//! The verb `mu config`: the configuration of one client, and the reload of the directory, from
//! a running server. It never starts a server.

use std::borrow::Cow;
use std::fmt::Write as _;
use std::process::ExitCode;

use clap::{Args, Subcommand};
use mu_client::ConfigScope;
use mu_config::theme::{FIELDS, Part, THEME_TABLE};
use mu_config::{
    DeviceName, EditorCounts, EditorTarget, FIELD_PATHS, Field, KeyContext, Kind, Os, REPORT,
    STORE, SeenRules, TimeDividers, WORLD_LAYOUTS_TABLE, Ways, filter, keyed_path,
};
use mu_proto as proto;

use crate::bootstrap::BootstrapArgs;
use crate::client::answered;
use crate::remote::{self, call};
use crate::surface_name::{find_on, unknown};

/// Arguments of `mu config`.
#[derive(Clone, Debug, Args)]
pub struct ConfigVerbArgs {
    #[command(subcommand)]
    command: ConfigCommand,
}

/// The commands of `mu config`.
#[derive(Clone, Debug, Subcommand)]
enum ConfigCommand {
    /// Print the configuration of one client as TOML, with the source of each field
    Show {
        #[command(flatten)]
        bootstrap: BootstrapArgs,
        /// The name of the device of the client. The default is this device
        #[arg(long, value_name = "NAME")]
        device: Option<String>,
        /// The name of the surface of the client, or <device>#<surface>. The default is no surface
        #[arg(long, value_name = "NAME", conflicts_with = "device")]
        surface: Option<String>,
        #[command(flatten)]
        client: ClientArgs,
    },
    /// Ask the server to read its configuration directory again
    Reload {
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
}

/// The client whose configuration a verb shows.
#[derive(Clone, Debug, Args)]
pub(crate) struct ClientArgs {
    /// The kind of the client
    #[arg(long, default_value = "tui")]
    kind: String,
    /// The OS of the client: macos or linux. The default is the OS of this machine
    #[arg(long)]
    os: Option<String>,
}

impl ClientArgs {
    /// The kind and the OS of the client.
    ///
    /// # Errors
    ///
    /// The text of an unknown kind or OS.
    pub(crate) fn parsed(&self) -> Result<(Kind, Os), String> {
        let kind = Kind::parse(&self.kind).map_err(|error| error.to_string())?;
        let os = self.os.as_deref().map_or(Ok(Os::current()), Os::parse);
        Ok((kind, os.map_err(|error| error.to_string())?))
    }
}

const VERB: &str = "config";

fn fail(error: &dyn std::fmt::Display) -> ExitCode {
    crate::fail(VERB, error)
}

/// Runs `mu config`.
pub fn run(args: &ConfigVerbArgs) -> ExitCode {
    let result = match &args.command {
        ConfigCommand::Show {
            bootstrap,
            device,
            surface,
            client,
        } => show(bootstrap, device.as_deref(), surface.as_deref(), client),
        ConfigCommand::Reload { bootstrap } => reload(bootstrap),
    };
    result.unwrap_or_else(|error| fail(&error))
}

fn show(
    bootstrap: &BootstrapArgs,
    device: Option<&str>,
    surface: Option<&str>,
    client: &ClientArgs,
) -> Result<ExitCode, String> {
    let server = bootstrap.server()?;
    let device = device
        .map(DeviceName::new)
        .transpose()
        .map_err(|error| error.to_string())?;
    let (kind, os) = client.parsed()?;
    let reply = remote::run(&server, async |client| {
        let scope = match (&device, surface) {
            (Some(device), _) => ConfigScope::Device(device.as_str()),
            (None, None) => ConfigScope::Own,
            (None, Some(typed)) => {
                let (key, _) = Box::pin(find_on(&server, &client, typed)).await?;
                ConfigScope::Surface(key.id)
            }
        };
        let reply = client.client_config(kind.name(), os.name(), scope);
        let reply = Box::pin(answered(&server, reply)).await?;
        // The server answers for the device after a remove of the surface.
        match surface {
            Some(typed) if reply.surface_name.is_empty() => Err(unknown(typed)),
            _ => Ok(reply),
        }
    })?;
    for notice in &reply.notices {
        crate::warn(VERB, &notice.text);
    }
    Ok(crate::print(VERB, &render(&reply)))
}

fn reload(bootstrap: &BootstrapArgs) -> Result<ExitCode, String> {
    let server = bootstrap.server()?;
    let reply = call(
        &server,
        |client| async move { client.reload_config().await },
    )?;
    for notice in reply.notices.iter().chain(&reply.failures) {
        crate::warn(VERB, &notice.text);
    }
    let mut lines = world_lines(&reply.worlds);
    lines.push_str(&restart_lines(&reply.restart));
    let printed = crate::print(VERB, &lines);
    if reply.notices.is_empty() {
        Ok(printed)
    } else {
        Ok(ExitCode::from(1))
    }
}

/// One line for each changed world of a reload, an add or a remove, with each control character
/// written as U+FFFD.
pub(crate) fn world_lines(worlds: &[proto::WorldChange]) -> String {
    worlds.iter().fold(String::new(), |mut text, change| {
        let what: Cow<'_, str> = match change.kind.as_known() {
            Some(proto::WorldChangeKind::WORLD_CHANGE_KIND_ADDED) => "added".into(),
            Some(proto::WorldChangeKind::WORLD_CHANGE_KIND_CHANGED) => changed_line(change).into(),
            Some(proto::WorldChangeKind::WORLD_CHANGE_KIND_REMOVED) => "removed".into(),
            Some(proto::WorldChangeKind::WORLD_CHANGE_KIND_REMOVED_AFTER_DISCONNECT) => {
                "removed, stays until it disconnects".into()
            }
            Some(proto::WorldChangeKind::WORLD_CHANGE_KIND_SCRIPTS_APPLIED) => {
                mu_core::SCRIPTS_APPLIED.into()
            }
            Some(proto::WorldChangeKind::WORLD_CHANGE_KIND_RENAMED) => "renamed".into(),
            Some(proto::WorldChangeKind::WORLD_CHANGE_KIND_UNSPECIFIED) | None => {
                "changed in a way that this mu does not know".into()
            }
        };
        let _ = writeln!(text, "{}: {what}", filter(&change.world, &STORE));
        text
    })
}

