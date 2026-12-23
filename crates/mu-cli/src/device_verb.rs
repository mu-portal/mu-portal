//! The verbs `mu device list`, `mu device revoke` and `mu device forget`: the paired devices of a
//! server, and the clients on its host.

use std::fmt::Write as _;
use std::io::{self, Write as _};
use std::process::ExitCode;

use clap::{Args, Subcommand};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use mu_client::PortalClient;
use mu_config::DevicePattern;
use mu_proto as proto;

use crate::bootstrap::{SERVER_ENV, Server, host_server_of};
use crate::client::answered;
use crate::question::yes_from_stdin;
use crate::remote::{self, call};

const VERB: &str = "device";

/// How many characters of a key hash a list shows.
const HASH_SHOWN: usize = 16;

/// What a list shows for a value that a device does not have.
const NONE: &str = "-";

/// Arguments of `mu device`.
#[derive(Clone, Debug, Args)]
pub struct DeviceArgs {
    #[command(subcommand)]
    command: DeviceCommand,
}

#[derive(Clone, Debug, Subcommand)]
enum DeviceCommand {
    /// List the paired devices and the clients on the host, with their last use
    List(HostArgs),
    /// Remove a paired device, and end its connections
    Revoke {
        /// The name of the device
        name: String,
        #[command(flatten)]
        host: HostArgs,
    },
    /// Remove what the server keeps about clients on the host that are not attached
    Forget(ForgetArgs),
}

#[derive(Clone, Debug, Args)]
struct ForgetArgs {
    #[arg(
        value_name = "PATTERN",
        value_parser = DevicePattern::new,
        required_unless_present = "all",
        help = "The device names. In a pattern, * is any text and ? is one character. Put quotes \
                around such a pattern, because a shell reads * and ? first"
    )]
    patterns: Vec<DevicePattern>,
    /// Remove each client on the host that is not attached
    #[arg(long, conflicts_with = "patterns")]
    all: bool,
    /// Ask no question
    #[arg(long)]
    yes: bool,
    #[command(flatten)]
    host: HostArgs,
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
        DeviceCommand::Forget(args) => return forget(args),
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

/// Removes the records that `args` names, and says what stays.
fn forget(args: &ForgetArgs) -> ExitCode {
    let forgotten = host_server_of(args.host.server.as_deref())
        .map_err(String::from)
        .and_then(|host| {
            let server = host.server;
            remote::run(&server, async |client| {
                Box::pin(forget_on(&server, &client, args)).await
            })
        });
    let Forgotten { names, stays } = match forgotten {
        Ok(forgotten) => forgotten,
        Err(error) => return crate::fail(VERB, &error),
    };
    let mut text = String::new();
    for name in &names {
        let _ = writeln!(text, "{name}: forgotten");
    }
    let printed = crate::print_filtered(VERB, &text);
    if stays { ExitCode::from(1) } else { printed }
}

/// What `mu device forget` did.
struct Forgotten {
    /// The names whose records are gone.
    names: Vec<String>,
    /// Whether something stays that a pattern named.
    stays: bool,
}

async fn forget_on(
    server: &Server,
    client: &PortalClient,
    args: &ForgetArgs,
) -> Result<Forgotten, String> {
    let devices = Box::pin(answered(server, client.list_devices())).await?;
    let (found, kept) = if args.all {
        let found = devices.iter().filter(|device| is_removable(device));
        (found.collect(), Vec::new())
    } else {
        chosen(&devices, &args.patterns)
    };
    for line in &kept {
        crate::report(&format_args!("mu {VERB}: {line}"));
    }
    let mut stays = !kept.is_empty();
    if found.is_empty() {
        return Ok(Forgotten {
            names: Vec::new(),
            stays,
        });
    }
    if !args.yes && !is_wanted(&found).await {
        return Err("nothing is forgotten".to_owned());
    }
    let names = found.iter().map(|device| device.name.clone()).collect();
    let answer = Box::pin(answered(server, client.forget_devices(names))).await?;
    for name in &answer.attached {
        stays = true;
        crate::report(&format_args!("mu {VERB}: {}", attached(name)));
    }
    Ok(Forgotten {
        names: answer.forgotten,
        stays,
    })
}

/// Whether `mu device forget` can remove the record of `device`.
const fn is_removable(device: &proto::Device) -> bool {
    device.on_host && !device.attached
}

