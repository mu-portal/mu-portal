//! The fields of a client layer, and the check of its `[keys]` table and the tables of key
//! contexts in it.

use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};

use crate::default_keys::default_keys;
use crate::entries::{
    ARRANGE_TABLE, ArgUse, COMPLETION_TABLE, CONFIRM_TABLE, EntryName, KeyContext, MODAL_TABLE,
    WORLD_ENTRIES,
};
use crate::key::{Key, KeySequence};
use crate::label::{CountPart, FieldError, LABEL_DEFAULT, Label, Segment, TargetLabel, words};
use crate::layout::DEFAULT_LAYOUT;
use crate::theme::{Theme, ThemeTable};
use crate::ways::Ways;
use crate::world_name::WorldKey;

/// How the client shows the echo line of a send.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "&'static str", try_from = "String")]
pub enum Echo {
    /// With no dim attribute.
    Show,
    /// With the dim attribute.
    #[default]
    Dim,
    /// Not at all.
    Hide,
}

impl Echo {
    /// Every value.
    pub const ALL: [Self; 3] = [Self::Show, Self::Dim, Self::Hide];

    /// The name of the value, as a layer writes it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Show => "show",
            Self::Dim => "dim",
            Self::Hide => "hide",
        }
    }

    /// The value named `name`.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        crate::names::by_name(&Self::ALL, Self::name, name)
    }
}

impl From<Echo> for &'static str {
    fn from(echo: Echo) -> Self {
        echo.name()
    }
}

impl TryFrom<String> for Echo {
    type Error = String;

    fn try_from(name: String) -> Result<Self, String> {
        Self::named(&name).ok_or_else(|| {
            format!(
                "{name:?} is no echo value: the values are {}",
                crate::listed(&Self::ALL.map(Self::name))
            )
        })
    }
}

/// How many minutes after its last use a client still counts a line as seen. With 0, the time does
/// not count.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(into = "u16", try_from = "i64")]
pub struct IdleMinutes(u16);

impl IdleMinutes {
    /// The highest number, which is one day.
    pub const MAX: u16 = 24 * 60;

    /// The number of the minutes.
    #[must_use]
    pub const fn get(self) -> u16 {
        self.0
    }
}

impl Default for IdleMinutes {
    fn default() -> Self {
        Self(10)
    }
}

impl From<IdleMinutes> for u16 {
    fn from(minutes: IdleMinutes) -> Self {
        minutes.0
    }
}

impl TryFrom<i64> for IdleMinutes {
    type Error = String;

    fn try_from(minutes: i64) -> Result<Self, String> {
        u16::try_from(minutes)
            .ok()
            .filter(|minutes| *minutes <= Self::MAX)
            .map(Self)
            .ok_or_else(|| format!("{minutes} is no number of minutes from 0 to {}", Self::MAX))
    }
}

/// The fields of one client layer. Each is optional, and an unset field serializes as nothing,
/// so a later layer without it keeps the value of an earlier layer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ClientLayer {
    /// How the client shows the echo line of a send.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub echo: Option<Echo>,
    /// Whether text of a game can blink.
    #[serde(
        default,
        rename = "game-blink",
        skip_serializing_if = "Option::is_none"
    )]
    pub game_blink: Option<bool>,
    /// The name of the layout of the screen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub layout: Option<String>,
    /// The table `[tabs]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tabs: Option<Tabs>,
    /// The table `[statusline]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub statusline: Option<Statusline>,
    /// The table `[seen]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub seen: Option<Seen>,
    /// The table `[notify]`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notify: Option<NotifyTable>,
    /// The table `[time-dividers]`.
    #[serde(
        default,
        rename = "time-dividers",
        skip_serializing_if = "Option::is_none"
    )]
    pub time_dividers: Option<TimeDividersTable>,
    /// The table `[editor-counts]`.
    #[serde(
        default,
        rename = "editor-counts",
        skip_serializing_if = "Option::is_none"
    )]
    pub editor_counts: Option<EditorCountsTable>,
    /// The table `[editor-target]`.
    #[serde(
        default,
        rename = "editor-target",
        skip_serializing_if = "Option::is_none"
    )]
    pub editor_target: Option<EditorTargetTable>,
    /// Each key name and the entry that it runs with its argument, or `none`, and the table of
    /// the keys of a modal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub keys: Option<BTreeMap<String, KeyValue>>,
    /// Each world name or game name, and the name of the layout of those worlds.
    #[serde(
        default,
        rename = "world-layouts",
        skip_serializing_if = "Option::is_none"
    )]
    pub world_layouts: Option<BTreeMap<String, String>>,
    /// The table `[theme]`: each part of the chrome and the fields of its style.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub theme: Option<ThemeTable>,
}

