//! The tables of the outputs and the editors and the quiet streams of a layout: their checks,
//! their changes and their text.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{BlockKind, BlockName, LayoutError, Step};
use crate::stream::{MAIN, NOTICES, Patterns, StreamName};
use crate::world_name::WorldPatterns;

/// The most tables of the outputs of a layout, and also the most tables of its editors.
pub const TABLES_MAX: usize = 32;

/// What the table `[outputs.<block>]` of a layout sets for the output `<block>`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OutputTable {
    /// The streams that the output shows, at least one. None gives the default of the name.
    pub show: Option<Patterns>,
    /// The streams whose lines the output leaves out.
    pub omit: Patterns,
    /// The worlds whose streams the output shows. None follows the current world.
    pub worlds: Option<WorldPatterns>,
    /// What gives the tabs of the pane of the output. None gives no tabs.
    pub group: Option<Group>,
}

/// What gives the tabs of the pane of an output.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Group {
    /// A tab for each stream of a line that the output shows.
    Stream,
    /// A tab for each set of the other persons of a page.
    Player,
}

impl Group {
    /// The value of the field `group`.
    #[must_use]
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Stream => "stream",
            Self::Player => "player",
        }
    }

    /// The group of the value `text` of the field `group`.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        match text {
            "stream" => Some(Self::Stream),
            "player" => Some(Self::Player),
            _ => None,
        }
    }
}

/// The value of `group` that removes the field.
pub const GROUP_NONE: &str = "none";

/// The change of the field `group` that a player types: `stream`, `player`, or `none`, which
/// removes the field.
///
/// # Errors
///
/// For any other text, the text and the reason, which names `group`.
pub fn group_value(text: &str) -> Result<Option<Group>, (String, &'static str)> {
    match text.trim() {
        GROUP_NONE => Ok(None),
        text => Group::parse(text).map(Some).ok_or_else(|| {
            (
                text.to_owned(),
                "the value of group is `stream`, `player` or `none`",
            )
        }),
    }
}

/// The table of an output as a layout file and the API hold it, before its checks.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TableFile {
    /// The patterns of `show`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show: Option<Vec<String>>,
    /// The patterns of `omit`.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub omit: Vec<String>,
    /// The patterns of `worlds`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub worlds: Option<Vec<String>>,
    /// The value of `group`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub group: Option<String>,
}

/// The table of an editor as a layout file and the API hold it, before its checks.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditorFile {
    /// The output whose tab in front is the target of the editor.
    pub to: String,
}

/// The new value of each field of a table that a change sets. A field with none stays.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableChange {
    /// The new `show`. An empty list goes back to the default.
    pub show: Option<Patterns>,
    /// The new `omit`.
    pub omit: Option<Patterns>,
    /// The new `worlds`. An inner none removes the field.
    pub worlds: Option<Option<WorldPatterns>>,
    /// The new `group`. An inner none removes the field.
    pub group: Option<Option<Group>>,
}

impl OutputTable {
    /// Whether the output `block` with this table shows a line of `streams`: one stream matches
    /// `show`, and none matches `omit`.
    #[must_use]
    pub fn shows(&self, block: &BlockName, streams: &[StreamName]) -> bool {
        streams.iter().any(|name| self.takes(block, name))
            && !streams.iter().any(|name| self.omit.matches(name))
    }

