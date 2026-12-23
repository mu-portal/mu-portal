//! The values that a client needs before a server answers: the URL of the server, with the
//! longest wait for an answer, and the name of the device.

use std::ffi::OsString;
use std::path::PathBuf;
use std::time::Duration;

use clap::Args;
use mu_client::PortalClient;
use mu_config::DeviceName;
use mu_identity::link;
use mu_remote::transport::RemoteTransport;
use url::Url;

use crate::client::{DEFAULT_WAIT, connect_wait, shown};
use crate::joined;
use crate::socket::SocketArgs;

/// The variable that names the server URL.
pub const SERVER_ENV: &str = "MU_SERVER";
/// The variable that names the device.
pub const DEVICE_ENV: &str = "MU_DEVICE";

/// The query option of the longest wait for an answer.
const CONNECT_WAIT: &str = "connect_wait";

/// The scheme of a server on this machine.
const LOCAL: &str = "unix";
/// The scheme of a joined server.
const JOINED: &str = "mu";

/// The longest wait for a joined server to answer, when nothing sets one.
pub(crate) const JOINED_WAIT: Duration = Duration::from_secs(15);

/// The longest wait for the end of the connection to a joined server.
const GOODBYE_MAX: Duration = Duration::from_secs(1);

/// The flags of the server URL and of the device name.
#[derive(Clone, Debug, Default, Args)]
pub struct BootstrapArgs {
    #[arg(
        long,
        env = SERVER_ENV,
        value_name = "URL",
        help = "The URL of the server: mu:// and the name of a joined server, or unix:// and the \
                path of a socket. The query option connect_wait sets the seconds to wait for an \
                answer"
    )]
    server: Option<String>,
    /// The name of this device: `--device`, then `MU_DEVICE`, then the host name in lowercase.
    #[arg(
        long,
        value_name = "NAME",
        help = "The name of this device. The default is MU_DEVICE, then the host name in lowercase"
    )]
    device: Option<String>,
}

/// The server that a client calls.
#[derive(Clone, Debug)]
pub struct Server {
    /// The URL as the messages name it.
    pub url: String,
    /// Where the server is.
    pub place: Place,
    /// The longest wait for an answer.
    pub wait: Duration,
}

/// Where a server is.
#[derive(Clone, Debug)]
pub enum Place {
    /// On this machine, at the path of its socket.
    Local(PathBuf),
    /// On another machine that this device joined.
    Joined(RemoteTransport),
}

/// A server on this machine, for the verbs that work only on the host of a server.
#[derive(Clone, Debug)]
pub struct HostServer {
    /// The server at `socket`.
    pub server: Server,
    /// The path of the socket.
    pub socket: PathBuf,
}

impl Server {
    /// The server at `socket`, which the messages name `url`.
    #[must_use]
    pub const fn local(url: String, socket: PathBuf, wait: Duration) -> Self {
        Self {
            url,
            place: Place::Local(socket),
            wait,
        }
    }

    /// The server as the message of a failed call names it: the path of its socket, or its URL.
    #[must_use]
    pub fn shown(&self) -> String {
        match &self.place {
            Place::Local(socket) => socket.display().to_string(),
            Place::Joined(_) => self.url.clone(),
        }
    }

    /// A client of the server, whose calls have no time limit of their own. Make it in the
    /// runtime of its calls.
    #[must_use]
    pub fn client(&self) -> PortalClient {
        self.limited_client().without_limit()
    }

    /// A client of the server with the default time limit of each call.
    #[must_use]
    pub fn limited_client(&self) -> PortalClient {
        match &self.place {
            Place::Local(socket) => PortalClient::unix(socket),
            Place::Joined(transport) => PortalClient::over(transport.clone()),
        }
    }

    /// Ends the connection to a joined server, so that the server knows at once that the device
    /// is gone.
    pub async fn close(&self) {
        if let Place::Joined(transport) = &self.place {
            // A server that is gone answers no goodbye.
            let _ = tokio::time::timeout(GOODBYE_MAX, transport.close()).await;
            if let Some(error) = transport.unstored() {
                crate::report(&format_args!(
                    "mu: the new address of {} is not stored: {error}",
                    self.url
                ));
            }
        }
    }

    /// The message of a server that did not answer within its wait.
    #[must_use]
    pub fn no_answer(&self) -> String {
        let cause = match self.place {
            Place::Local(_) => "",
            Place::Joined(_) => ": it does not run, or it has no paired device",
        };
        format!(
            "the server on {} did not answer within {}{cause}",
            self.url,
            shown(self.wait)
        )
    }
}