/// A value of `[keys]`: a binding, or the table of the bindings of a key context.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(untagged)]
pub enum KeyValue {
    /// An entry, with its argument after a space if the binding gives one, or `none`.
    Binding(String),
    /// Each key name of the table and what it runs.
    Table(BTreeMap<String, String>),
}

// An untagged derive reports only that no variant matched. This visitor keeps the reason, such as
// a number where the name of an entry goes.
impl<'de> Deserialize<'de> for KeyValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        struct Visitor;

        impl<'de> serde::de::Visitor<'de> for Visitor {
            type Value = KeyValue;

            fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
                formatter
                    .write_str(
                    "the name of an entry, or the table keys.modal, keys.completion, keys.arrange or keys.confirm",
                )
            }

            fn visit_str<E: serde::de::Error>(self, value: &str) -> Result<KeyValue, E> {
                Ok(KeyValue::Binding(value.to_owned()))
            }

            fn visit_map<A: serde::de::MapAccess<'de>>(
                self,
                mut map: A,
            ) -> Result<KeyValue, A::Error> {
                let mut table = BTreeMap::new();
                while let Some((key, value)) = map.next_entry::<String, String>()? {
                    table.insert(key, value);
                }
                Ok(KeyValue::Table(table))
            }
        }

        deserializer.deserialize_any(Visitor)
    }
}

/// The bindings of `[keys]` and of each table of a key context in it, apart.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KeyTables {
    /// The bindings of the panes, from `[keys]`.
    pub panes: BTreeMap<String, String>,
    /// The bindings of a modal, from `[keys.modal]`.
    pub modal: BTreeMap<String, String>,
    /// The bindings of the completion menu, from `[keys.completion]`.
    pub completion: BTreeMap<String, String>,
    /// The bindings of arrange mode, from `[keys.arrange]`.
    pub arrange: BTreeMap<String, String>,
    /// The bindings of the confirm box, from `[keys.confirm]`.
    pub confirm: BTreeMap<String, String>,
}

impl KeyTables {
    /// The default keys of each context, each with its canonical name.
    #[must_use]
    pub fn defaults() -> Self {
        let mut tables = Self::default();
        for context in KeyContext::ALL {
            *tables.of_mut(context) = default_keys()
                .of(context)
                .map(|(sequence, entry, arg)| {
                    let value =
                        arg.map_or_else(|| entry.to_owned(), |arg| format!("{entry} {arg}"));
                    (sequence.to_string(), value)
                })
                .collect();
        }
        tables
    }

    /// The bindings of `context`.
    #[must_use]
    pub const fn of(&self, context: KeyContext) -> &BTreeMap<String, String> {
        match context {
            KeyContext::Panes => &self.panes,
            KeyContext::Modal => &self.modal,
            KeyContext::Completion => &self.completion,
            KeyContext::Arrange => &self.arrange,
            KeyContext::Confirm => &self.confirm,
        }
    }

    /// The bindings of `context`, to change.
    pub const fn of_mut(&mut self, context: KeyContext) -> &mut BTreeMap<String, String> {
        match context {
            KeyContext::Panes => &mut self.panes,
            KeyContext::Modal => &mut self.modal,
            KeyContext::Completion => &mut self.completion,
            KeyContext::Arrange => &mut self.arrange,
            KeyContext::Confirm => &mut self.confirm,
        }
    }

