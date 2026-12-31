//! The verbs of `mu device`: the host and the paired devices of a server, and their settings.

use std::fmt::Write as _;
use std::io::{self, Write as _};
use std::process::ExitCode;

use clap::{Args, Subcommand};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use mu_client::{DeviceId, NO_ID, PortalClient};
use mu_proto as proto;
use serde_json::{Value, json};

use crate::bootstrap::{BootstrapArgs, Server};
use crate::client::answered;
use crate::editor;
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
    /// List the host and the paired devices, with their last use
    List {
        /// Print a JSON array, with the id of each device
        #[arg(long)]
        json: bool,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Print one device and its settings
    Show {
        /// The name of the device
        name: String,
        /// Print a JSON object, with the id of the device
        #[arg(long)]
        json: bool,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Give a device another name
    Rename {
        /// The name of the device
        old: String,
        /// The new name
        new: String,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Change the settings of a device in the editor of VISUAL or EDITOR
    Edit {
        /// The name of the device
        name: String,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Remove a paired device and its settings, and end its connections
    Revoke {
        /// The name of the device
        name: String,
        /// Ask no question
        #[arg(long)]
        yes: bool,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
}

/// Runs one verb of `mu device`.
pub fn run(args: &DeviceArgs) -> ExitCode {
    let text = match &args.command {
        DeviceCommand::List { json, bootstrap } => list(*json, bootstrap),
        DeviceCommand::Show {
            name,
            json,
            bootstrap,
        } => show(name, *json, bootstrap),
        DeviceCommand::Rename {
            old,
            new,
            bootstrap,
        } => rename(old, new, bootstrap),
        DeviceCommand::Edit { name, bootstrap } => edit(name, bootstrap),
        DeviceCommand::Revoke {
            name,
            yes,
            bootstrap,
        } => revoke(name, *yes, bootstrap),
    };
    match text {
        Ok(text) => crate::print_filtered(VERB, &text),
        Err(error) => crate::fail(VERB, &error),
    }
}

fn list(is_json: bool, bootstrap: &BootstrapArgs) -> Result<String, String> {
    let server = bootstrap.server()?;
    let devices = call(&server, async |client| client.list_devices().await)?;
    if is_json {
        let entries = devices.iter().map(entry).collect::<Result<Vec<_>, _>>()?;
        return json_text(&Value::Array(entries));
    }
    Ok(table(&devices, &TimeZone::system()))
}

fn show(name: &str, is_json: bool, bootstrap: &BootstrapArgs) -> Result<String, String> {
    let server = bootstrap.server()?;
    let (device, settings) = remote::run(&server, async |client| {
        let (id, device) = Box::pin(named(&server, &client, name)).await?;
        let settings = Box::pin(answered(&server, client.device_settings(id))).await?;
        Ok((device, settings.text))
    })?;
    if is_json {
        let mut entry = entry(&device)?;
        entry["settings"] = json!(settings);
        return json_text(&entry);
    }
    let mut text = format!(
        "name: {name}\nscope: {}\npresence: {}\n",
        scope(&device),
        presence(&device, &TimeZone::system())
    );
    match settings {
        None => text.push_str("no settings\n"),
        Some(settings) => {
            let _ = write!(text, "settings:\n{settings}");
            if !text.ends_with('\n') {
                text.push('\n');
            }
        }
    }
    Ok(text)
}

fn rename(old: &str, new: &str, bootstrap: &BootstrapArgs) -> Result<String, String> {
    let server = bootstrap.server()?;
    remote::run(&server, async |client| {
        let (id, _) = Box::pin(named(&server, &client, old)).await?;
        Box::pin(answered(&server, client.rename_device(id, new))).await
    })?;
    Ok(format!("{old}: renamed to {new}\n"))
}

fn edit(name: &str, bootstrap: &BootstrapArgs) -> Result<String, String> {
    let server = bootstrap.server()?;
    remote::run(&server, async |client| {
        // The name can move to another device while the editor runs, and the id cannot.
        let (id, _) = Box::pin(named(&server, &client, name)).await?;
        let settings = Box::pin(answered(&server, client.device_settings(id))).await?;
        let text = settings.text.unwrap_or_default();
        // The editor of the person takes as long as it takes, and the tasks of the connection go
        // on meanwhile.
        let edited = tokio::task::block_in_place(|| editor::edit(&text))?;
        let Some(changed) = edited else {
            return Ok(format!("{name}: not changed\n"));
        };
        let save = client.save_device_settings(id, &changed.text, &settings.version);
        match Box::pin(answered(&server, save)).await {
            Ok(()) => Ok(format!("{name}: saved\n")),
            Err(error) => Err(changed.kept(&error)),
        }
    })
}

fn revoke(name: &str, yes: bool, bootstrap: &BootstrapArgs) -> Result<String, String> {
    let server = bootstrap.server()?;
    remote::run(&server, async |client| {
        let (id, device) = Box::pin(named(&server, &client, name)).await?;
        if device.on_host {
            return Err(format!(
                "{name}: this is the host of the server, and it stays"
            ));
        }
        if !yes && !is_wanted(&device).await {
            return Err(format!("{name}: not revoked"));
        }
        Box::pin(answered(&server, client.revoke_device(id))).await?;
        Ok(format!("{name}: revoked\n"))
    })
}

/// The device of `server` with the name `name`, and its id.
async fn named(
    server: &Server,
    client: &PortalClient,
    name: &str,
) -> Result<(DeviceId, proto::Device), String> {
    let devices = Box::pin(answered(server, client.list_devices())).await?;
    let mut devices = devices.into_iter();
    let device = devices
        .find(|device| device.name == name)
        .ok_or_else(|| format!("{name}: no device has this name"))?;
    let id = DeviceId::parse(&device.id)
        .ok_or_else(|| format!("{name}: the server gave no id for the device, {NO_ID}"))?;
    Ok((id, device))
}

/// Asks whether `device` goes.
async fn is_wanted(device: &proto::Device) -> bool {
    let name = &device.name;
    let what = if device.has_settings {
        format!("Revoke {name} and delete its settings?")
    } else {
        format!("Revoke {name}?")
    };
    // A closed stderr hides the question, and the read still works.
    let _ = write!(io::stderr(), "{what} [y/N] ");
    yes_from_stdin(VERB).await
}

/// `value` as text for a person and a program, with a line end.
fn json_text(value: &Value) -> Result<String, String> {
    let mut text = serde_json::to_string_pretty(value).map_err(|error| error.to_string())?;
    text.push('\n');
    Ok(text)
}

/// The JSON entry of `device`.
fn entry(device: &proto::Device) -> Result<Value, String> {
    let name = &device.name;
    let last_used = device
        .last_used_ms
        .map(Timestamp::from_millisecond)
        .transpose()
        .map_err(|error| format!("{name}: the server gave a bad time of the last use: {error}"))?;
    Ok(json!({
        "name": name,
        "id": device.id,
        "host": device.on_host,
        "scope": scope(device),
        "attached": device.attached,
        "last_used": last_used.map(|time| time.to_string()),
        "current_world": device.current_world,
    }))
}

/// The scope of `device` in words.
fn scope(device: &proto::Device) -> &'static str {
    match device.scope.as_known() {
        Some(proto::DeviceScope::Read) => "read",
        Some(proto::DeviceScope::Play) => "play",
        Some(proto::DeviceScope::Owner) => "owner",
        Some(proto::DeviceScope::Unspecified) | None => "?",
    }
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
    let scope = if device.on_host {
        "host"
    } else {
        scope(device)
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
