//! The layouts that mu ships, and the content of a layout file.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

use super::{EditorFile, Layout, TableFile};

/// The content of a layout file: the lines of the plan, the quiet streams and the tables of
/// the outputs and the editors. The API carries a layout in the same four fields.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct LayoutFile {
    /// The lines of the plan.
    pub place: Vec<String>,
    /// The quiet streams.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub quiet: Vec<String>,
    /// The table of each output that has one, by its name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub outputs: BTreeMap<String, TableFile>,
    /// The table of each editor that has one, by its name.
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub editors: BTreeMap<String, EditorFile>,
}

/// A layout that mu ships: its name, its lines and its quiet streams.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BuiltIn {
    /// The name.
    pub name: &'static str,
    /// The lines of the plan.
    pub lines: &'static [&'static str],
    /// The quiet streams.
    pub quiet: &'static [&'static str],
}

/// The name of the layout of a client whose configuration names none.
pub const DEFAULT_LAYOUT: &str = "default";

/// Every built-in layout, in the order of the names.
pub const BUILT_IN: &[BuiltIn] = &[BuiltIn {
    name: "default",
    lines: &[
        "output",
        "tabs above main",
        "editor below main",
        "statusline below editor",
    ],
    quiet: &["sent"],
}];

impl BuiltIn {
    /// The built-in layout named `name`.
    #[must_use]
    pub fn named(name: &str) -> Option<&'static Self> {
        BUILT_IN.iter().find(|each| each.name == name)
    }

    /// The content of a layout file of this layout.
    #[must_use]
    pub fn file(&self) -> LayoutFile {
        let owned = |texts: &[&str]| texts.iter().map(ToString::to_string).collect();
        LayoutFile {
            place: owned(self.lines),
            quiet: owned(self.quiet),
            outputs: BTreeMap::new(),
            editors: BTreeMap::new(),
        }
    }

    /// The checked layout.
    ///
    /// # Errors
    ///
    /// A [`super::LayoutError`] if the layout is bad, which the test of this table rules out.
    pub fn layout(&self) -> Result<Layout, super::LayoutError> {
        Layout::from_file(&self.file())
    }
}