    /// The table `[keys]` that holds these bindings, with the table of each other key context in
    /// it if that table has a binding.
    #[must_use]
    pub fn to_keys(&self) -> BTreeMap<String, KeyValue> {
        let mut keys: BTreeMap<String, KeyValue> = self
            .panes
            .iter()
            .map(|(key, value)| (key.clone(), KeyValue::Binding(value.clone())))
            .collect();
        for (name, table) in [
            (MODAL_TABLE, &self.modal),
            (COMPLETION_TABLE, &self.completion),
            (ARRANGE_TABLE, &self.arrange),
            (CONFIRM_TABLE, &self.confirm),
        ] {
            if !table.is_empty() {
                keys.insert(name.to_owned(), KeyValue::Table(table.clone()));
            }
        }
        keys
    }
}

/// Splits a `[keys]` table into its bindings and the bindings of `[keys.modal]`,
/// `[keys.completion]`, `[keys.arrange]` and `[keys.confirm]`.
///
/// # Errors
///
/// A [`KeyError`] whose key is the name of the first table other than `modal`, `completion`,
/// `arrange` and `confirm`.
pub fn key_tables(keys: &BTreeMap<String, KeyValue>) -> Result<KeyTables, KeyError> {
    let mut tables = KeyTables::default();
    for (key, value) in keys {
        match value {
            KeyValue::Binding(entry) => {
                tables.panes.insert(key.clone(), entry.clone());
            }
            KeyValue::Table(table) => {
                table.clone_into(tables.of_mut(context_of_table(key)?));
            }
        }
    }
    Ok(tables)
}

/// The key context whose keys the table `name` in `[keys]` binds.
///
/// # Errors
///
/// A [`KeyError`] for a name other than `modal`, `completion`, `arrange` and `confirm`.
pub(crate) fn context_of_table(name: &str) -> Result<KeyContext, KeyError> {
    match name {
        MODAL_TABLE => Ok(KeyContext::Modal),
        COMPLETION_TABLE => Ok(KeyContext::Completion),
        ARRANGE_TABLE => Ok(KeyContext::Arrange),
        CONFIRM_TABLE => Ok(KeyContext::Confirm),
        _ => Err(KeyError {
            key: name.to_owned(),
            reason: format!(
                "{name} is no key context: the only tables in keys are modal, completion, arrange and confirm"
            ),
        }),
    }
}

/// The table `[tabs]` of a client layer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tabs {
    /// The label of a world tab.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
}

/// The table `[statusline]` of a client layer.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Statusline {
    /// The names of the segments from the left edge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub left: Option<Vec<String>>,
    /// The names of the segments to the right edge.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub right: Option<Vec<String>>,
}

/// The table `[seen]` of a client layer: when a line on the screen counts as seen.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct Seen {
    /// How long after its last use the client counts a line as seen.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub idle_minutes: Option<IdleMinutes>,
    /// Whether a line counts only while the window has the focus.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub terminal_focus: Option<bool>,
}

impl Seen {
    /// The rules of the table, with the default for each field that no layer sets.
    #[must_use]
    pub fn rules(&self) -> SeenRules {
        let default = SeenRules::default();
        SeenRules {
            idle_minutes: self.idle_minutes.unwrap_or(default.idle_minutes),
            terminal_focus: self.terminal_focus.unwrap_or(default.terminal_focus),
        }
    }
}

/// When a line on the screen of a client counts as seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SeenRules {
    /// How long after its last use the client counts a line as seen.
    pub idle_minutes: IdleMinutes,
    /// Whether a line counts only while the window has the focus.
    pub terminal_focus: bool,
}

impl Default for SeenRules {
    fn default() -> Self {
        Self {
            idle_minutes: IdleMinutes::default(),
            terminal_focus: true,
        }
    }
}