/// What `mu` says about a `changed` world: that the change applied, and each setting that
/// waits.
fn changed_line(change: &proto::WorldChange) -> String {
    let waits: Vec<_> = change
        .waits
        .iter()
        .map(|field| filter(field, &STORE))
        .collect();
    let Some((last, first)) = waits.split_last() else {
        return "changed, applied".to_owned();
    };
    let applied = if change.applied { "applied, " } else { "" };
    let (fields, verb) = if first.is_empty() {
        (last.clone(), "applies")
    } else {
        (format!("{} and {last}", first.join(", ")), "apply")
    };
    format!("changed, {applied}{fields} {verb} at the next connect")
}

/// One line for each path of `restart`, with each control character written as U+FFFD.
#[must_use]
pub fn restart_lines(restart: &[String]) -> String {
    restart.iter().fold(String::new(), |mut text, path| {
        let _ = writeln!(
            text,
            "{}: the change applies at the restart of the server",
            filter(path, &STORE)
        );
        text
    })
}

/// The name of the source of the field at `path` in `reply`.
fn source<'a>(reply: &'a proto::GetClientConfigResponse, path: &str) -> &'a str {
    reply.sources.get(path).map_or("default", String::as_str)
}

/// The bindings of each key context in `reply`.
fn bindings(reply: &proto::GetClientConfigResponse) -> [(KeyContext, &[proto::Binding]); 5] {
    [
        (KeyContext::Panes, &reply.bindings),
        (KeyContext::Modal, &reply.modal_bindings),
        (KeyContext::Completion, &reply.completion_bindings),
        (KeyContext::Arrange, &reply.arrange_bindings),
        (KeyContext::Confirm, &reply.confirm_bindings),
    ]
}

/// The value of `field` in `reply` and the name of its source, or none for a field that has no
/// value there.
#[must_use]
pub fn field_in<'a>(
    reply: &'a proto::GetClientConfigResponse,
    field: &Field,
) -> Option<(toml::Value, &'a str)> {
    let string = |text: &str| toml::Value::String(text.to_owned());
    let (value, path) = match field {
        Field::Plain(path) => (plain_value(reply, path)?, (*path).to_owned()),
        Field::Theme(part, name) => {
            let key = format!("{}.{name}", part.name());
            let value = reply.theme.get(&key)?.parse().ok()?;
            (value, format!("{THEME_TABLE}.{key}"))
        }
        Field::WorldLayout(key) => {
            let mut entries = reply.world_layouts.iter();
            let entry = entries.find(|entry| entry.key == key.as_str())?;
            let path = keyed_path(WORLD_LAYOUTS_TABLE, &entry.key);
            (string(&entry.name), path)
        }
        Field::Key(context, _) => {
            let (_, bindings) = bindings(reply)
                .into_iter()
                .find(|each| each.0 == *context)?;
            let binding = bindings
                .iter()
                .find(|binding| field.has_key(&binding.key))?;
            (string(&binding.entry), context.path(&binding.key))
        }
    };
    Some((value, source(reply, &path)))
}

