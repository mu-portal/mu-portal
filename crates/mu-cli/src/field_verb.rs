//! The verbs `get`, `set` and `unset` of `mu device` and `mu surface`: one field of the settings of
//! a device or of a surface.

use clap::Args;
use mu_client::{ConfigScope, DeviceId, PortalClient, SurfaceKey};
use mu_config::{BadField, Field, field_text};
use serde_json::json;

use crate::bootstrap::Server;
use crate::client::answered;
use crate::config_verb::{ClientArgs, field_in};
use crate::editor::saved_line;
use crate::layout_verb::kept_lines;
use crate::print::json_text;
use crate::surface_name::unknown;

/// The path of a field, as an argument.
#[derive(Clone, Debug, Args)]
pub(crate) struct PathArg {
    /// The path of a field as `mu config show` prints it, with no quotes, such as echo,
    /// theme.tab.bold, world-layouts.alpha/aria or keys.ctrl+t
    #[arg(value_name = "FIELD")]
    path: String,
}

impl PathArg {
    fn field(&self) -> Result<Field, String> {
        self.path
            .parse()
            .map_err(|error: BadField| error.to_string())
    }
}

/// The arguments of `get` after the name.
#[derive(Clone, Debug, Args)]
pub(crate) struct GetArgs {
    #[command(flatten)]
    path: PathArg,
    /// Print a JSON object, with the source of the value
    #[arg(long)]
    json: bool,
    #[command(flatten)]
    client: ClientArgs,
}

/// The arguments of `set` after the name.
#[derive(Clone, Debug, Args)]
pub(crate) struct SetArgs {
    #[command(flatten)]
    path: PathArg,
    /// The value with no quotes. A list has a comma between its entries
    #[arg(allow_hyphen_values = true)]
    value: String,
}

/// A change of one field: a new value, or none to remove the field.
pub(crate) struct Change<'a> {
    path: &'a str,
    value: Option<&'a str>,
}

impl SetArgs {
    /// The change of `set`.
    ///
    /// # Errors
    ///
    /// The text of a path that no field has.
    pub(crate) fn change(&self) -> Result<Change<'_>, String> {
        self.path.field()?;
        Ok(Change {
            path: &self.path.path,
            value: Some(&self.value),
        })
    }
}

impl PathArg {
    /// The change of `unset`.
    ///
    /// # Errors
    ///
    /// The text of a path that no field has.
    pub(crate) fn removal(&self) -> Result<Change<'_>, String> {
        self.field()?;
        Ok(Change {
            path: &self.path,
            value: None,
        })
    }
}

/// A device or a surface whose settings a verb reads or changes.
#[derive(Clone, Copy)]
pub(crate) enum Owner {
    Device(DeviceId),
    Surface(SurfaceKey),
}

/// Applies `change` to the settings of `owner`, which the user named `name`. Gives the lines that
/// say what happened.
///
/// # Errors
///
/// The text of a change that the server refuses, or of a failed call.
pub(crate) async fn apply(
    server: &Server,
    client: &PortalClient,
    owner: Owner,
    name: &str,
    change: Change<'_>,
) -> Result<String, String> {
    let Change { path, value } = change;
    let (changed, kept_by) = match owner {
        Owner::Device(id) => {
            let call = client.set_device_field(id, path, value);
            let reply = Box::pin(answered(server, call)).await?;
            (reply.changed, reply.kept_by)
        }
        Owner::Surface(key) => {
            let call = client.set_surface_field(key, path, value);
            (Box::pin(answered(server, call)).await?, Vec::new())
        }
    };
    let mut text = saved_line(name, changed);
    if changed && value.is_some() {
        text.push_str(&kept_lines(&kept_by, path));
    }
    Ok(text)
}

/// The value that a client of `owner`, which the user named `name`, has for the field of `args`. A
/// notice of the server goes to stderr.
///
/// # Errors
///
/// The text of a field with no value in effect, or of a failed call.
pub(crate) async fn get(
    server: &Server,
    client: &PortalClient,
    verb: &str,
    owner: Owner,
    name: &str,
    args: &GetArgs,
) -> Result<String, String> {
    let field = args.path.field()?;
    let path = &args.path.path;
    let (kind, os) = args.client.parsed()?;
    let scope = match owner {
        Owner::Device(_) => ConfigScope::Device(name),
        Owner::Surface(key) => ConfigScope::Surface(key.id),
    };
    let reply = client.client_config(kind.name(), os.name(), scope);
    let reply = Box::pin(answered(server, reply)).await?;
    // The server answers for the device after a remove of the surface.
    if matches!(owner, Owner::Surface(_)) && reply.surface_name.is_empty() {
        return Err(unknown(name));
    }
    for notice in &reply.notices {
        crate::warn(verb, &notice.text);
    }
    let (value, source) =
        field_in(&reply, &field).ok_or_else(|| format!("{path}: no value is in effect"))?;
    if args.json {
        return json_text(&json!({ "field": path, "value": value, "source": source }));
    }
    Ok(field_text(&value) + "\n")
}
