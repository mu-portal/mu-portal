//! The verb `mu client`.

use std::cell::{Cell, RefCell};
use std::env::var_os;
use std::fs::{File, OpenOptions};
use std::io::{self, IsTerminal as _};
use std::os::unix::process::CommandExt as _;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, ExitCode, Stdio};
use std::time::Duration;

use clap::Args;
use jiff::tz::TimeZone;
use mu_client::{
    ClientError, ConfigScope, NamedWorld, OpenSurface, PortalClient, Refusal, SurfaceAnswer,
};
use mu_config::{Kind, Os, SurfaceName};
use mu_identity::private_file::{current_uid, private_dir};
use mu_model::Setup;
use tokio::net::UnixStream;

use crate::bootstrap::{BootstrapArgs, Place, Server};
use crate::journal::data_dir;
use crate::socket::socket_dir;

/// The log of a server that a client started, in the socket directory.
pub const SERVER_LOG: &str = "server.log";

/// Arguments of the client. `mu` and `mu client` both accept them.
#[derive(Clone, Debug, Default, Args)]
pub struct ClientArgs {
    #[command(flatten)]
    bootstrap: BootstrapArgs,
    /// The surface of this device to run. The first start with a name makes the surface.
    /// Without it, the client runs the surface `default`.
    #[arg(long, value_name = "name")]
    surface: Option<String>,
}

fn fail(error: &dyn std::fmt::Display) -> ExitCode {
    crate::fail("client", error)
}

/// The longest wait for a server to answer, when nothing sets one.
pub(crate) const DEFAULT_WAIT: Duration = Duration::from_secs(5);

/// The wait of `seconds`, or the reason that it is no wait. A value under 1 ns is no wait. A
/// finite value above the longest [`Duration`] is the longest one.
pub(crate) fn connect_wait(seconds: f64) -> Result<Duration, String> {
    if !seconds.is_finite() || seconds < 1e-9 {
        return Err(format!(
            "{seconds} is not a finite number of seconds of 1 ns or more"
        ));
    }
    Ok(Duration::try_from_secs_f64(seconds).unwrap_or(Duration::MAX))
}

/// The wait as the messages print it, such as `5 s` or `0.2 s`.
pub(crate) fn shown(wait: Duration) -> String {
    format!("{} s", wait.as_secs_f64())
}

/// The answer of `call` to `server`, or the error to print: the error of the call, or a server
/// that did not answer within its wait.
pub(crate) async fn answered<T>(
    server: &Server,
    call: impl Future<Output = Result<T, ClientError>>,
) -> Result<T, String> {
    let call = async {
        call.await
            .map_err(|error| format!("{}: {error}", server.url))
    };
    timed(call, server.wait, || server.no_answer()).await
}

/// The answer of `call`, or the text of `late` when `wait` ends first.
///
/// # Errors
///
/// The error of `call`, or the text of `late`.
pub(crate) async fn timed<T>(
    call: impl Future<Output = Result<T, String>>,
    wait: Duration,
    late: impl FnOnce() -> String,
) -> Result<T, String> {
    mu_client::within(wait, call)
        .await
        .unwrap_or_else(|_| Err(late()))
}

/// The clients of the terminal client on `server`: the first one runs the terminal client with
/// the default time limit of each call. The second one makes the steps before the screen opens,
/// with no time limit of its own, because the wait of the server bounds them.
fn terminal_clients(server: &Server) -> (PortalClient, PortalClient) {
    let client = server.limited_client();
    let steps = client.without_limit();
    (client, steps)
}

/// What answered on the socket before the first list.
pub(crate) enum Found {
    /// Nothing listens: the socket path has no file, or the connection is refused.
    Nothing,
    /// A connection opened, so a server listens.
    Listener,
}

/// Whether anything listens on `socket`, or the error of a connection that neither opened nor
/// found that nothing listens.
pub(crate) async fn listener(socket: &Path) -> io::Result<Found> {
    match UnixStream::connect(socket).await {
        Ok(_) => Ok(Found::Listener),
        Err(error)
            if matches!(
                error.kind(),
                io::ErrorKind::NotFound | io::ErrorKind::ConnectionRefused
            ) =>
        {
            Ok(Found::Nothing)
        }
        Err(error) => Err(error),
    }
}