/// The value of the field at `path` of [`FIELD_PATHS`] in `reply`, as TOML, or none for a path
/// that the reply does not carry. A table that a server of an older build does not send has its
/// default values.
fn plain_value(reply: &proto::GetClientConfigResponse, path: &str) -> Option<toml::Value> {
    let list = |names: &[String]| {
        toml::Value::Array(names.iter().cloned().map(toml::Value::String).collect())
    };
    let (seen, rules) = (reply.seen.as_option(), SeenRules::default());
    let (notify, ways) = (reply.notify.as_option(), Ways::ALL);
    let (dividers, kinds) = (reply.time_dividers.as_option(), TimeDividers::default());
    let (sent, counts) = (reply.editor_counts.as_option(), EditorCounts::default());
    // An older server sends no table, and each field then has its default.
    let target = |sent_text: fn(&proto::EditorTarget) -> &str, default: &str| {
        let text = reply.editor_target.as_option().map_or(default, sent_text);
        Some(toml::Value::String(text.to_owned()))
    };
    let words = EditorTarget::default();
    match path {
        "echo" => Some(toml::Value::String(reply.echo.clone())),
        "game-blink" => Some(toml::Value::Boolean(reply.game_blink)),
        "layout" => Some(toml::Value::String(reply.layout_name.clone())),
        "tabs.label" => Some(toml::Value::String(reply.tab_label.clone())),
        "statusline.left" => Some(list(&reply.statusline_left)),
        "statusline.right" => Some(list(&reply.statusline_right)),
        "seen.idle-minutes" => Some(toml::Value::Integer(seen.map_or_else(
            || rules.idle_minutes.get().into(),
            |seen| seen.idle_minutes.into(),
        ))),
        "seen.terminal-focus" => Some(toml::Value::Boolean(
            seen.map_or(rules.terminal_focus, |seen| seen.terminal_focus),
        )),
        "notify.notice" => Some(toml::Value::Boolean(
            notify.map_or(ways.notice, |sent| sent.notice),
        )),
        "notify.bell" => Some(toml::Value::Boolean(
            notify.map_or(ways.bell, |sent| sent.bell),
        )),
        "notify.desktop" => Some(toml::Value::Boolean(
            notify.map_or(ways.desktop, |sent| sent.desktop),
        )),
        "time-dividers.date" => Some(toml::Value::Boolean(
            dividers.map_or(kinds.date, |sent| sent.date),
        )),
        "time-dividers.reconnect" => Some(toml::Value::Boolean(
            dividers.map_or(kinds.reconnect, |sent| sent.reconnect),
        )),
        "editor-counts.show" => Some(sent.map_or_else(
            || {
                let names = counts.show.iter().map(|each| each.name().to_owned());
                list(&names.collect::<Vec<_>>())
            },
            |sent| list(&sent.show),
        )),
        "editor-counts.labels" => Some(toml::Value::String(sent.map_or_else(
            || counts.labels.name().to_owned(),
            |sent| sent.labels.clone(),
        ))),
        "editor-target.label" => target(|sent| &sent.label, words.label.text()),
        "editor-target.new-page" => target(|sent| &sent.new_page, &words.new_page),
        "editor-target.no-target" => target(|sent| &sent.no_target, &words.no_target),
        "editor-target.draft-mark" => target(|sent| &sent.draft_mark, &words.draft_mark),
        _ => None,
    }
}

/// The key `key` as a part of a dotted TOML key: bare if TOML allows it, and quoted if not.
fn key_part(key: &str) -> String {
    toml_edit::Key::new(key).display_repr().into_owned()
}

