//! The verbs `mu device list` and `mu device revoke`: the paired devices of a server.

use std::fmt::Write as _;
use std::process::ExitCode;

use clap::{Args, Subcommand};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use mu_proto as proto;

use crate::bootstrap::{SERVER_ENV, host_server_of};
use crate::remote::call;

const VERB: &str = "device";

/// How many characters of a key hash a list shows.
const HASH_SHOWN: usize = 16;

/// Arguments of `mu device`.
#[derive(Clone, Debug, Args)]
pub struct DeviceArgs {
    #[command(subcommand)]
    command: DeviceCommand,
}

#[derive(Clone, Debug, Subcommand)]
enum DeviceCommand {
    /// List the paired devices
    List(HostArgs),
    /// Remove a paired device, and end its connections
    Revoke {
        /// The name of the device
        name: String,
        #[command(flatten)]
        host: HostArgs,
    },
}

#[derive(Clone, Debug, Args)]
struct HostArgs {
    #[arg(
        long,
        env = SERVER_ENV,
        value_name = "URL",
        help = "The URL of the server: unix:// and the path of its socket. The query option \
                connect_wait sets the seconds to wait for an answer"
    )]
    server: Option<String>,
}

/// Runs one verb of `mu device`.
pub fn run(args: &DeviceArgs) -> ExitCode {
    let text = match &args.command {
        DeviceCommand::List(host) => list(host),
        DeviceCommand::Revoke { name, host } => revoke(name, host),
    };
    match text {
        Ok(text) => crate::print_filtered(VERB, &text),
        Err(error) => crate::fail(VERB, &error),
    }
}

fn list(host: &HostArgs) -> Result<String, String> {
    let server = host_server_of(host.server.as_deref())?.server;
    let devices = call(&server, async |client| client.list_devices().await)?;
    Ok(table(&devices, &TimeZone::system()))
}

fn revoke(name: &str, host: &HostArgs) -> Result<String, String> {
    let server = host_server_of(host.server.as_deref())?.server;
    call(&server, async |client| client.revoke_device(name).await)?;
    Ok(format!("{name}: revoked\n"))
}

/// One line for each of `devices`, in their order, with the days of `zone`.
fn table(devices: &[proto::Device], zone: &TimeZone) -> String {
    if devices.is_empty() {
        return "no paired devices\n".to_owned();
    }
    let width = devices.iter().map(|device| device.name.len()).max();
    let width = width.unwrap_or_default();
    let mut text = String::new();
    for device in devices {
        let scope = match device.scope.as_known() {
            Some(proto::DeviceScope::Read) => "read",
            Some(proto::DeviceScope::Play) => "play",
            Some(proto::DeviceScope::Owner) => "owner",
            Some(proto::DeviceScope::Unspecified) | None => "?",
        };
        let day = Timestamp::from_millisecond(device.paired_ms).map_or_else(
            |_| "?".to_owned(),
            |time| zone.to_datetime(time).date().to_string(),
        );
        let state = if device.connected {
            "connected"
        } else {
            "not connected"
        };
        let hash: String = device.key_hash.chars().take(HASH_SHOWN).collect();
        let name = &device.name;
        let _ = writeln!(text, "{name:width$}  {scope:5}  {day}  {state:13}  {hash}");
    }
    text
}