/// The text for a surface that another client runs.
fn in_use(name: &str) -> String {
    format!(
        "the surface {name} is in use on this device. Start another one with mu client --surface <name>"
    )
}

/// The surface that a client runs, or the text of the refusal that leaves it with none.
type Runs = Result<Box<OpenSurface>, String>;

/// What a client runs after `answer` of `server` to its open. A client whose device cannot have a
/// surface runs with none, unless the user named one, which `is_named` says.
///
/// # Errors
///
/// The text of a surface that another client runs, of a refusal for a named surface, or of
/// another failure.
fn surface_of(
    answer: Result<SurfaceAnswer, ClientError>,
    is_named: bool,
    server: &str,
) -> Result<Runs, String> {
    match answer {
        Ok(SurfaceAnswer::Opened(open)) => Ok(Ok(open)),
        Ok(SurfaceAnswer::InUse(name)) => Err(in_use(&name)),
        Err(
            error @ ClientError::Refused {
                refusal: Refusal::PermissionDenied | Refusal::FailedPrecondition,
                ..
            },
        ) if !is_named => Ok(Err(error.reason())),
        Err(error) => Err(format!("{server}: {error}")),
    }
}

/// Runs the terminal client. Only the check of the surface name and the read of the server URL run
/// before the check of the terminal, so a client with no terminal creates no directory and no
/// file. If nothing listens on the socket, the
/// client starts a server in the background. It makes the first list of the worlds, waits for
/// the first store hash of `WatchConfig`, opens its surface and gets its client configuration, all
/// within one wait of `connect_wait`, before the screen opens.
pub fn run(args: &ClientArgs) -> ExitCode {
    let surface = match args.surface.as_deref().map(SurfaceName::new).transpose() {
        Ok(surface) => surface,
        Err(error) => return fail(&error),
    };
    let server = match args.bootstrap.server() {
        Ok(server) => server,
        Err(error) => return fail(&error),
    };
    if !io::stdin().is_terminal() || !io::stdout().is_terminal() {
        return fail(&"stdin and stdout must be a terminal");
    }
    let reach = match Reach::new(&server) {
        Ok(reach) => reach,
        Err(error) => return fail(&error),
    };
    let runtime = match tokio::runtime::Runtime::new() {
        Ok(runtime) => runtime,
        Err(error) => return fail(&error),
    };
    runtime.block_on(async {
        let result = screen(&server, &reach, surface.as_ref()).await;
        server.close().await;
        match result {
            Ok(warning) => {
                if let Some(warning) = warning {
                    crate::warn("client", &warning);
                }
                ExitCode::SUCCESS
            }
            Err(error) => fail(&error),
        }
    })
}

/// Reaches the server, and runs the terminal client on it to its end, with the surface `named` or
/// else the surface `default`. Gives the warning that came after the last frame.
async fn screen(
    server: &Server,
    reach: &Reach,
    named: Option<&SurfaceName>,
) -> Result<Option<String>, String> {
    let (client, steps) = terminal_clients(server);
    let name = server.shown();
    let failed = |error: ClientError| format!("{name}: {error}");
    let list = reach.list(&steps);
    // Opens the watch once to make sure that the server serves it; the driver of the core opens
    // its own watch, whose first hash covers any reload in between.
    let hash = async {
        let mut hashes = steps.watch_config().await.map_err(failed)?;
        hashes
            .next()
            .await
            .map_err(failed)?
            .ok_or_else(|| format!("{name}: the watch of the configuration ended"))
    };
    let start = async {
        let surface = named.map_or(SurfaceName::DEFAULT, SurfaceName::as_str);
        let answer = steps.open_surface(surface).await;
        let surface = surface_of(answer, named.is_some(), &name)?;
        let scope = surface.as_ref().map_or(ConfigScope::Own, |open| {
            ConfigScope::Surface(open.opened().surface.id)
        });
        let config = steps
            .client_config(Kind::Tui.name(), Os::current().name(), scope)
            .await
            .map_err(failed)?;
        Ok((surface, config))
    };
    let late = || reach.late();
    let (surface, config) = Box::pin(in_one_wait(server.wait, list, hash, start, late)).await?;
    // The system gives no zone in a container with no zone data, so the times are in UTC there.
    let zone = TimeZone::try_system().unwrap_or(TimeZone::UTC);
    let (core, port) = mu_model::core(Setup {
        zone: zone.clone(),
        configuration: Some(config),
        drafts: data_dir(var_os("XDG_DATA_HOME"), var_os("HOME")),
        surface: surface
            .as_ref()
            .map(|open| open.opened().clone())
            .map_err(Clone::clone),
        ..Setup::new(Kind::Tui)
    });
    let drive = |listener| mu_model::drive(port, client, surface.ok(), listener);
    let warning = mu_tui::run(core.clone(), mu_model::system_ms, zone, drive)
        .await
        .map_err(|error| error.to_string())?;
    let Some(name) = core.snapshot().lost_surface else {
        return Ok(warning);
    };
    if let Some(warning) = warning {
        crate::warn("client", &warning);
    }
    Err(in_use(&name))
}