/// The table `[notify]` of a client layer: the ways in which a client notifies about a line.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NotifyTable {
    /// Whether the client shows a notice.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub notice: Option<bool>,
    /// Whether the client rings the bell.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bell: Option<bool>,
    /// Whether the client shows a notification of the desktop.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub desktop: Option<bool>,
}

impl NotifyTable {
    /// The ways of the table. Each way that no layer sets is on.
    #[must_use]
    pub fn ways(&self) -> Ways {
        Ways {
            notice: self.notice.unwrap_or(Ways::ALL.notice),
            bell: self.bell.unwrap_or(Ways::ALL.bell),
            desktop: self.desktop.unwrap_or(Ways::ALL.desktop),
        }
    }
}

/// The table `[time-dividers]` of a client layer: which kinds of time divider a client shows.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TimeDividersTable {
    /// Whether a time divider shows a new date.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<bool>,
    /// Whether a time divider shows a reconnect.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reconnect: Option<bool>,
}

impl TimeDividersTable {
    /// The kinds of the table, with the default for each field that no layer sets.
    #[must_use]
    pub fn kinds(&self) -> TimeDividers {
        let default = TimeDividers::default();
        TimeDividers {
            date: self.date.unwrap_or(default.date),
            reconnect: self.reconnect.unwrap_or(default.reconnect),
        }
    }
}

/// Which kinds of time divider a client shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TimeDividers {
    /// Whether a time divider shows a new date.
    pub date: bool,
    /// Whether a time divider shows a reconnect.
    pub reconnect: bool,
}

impl Default for TimeDividers {
    fn default() -> Self {
        Self {
            date: true,
            reconnect: true,
        }
    }
}

/// How the readout of an editor labels its counts.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum CountLabels {
    /// With the word of each count.
    #[default]
    Words,
    /// With one letter after each count, and the limit as a percent alone.
    Letters,
    /// With no label.
    Bare,
}

impl CountLabels {
    /// Every value.
    pub const ALL: [Self; 3] = [Self::Words, Self::Letters, Self::Bare];

    /// The name of the value, as a layer writes it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Words => "words",
            Self::Letters => "letters",
            Self::Bare => "none",
        }
    }

    /// Checks the name of a label form.
    ///
    /// # Errors
    ///
    /// A [`FieldError`] for a name that no form has.
    pub fn check(name: &str) -> Result<Self, FieldError> {
        crate::names::by_name(&Self::ALL, Self::name, name).ok_or_else(|| FieldError {
            reason: format!(
                "{name} is no label form: the forms are {}",
                crate::listed(&Self::ALL.map(Self::name))
            ),
        })
    }
}

/// The table `[editor-counts]` of a client layer: the readout of the text of an editor.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EditorCountsTable {
    /// The names of the counts, in the order that they show.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub show: Option<Vec<String>>,
    /// The name of the label form.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub labels: Option<String>,
}

impl EditorCountsTable {
    /// The readout of the table, with the default for each field that no layer sets.
    ///
    /// # Errors
    ///
    /// The path of the first bad field, and what is wrong with it.
    pub fn counts(&self) -> Result<EditorCounts, (&'static str, FieldError)> {
        let default = EditorCounts::default();
        Ok(EditorCounts {
            show: match &self.show {
                Some(names) => {
                    CountPart::check(names).map_err(|error| ("editor-counts.show", error))?
                }
                None => default.show,
            },
            labels: match &self.labels {
                Some(name) => {
                    CountLabels::check(name).map_err(|error| ("editor-counts.labels", error))?
                }
                None => default.labels,
            },
        })
    }
}

/// The readout of the text of an editor.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorCounts {
    /// The counts, in the order that they show. An empty list shows no readout.
    pub show: Vec<CountPart>,
    /// How the counts are labeled.
    pub labels: CountLabels,
}

impl Default for EditorCounts {
    fn default() -> Self {
        Self {
            show: CountPart::ALL.to_vec(),
            labels: CountLabels::default(),
        }
    }
}