    /// The streams of `streams` that the output `block` shows, in their order, for a line that
    /// [`OutputTable::shows`]. A line that the output does not show gives none.
    #[must_use]
    pub fn shown_streams<'a>(
        &self,
        block: &BlockName,
        streams: &'a [StreamName],
    ) -> Vec<&'a StreamName> {
        if !self.shows(block, streams) {
            return Vec::new();
        }
        streams
            .iter()
            .filter(|name| self.takes(block, name))
            .collect()
    }

    /// Whether the output takes a line of `world`: an output with `worlds` takes a line of a
    /// world that one of its patterns matches, and a line of no world. An output with no
    /// `worlds` takes each line.
    #[must_use]
    pub fn admits(&self, world: Option<&str>) -> bool {
        match (&self.worlds, world) {
            (Some(worlds), Some(world)) => worlds.matches(world),
            _ => true,
        }
    }

    /// The patterns that the output `block` shows: its `show`, or the default streams of its
    /// name.
    #[must_use]
    pub fn shown_patterns(&self, block: &BlockName) -> Vec<String> {
        match &self.show {
            Some(show) => show.to_texts(),
            None => default_streams(block)
                .into_iter()
                .map(str::to_owned)
                .collect(),
        }
    }

    /// Whether the `show` of the output `block`, or its default, matches `name`.
    #[must_use]
    pub fn takes(&self, block: &BlockName, name: &StreamName) -> bool {
        match &self.show {
            Some(show) => show.matches(name),
            None => default_streams(block).contains(&name.as_str()),
        }
    }

    /// Whether the `show` of the output `block` holds `name` itself. A pattern such as `*` does not
    /// count. An output with no `show` holds only its own name.
    #[must_use]
    pub fn names(&self, block: &BlockName, name: &StreamName) -> bool {
        match &self.show {
            Some(show) => show.to_texts().iter().any(|text| text == name.as_str()),
            None => block.as_str() == name.as_str(),
        }
    }

    pub(super) fn changed(&self, change: TableChange) -> Self {
        Self {
            show: match change.show {
                Some(show) => (!show.is_empty()).then_some(show),
                None => self.show.clone(),
            },
            omit: change.omit.unwrap_or_else(|| self.omit.clone()),
            worlds: change.worlds.unwrap_or_else(|| self.worlds.clone()),
            group: change.group.unwrap_or(self.group),
        }
    }

    /// The content of a layout file of this table.
    #[must_use]
    pub fn file(&self) -> TableFile {
        TableFile {
            show: self.show.as_ref().map(Patterns::to_texts),
            omit: self.omit.to_texts(),
            worlds: self.worlds.as_ref().map(WorldPatterns::to_texts),
            group: self.group.map(|group| group.as_str().to_owned()),
        }
    }

    /// The lines of this table of the output `block`, as a layout file writes them.
    #[must_use]
    pub fn text(&self, block: &BlockName) -> Vec<String> {
        let mut lines = vec![format!("[outputs.{block}]")];
        if let Some(show) = &self.show {
            lines.push(list_text("show", show));
        }
        if !self.omit.is_empty() {
            lines.push(list_text("omit", &self.omit));
        }
        if let Some(worlds) = &self.worlds {
            lines.push(quoted_list("worlds", &worlds.to_texts()));
        }
        if let Some(group) = self.group {
            lines.push(format!("group = \"{}\"", group.as_str()));
        }
        lines
    }
}

/// The streams that an output with the name `block` and no `show` shows.
pub(super) fn default_streams(block: &BlockName) -> Vec<&str> {
    if block.as_str() == MAIN {
        vec![MAIN, NOTICES]
    } else {
        vec![block.as_str()]
    }
}

/// The line of a layout file that gives `field` the list `patterns`. A pattern holds no quote
/// and no backslash, so it needs no escape.
#[must_use]
pub fn list_text(field: &str, patterns: &Patterns) -> String {
    quoted_list(field, &patterns.to_texts())
}

fn quoted_list(field: &str, texts: &[String]) -> String {
    let quoted: Vec<String> = texts.iter().map(|text| format!("\"{text}\"")).collect();
    format!("{field} = [{}]", quoted.join(", "))
}

/// The list of the field `field`.
pub(super) fn list(field: &str, texts: &[String]) -> Result<Patterns, LayoutError> {
    Patterns::new(texts)
        .map_err(|(word, reason)| LayoutError::whole(word, format!("{field}: {reason}")))
}

/// The checked tables of `files`, and the name of each table. A table with each field at its
/// default is not kept, but its name still has a part in [`check_kinds`].
pub(super) fn read(
    files: &BTreeMap<String, TableFile>,
) -> Result<(BTreeMap<BlockName, OutputTable>, Vec<BlockName>), LayoutError> {
    if files.len() > TABLES_MAX {
        return Err(too_many(files.len()));
    }
    let mut tables = BTreeMap::new();
    let mut seen = Vec::with_capacity(files.len());
    for (key, file) in files {
        let block = BlockName::new(key)
            .map_err(|reason| LayoutError::whole(key, format!("outputs: {reason}")))?;
        if seen.contains(&block) {
            return Err(LayoutError::whole(
                block.as_str(),
                "outputs: two tables have this name",
            ));
        }
        seen.push(block.clone());
        let show = match &file.show {
            None => None,
            Some(texts) => {
                let field = format!("outputs.{block}.show");
                let show = list(&field, texts)?;
                if show.is_empty() {
                    return Err(LayoutError::whole(
                        "",
                        format!("{field}: the list takes at least 1 pattern"),
                    ));
                }
                Some(show)
            }
        };
        let table = OutputTable {
            show,
            omit: list(&format!("outputs.{block}.omit"), &file.omit)?,
            worlds: match &file.worlds {
                None => None,
                Some(texts) => Some(WorldPatterns::new(texts).map_err(|(word, reason)| {
                    LayoutError::whole(word, format!("outputs.{block}.worlds: {reason}"))
                })?),
            },
            group: match &file.group {
                None => None,
                Some(text) => Some(Group::parse(text).ok_or_else(|| {
                    LayoutError::whole(
                        text,
                        format!("outputs.{block}.group: the value is `stream` or `player`"),
                    )
                })?),
            },
        };
        if table != OutputTable::default() {
            tables.insert(block, table);
        }
    }
    Ok((tables, seen))
}