/// The way to one server: its address and its wait, its log, the last error of a start, and
/// whether this verb started it. A verb that reaches a server on this machine makes sure that the
/// socket directory is private, starts a server when nothing listens, and waits for its answer. It
/// never starts a joined server.
pub(crate) struct Reach {
    server: Server,
    /// The socket and the log of a server on this machine.
    local: Option<(PathBuf, PathBuf)>,
    started: Cell<bool>,
    last_error: RefCell<Option<ClientError>>,
}

impl Reach {
    /// The way to `server`.
    ///
    /// # Errors
    ///
    /// The text of a socket directory that the verb cannot make or read, or that is not private
    /// to this user.
    pub(crate) fn new(server: &Server) -> Result<Self, String> {
        let local = match &server.place {
            Place::Joined(_) => None,
            Place::Local(socket) => {
                let dir = socket_dir(socket);
                private_dir(dir, current_uid()).map_err(|error| error.to_string())?;
                Some((socket.clone(), dir.join(SERVER_LOG)))
            }
        };
        Ok(Self {
            server: server.clone(),
            local,
            started: Cell::new(false),
            last_error: RefCell::new(None),
        })
    }

    /// Lists the worlds of the server one time if a server listens. If nothing listens, it starts
    /// a server and tries the list until the server answers. The caller bounds the wait.
    ///
    /// # Errors
    ///
    /// The text of a failed start, a failed connection, or a failed list.
    pub(crate) async fn list(&self, client: &PortalClient) -> Result<(), String> {
        self.first_list(client, async |client| client.list_worlds().await.map(drop))
            .await
    }

    /// The listed world with exactly the name `name`, or none. It reads the list as
    /// [`Reach::list`] does, so it starts a server if nothing listens.
    ///
    /// # Errors
    ///
    /// The text of a failed start, a failed connection, or a failed list.
    pub(crate) async fn named(
        &self,
        client: &PortalClient,
        name: &str,
    ) -> Result<Option<NamedWorld>, String> {
        self.first_list(client, async |client| client.world_named(name).await)
            .await
    }

    /// The answer of `read`, a call that lists the worlds. If a server listens, `read` runs one
    /// time. If nothing listens, it starts a server and tries `read` until the server answers.
    async fn first_list<T>(
        &self,
        client: &PortalClient,
        read: impl AsyncFn(&PortalClient) -> Result<T, ClientError>,
    ) -> Result<T, String> {
        let name = self.server.shown();
        let found = match &self.local {
            None => Ok(Found::Listener),
            Some((socket, _)) => listener(socket).await,
        };
        match (found, &self.local) {
            (Ok(Found::Nothing), Some((socket, log))) => {
                start_server(socket, log, None)?;
                self.started.set(true);
                Ok(answers(client, &self.last_error, read).await)
            }
            (Ok(_), _) => read(client)
                .await
                .map_err(|error| format!("{name}: {error}")),
            (Err(error), _) => Err(format!("{name}: {error}")),
        }
    }

    /// The text of a wait that ended. For a server that this verb started, it names the last
    /// error and the log of the server.
    pub(crate) fn late(&self) -> String {
        let late = self.server.no_answer();
        let Some((_, log)) = self.local.as_ref().filter(|_| self.started.get()) else {
            return late;
        };
        let cause = self
            .last_error
            .borrow()
            .as_ref()
            .map_or_else(String::new, |error| format!("; the last error was {error}"));
        format!("{late}{cause}; read {}", log.display())
    }
}