/// The words of the label of a bound editor with the tab `all` in front, when no layer sets them.
const NEW_PAGE_DEFAULT: &str = "no target \u{b7} name=text starts a page";
/// The words of the label of a bound editor with no target, when no layer sets them.
const NO_TARGET_DEFAULT: &str = "no target";
/// The mark of a tab with unsent text, when no layer sets one.
const DRAFT_MARK_DEFAULT: &str = "~";

/// The table `[editor-target]` of a client layer: the words of a bound editor and the draft mark.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields, rename_all = "kebab-case")]
pub struct EditorTargetTable {
    /// The label of a conversation, with `{tab}` for the name of its tab.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub label: Option<String>,
    /// The label of the tab `all`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub new_page: Option<String>,
    /// The label of no target.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub no_target: Option<String>,
    /// The mark of a tab with unsent text. An empty text shows no mark.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub draft_mark: Option<String>,
}

impl EditorTargetTable {
    /// The settings of the table, with the default for each field that no layer sets.
    ///
    /// # Errors
    ///
    /// The path of the first bad field, and what is wrong with it.
    pub fn target(&self) -> Result<EditorTarget, (&'static str, FieldError)> {
        let default = EditorTarget::default();
        let text = |path, value: &Option<String>, default: String| match value {
            Some(value) => words(value)
                .map(|()| value.clone())
                .map_err(|error| (path, error)),
            None => Ok(default),
        };
        Ok(EditorTarget {
            label: match &self.label {
                Some(label) => {
                    TargetLabel::parse(label).map_err(|error| ("editor-target.label", error))?
                }
                None => default.label,
            },
            new_page: text("editor-target.new-page", &self.new_page, default.new_page)?,
            no_target: text(
                "editor-target.no-target",
                &self.no_target,
                default.no_target,
            )?,
            draft_mark: text(
                "editor-target.draft-mark",
                &self.draft_mark,
                default.draft_mark,
            )?,
        })
    }
}

/// The words of a bound editor, and the draft mark.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EditorTarget {
    /// The label of a conversation.
    pub label: TargetLabel,
    /// The label of the tab `all`.
    pub new_page: String,
    /// The label of no target.
    pub no_target: String,
    /// The mark of a tab with unsent text, or nothing for no mark.
    pub draft_mark: String,
}

impl Default for EditorTarget {
    fn default() -> Self {
        Self {
            label: TargetLabel::default(),
            new_page: NEW_PAGE_DEFAULT.to_owned(),
            no_target: NO_TARGET_DEFAULT.to_owned(),
            draft_mark: DRAFT_MARK_DEFAULT.to_owned(),
        }
    }
}

impl ClientLayer {
    /// The built-in values: each field of [`FIELD_PATHS`] set, the built-in theme, and the
    /// default keys.
    #[must_use]
    pub fn defaults() -> Self {
        let seen = SeenRules::default();
        let dividers = TimeDividers::default();
        let counts = EditorCounts::default();
        Self {
            echo: Some(Echo::default()),
            game_blink: Some(false),
            layout: Some(DEFAULT_LAYOUT.to_owned()),
            tabs: Some(Tabs {
                label: Some(LABEL_DEFAULT.to_owned()),
            }),
            statusline: Some(Statusline {
                left: Some(names(&Segment::LEFT_DEFAULT)),
                right: Some(names(&Segment::RIGHT_DEFAULT)),
            }),
            seen: Some(Seen {
                idle_minutes: Some(seen.idle_minutes),
                terminal_focus: Some(seen.terminal_focus),
            }),
            notify: Some(NotifyTable {
                notice: Some(Ways::ALL.notice),
                bell: Some(Ways::ALL.bell),
                desktop: Some(Ways::ALL.desktop),
            }),
            time_dividers: Some(TimeDividersTable {
                date: Some(dividers.date),
                reconnect: Some(dividers.reconnect),
            }),
            editor_counts: Some(EditorCountsTable {
                show: Some(
                    counts
                        .show
                        .iter()
                        .map(|each| each.name().to_owned())
                        .collect(),
                ),
                labels: Some(counts.labels.name().to_owned()),
            }),
            editor_target: Some(EditorTargetTable {
                label: Some(TargetLabel::default().text().to_owned()),
                new_page: Some(NEW_PAGE_DEFAULT.to_owned()),
                no_target: Some(NO_TARGET_DEFAULT.to_owned()),
                draft_mark: Some(DRAFT_MARK_DEFAULT.to_owned()),
            }),
            keys: Some(KeyTables::defaults().to_keys()),
            world_layouts: None,
            theme: Some(Theme::builtin().to_table()),
        }
    }
}

