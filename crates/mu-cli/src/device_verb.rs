//! The verbs of `mu device`: the host and the paired devices of a server, and their settings.

use std::process::ExitCode;

use clap::{Args, Subcommand};
use jiff::Timestamp;
use jiff::tz::TimeZone;
use mu_client::{DeviceId, NO_ID, PortalClient};
use mu_proto as proto;
use serde_json::{Value, json};

use crate::bootstrap::{BootstrapArgs, Server};
use crate::client::answered;
use crate::editor::edit_settings;
use crate::field_verb::{self, Change, GetArgs, Owner, PathArg, SetArgs};
use crate::print::{NONE, columns, json_text, last_used, presence, settings_text};
use crate::question::is_wanted;
use crate::remote::{self, call};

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
    /// Print the value that a client of a device has for one field
    Get {
        /// The name of the device
        name: String,
        #[command(flatten)]
        args: GetArgs,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Set one field in the settings of a device
    Set {
        /// The name of the device
        name: String,
        #[command(flatten)]
        args: SetArgs,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Remove one field from the settings of a device
    Unset {
        /// The name of the device
        name: String,
        #[command(flatten)]
        path: PathArg,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Remove a paired device, its surfaces and the settings of each, and end its connections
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
        DeviceCommand::Get {
            name,
            args,
            bootstrap,
        } => get(name, args, bootstrap),
        DeviceCommand::Set {
            name,
            args,
            bootstrap,
        } => args
            .change()
            .and_then(|change| apply(name, change, bootstrap)),
        DeviceCommand::Unset {
            name,
            path,
            bootstrap,
        } => path
            .removal()
            .and_then(|change| apply(name, change, bootstrap)),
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
        return json_text(&entries);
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
    let text = format!(
        "name: {name}\nscope: {}\npresence: {}\n",
        scope(&device),
        presence(device.attached, device.last_used_ms, &TimeZone::system())
    );
    Ok(text + &settings_text(settings.as_deref()))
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
        edit_settings(name, settings.text.as_deref(), async |text| {
            let save = client.save_device_settings(id, text, &settings.version);
            Box::pin(answered(&server, save)).await
        })
        .await
    })
}

fn get(name: &str, args: &GetArgs, bootstrap: &BootstrapArgs) -> Result<String, String> {
    let server = bootstrap.server()?;
    remote::run(&server, async |client| {
        let (id, _) = Box::pin(named(&server, &client, name)).await?;
        let owner = Owner::Device(id);
        Box::pin(field_verb::get(&server, &client, VERB, owner, name, args)).await
    })
}

fn apply(name: &str, change: Change<'_>, bootstrap: &BootstrapArgs) -> Result<String, String> {
    let server = bootstrap.server()?;
    remote::run(&server, async |client| {
        let (id, _) = Box::pin(named(&server, &client, name)).await?;
        let owner = Owner::Device(id);
        Box::pin(field_verb::apply(&server, &client, owner, name, change)).await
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
        let what = format!("{name} with its surfaces");
        if !yes && !is_wanted(VERB, "Revoke", &what, device.has_settings).await {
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

/// The JSON entry of `device`.
fn entry(device: &proto::Device) -> Result<Value, String> {
    let name = &device.name;
    Ok(json!({
        "name": name,
        "id": device.id,
        "host": device.on_host,
        "scope": scope(device),
        "attached": device.attached,
        "last_used": last_used(name, device.last_used_ms)?,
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

/// One line for each of `devices`, in their order, with the days and times of `zone`.
fn table(devices: &[proto::Device], zone: &TimeZone) -> String {
    if devices.is_empty() {
        return "no devices\n".to_owned();
    }
    let rows: Vec<[String; 6]> = devices.iter().map(|device| row(device, zone)).collect();
    columns(&rows)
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
        presence(device.attached, device.last_used_ms, zone),
        device.current_world.clone().unwrap_or_else(none),
        if hash.is_empty() { none() } else { hash },
    ]
}