/// The configuration as TOML: the revision on the first line, then each field and each binding
/// with a comment that names its source. Each control character other than the line break and
/// the tab is written as U+FFFD.
#[must_use]
pub fn render(reply: &proto::GetClientConfigResponse) -> String {
    let mut text = format!("# revision {}\n", reply.revision);
    for path in FIELD_PATHS {
        if let Some((value, source)) = field_in(reply, &Field::Plain(path)) {
            let _ = writeln!(text, "{path} = {value} # {source}");
        }
    }
    // A dotted key is TOML only before the first table header, so these lines come before
    // `[keys]`.
    for entry in &reply.world_layouts {
        let name = toml::Value::String(entry.name.clone());
        let _ = writeln!(
            text,
            "{WORLD_LAYOUTS_TABLE}.{} = {name} # {}",
            key_part(&entry.key),
            source(reply, &keyed_path(WORLD_LAYOUTS_TABLE, &entry.key))
        );
    }
    for part in Part::ALL {
        for field in FIELDS {
            let field = Field::Theme(part, field);
            if let Some((value, source)) = field_in(reply, &field) {
                let _ = writeln!(text, "{field} = {value} # {source}");
            }
        }
    }
    let _ = writeln!(text, "# the lines of the layout {}:", reply.layout_name);
    let file = mu_model::layout_file(&reply.layout);
    for line in mu_config::layout::numbered(&file.place) {
        let _ = writeln!(text, "#   {line}");
    }
    // A layout of the server passed its check, so its tables read back.
    if let Ok(layout) = mu_config::layout::Layout::from_file(&file) {
        for line in layout.tables_text() {
            let _ = writeln!(text, "#   {line}");
        }
    }
    for (context, bindings) in bindings(reply) {
        if !bindings.is_empty() {
            let _ = writeln!(text, "\n[{}]", context.table());
        }
        for binding in bindings {
            let key = toml::Value::String(binding.key.clone());
            let entry = toml::Value::String(binding.entry.clone());
            let _ = writeln!(
                text,
                "{key} = {entry} # {}",
                source(reply, &context.path(&binding.key))
            );
        }
    }
    filter(&text, &REPORT)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn theme_entries_print_in_the_order_of_the_parts_before_the_keys_header() {
        let reply = proto::GetClientConfigResponse {
            theme: [
                ("hint.italic", "true"),
                ("tab-focus.fg", "\"#61afef\""),
                ("tab-focus.bold", "true"),
            ]
            .into_iter()
            .map(|(key, value)| (key.to_owned(), value.to_owned()))
            .collect(),
            bindings: vec![proto::Binding {
                key: "alt+n".to_owned(),
                entry: "world-next".to_owned(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let text = render(&reply);
        let at = |line: &str| text.find(line).unwrap_or_else(|| panic!("{line}: {text}"));
        let fg = at("theme.tab-focus.fg = \"#61afef\" # default");
        let bold = at("theme.tab-focus.bold = true # default");
        let hint = at("theme.hint.italic = true # default");
        assert!(fg < bold && bold < hint && hint < at("[keys]"), "{text}");
        assert!(text.parse::<toml::Table>().is_ok(), "{text}");
    }

    #[test]
    fn tables_that_an_older_server_does_not_send_have_their_defaults() {
        let text = render(&proto::GetClientConfigResponse::default());
        for line in [
            "seen.idle-minutes = 10 # default\n",
            "seen.terminal-focus = true # default\n",
            "notify.notice = true # default\n",
            "notify.bell = true # default\n",
            "notify.desktop = true # default\n",
            "time-dividers.date = true # default\n",
            "time-dividers.reconnect = true # default\n",
            "editor-counts.show = [\"chars\", \"words\", \"lines\", \"limit\"] # default\n",
            "editor-counts.labels = \"words\" # default\n",
            "editor-target.label = \"to {tab}\" # default\n",
            "editor-target.draft-mark = \"~\" # default\n",
        ] {
            assert!(text.contains(line), "{line}: {text}");
        }
    }

    #[test]
    fn a_table_that_the_server_sends_keeps_its_values() {
        let reply = proto::GetClientConfigResponse {
            seen: proto::SeenRules {
                idle_minutes: 30,
                ..Default::default()
            }
            .into(),
            ..Default::default()
        };
        let text = render(&reply);
        for line in [
            "seen.idle-minutes = 30 # default\n",
            "seen.terminal-focus = false # default\n",
            "time-dividers.date = true # default\n",
            "time-dividers.reconnect = true # default\n",
        ] {
            assert!(text.contains(line), "{line}: {text}");
        }
    }

    #[test]
    fn world_layouts_print_before_the_keys_header() {
        let reply = proto::GetClientConfigResponse {
            world_layouts: vec![
                proto::NamedLayout {
                    key: "alpha/aria".to_owned(),
                    name: "bare".to_owned(),
                    ..Default::default()
                },
                proto::NamedLayout {
                    key: "alpha".to_owned(),
                    name: "side".to_owned(),
                    ..Default::default()
                },
            ],
            bindings: vec![proto::Binding {
                key: "alt+n".to_owned(),
                entry: "world-next".to_owned(),
                ..Default::default()
            }],
            ..Default::default()
        };
        let text = render(&reply);
        let world = text
            .find("world-layouts.\"alpha/aria\" = \"bare\" # default")
            .expect("the world entry");
        let game = text
            .find("world-layouts.alpha = \"side\" # default")
            .expect("the game entry");
        let keys = text.find("[keys]").expect("the header");
        assert!(world < keys && game < keys, "{text}");
        assert!(text.parse::<toml::Table>().is_ok(), "{text}");
    }
}