fn names(segments: &[Segment]) -> Vec<String> {
    segments.iter().map(|each| each.name().to_owned()).collect()
}

/// The path of each field of a client layer outside its keyed tables, in the order of
/// `mu config show`. A binding of `[keys]` has the path `keys.<key>`, and an entry of
/// `[world-layouts]` has the path `world-layouts.<key>`.
pub const FIELD_PATHS: &[&str] = &[
    "echo",
    "game-blink",
    "layout",
    "tabs.label",
    "statusline.left",
    "statusline.right",
    "seen.idle-minutes",
    "seen.terminal-focus",
    "notify.notice",
    "notify.bell",
    "notify.desktop",
    "time-dividers.date",
    "time-dividers.reconnect",
    "editor-counts.show",
    "editor-counts.labels",
    "editor-target.label",
    "editor-target.new-page",
    "editor-target.no-target",
    "editor-target.draft-mark",
];

/// The name of the table of the bindings.
pub const KEYS_TABLE: &str = "keys";
/// The name of the table of the layout of each world.
pub const WORLD_LAYOUTS_TABLE: &str = "world-layouts";

/// The path of the entry `key` of the keyed table `table`.
#[must_use]
pub fn keyed_path(table: &str, key: &str) -> String {
    format!("{table}.{key}")
}

/// Checks the fields of a layer other than `[keys]`: the label, the two lists of segments,
/// `[editor-counts]`, `[editor-target]`, each key of `[world-layouts]`, and each part and field of
/// `[theme]`.
///
/// # Errors
///
/// The path of the first bad field, and what is wrong with it.
pub fn check_fields(layer: &ClientLayer) -> Result<(), (String, FieldError)> {
    if let Some(label) = layer.tabs.as_ref().and_then(|tabs| tabs.label.as_ref()) {
        Label::parse(label).map_err(|error| ("tabs.label".to_owned(), error))?;
    }
    if let Some(statusline) = &layer.statusline {
        for (path, list) in [
            ("statusline.left", &statusline.left),
            ("statusline.right", &statusline.right),
        ] {
            if let Some(list) = list {
                Segment::check(list).map_err(|error| (path.to_owned(), error))?;
            }
        }
    }
    if let Some(counts) = &layer.editor_counts {
        counts
            .counts()
            .map_err(|(path, error)| (path.to_owned(), error))?;
    }
    if let Some(target) = &layer.editor_target {
        target
            .target()
            .map_err(|(path, error)| (path.to_owned(), error))?;
    }
    for key in layer.world_layouts.iter().flat_map(BTreeMap::keys) {
        key.parse::<WorldKey>().map_err(|error| {
            (
                keyed_path(WORLD_LAYOUTS_TABLE, key),
                FieldError {
                    reason: error.to_string(),
                },
            )
        })?;
    }
    if let Some(theme) = &layer.theme {
        Theme::from_table(theme)?;
    }
    Ok(())
}

/// The value of a binding that makes the key do nothing.
pub const NONE: &str = "none";

/// What a key runs.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Binding {
    /// An entry, with the argument that the binding gives it.
    Entry {
        /// The name of the entry.
        name: &'static str,
        /// The argument, with no space at its ends, or none.
        arg: Option<String>,
    },
    /// Nothing. The key does not fall back to the same key with no modifier.
    None,
}

/// A bad binding of `[keys]`. Its text is the reason alone, so the reader of the file puts the
/// file and the key before it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyError {
    /// The key name of the binding, as the file writes it.
    pub key: String,
    /// What is wrong with it.
    pub reason: String,
}