/// The answer of `config`, after `list` and then `hash` succeed, or the first error. All three
/// steps run within one wait of `wait`, and the text of `late` is a wait that ended first.
async fn in_one_wait<A, B, C>(
    wait: Duration,
    list: impl Future<Output = Result<A, String>>,
    hash: impl Future<Output = Result<B, String>>,
    config: impl Future<Output = Result<C, String>>,
    late: impl FnOnce() -> String,
) -> Result<C, String> {
    let steps = async {
        list.await?;
        hash.await?;
        config.await
    };
    timed(steps, wait, late).await
}

/// Starts `mu server` for `socket` in its own process group, with stdout and stderr appended to
/// `log`. It runs the command name of this process, so a later restart follows a link that an
/// upgrade changed. Without `config`, the server finds its directory from the environment that
/// it inherits.
pub(crate) fn start_server(
    socket: &Path,
    log: &Path,
    config: Option<&Path>,
) -> Result<Child, String> {
    let log_failed = |error: io::Error| format!("{}: {error}", log.display());
    let file: File = OpenOptions::new()
        .create(true)
        .append(true)
        .open(log)
        .map_err(log_failed)?;
    let program = std::env::args_os()
        .next()
        .map_or_else(std::env::current_exe, |name| Ok(name.into()))
        .map_err(|error| format!("the path of mu: {error}"))?;
    let mut command = Command::new(&program);
    command.arg("server").arg("--socket").arg(socket);
    if let Some(config) = config {
        command.arg("--config").arg(config);
    }
    command
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(file.try_clone().map_err(log_failed)?)
        .stderr(file)
        .spawn()
        .map_err(|error| format!("cannot run {}: {error}", program.display()))
}

/// Tries `read`, a call that lists the worlds, with the backoff of the resume until it succeeds.
/// It gives the answer, and keeps the last error in `last`.
async fn answers<T>(
    client: &PortalClient,
    last: &RefCell<Option<ClientError>>,
    read: impl AsyncFn(&PortalClient) -> Result<T, ClientError>,
) -> T {
    let mut backoff = mu_client::backoff();
    loop {
        match read(client).await {
            Ok(answer) => return answer,
            Err(error) => *last.borrow_mut() = Some(error),
        }
        let step = backoff.next().unwrap_or(DEFAULT_WAIT);
        tokio::time::sleep(step).await;
    }
}

#[cfg(test)]
mod tests {
    use mu_client::Code;

    use super::*;

    #[tokio::test]
    async fn the_terminal_client_has_the_default_limit() {
        let socket = PathBuf::from("/nonexistent/s.sock");
        let server = Server::local(
            "unix:///nonexistent/s.sock".to_owned(),
            socket,
            DEFAULT_WAIT,
        );
        let (client, steps) = terminal_clients(&server);
        assert_eq!(
            (client.limit(), steps.limit()),
            (Some(mu_client::CALL_LIMIT), None)
        );
    }

    #[test]
    fn another_failure_of_the_open_ends_the_start() {
        for is_named in [false, true] {
            let answer = Err(ClientError::Failed {
                code: Code::Internal,
                message: "no answer".to_owned(),
            });
            let result = surface_of(answer, is_named, "the server").map(|_| ());
            let expected = "the server: internal: no answer";
            assert_eq!(result, Err(expected.to_owned()));
        }
    }

    #[test]
    fn a_wait_beyond_the_longest_duration_is_the_longest() {
        assert_eq!(connect_wait(1e20), Ok(Duration::MAX));
    }

    #[test]
    fn a_wait_of_one_nanosecond_is_a_wait() {
        assert_eq!(connect_wait(1e-9), Ok(Duration::from_nanos(1)));
    }

    /// A step that takes `seconds` of the paused clock and succeeds.
    async fn step(seconds: f64) -> Result<(), String> {
        tokio::time::sleep(Duration::from_secs_f64(seconds)).await;
        Ok(())
    }

    #[tokio::test(start_paused = true)]
    async fn one_wait_covers_the_three_steps() {
        let wait = Duration::from_secs(1);
        let late = || "late".to_owned();
        let on_time = in_one_wait(wait, step(0.3), step(0.3), step(0.3), late).await;
        let too_late = in_one_wait(wait, step(0.4), step(0.4), step(0.4), late).await;
        assert_eq!((on_time, too_late), (Ok(()), Err("late".to_owned())));
    }
}
