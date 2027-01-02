//! The verb `mu layout`: the layouts of a running server, and the changes of them. It never
//! starts a server.

use std::fmt::Write as _;
use std::process::ExitCode;

use clap::{ArgGroup, Args, Subcommand};
use mu_client::{ClientError, PortalClient, Refusal, SettingsOf};
use mu_config::layout::{BlockName, Layout, Leftover, REWRITTEN, lost_notice, numbered, preview};
use mu_config::layout::{Group, group_value};
use mu_config::stream::Patterns;
use mu_config::{STORE, SurfaceName, WorldPatterns, filter, worlds_value};
use mu_proto as proto;
use proto::__buffa::oneof::edit_layout_request::Change as EditChange;

use crate::bootstrap::{BootstrapArgs, Server};
use crate::client::answered;
use crate::remote::{self, call};
use crate::surface_name::find_on;

/// Arguments of `mu layout`.
#[derive(Clone, Debug, Args)]
pub struct LayoutArgs {
    #[command(subcommand)]
    command: LayoutCommand,
}

/// The commands of `mu layout`.
#[derive(Clone, Debug, Subcommand)]
enum LayoutCommand {
    /// Print each layout with a picture of its panes
    List {
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Print the numbered lines of one layout and a picture of its panes
    PlanShow {
        /// The name of the layout
        name: String,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Set the layout of this device or of a surface of it, or of one world or one game there
    Use {
        /// The name of the layout
        name: String,
        #[command(flatten)]
        target: Target,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Remove the layout of one world or one game on this device or on a surface of it
    Forget {
        #[command(flatten)]
        target: Target,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
    /// Put a block on the screen of a layout, with a sentence such as "tabs at top"
    BlockPlace {
        /// The name of the layout
        layout: String,
        /// The sentence
        sentence: String,
        #[command(flatten)]
        edit: EditArgs,
    },
    /// Take a block off the screen of a layout
    BlockHide {
        /// The name of the layout
        layout: String,
        /// The name of the block
        #[arg(value_name = "BLOCK")]
        block: String,
        #[command(flatten)]
        edit: EditArgs,
    },
    /// Give a block of a layout another name
    BlockRename {
        /// The name of the layout
        layout: String,
        /// The name of the block
        #[arg(value_name = "BLOCK")]
        block: String,
        /// The new name of the block
        name: String,
        #[command(flatten)]
        edit: EditArgs,
    },
    /// Set the size of a block of a layout, such as 30%, 12 or "max 3", or fill for no size
    BlockSize {
        /// The name of the layout
        layout: String,
        /// The name of the block
        #[arg(value_name = "BLOCK")]
        block: String,
        /// The size
        size: String,
        #[command(flatten)]
        edit: EditArgs,
    },
    /// Put a line into the plan of a layout
    PlanInsert {
        /// The name of the layout
        layout: String,
        /// The number of the new line, from 1
        number: u32,
        /// The sentence
        sentence: String,
        #[command(flatten)]
        edit: EditArgs,
    },
    /// Replace one line of the plan of a layout
    PlanEdit {
        /// The name of the layout
        layout: String,
        /// The number of the line, or the name of its block
        line: String,
        /// The new sentence
        sentence: String,
        #[command(flatten)]
        edit: EditArgs,
    },
    /// Remove one line of the plan of a layout
    PlanDelete {
        /// The name of the layout
        layout: String,
        /// The number of the line, or the name of its block
        line: String,
        #[command(flatten)]
        edit: EditArgs,
    },
    /// Set the streams that an output of a layout shows and omits, and its worlds
    #[command(group(ArgGroup::new("field").required(true).multiple(true)))]
    OutputSet {
        /// The name of the layout
        layout: String,
        /// The name of the output
        #[arg(value_name = "BLOCK")]
        block: String,
        /// The patterns of the streams to show, such as "chan-*,pages". Empty for the default
        #[arg(long, group = "field")]
        show: Option<String>,
        /// The patterns of the streams to leave out. Empty for none
        #[arg(long, group = "field")]
        omit: Option<String>,
        /// The patterns of the worlds to show, such as "alpha/*,beta/bryn", `all` for every
        /// world, or `current` for the current world
        #[arg(long, group = "field")]
        worlds: Option<String>,
        /// The group of the tabs: `stream`, `player`, or `none` for one log
        #[arg(long, group = "field")]
        group: Option<String>,
        #[command(flatten)]
        edit: EditArgs,
    },
    /// Set the quiet streams of a layout, or `-` for none
    QuietSet {
        /// The name of the layout
        layout: String,
        /// The patterns of the streams
        #[arg(required = true)]
        patterns: Vec<String>,
        #[command(flatten)]
        edit: EditArgs,
    },
    /// Print each block of a layout with its rectangle and what it shows
    BlockList {
        /// The name of the layout
        name: String,
        /// The columns of the screen
        #[arg(long, default_value_t = 80)]
        width: u32,
        /// The rows of the screen
        #[arg(long, default_value_t = 24)]
        height: u32,
        /// Print one JSON document
        #[arg(long)]
        json: bool,
        #[command(flatten)]
        bootstrap: BootstrapArgs,
    },
}

/// The message of the patterns that the text of `option` gives.
fn patterns(option: &str, text: &str) -> Result<proto::PatternList, String> {
    let list = Patterns::read(text)
        .map_err(|(word, reason)| format!("{option}: {}: {reason}", filter(&word, &STORE)))?;
    Ok(proto::PatternList {
        patterns: list.to_texts(),
        ..Default::default()
    })
}

/// The message of the value of `--worlds`: an empty list for `current`, which removes the field.
fn world_patterns(text: &str) -> Result<proto::PatternList, String> {
    let list = worlds_value(text).map_err(|(word, reason)| {
        if word.is_empty() {
            format!("--worlds: {reason}")
        } else {
            format!("--worlds: {}: {reason}", filter(&word, &STORE))
        }
    })?;
    Ok(proto::PatternList {
        patterns: list.as_ref().map_or_else(Vec::new, WorldPatterns::to_texts),
        ..Default::default()
    })
}

/// The message of the value of `--group`: no group for `none`.
fn group_change(text: &str) -> Result<proto::GroupChange, String> {
    let group = group_value(text)
        .map_err(|(word, reason)| format!("--group: {}: {reason}", filter(&word, &STORE)))?;
    Ok(proto::GroupChange {
        group: mu_model::output_group(group.map(Group::as_str)).into(),
        ..Default::default()
    })
}

/// The change of `mu layout block-rename`.
fn rename_change(block: &str, name: &str) -> EditChange {
    EditChange::Rename(Box::new(proto::Rename {
        from: block.to_owned(),
        to: name.to_owned(),
        ..Default::default()
    }))
}

/// The change of `mu layout block-size`.
fn size_change(name: &str, size: &str) -> EditChange {
    EditChange::Size(Box::new(proto::SizeChange {
        name: name.to_owned(),
        size: size.to_owned(),
        ..Default::default()
    }))
}

/// The fields of `mu layout output-set`, each absent when the verb does not name it.
struct OutputFields<'a> {
    show: Option<&'a str>,
    omit: Option<&'a str>,
    worlds: Option<&'a str>,
    group: Option<&'a str>,
}

/// The change of `mu layout output-set`.
fn output_change(name: &str, fields: &OutputFields<'_>) -> Result<EditChange, String> {
    let show = fields
        .show
        .map(|text| patterns("--show", text))
        .transpose()?;
    let omit = fields
        .omit
        .map(|text| patterns("--omit", text))
        .transpose()?;
    let worlds = fields.worlds.map(world_patterns).transpose()?;
    let group = fields.group.map(group_change).transpose()?;
    Ok(EditChange::Output(Box::new(proto::OutputChange {
        name: name.to_owned(),
        show: show.into(),
        omit: omit.into(),
        worlds: worlds.into(),
        group: group.into(),
        ..Default::default()
    })))
}

/// The world or the game of a layout choice.
#[derive(Clone, Debug, Args)]
struct Target {
    /// The name of a world, for the layout of that world
    #[arg(long, conflicts_with = "game")]
    world: Option<String>,
    /// The name of a game, for the layout of each world of that game
    #[arg(long)]
    game: Option<String>,
    /// The name of a surface of this device, for the settings of that surface. The default is the
    /// settings of the device
    #[arg(long, value_name = "NAME")]
    surface: Option<String>,
}

impl Target {
    fn key(&self) -> Option<&str> {
        self.world.as_deref().or(self.game.as_deref())
    }
}

/// The arguments that each change of a layout takes.
#[derive(Clone, Debug, Args)]
struct EditArgs {
    /// The name of a world. A change of a built-in layout then sets the layout of that world
    #[arg(long)]
    world: Option<String>,
    /// The name of a surface of this device. A change of a built-in layout then sets the layout of
    /// that surface
    #[arg(long, value_name = "NAME")]
    surface: Option<String>,
    /// Replace the layout that has the name of the new layout of a built-in one
    #[arg(long)]
    replace: bool,
    #[command(flatten)]
    bootstrap: BootstrapArgs,
}

const VERB: &str = "layout";

/// The field of the settings that holds the layout.
const LAYOUT_FIELD: &str = "layout";

/// The columns and the rows of the picture of a layout.
const PICTURE: (u16, u16) = (40, 12);

fn fail(error: &dyn std::fmt::Display) -> ExitCode {
    crate::fail(VERB, error)
}

/// Runs `mu layout`.
pub fn run(args: &LayoutArgs) -> ExitCode {
    let result = match &args.command {
        LayoutCommand::List { bootstrap } => list(bootstrap),
        LayoutCommand::PlanShow { name, bootstrap } => show(bootstrap, name),
        LayoutCommand::Use {
            name,
            target,
            bootstrap,
        } => choose(bootstrap, name, target),
        LayoutCommand::Forget { target, bootstrap } => match target.key() {
            Some(_) => choose(bootstrap, "", target),
            None => Err("give --world or --game".to_owned()),
        },
        LayoutCommand::BlockPlace {
            layout,
            sentence,
            edit,
        } => change(layout, edit, EditChange::Place(sentence.clone())),
        LayoutCommand::BlockHide {
            layout,
            block,
            edit,
        } => change(layout, edit, EditChange::Hide(block.clone())),
        LayoutCommand::BlockRename {
            layout,
            block,
            name,
            edit,
        } => change(layout, edit, rename_change(block, name)),
        LayoutCommand::BlockSize {
            layout,
            block,
            size,
            edit,
        } => change(layout, edit, size_change(block, size)),
        LayoutCommand::PlanInsert {
            layout,
            number,
            sentence,
            edit,
        } => change(
            layout,
            edit,
            EditChange::Insert(Box::new(proto::InsertLine {
                number: *number,
                line: sentence.clone(),
                ..Default::default()
            })),
        ),
        LayoutCommand::PlanEdit {
            layout,
            line,
            sentence,
            edit,
        } => change(
            layout,
            edit,
            EditChange::Replace(Box::new(proto::ReplaceLine {
                line: line.clone(),
                sentence: sentence.clone(),
                ..Default::default()
            })),
        ),
        LayoutCommand::PlanDelete { layout, line, edit } => {
            change(layout, edit, EditChange::Delete(line.clone()))
        }
        LayoutCommand::OutputSet {
            layout,
            block,
            show,
            omit,
            worlds,
            group,
            edit,
        } => output_change(
            block,
            &OutputFields {
                show: show.as_deref(),
                omit: omit.as_deref(),
                worlds: worlds.as_deref(),
                group: group.as_deref(),
            },
        )
        .and_then(|each| change(layout, edit, each)),
        LayoutCommand::QuietSet {
            layout,
            patterns: texts,
            edit,
        } => patterns("quiet", &texts.join(" "))
            .and_then(|list| change(layout, edit, EditChange::QuietStreams(Box::new(list)))),
        LayoutCommand::BlockList {
            name,
            width,
            height,
            json,
            bootstrap,
        } => describe(bootstrap, name, *width, *height, *json),
    };
    result.unwrap_or_else(|error| fail(&error))
}

fn layouts(bootstrap: &BootstrapArgs) -> Result<proto::ListLayoutsResponse, String> {
    let server = bootstrap.server()?;
    call(&server, |client| async move { client.list_layouts().await })
}

/// The numbered lines of `layout`, then its quiet streams and tables, then its picture. A
/// layout that this binary cannot read gives its lines and no picture.
#[must_use]
pub fn described(layout: &proto::NamedLayout) -> String {
    let mut text = String::new();
    let file = mu_model::layout_file(&layout.plan);
    let lines: Vec<_> = file.place.iter().map(|line| filter(line, &STORE)).collect();
    for line in numbered(&lines) {
        let _ = writeln!(text, "{line}");
    }
    if let Ok(checked) = Layout::from_file(&file) {
        for line in checked.tables_text() {
            let _ = writeln!(text, "{line}");
        }
        for row in preview(&checked, PICTURE.0, PICTURE.1) {
            let _ = writeln!(text, "{row}");
        }
    }
    text
}

fn list(bootstrap: &BootstrapArgs) -> Result<ExitCode, String> {
    let reply = layouts(bootstrap)?;
    for notice in &reply.notices {
        crate::warn(VERB, &notice.text);
    }
    let mut text = String::new();
    for layout in &reply.layouts {
        let mark = if layout.built_in { " (built-in)" } else { "" };
        let _ = writeln!(text, "{}{mark}", filter(&layout.name, &STORE));
        text.push_str(&described(layout));
        text.push('\n');
    }
    Ok(crate::print(VERB, &text))
}

fn show(bootstrap: &BootstrapArgs, name: &str) -> Result<ExitCode, String> {
    let reply = layouts(bootstrap)?;
    if let Some(layout) = reply.layouts.iter().find(|layout| layout.name == name) {
        return Ok(crate::print(VERB, &described(layout)));
    }
    let file = mu_server::layout_path(name);
    match reply.notices.iter().find(|notice| notice.path == file) {
        Some(notice) => {
            crate::warn(VERB, &notice.text);
            Ok(ExitCode::from(1))
        }
        None => Err(format!("no layout is named {}", filter(name, &STORE))),
    }
}

/// The settings that a verb with `--surface <surface>` changes.
async fn settings_of(
    server: &Server,
    client: &PortalClient,
    surface: Option<&str>,
) -> Result<SettingsOf, String> {
    let Some(name) = surface else {
        return Ok(SettingsOf::Device);
    };
    let name = SurfaceName::new(name).map_err(|error| error.to_string())?;
    let (key, _) = Box::pin(find_on(server, client, name.as_str())).await?;
    Ok(SettingsOf::Surface(key.id))
}

/// One line for each surface of `kept_by`, whose own value of `field` hides the value of the device.
pub(crate) fn kept_lines(kept_by: &[String], field: &str) -> String {
    kept_by.iter().fold(String::new(), |mut text, surface| {
        let _ = writeln!(text, "{} keeps its own {field}", filter(surface, &STORE));
        text
    })
}

fn choose(bootstrap: &BootstrapArgs, name: &str, target: &Target) -> Result<ExitCode, String> {
    let server = bootstrap.server()?;
    let kept_by = remote::run(&server, async |client| {
        let surface = target.surface.as_deref();
        let of = Box::pin(settings_of(&server, &client, surface)).await?;
        Box::pin(answered(&server, client.use_layout(name, target.key(), of))).await
    })?;
    Ok(crate::print(VERB, &kept_lines(&kept_by, LAYOUT_FIELD)))
}

/// The error of an edit. If the name of the new layout is taken, it names the flag that replaces
/// that layout.
fn name_the_flag(error: ClientError) -> ClientError {
    match error {
        ClientError::Refused {
            refusal: refusal @ Refusal::AlreadyExists,
            message,
        } => ClientError::Refused {
            refusal,
            message: format!("{message}. Use --replace to replace it"),
        },
        other => other,
    }
}

fn change(layout: &str, edit: &EditArgs, change: EditChange) -> Result<ExitCode, String> {
    let server = edit.bootstrap.server()?;
    let mut request = proto::EditLayoutRequest {
        name: layout.to_owned(),
        world: edit.world.clone().unwrap_or_default(),
        change: Some(change),
        replace_existing: edit.replace,
        ..Default::default()
    };
    let renamed = match &request.change {
        Some(EditChange::Rename(rename)) => BlockName::new(&rename.to).ok(),
        _ => None,
    };
    let reply = remote::run(&server, async |client| {
        let surface = edit.surface.as_deref();
        let of = Box::pin(settings_of(&server, &client, surface)).await?;
        request.surface_id = of.surface_id();
        let reply = async { client.edit_layout(request).await.map_err(name_the_flag) };
        Box::pin(answered(&server, reply)).await
    })?;
    if reply.rewritten {
        crate::warn(VERB, &REWRITTEN);
    }
    let lost: Vec<(&str, &str)> = reply
        .lost
        .iter()
        .map(|lost| (lost.block.as_str(), lost.size.as_str()))
        .collect();
    if let Some(notice) = lost_notice(&lost) {
        crate::warn(VERB, &notice);
    }
    let leftover = match reply.leftover.as_known() {
        Some(proto::LeftoverTable::LEFTOVER_TABLE_TAKEN) => Some(Leftover::Taken),
        Some(proto::LeftoverTable::LEFTOVER_TABLE_REPLACED) => Some(Leftover::Replaced),
        Some(proto::LeftoverTable::LEFTOVER_TABLE_UNSPECIFIED) | None => None,
    };
    if let (Some(block), Some(leftover)) = (renamed, leftover) {
        // A server with a newer plan grammar gives a plan that this binary cannot read.
        if let Ok(layout) = Layout::from_file(&mu_model::layout_file(&reply.plan)) {
            crate::warn(VERB, &layout.leftover_notice(&block, leftover));
        }
    }
    let saved = proto::NamedLayout {
        name: reply.name.clone(),
        plan: reply.plan,
        ..Default::default()
    };
    let mut text = String::new();
    let _ = writeln!(text, "{}", filter(&reply.name, &STORE));
    text.push_str(&described(&saved));
    text.push_str(&kept_lines(&reply.kept_by, LAYOUT_FIELD));
    Ok(crate::print(VERB, &text))
}

fn describe(
    bootstrap: &BootstrapArgs,
    name: &str,
    width: u32,
    height: u32,
    json: bool,
) -> Result<ExitCode, String> {
    let server = bootstrap.server()?;
    let name = name.to_owned();
    let reply = call(&server, |client| async move {
        client.describe_layout(&name, width, height).await
    })?;
    let text = if json {
        let blocks: Vec<serde_json::Value> = reply
            .blocks
            .iter()
            .map(|block| {
                serde_json::json!({
                    "name": block.name,
                    "kind": block.kind,
                    "line": block.line,
                    "x": block.x,
                    "y": block.y,
                    "width": block.width,
                    "height": block.height,
                    "front": block.front,
                    "data_source": block.data_source,
                })
            })
            .collect();
        crate::print::json_text(&blocks)?
    } else {
        reply.blocks.iter().fold(String::new(), |mut text, block| {
            let _ = writeln!(
                text,
                "{}. {} ({}): column {}, row {}, {} by {}{}: {}",
                block.line,
                filter(&block.name, &STORE),
                filter(&block.kind, &STORE),
                block.x + 1,
                block.y + 1,
                block.width,
                block.height,
                if block.front { "" } else { ", behind" },
                filter(&block.data_source, &STORE),
            );
            text
        })
    };
    Ok(crate::print(VERB, &text))
}