/// The checked tables `[editors.<name>]` of `files`: each editor with the output that it names.
pub(super) fn read_editors(
    files: &BTreeMap<String, EditorFile>,
) -> Result<BTreeMap<BlockName, BlockName>, LayoutError> {
    let mut editors = BTreeMap::new();
    for (key, file) in files {
        let editor = BlockName::new(key)
            .map_err(|reason| LayoutError::whole(key, format!("editors: {reason}")))?;
        let output = BlockName::new(&file.to).map_err(|reason| {
            LayoutError::whole(&file.to, format!("editors.{editor}.to: {reason}"))
        })?;
        if editors.insert(editor.clone(), output).is_some() {
            return Err(LayoutError::whole(
                editor.as_str(),
                "editors: two tables have this name",
            ));
        }
    }
    Ok(editors)
}

/// Refuses a table of `editors` that names a block of `steps` that is no `editor`, and too many
/// tables.
pub(super) fn check_editors(
    steps: &[Step],
    editors: &BTreeMap<BlockName, BlockName>,
) -> Result<(), LayoutError> {
    if editors.len() > TABLES_MAX {
        return Err(too_many(editors.len()));
    }
    match editors.keys().find(|block| {
        steps
            .iter()
            .any(|step| step.name == **block && step.kind != BlockKind::Editor)
    }) {
        Some(block) => Err(LayoutError::whole(
            block.as_str(),
            format!("editors.{block}: this block is no `editor`"),
        )),
        None => Ok(()),
    }
}

/// The lines of the table of the editor `editor`, as a layout file writes them.
pub(super) fn editor_text(editor: &BlockName, output: &BlockName) -> [String; 2] {
    [format!("[editors.{editor}]"), format!("to = \"{output}\"")]
}

/// Refuses a table of `blocks` that names a block of `steps` that is no `output`.
pub(super) fn check_kinds<'a>(
    steps: &[Step],
    mut blocks: impl Iterator<Item = &'a BlockName>,
) -> Result<(), LayoutError> {
    match blocks.find(|block| {
        steps
            .iter()
            .any(|step| step.name == **block && step.kind != BlockKind::Output)
    }) {
        Some(block) => Err(LayoutError::whole(
            block.as_str(),
            format!("outputs.{block}: this block is no `output`"),
        )),
        None => Ok(()),
    }
}

fn too_many(count: usize) -> LayoutError {
    LayoutError::whole(
        count.to_string(),
        format!("a layout has at most {TABLES_MAX} tables"),
    )
}

/// The checks of the tables against the plan: no table of `main` sets `worlds`, because `main`
/// shows the current world, one output shows the stream `notices` for every world, and no table
/// names a block that is no `output`. An output with `worlds` shows `notices` for every world
/// only if its list holds the pattern `*` itself. A layout can leave out `main`, and the parser
/// already refuses a second one.
pub(super) fn check(
    steps: &[Step],
    tables: &BTreeMap<BlockName, OutputTable>,
) -> Result<(), LayoutError> {
    if tables.len() > TABLES_MAX {
        return Err(too_many(tables.len()));
    }
    check_kinds(steps, tables.keys())?;
    let outputs = || steps.iter().filter(|step| step.kind == BlockKind::Output);
    if tables
        .iter()
        .any(|(block, table)| block.as_str() == MAIN && table.worlds.is_some())
    {
        return Err(LayoutError::whole(
            MAIN,
            "outputs.main.worlds: the output `main` shows the current world",
        ));
    }
    let notices = [StreamName::notices()];
    let none = OutputTable::default();
    if !outputs().any(|step| {
        let table = tables.get(&step.name).unwrap_or(&none);
        table.shows(&step.name, &notices)
            && table.worlds.as_ref().is_none_or(WorldPatterns::has_every)
    }) {
        return Err(LayoutError::whole(
            NOTICES,
            "a layout holds an `output` that shows the stream `notices` of every world: one \
             with no `worlds`, or with the pattern `*` in its list",
        ));
    }
    Ok(())
}