impl fmt::Display for KeyError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.reason)
    }
}

impl std::error::Error for KeyError {}

/// Checks each binding of the table of `context`, and gives each key with what it runs, in the
/// order of `keys`.
///
/// # Errors
///
/// A [`KeyError`] for the first bad binding in the order of `keys`. Its key is bad: a bad key, two
/// names of one key, a key sequence outside `[keys]`, a wheel step for the confirm box, or a key
/// that both runs an entry and starts a sequence. Or its value is bad: a control character, an
/// empty value, a space at its start, an unknown entry, an argument for `none` or for an entry that
/// takes none, no argument for an entry that needs one, an entry that does not run in `context`, or
/// a key sequence that runs `leader-start`.
pub fn check_keys<'a>(
    context: KeyContext,
    keys: impl IntoIterator<Item = (&'a String, &'a String)>,
) -> Result<Vec<(KeySequence, Binding)>, KeyError> {
    let mut bindings: Vec<(KeySequence, Binding)> = Vec::new();
    let mut names: Vec<&str> = Vec::new();
    for (key, value) in keys {
        let error = |reason: String| KeyError {
            key: key.clone(),
            reason,
        };
        let sequence = KeySequence::parse(key).map_err(|parse| error(parse.reason))?;
        let is_sequence = sequence.single().is_none();
        if is_sequence && context != KeyContext::Panes {
            return Err(error(format!(
                "{key} is a key sequence, and only the table keys takes one"
            )));
        }
        if context == KeyContext::Confirm
            && let Some(name) = sequence.single()
            && matches!(name.key, Key::WheelUp | Key::WheelDown)
        {
            return Err(error(format!(
                "{key} is a wheel step, and the mouse does not answer the confirm box"
            )));
        }
        if let Some(place) = bindings.iter().position(|(each, _)| *each == sequence) {
            return Err(error(format!(
                "{} and {key} name the same key",
                names[place]
            )));
        }
        if let Some(place) = bindings
            .iter()
            .position(|(each, _)| each.clashes_with(&sequence))
        {
            return Err(error(format!(
                "{} and {key} clash: a key cannot run an entry and start a sequence",
                names[place]
            )));
        }
        if value.chars().any(char::is_control) {
            return Err(error(format!(
                "the value of {key} holds a control character"
            )));
        }
        if value.is_empty() || value.starts_with(' ') {
            return Err(error("the value names no entry".to_owned()));
        }
        let (name, arg) = split_value(value);
        let binding = if name == NONE {
            if arg.is_some() {
                return Err(error("none takes no argument".to_owned()));
            }
            Binding::None
        } else {
            let entry =
                EntryName::named(name).ok_or_else(|| error(format!("no entry is named {name}")))?;
            match (entry.arg, arg) {
                (ArgUse::None, Some(_)) => {
                    return Err(error(format!(
                        "{name} takes no argument, so a key cannot give it one"
                    )));
                }
                (ArgUse::Required, None) => {
                    return Err(error(format!(
                        "{name} needs an argument: write it after the entry and a space"
                    )));
                }
                (ArgUse::None, None) | (ArgUse::Optional, _) | (ArgUse::Required, Some(_)) => {}
            }
            if is_sequence && entry.name == LEADER_ENTRY {
                return Err(error(
                    "a sequence cannot run leader-start: bind leader-start to one key".to_owned(),
                ));
            }
            if !entry.contexts.has(context) {
                return Err(error(not_in(context, entry)));
            }
            Binding::Entry {
                name: entry.name,
                arg: arg.map(str::to_owned),
            }
        };
        bindings.push((sequence, binding));
        names.push(key);
    }
    Ok(bindings)
}

