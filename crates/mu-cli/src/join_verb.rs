//! The verbs `mu join` and `mu leave`: the servers of this device.

use std::io::{self, BufRead, IsTerminal as _};
use std::path::PathBuf;
use std::process::ExitCode;

use clap::Args;
use mu_config::DeviceName;
use mu_identity::link::Link;
use mu_remote::join::{Joining, Named};
use mu_remote::store::{JoinedServer, PairingFile};
use secrecy::SecretString;
use tokio::runtime::Runtime;

use crate::bootstrap::{JOINED_WAIT, host_name};
use crate::name_offer::{host_or_offer, offer};
use crate::{joined, password};

const JOIN: &str = "join";
const LEAVE: &str = "leave";

/// Arguments of `mu join`.
#[derive(Clone, Debug, Args)]
pub struct JoinArgs {
    #[arg(
        long,
        value_name = "NAME",
        help = "The name of this device on the server. The default is the host name in \
                lowercase"
    )]
    device: Option<String>,
    /// The name of the server on this device. The default is the name in the link
    #[arg(long, value_name = "NAME")]
    name: Option<String>,
}

/// Arguments of `mu leave`.
#[derive(Clone, Debug, Args)]
pub struct LeaveArgs {
    /// The name of the server
    name: String,
}

/// Runs `mu join`.
pub fn join(args: &JoinArgs) -> ExitCode {
    match joined_server(args, &mut io::stdin().lock()) {
        Ok(name) => crate::print(JOIN, &format!("{name}: joined\n")),
        Err(error) => crate::fail(JOIN, &error),
    }
}

/// Writes `text` as one line to stderr.
fn say(text: &str) {
    crate::report(&format_args!("mu {JOIN}: {text}"));
}

/// The path of the pairing file.
fn file_path() -> Result<PathBuf, String> {
    joined::pairing_path()
        .ok_or_else(|| "the pairing file has no directory: set XDG_DATA_HOME or HOME".to_owned())
}

/// Pairs this device with the server of the link on `input`, and gives the name of the server.
fn joined_server(args: &JoinArgs, input: &mut impl BufRead) -> Result<DeviceName, String> {
    let wanted = args
        .name
        .as_deref()
        .map(DeviceName::new)
        .transpose()
        .map_err(|error| format!("--name: {error}"))?;
    let given = args
        .device
        .as_deref()
        .map(DeviceName::new)
        .transpose()
        .map_err(|error| error.to_string())?;
    if io::stdin().is_terminal() {
        say("paste the link of mu pair, and press Enter");
    }
    let text = password::first_line(input, "link").map_err(|error| error.to_string())?;
    let link = Link::parse(&SecretString::from(text)).map_err(|error| error.to_string())?;
    let device = match given {
        Some(name) => name,
        None => host_or_offer(&host_name(), "--device", input, &mut say)?,
    };
    let text = |error: mu_identity::private_file::PrivateFileError| error.to_string();
    let file = PairingFile::open_or_create(&file_path()?).map_err(text)?;
    let mut name = wanted.unwrap_or_else(|| link.name.clone());
    let servers = file.servers().map_err(text)?;
    while servers
        .iter()
        .any(|server| server.name == name && server.key != link.server)
    {
        let why = format!("this device joined another server with the name {name}");
        name = offer(&why, "--name", input, &mut say)?;
    }
    pair(&file, &link, device, input)?;
    let server = JoinedServer {
        name: name.clone(),
        key: link.server,
        reach: link.reach,
    };
    file.put(&server).map_err(|error| {
        format!(
            "the host paired this device, but this device could not store the server: {error}. \
             Repair the file, and run mu pair and mu join again"
        )
    })?;
    Ok(name)
}

/// Runs the steps of the pairing up to the yes of the host.
fn pair(
    file: &PairingFile,
    link: &Link,
    mut device: DeviceName,
    input: &mut impl BufRead,
) -> Result<(), String> {
    let runtime = Runtime::new().map_err(|error| error.to_string())?;
    let start = Joining::start(file.key(), link, &device, JOINED_WAIT);
    let (mut joining, mut named) = runtime.block_on(start).map_err(|error| error.to_string())?;
    let mut steps = || {
        loop {
            match named {
                Named::InUse => {
                    let why = format!("another device of the server has the name {device}");
                    device = offer(&why, "--device", input, &mut say)?;
                    named = runtime
                        .block_on(joining.rename(&device))
                        .map_err(|error| error.to_string())?;
                }
                Named::Code(code) => {
                    say(&format!(
                        "the code is {code}. Compare it with the code on the host, and answer there"
                    ));
                    return runtime
                        .block_on(joining.finish())
                        .map_err(|error| error.to_string());
                }
            }
        }
    };
    let paired = steps();
    runtime.block_on(joining.close());
    paired
}

/// Runs `mu leave`.
pub fn leave(args: &LeaveArgs) -> ExitCode {
    match left(&args.name) {
        Ok(()) => {
            crate::report(&format_args!(
                "mu {LEAVE}: the server still knows this device until its owner runs mu device \
                 revoke on the host"
            ));
            crate::print(LEAVE, &format!("{}: left\n", args.name))
        }
        Err(error) => crate::fail(LEAVE, &error),
    }
}

fn left(name: &str) -> Result<(), String> {
    let file = joined::open()?;
    if let Some(file) = &file
        && file.remove(name).map_err(|error| error.to_string())?
    {
        return Ok(());
    }
    Err(joined::unknown(name, &joined::servers_of(file.as_ref())?))
}
