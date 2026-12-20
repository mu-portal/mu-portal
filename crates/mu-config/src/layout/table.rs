//! The tables of the outputs and the quiet streams of a layout: their checks, their changes and
//! their text.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{BlockId, BlockKind, LayoutError, Step};
use crate::stream::{MAIN, NOTICES, Patterns, StreamName};

/// The most tables of a layout.
pub const TABLES_MAX: usize = 32;

/// What the table `[outputs.<id>]` of a layout sets for the output `<id>`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct OutputTable {
    /// The streams that the output shows, at least one. None gives the default of the id.
    pub show: Option<Patterns>,
    /// The streams whose lines the output leaves out.
    pub omit: Patterns,
    /// Whether the output shows its streams for every world.
    pub all_worlds: bool,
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
    /// Whether the output shows its streams for every world.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub all_worlds: bool,
}

/// The new value of each field of a table that a change sets. A field with none stays.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct TableChange {
    /// The new `show`. An empty list goes back to the default.
    pub show: Option<Patterns>,
    /// The new `omit`.
    pub omit: Option<Patterns>,
    /// The new `all_worlds`.
    pub all_worlds: Option<bool>,
}

impl OutputTable {
    /// Whether the output `id` with this table shows a line of `streams`: one stream matches
    /// `show`, and none matches `omit`.
    #[must_use]
    pub fn shows(&self, id: &BlockId, streams: &[StreamName]) -> bool {
        streams.iter().any(|name| self.takes(id, name))
            && !streams.iter().any(|name| self.omit.matches(name))
    }

    /// Whether the `show` of the output `id`, or its default, matches `name`.
    #[must_use]
    pub fn takes(&self, id: &BlockId, name: &StreamName) -> bool {
        match &self.show {
            Some(show) => show.matches(name),
            None => name.as_str() == id.as_str() || id.as_str() == MAIN && name.as_str() == NOTICES,
        }
    }

    pub(super) fn changed(&self, change: TableChange) -> Self {
        Self {
            show: match change.show {
                Some(show) => (!show.is_empty()).then_some(show),
                None => self.show.clone(),
            },
            omit: change.omit.unwrap_or_else(|| self.omit.clone()),
            all_worlds: change.all_worlds.unwrap_or(self.all_worlds),
        }
    }

    /// The content of a layout file of this table.
    #[must_use]
    pub fn file(&self) -> TableFile {
        TableFile {
            show: self.show.as_ref().map(Patterns::to_texts),
            omit: self.omit.to_texts(),
            all_worlds: self.all_worlds,
        }
    }

    /// The lines of this table of the output `id`, as a layout file writes them.
    #[must_use]
    pub fn text(&self, id: &BlockId) -> Vec<String> {
        let mut lines = vec![format!("[outputs.{id}]")];
        if let Some(show) = &self.show {
            lines.push(list_text("show", show));
        }
        if !self.omit.is_empty() {
            lines.push(list_text("omit", &self.omit));
        }
        if self.all_worlds {
            lines.push("all_worlds = true".to_owned());
        }
        lines
    }
}

/// The line of a layout file that gives `field` the list `patterns`. A pattern holds no quote
/// and no backslash, so it needs no escape.
#[must_use]
pub fn list_text(field: &str, patterns: &Patterns) -> String {
    let quoted: Vec<String> = patterns
        .as_slice()
        .iter()
        .map(|pattern| format!("\"{pattern}\""))
        .collect();
    format!("{field} = [{}]", quoted.join(", "))
}

/// The list of the field `field`.
pub(super) fn list(field: &str, texts: &[String]) -> Result<Patterns, LayoutError> {
    Patterns::new(texts)
        .map_err(|(word, reason)| LayoutError::whole(word, format!("{field}: {reason}")))
}

/// The checked tables of `files`, and the id of each table. A table with each field at its
/// default is not kept, but its id still has a part in [`check_kinds`].
pub(super) fn read(
    files: &BTreeMap<String, TableFile>,
) -> Result<(BTreeMap<BlockId, OutputTable>, Vec<BlockId>), LayoutError> {
    if files.len() > TABLES_MAX {
        return Err(too_many(files.len()));
    }
    let mut tables = BTreeMap::new();
    let mut seen = Vec::with_capacity(files.len());
    for (key, file) in files {
        let id = BlockId::new(key)
            .map_err(|reason| LayoutError::whole(key, format!("outputs: {reason}")))?;
        if seen.contains(&id) {
            return Err(LayoutError::whole(
                id.as_str(),
                "outputs: two tables have this id",
            ));
        }
        seen.push(id.clone());
        let show = match &file.show {
            None => None,
            Some(texts) => {
                let field = format!("outputs.{id}.show");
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
            omit: list(&format!("outputs.{id}.omit"), &file.omit)?,
            all_worlds: file.all_worlds,
        };
        if table != OutputTable::default() {
            tables.insert(id, table);
        }
    }
    Ok((tables, seen))
}

/// Refuses a table of `ids` that names a block of `steps` that is no `output`.
pub(super) fn check_kinds<'a>(
    steps: &[Step],
    mut ids: impl Iterator<Item = &'a BlockId>,
) -> Result<(), LayoutError> {
    match ids.find(|id| {
        steps
            .iter()
            .any(|step| step.id == **id && step.kind != BlockKind::Output)
    }) {
        Some(id) => Err(LayoutError::whole(
            id.as_str(),
            format!("outputs.{id}: this block is no `output`"),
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

/// The checks of the tables against the plan: no table of `main` sets `all_worlds`, because `main`
/// shows the current world, one output shows the stream `notices`, and no table names a block
/// that is no `output`. A layout can leave out `main`, and the parser already refuses a second
/// one.
pub(super) fn check(
    steps: &[Step],
    tables: &BTreeMap<BlockId, OutputTable>,
) -> Result<(), LayoutError> {
    if tables.len() > TABLES_MAX {
        return Err(too_many(tables.len()));
    }
    check_kinds(steps, tables.keys())?;
    let outputs = || steps.iter().filter(|step| step.kind == BlockKind::Output);
    if tables
        .iter()
        .any(|(id, table)| id.as_str() == MAIN && table.all_worlds)
    {
        return Err(LayoutError::whole(
            MAIN,
            "outputs.main.all_worlds: the output `main` shows the current world",
        ));
    }
    let notices = [StreamName::notices()];
    let none = OutputTable::default();
    if !outputs().any(|step| {
        tables
            .get(&step.id)
            .unwrap_or(&none)
            .shows(&step.id, &notices)
    }) {
        return Err(LayoutError::whole(
            NOTICES,
            "a layout holds an `output` that shows the stream `notices`",
        ));
    }
    Ok(())
}