/// The devices of `devices` that `patterns` name and that can go, and a line for each thing that
/// the patterns name and that stays.
fn chosen<'a>(
    devices: &'a [proto::Device],
    patterns: &[DevicePattern],
) -> (Vec<&'a proto::Device>, Vec<String>) {
    let named =
        |device: &proto::Device| patterns.iter().any(|pattern| pattern.matches(&device.name));
    let (found, stay): (Vec<_>, Vec<_>) = devices
        .iter()
        .filter(|device| named(device))
        .partition(|device| is_removable(device));
    let stay = stay.into_iter().map(|device| {
        let name = &device.name;
        if device.on_host {
            attached(name)
        } else {
            format!("{name}: a paired device stays, and mu device revoke {name} removes it")
        }
    });
    let unknown = patterns
        .iter()
        .filter(|pattern| !devices.iter().any(|device| pattern.matches(&device.name)))
        .map(|pattern| format!("{}: no client on the host has this name", pattern.as_str()));
    (found, stay.chain(unknown).collect())
}

/// The line for the client `name` that stays because it is attached.
fn attached(name: &str) -> String {
    format!("{name}: a client is attached, so its record stays")
}

/// Shows `devices` with their last use, and asks whether they go.
async fn is_wanted(devices: &[&proto::Device]) -> bool {
    let zone = TimeZone::system();
    let width = width_of(devices.iter().map(|device| device.name.as_str()));
    for device in devices {
        let name = &device.name;
        crate::report(&format_args!("{name:width$}  {}", presence(device, &zone)));
    }
    let question = match devices.len() {
        1 => "Forget this device?".to_owned(),
        count => format!("Forget these {count} devices?"),
    };
    // A closed stderr hides the question, and the read still works.
    let _ = write!(io::stderr(), "{question} [y/N] ");
    yes_from_stdin(VERB).await
}

/// The width of the longest of `texts`.
fn width_of<'a>(texts: impl Iterator<Item = &'a str>) -> usize {
    texts
        .map(|text| text.chars().count())
        .max()
        .unwrap_or_default()
}

/// Whether a client of `device` is attached, or else its last use in the time of `zone`.
fn presence(device: &proto::Device, zone: &TimeZone) -> String {
    match device.last_used_ms {
        _ if device.attached => "attached".to_owned(),
        None => "not attached".to_owned(),
        Some(last) => Timestamp::from_millisecond(last).map_or_else(
            |_| "last used ?".to_owned(),
            |time| {
                format!(
                    "last used {}",
                    zone.to_datetime(time).strftime("%Y-%m-%d %H:%M")
                )
            },
        ),
    }
}

/// One line for each of `devices`, in their order, with the days and times of `zone`.
fn table(devices: &[proto::Device], zone: &TimeZone) -> String {
    if devices.is_empty() {
        return "no devices\n".to_owned();
    }
    let rows: Vec<[String; 6]> = devices.iter().map(|device| row(device, zone)).collect();
    let widths: [usize; 6] =
        std::array::from_fn(|column| width_of(rows.iter().map(|row| row[column].as_str())));
    let mut text = String::new();
    for row in &rows {
        let mut line = String::new();
        for (cell, width) in row.iter().zip(widths) {
            let _ = write!(line, "{cell:width$}  ");
        }
        let _ = writeln!(text, "{}", line.trim_end());
    }
    text
}

/// The name, the scope, the day of the pairing, the presence, the current world and the hash of
/// `device`.
fn row(device: &proto::Device, zone: &TimeZone) -> [String; 6] {
    let none = || NONE.to_owned();
    let scope = match device.scope.as_known() {
        _ if device.on_host => "host",
        Some(proto::DeviceScope::Read) => "read",
        Some(proto::DeviceScope::Play) => "play",
        Some(proto::DeviceScope::Owner) => "owner",
        Some(proto::DeviceScope::Unspecified) | None => "?",
    };
    let day = if device.on_host {
        none()
    } else {
        Timestamp::from_millisecond(device.paired_ms).map_or_else(
            |_| "?".to_owned(),
            |time| zone.to_datetime(time).date().to_string(),
        )
    };
    let hash: String = device.key_hash.chars().take(HASH_SHOWN).collect();
    [
        device.name.clone(),
        scope.to_owned(),
        day,
        presence(device, zone),
        device.current_world.clone().unwrap_or_else(none),
        if hash.is_empty() { none() } else { hash },
    ]
}