impl BootstrapArgs {
    /// The server of a client verb: of `--server`, then of `MU_SERVER`, then the only joined
    /// server, then the default socket. An empty value counts as unset.
    ///
    /// # Errors
    ///
    /// The text of [`server_of`].
    pub fn server(&self) -> Result<Server, String> {
        server_of(self.server.as_deref())
    }

    /// The server of a verb of the host, as [`host_server_of`] finds it.
    ///
    /// # Errors
    ///
    /// The text that names the URL and the reason.
    pub fn host_server(&self) -> Result<HostServer, String> {
        Ok(host_server_of(self.server.as_deref())?)
    }

    /// The device of `--device`, then of `MU_DEVICE`, then the host name in lowercase.
    ///
    /// # Errors
    ///
    /// The text that names the bad name.
    pub fn device(&self) -> Result<DeviceName, String> {
        device_name(
            self.device.as_deref(),
            std::env::var_os(DEVICE_ENV),
            host_name,
        )
    }
}

/// The host name of the machine in lowercase.
pub(crate) fn host_name() -> String {
    rustix::system::uname()
        .nodename()
        .to_string_lossy()
        .to_lowercase()
}

/// The device of `flag`, then of the variable `var`, then of `host`. An empty variable counts
/// as unset, and an empty flag is a bad name.
///
/// # Errors
///
/// The text that names the bad name. A bad host name also names `--device`.
pub fn device_name(
    flag: Option<&str>,
    var: Option<OsString>,
    host: impl FnOnce() -> String,
) -> Result<DeviceName, String> {
    if let Some(name) = user_name(flag, var)? {
        return Ok(name);
    }
    let host = host();
    DeviceName::new(&host).map_err(|error| {
        format!(
            "the host name {host:?} is not a device name, so set --device or {DEVICE_ENV}: {}",
            error.reason
        )
    })
}

/// The device of `flag`, then of the variable `MU_DEVICE`, or none if the user named none.
///
/// # Errors
///
/// The text that names the bad name.
pub fn given_device(flag: Option<&str>) -> Result<Option<DeviceName>, String> {
    user_name(flag, std::env::var_os(DEVICE_ENV))
}

fn user_name(flag: Option<&str>, var: Option<OsString>) -> Result<Option<DeviceName>, String> {
    if let Some(name) = flag {
        return DeviceName::new(name)
            .map(Some)
            .map_err(|error| error.to_string());
    }
    var.filter(|name| !name.is_empty())
        .map(|name| DeviceName::new(&name.to_string_lossy()))
        .transpose()
        .map_err(|error| format!("{DEVICE_ENV}: {error}"))
}

/// The server of the URL `url` for a client verb. For none, it is the only joined server, or the
/// default socket if the device joined no server. An empty value counts as none.
///
/// # Errors
///
/// The text that names the URL and the reason. The text for a link of `mu pair` does not hold the
/// link, because the link is a secret. With no URL and more than one joined server, the text names
/// the servers.
pub fn server_of(url: Option<&str>) -> Result<Server, String> {
    let joined = |url: String, name: &str, wait: Option<Duration>| {
        let wait = wait.unwrap_or(JOINED_WAIT);
        let transport = joined::transport(name, wait).map_err(|error| format!("{url}: {error}"))?;
        Ok(Server {
            url,
            place: Place::Joined(transport),
            wait,
        })
    };
    let Some(url) = given(url) else {
        return joined::only_server()?.map_or_else(
            || Ok(default_server().server),
            |name| joined(format!("{JOINED}://{name}"), name.as_str(), None),
        );
    };
    match parse_url(url)? {
        (Target::Socket(socket), wait) => Ok(at_socket(url, socket, wait).server),
        (Target::Name(name), wait) => joined(url.to_owned(), &name, wait),
    }
}

/// Why a URL gives no server to a verb of the host. Each text names the URL, but the text for a
/// link of `mu pair` does not hold the link, because the link is a secret.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum HostError {
    /// The URL is not one of `mu`.
    Url(String),
    /// The URL of a joined server.
    Joined(String),
}

impl From<HostError> for String {
    fn from(error: HostError) -> Self {
        match error {
            HostError::Url(text) | HostError::Joined(text) => text,
        }
    }
}

