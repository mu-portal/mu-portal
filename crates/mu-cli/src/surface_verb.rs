//! The verbs of `mu surface`: the surfaces of the devices of a server, and their settings.

use std::process::ExitCode;

use clap::{Args, Subcommand};
use jiff::tz::TimeZone;
use mu_client::{PortalClient, SurfaceKey};
use mu_proto as proto;
use serde_json::{Value, json};

use crate::bootstrap::{BootstrapArgs, Server};
use crate::client::answered;
use crate::editor::edit_settings;
use crate::field_verb::{self, Change, GetArgs, Owner, PathArg, SetArgs};
use crate::print::{NONE, columns, json_text, last_used, presence, settings_text};
use crate::question::is_wanted;
use crate::remote::{self, call};
use crate::surface_name::{find, full};

const VERB: &str = "surface";

/// Arguments of `mu surface`.
#[derive(Clone, Debug, Args)]
pub struct SurfaceArgs {
    #[command(subcommand)]
    command: SurfaceCommand,
}

#[derive(Clone, Debug, Subcommand)]
enum SurfaceCommand {
    /// List the surfaces of each device, with their last use
    List {
        /// Print a JSON array, with the id of each surface
        #[arg(long)]
        json: bool,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Print one surface and its settings
    Show {
        /// The name of the surface, or <device>#<surface>
        name: String,
        /// Print a JSON object, with the id of the surface
        #[arg(long)]
        json: bool,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Give a surface another name
    Rename {
        /// The name of the surface, or <device>#<surface>
        old: String,
        /// The new name
        new: String,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Change the settings of a surface in the editor of VISUAL or EDITOR
    Edit {
        /// The name of the surface, or <device>#<surface>
        name: String,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Print the value that a client of a surface has for one field
    Get {
        /// The name of the surface, or <device>#<surface>
        name: String,
        #[command(flatten)]
        args: GetArgs,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Set one field in the settings of a surface
    Set {
        /// The name of the surface, or <device>#<surface>
        name: String,
        #[command(flatten)]
        args: SetArgs,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Remove one field from the settings of a surface
    Unset {
        /// The name of the surface, or <device>#<surface>
        name: String,
        #[command(flatten)]
        path: PathArg,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Remove a surface that no client runs, and its settings
    Remove {
        /// The name of the surface, or <device>#<surface>
        name: String,
        /// Ask no question
        #[arg(long)]
        yes: bool,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
}

/// Runs one verb of `mu surface`.
pub fn run(args: &SurfaceArgs) -> ExitCode {
    let text = match &args.command {
        SurfaceCommand::List { json, bootstrap } => list(*json, bootstrap),
        SurfaceCommand::Show {
            name,
            json,
            bootstrap,
        } => show(name, *json, bootstrap),
        SurfaceCommand::Rename {
            old,
            new,
            bootstrap,
        } => rename(old, new, bootstrap),
        SurfaceCommand::Edit { name, bootstrap } => edit(name, bootstrap),
        SurfaceCommand::Get {
            name,
            args,
            bootstrap,
        } => get(name, args, bootstrap),
        SurfaceCommand::Set {
            name,
            args,
            bootstrap,
        } => args
            .change()
            .and_then(|change| apply(name, change, bootstrap)),
        SurfaceCommand::Unset {
            name,
            path,
            bootstrap,
        } => path
            .removal()
            .and_then(|change| apply(name, change, bootstrap)),
        SurfaceCommand::Remove {
            name,
            yes,
            bootstrap,
        } => remove(name, *yes, bootstrap),
    };
    match text {
        Ok(text) => crate::print_filtered(VERB, &text),
        Err(error) => crate::fail(VERB, &error),
    }
}

fn list(is_json: bool, bootstrap: &BootstrapArgs) -> Result<String, String> {
    let server = bootstrap.server()?;
    let surfaces = call(&server, async |client| client.list_surfaces().await)?.surfaces;
    if is_json {
        let entries = surfaces.iter().map(entry).collect::<Result<Vec<_>, _>>()?;
        return json_text(&entries);
    }
    if surfaces.is_empty() {
        return Ok("no surfaces\n".to_owned());
    }
    Ok(table(&surfaces))
}

fn show(name: &str, is_json: bool, bootstrap: &BootstrapArgs) -> Result<String, String> {
    let server = bootstrap.server()?;
    let (surface, settings) = remote::run(&server, async |client| {
        let (key, surface) = Box::pin(named(&server, &client, name)).await?;
        let settings = Box::pin(answered(&server, client.surface_settings(key))).await?;
        Ok((surface, settings.text))
    })?;
    if is_json {
        let mut entry = entry(&surface)?;
        entry["settings"] = json!(settings);
        return json_text(&entry);
    }
    Ok(table(&[surface]) + &settings_text(settings.as_deref()))
}

fn rename(old: &str, new: &str, bootstrap: &BootstrapArgs) -> Result<String, String> {
    let server = bootstrap.server()?;
    remote::run(&server, async |client| {
        let (key, _) = Box::pin(named(&server, &client, old)).await?;
        Box::pin(answered(&server, client.rename_surface(key, new))).await
    })?;
    Ok(format!("{old}: renamed to {new}\n"))
}

fn edit(name: &str, bootstrap: &BootstrapArgs) -> Result<String, String> {
    let server = bootstrap.server()?;
    remote::run(&server, async |client| {
        // The name can move to another surface while the editor runs, and the ids cannot.
        let (key, _) = Box::pin(named(&server, &client, name)).await?;
        let settings = Box::pin(answered(&server, client.surface_settings(key))).await?;
        edit_settings(name, settings.text.as_deref(), async |text| {
            let save = client.save_surface_settings(key, text, &settings.version);
            Box::pin(answered(&server, save)).await
        })
        .await
    })
}

fn get(name: &str, args: &GetArgs, bootstrap: &BootstrapArgs) -> Result<String, String> {
    let server = bootstrap.server()?;
    remote::run(&server, async |client| {
        let (id, _) = Box::pin(named(&server, &client, name)).await?;
        let owner = Owner::Surface(id);
        Box::pin(field_verb::get(&server, &client, VERB, owner, name, args)).await
    })
}

fn apply(name: &str, change: Change<'_>, bootstrap: &BootstrapArgs) -> Result<String, String> {
    let server = bootstrap.server()?;
    remote::run(&server, async |client| {
        let (id, _) = Box::pin(named(&server, &client, name)).await?;
        let owner = Owner::Surface(id);
        Box::pin(field_verb::apply(&server, &client, owner, name, change)).await
    })
}

fn remove(name: &str, yes: bool, bootstrap: &BootstrapArgs) -> Result<String, String> {
    let server = bootstrap.server()?;
    remote::run(&server, async |client| {
        let (key, surface) = Box::pin(named(&server, &client, name)).await?;
        if !yes && !is_wanted(VERB, "Remove", name, surface.has_settings).await {
            return Err(format!("{name}: not removed"));
        }
        Box::pin(answered(&server, client.remove_surface(key))).await?;
        Ok(format!("{name}: removed\n"))
    })
}

/// The surface of `server` that `name` names, and its ids.
async fn named(
    server: &Server,
    client: &PortalClient,
    name: &str,
) -> Result<(SurfaceKey, proto::Surface), String> {
    let listed = Box::pin(answered(server, client.list_surfaces())).await?;
    find(listed.surfaces, &listed.device, name)
}

/// The JSON entry of `surface`.
fn entry(surface: &proto::Surface) -> Result<Value, String> {
    Ok(json!({
        "device": surface.device,
        "device_id": surface.device_id,
        "name": surface.name,
        "id": surface.id,
        "attached": surface.attached,
        "last_used": last_used(&full(surface), surface.last_used_ms)?,
        "current_world": surface.current_world,
    }))
}

/// One line for each of `surfaces`, in their order: the full name, the presence and the current
/// world.
fn table(surfaces: &[proto::Surface]) -> String {
    let zone = TimeZone::system();
    let rows: Vec<[String; 3]> = surfaces
        .iter()
        .map(|surface| {
            let world = surface.current_world.clone();
            [
                full(surface),
                presence(surface.attached, surface.last_used_ms, &zone),
                world.unwrap_or_else(|| NONE.to_owned()),
            ]
        })
        .collect();
    columns(&rows)
}