/// Why `entry` does not run in `context`, with the entries that its table binds.
fn not_in(context: KeyContext, entry: &EntryName) -> String {
    let name = entry.name;
    match context {
        KeyContext::Panes if entry.contexts.has(KeyContext::Arrange) => {
            format!("{name} runs only in arrange mode, so bind it in keys.arrange")
        }
        KeyContext::Panes => {
            format!("{name} runs only in a modal, so bind it in keys.modal")
        }
        KeyContext::Modal => format!(
            "{name} does not run in a modal: keys.modal binds the modal entries, help-toggle, commands-toggle and client-quit"
        ),
        KeyContext::Completion => format!(
            "{name} does not run in the completion menu: keys.completion binds modal-up, modal-down, modal-run, modal-close, modal-erase and client-quit"
        ),
        KeyContext::Arrange => format!(
            "{name} does not run in arrange mode: keys.arrange binds the entries of arrange mode other than arrange-start, editor-undo and client-quit"
        ),
        KeyContext::Confirm => format!(
            "{name} does not run in the confirm box: keys.confirm binds modal-run and modal-close"
        ),
    }
}

/// The entry and the argument of the value of a binding. The entry is the text before the first
/// space. The argument is the text after it with no space at its ends, and an empty one is none.
/// A typed command splits at the same places.
fn split_value(value: &str) -> (&str, Option<&str>) {
    let (name, rest) = value.split_once(' ').unwrap_or((value, ""));
    let arg = rest.trim_matches(' ');
    (name, (!arg.is_empty()).then_some(arg))
}

/// The world that the value of a binding names: the argument of an entry of [`WORLD_ENTRIES`]. None
/// for each other entry. Its argument is a free text, such as a line for a game or the setting of an
/// output, so a name in it is only a part of that text.
#[must_use]
pub fn world_of_binding(value: &str) -> Option<&str> {
    let (name, arg) = split_value(value);
    arg.filter(|_| WORLD_ENTRIES.contains(&name))
}

/// The entries that leave arrange mode.
const LEAVES: [&str; 3] = ["arrange-save", "arrange-cancel", "client-quit"];

/// The entries that answer a question: yes, and no.
pub const ANSWERS: [&str; 2] = ["modal-run", "modal-close"];

/// Why a client cannot use `table`, the bindings of `context` after the merge with the default
/// keys, or none. An arrange table needs a key or a wheel step that leaves the mode, and a confirm
/// table needs a key for each of the two answers. The default keys then apply.
#[must_use]
pub fn no_way_out(context: KeyContext, table: &BTreeMap<String, String>) -> Option<String> {
    let is_bound = |name: &&str| table.values().any(|value| split_value(value).0 == *name);
    match context {
        KeyContext::Arrange if !LEAVES.iter().any(is_bound) => Some(format!(
            "keys.arrange binds no key to {}, {} or {}, so arrange mode uses its default keys",
            LEAVES[0], LEAVES[1], LEAVES[2]
        )),
        KeyContext::Confirm if !ANSWERS.iter().all(is_bound) => Some(format!(
            "keys.confirm binds no key to {} or no key to {}, so the box of a quit uses its \
             default keys",
            ANSWERS[0], ANSWERS[1]
        )),
        _ => None,
    }
}

/// The name of the entry that starts a leader sequence.
pub const LEADER_ENTRY: &str = "leader-start";

/// Drops each key of the merged table `table` that clashes with a key of a later layer, and
/// gives the dropped keys. `place_of` gives the place of the layer that set a key, later layers
/// at higher places. A key that does not read as a key is left alone, because each layer passed
/// [`check_keys`].
pub fn drop_shadowed(
    table: &mut BTreeMap<String, String>,
    place_of: impl Fn(&str) -> usize,
) -> Vec<String> {
    let keys: Vec<(String, KeySequence)> = table
        .keys()
        .filter_map(|key| Some((key.clone(), KeySequence::parse(key).ok()?)))
        .collect();
    let dropped: Vec<String> = keys
        .iter()
        .filter(|(key, sequence)| {
            keys.iter().any(|(other, other_sequence)| {
                sequence.clashes_with(other_sequence) && place_of(other) > place_of(key)
            })
        })
        .map(|(key, _)| key.clone())
        .collect();
    for key in &dropped {
        table.remove(key);
    }
    dropped
}