/// The server of the URL `url` for a verb of the host, or of the default socket for none. It
/// never reads the pairing file.
///
/// # Errors
///
/// A [`HostError`] for a bad URL and for the URL of a joined server.
pub fn host_server_of(url: Option<&str>) -> Result<HostServer, HostError> {
    let Some(url) = given(url) else {
        return Ok(default_server());
    };
    match parse_url(url).map_err(HostError::Url)? {
        (Target::Socket(socket), wait) => Ok(at_socket(url, socket, wait)),
        (Target::Name(_), _) => Err(HostError::Joined(format!(
            "{url}: this command works only on the host of the server"
        ))),
    }
}

/// `url`, if it is not empty.
fn given(url: Option<&str>) -> Option<&str> {
    url.filter(|url| !url.is_empty())
}

/// The server at the default socket.
fn default_server() -> HostServer {
    let socket = SocketArgs::default().resolve();
    at_socket(&format!("{LOCAL}://{}", socket.display()), socket, None)
}

fn at_socket(url: &str, socket: PathBuf, wait: Option<Duration>) -> HostServer {
    let wait = wait.unwrap_or(DEFAULT_WAIT);
    HostServer {
        server: Server::local(url.to_owned(), socket.clone(), wait),
        socket,
    }
}

/// What a server URL names.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Target {
    /// The path of a socket.
    Socket(PathBuf),
    /// The name of a joined server.
    Name(String),
}

/// What `text` names, and its `connect_wait`. A URL is `unix://` and an absolute path with percent
/// escapes, or `mu://` and the name of a joined server.
///
/// # Errors
///
/// The text that names the URL and the reason. The text for a link of `mu pair` does not hold the
/// link, because the link is a secret.
fn parse_url(text: &str) -> Result<(Target, Option<Duration>), String> {
    let start = text.trim_start().get(..link::START.len());
    if start.is_some_and(|start| start.eq_ignore_ascii_case(link::START)) {
        return Err("the server URL is a link of mu pair: give the link to mu join".to_owned());
    }
    let refused = |reason: &str| format!("{text}: {reason}");
    let url = Url::parse(text).map_err(|error| refused(&error.to_string()))?;
    if !matches!(url.scheme(), LOCAL | JOINED) {
        return Err(refused(&format!(
            "the scheme is {}: a server URL is {LOCAL}:// and the path of a socket, or {JOINED}:// \
             and the name of a joined server",
            url.scheme()
        )));
    }
    if url.fragment().is_some() {
        return Err(refused("a server URL has no fragment"));
    }
    let target = if url.scheme() == LOCAL {
        Target::Socket(socket_of(&url).map_err(refused)?)
    } else {
        Target::Name(name_of(&url).map_err(refused)?)
    };
    let mut wait = None;
    for (name, value) in url.query_pairs() {
        if name != CONNECT_WAIT {
            return Err(refused(&format!(
                "{name} is no option: the only option is {CONNECT_WAIT}"
            )));
        }
        if wait.is_some() {
            return Err(refused(&format!("{CONNECT_WAIT} is there twice")));
        }
        let seconds: f64 = value
            .parse()
            .map_err(|_| refused(&format!("{CONNECT_WAIT}: {value:?} is not a number")))?;
        wait = Some(
            connect_wait(seconds)
                .map_err(|reason| refused(&format!("{CONNECT_WAIT}: {reason}")))?,
        );
    }
    Ok((target, wait))
}

/// The path of the socket in `url`, or the reason that it has none.
fn socket_of(url: &Url) -> Result<PathBuf, &'static str> {
    if !url.has_authority() {
        return Err("write unix:// and an absolute path");
    }
    if url.host_str().is_some_and(|host| !host.is_empty()) {
        return Err("a server URL has no host after unix://");
    }
    url.to_file_path().map_err(|()| "the path is not absolute")
}

/// The name of the joined server in `url`, or the reason that it has none.
fn name_of(url: &Url) -> Result<String, &'static str> {
    let name = url.host_str().filter(|name| !name.is_empty());
    let name = name.ok_or("write mu:// and the name of a joined server")?;
    if url.port().is_some() || !url.username().is_empty() || url.password().is_some() {
        return Err("the URL of a joined server has no port, no user and no password");
    }
    if !url.path().is_empty() {
        return Err("the URL of a joined server has no path");
    }
    Ok(name.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_bad_host_name_names_the_device_flag() {
        let error = device_name(None, None, || "my mac".to_owned()).unwrap_err();
        assert!(
            error.contains("\"my mac\"") && error.contains("--device"),
            "{error}"
        );
    }

    #[test]
    fn a_decoded_path() {
        let socket = Target::Socket(PathBuf::from("/tmp/a b/s.sock"));
        assert_eq!(parse_url("unix:///tmp/a%20b/s.sock"), Ok((socket, None)));
    }
}
