//! The theme of the client: the parts of the chrome, the style of each part, and the values
//! of a color. The server checks the table `[theme]` of a layer with this module, and the
//! client reads the theme of a reply with it.

use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use unicode_segmentation::UnicodeSegmentation;

use crate::label::FieldError;

/// The name of the table of the theme.
pub const THEME_TABLE: &str = "theme";

/// One part of the chrome.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Part {
    /// A tab of a world, added to the style of the row.
    Tab,
    /// The tab of the current world, added to the style of the row.
    TabFocus,
    /// The tab of a world with unseen lines, added to the style of the row.
    TabUnseen,
    /// A rule between two panes.
    Rule,
    /// The rule under the mouse that a drag can move, or the rule of a drag.
    RuleActive,
    /// A name in a title row, added to the style of the row.
    Title,
    /// The name of the block in front of a stack, added to the style of the row.
    TitleFront,
    /// The name of the block in front of a pane that has the scroll keys and is not the pane that has
    /// them by default, added to the style of the row.
    TitleScroll,
    /// The world tab row, under each thing that it shows.
    WorldTabRow,
    /// The pane tab row of each output pane, under each thing that it shows.
    PaneTabRow,
    /// The mark at the end of the scroll bar of an output, after a line came while it was scrolled
    /// back.
    ScrollUnseen,
    /// The source bar and the sign in the status column of an output and of the search view.
    SourceBar,
    /// Each cell of a link in the text of a line of an output, under the style of the line.
    Link,
    /// The words and the rule of a time divider, the row between two lines of an output that a new
    /// date or a lost connection keeps apart.
    TimeDivider,
    /// The counts of an editor on a divider line, added to the style of the line.
    EditorCount,
    /// The counts of a text over the draft limit, added to the style of `notice-warning`.
    EditorCountOver,
    /// The label of a bound editor with a person in front, added to the style of the line.
    EditorTarget,
    /// The label of a bound editor with no person to send to, added to the style of `notice-info`.
    EditorTargetOpen,
    /// The draft mark after the name of a tab, added to the style of the name.
    TabDraft,
    /// The statusline.
    Statusline,
    /// The hint with no world.
    Hint,
    /// A notice of the level info.
    NoticeInfo,
    /// A notice of the level warning.
    NoticeWarning,
    /// A notice of the level error.
    NoticeError,
    /// An event of the system or a credential.
    System,
    /// A line of a modal.
    Modal,
    /// The frame of a modal, and the rules inside it.
    ModalFrame,
    /// The title of a modal.
    ModalTitle,
    /// Each cell outside an open modal, added to the style of the cell.
    ModalBackdrop,
    /// The name in the heading rule of a group of the entry view.
    ModalHeading,
    /// The keys of an entry in the entry view.
    ModalKey,
    /// A character that matches the filter, added to the style of the cell.
    ModalMatch,
    /// The selected row of a modal, added to the style of each cell.
    ModalSelected,
    /// A marked row of the search view, added to the style of each cell.
    ModalMarked,
    /// The hint of an empty filter, the labels of the page of an entry, the sign of a line break
    /// in a row, and the header and the footer of a quote in the review step.
    ModalFilter,
    /// The name of an entry, a value of the argument step, and the editor of a listed draft.
    ModalName,
    /// The text of the argument of an entry.
    ModalArgument,
    /// The description of an entry.
    ModalDescription,
    /// The ghost text of completion, after the cursor of the editor, and the hint of an argument,
    /// after the name.
    CompletionGhost,
    /// The frame and the mark of a pane of arrange mode. The panes take the six parts in turn,
    /// and a pane takes the next part if a pane that touches it has the part of its turn.
    ArrangePane1,
    /// The second of the six parts that the panes of arrange mode take in turn.
    ArrangePane2,
    /// The third of the six parts that the panes of arrange mode take in turn.
    ArrangePane3,
    /// The fourth of the six parts that the panes of arrange mode take in turn.
    ArrangePane4,
    /// The fifth of the six parts that the panes of arrange mode take in turn.
    ArrangePane5,
    /// The sixth of the six parts that the panes of arrange mode take in turn.
    ArrangePane6,
    /// A badge of arrange mode and the label of its last row, added to the style of the pane.
    /// With no pick, the label adds it to the style of the last row.
    ArrangeBadge,
    /// The mark of the picked block, added to the style of its pane.
    ArrangePicked,
    /// Each cell of text of a pane in arrange mode, added to the style of the cell.
    ArrangeContent,
    /// The part of a pane where the pick lands, added to the style of each cell.
    ArrangeDrop,
    /// A touch point of arrange mode, added to the style of its pane.
    ArrangeTouch,
    /// The touch point under the mouse, added to the style of its pane.
    ArrangeTouchActive,
    /// The last row of arrange mode.
    ArrangeRow,
    /// A key name in the last row of arrange mode, added to the style of the row.
    ArrangeKey,
}

impl Part {
    /// Every part, in the order of `mu config show`.
    pub const ALL: [Self; 53] = [
        Self::Tab,
        Self::TabFocus,
        Self::TabUnseen,
        Self::Rule,
        Self::RuleActive,
        Self::Title,
        Self::TitleFront,
        Self::TitleScroll,
        Self::WorldTabRow,
        Self::PaneTabRow,
        Self::ScrollUnseen,
        Self::SourceBar,
        Self::Link,
        Self::TimeDivider,
        Self::EditorCount,
        Self::EditorCountOver,
        Self::EditorTarget,
        Self::EditorTargetOpen,
        Self::TabDraft,
        Self::Statusline,
        Self::Hint,
        Self::NoticeInfo,
        Self::NoticeWarning,
        Self::NoticeError,
        Self::System,
        Self::Modal,
        Self::ModalFrame,
        Self::ModalTitle,
        Self::ModalBackdrop,
        Self::ModalHeading,
        Self::ModalKey,
        Self::ModalMatch,
        Self::ModalSelected,
        Self::ModalMarked,
        Self::ModalFilter,
        Self::ModalName,
        Self::ModalArgument,
        Self::ModalDescription,
        Self::CompletionGhost,
        Self::ArrangePane1,
        Self::ArrangePane2,
        Self::ArrangePane3,
        Self::ArrangePane4,
        Self::ArrangePane5,
        Self::ArrangePane6,
        Self::ArrangeBadge,
        Self::ArrangePicked,
        Self::ArrangeContent,
        Self::ArrangeDrop,
        Self::ArrangeTouch,
        Self::ArrangeTouchActive,
        Self::ArrangeRow,
        Self::ArrangeKey,
    ];

    /// The parts of the panes of arrange mode, in the order of their turns.
    pub const ARRANGE_PANES: [Self; 6] = [
        Self::ArrangePane1,
        Self::ArrangePane2,
        Self::ArrangePane3,
        Self::ArrangePane4,
        Self::ArrangePane5,
        Self::ArrangePane6,
    ];

    /// The name of the part, as a layer writes it.
    #[must_use]
    pub const fn name(self) -> &'static str {
        match self {
            Self::Tab => "tab",
            Self::TabFocus => "tab-focus",
            Self::TabUnseen => "tab-unseen",
            Self::Rule => "rule",
            Self::RuleActive => "rule-active",
            Self::Title => "title",
            Self::TitleFront => "title-front",
            Self::TitleScroll => "title-scroll",
            Self::WorldTabRow => "world-tab-row",
            Self::PaneTabRow => "pane-tab-row",
            Self::ScrollUnseen => "scroll-unseen",
            Self::SourceBar => "source-bar",
            Self::Link => "link",
            Self::TimeDivider => "time-divider",
            Self::EditorCount => "editor-count",
            Self::EditorCountOver => "editor-count-over",
            Self::EditorTarget => "editor-target",
            Self::EditorTargetOpen => "editor-target-open",
            Self::TabDraft => "tab-draft",
            Self::Statusline => "statusline",
            Self::Hint => "hint",
            Self::NoticeInfo => "notice-info",
            Self::NoticeWarning => "notice-warning",
            Self::NoticeError => "notice-error",
            Self::System => "system",
            Self::Modal => "modal",
            Self::ModalFrame => "modal-frame",
            Self::ModalTitle => "modal-title",
            Self::ModalBackdrop => "modal-backdrop",
            Self::ModalHeading => "modal-heading",
            Self::ModalKey => "modal-key",
            Self::ModalMatch => "modal-match",
            Self::ModalSelected => "modal-selected",
            Self::ModalMarked => "modal-marked",
            Self::ModalFilter => "modal-filter",
            Self::ModalName => "modal-name",
            Self::ModalArgument => "modal-argument",
            Self::ModalDescription => "modal-description",
            Self::CompletionGhost => "completion-ghost",
            Self::ArrangePane1 => "arrange-pane-1",
            Self::ArrangePane2 => "arrange-pane-2",
            Self::ArrangePane3 => "arrange-pane-3",
            Self::ArrangePane4 => "arrange-pane-4",
            Self::ArrangePane5 => "arrange-pane-5",
            Self::ArrangePane6 => "arrange-pane-6",
            Self::ArrangeBadge => "arrange-badge",
            Self::ArrangePicked => "arrange-picked",
            Self::ArrangeContent => "arrange-content",
            Self::ArrangeDrop => "arrange-drop",
            Self::ArrangeTouch => "arrange-touch",
            Self::ArrangeTouchActive => "arrange-touch-active",
            Self::ArrangeRow => "arrange-row",
            Self::ArrangeKey => "arrange-key",
        }
    }

    /// Whether the style of the part takes the field `leader`.
    #[must_use]
    pub const fn has_leader(self) -> bool {
        matches!(
            self,
            Self::NoticeInfo | Self::NoticeWarning | Self::NoticeError | Self::System
        )
    }

    /// The part named `name`.
    #[must_use]
    pub fn named(name: &str) -> Option<Self> {
        crate::names::by_name(&Self::ALL, Self::name, name)
    }

    const fn index(self) -> usize {
        self as usize
    }
}

/// The fields of the style of a part, in the order of `mu config show`.
pub const FIELDS: [&str; 9] = [
    "fg",
    "bg",
    "bold",
    "dim",
    "italic",
    "underline",
    "underline-color",
    "reverse",
    "leader",
];

/// The most graphemes that a leader holds.
pub const LEADER_GRAPHEMES: usize = 4;

/// A value of a field of `[theme]`, as the file writes it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ThemeValue {
    /// A boolean.
    Bool(bool),
    /// An integer.
    Int(i64),
    /// A string.
    Text(String),
    /// A value of another kind, with the name of the kind. No field takes it.
    Other(&'static str),
}

impl From<toml::Value> for ThemeValue {
    fn from(value: toml::Value) -> Self {
        match value {
            toml::Value::Boolean(value) => Self::Bool(value),
            toml::Value::Integer(value) => Self::Int(value),
            toml::Value::String(value) => Self::Text(value),
            toml::Value::Float(_) => Self::Other("float"),
            toml::Value::Datetime(_) => Self::Other("date"),
            toml::Value::Array(_) => Self::Other("array"),
            toml::Value::Table(_) => Self::Other("table"),
        }
    }
}

impl<'de> Deserialize<'de> for ThemeValue {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        toml::Value::deserialize(deserializer).map(Self::from)
    }
}

impl Serialize for ThemeValue {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        if let ThemeValue::Other(kind) = self {
            return Err(serde::ser::Error::custom(format!(
                "a {kind} is no theme value"
            )));
        }
        toml::Value::from(self.clone()).serialize(serializer)
    }
}

impl From<ThemeValue> for toml::Value {
    fn from(value: ThemeValue) -> Self {
        match value {
            ThemeValue::Bool(value) => Self::Boolean(value),
            ThemeValue::Int(value) => Self::Integer(value),
            ThemeValue::Text(value) => Self::String(value),
            ThemeValue::Other(kind) => Self::String(kind.to_owned()),
        }
    }
}

impl ThemeValue {
    /// The TOML text of the value, as a reply of the server carries it.
    #[must_use]
    pub fn to_reply(&self) -> String {
        toml::Value::from(self.clone()).to_string()
    }

    /// The value of a text that [`ThemeValue::to_reply`] writes.
    ///
    /// # Errors
    ///
    /// The text is no TOML value.
    pub fn from_reply(text: &str) -> Result<Self, FieldError> {
        text.parse::<toml::Value>()
            .map(Self::from)
            .map_err(|_| FieldError {
                reason: format!("{text:?} is no TOML value"),
            })
    }
}

/// The names of the 16 colors, by index.
pub const COLOR_NAMES: [&str; 16] = [
    "black",
    "red",
    "green",
    "yellow",
    "blue",
    "magenta",
    "cyan",
    "white",
    "bright-black",
    "bright-red",
    "bright-green",
    "bright-yellow",
    "bright-blue",
    "bright-magenta",
    "bright-cyan",
    "bright-white",
];

/// The name of the color of the terminal.
pub const DEFAULT_COLOR: &str = "default";

/// A color of a style.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Color {
    /// The color of the terminal.
    #[default]
    Default,
    /// One of the 16 colors, by its index in [`COLOR_NAMES`].
    Named(u8),
    /// An index of the 256-color table.
    Indexed(u8),
    /// A 24-bit color.
    Rgb(u8, u8, u8),
}

impl Color {
    /// The color of `value`: `default`, a name of the 16 colors, `#` and six hexadecimal digits,
    /// or an integer from 0 to 255.
    ///
    /// # Errors
    ///
    /// What is wrong with the value.
    pub fn parse(value: &ThemeValue) -> Result<Self, FieldError> {
        let bad = |reason: String| FieldError { reason };
        match value {
            ThemeValue::Int(index) => u8::try_from(*index)
                .map(Self::Indexed)
                .map_err(|_| bad(format!("{index} is no color index: an index is 0 to 255"))),
            ThemeValue::Text(text) => Self::parse_text(text).ok_or_else(|| {
                bad(format!(
                    "{text:?} is no color: a color is {DEFAULT_COLOR}, a name of the 16 colors, \
                     # and six hexadecimal digits, or an index from 0 to 255"
                ))
            }),
            ThemeValue::Bool(_) => Err(bad("a boolean is no color".to_owned())),
            ThemeValue::Other(kind) => Err(bad(format!("a {kind} is no color"))),
        }
    }

    fn parse_text(text: &str) -> Option<Self> {
        if text == DEFAULT_COLOR {
            return Some(Self::Default);
        }
        if let Some(index) = COLOR_NAMES.iter().position(|name| *name == text) {
            return u8::try_from(index).ok().map(Self::Named);
        }
        let digits = text.strip_prefix('#')?;
        if digits.len() != 6 || !digits.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        let part = |at: usize| u8::from_str_radix(&digits[at..at + 2], 16).ok();
        Some(Self::Rgb(part(0)?, part(2)?, part(4)?))
    }

    /// The value of the color, as a layer writes it.
    #[must_use]
    pub fn value(self) -> ThemeValue {
        match self {
            Self::Default => ThemeValue::Text(DEFAULT_COLOR.to_owned()),
            Self::Named(index) => ThemeValue::Text(
                COLOR_NAMES
                    .get(usize::from(index))
                    .copied()
                    .unwrap_or(DEFAULT_COLOR)
                    .to_owned(),
            ),
            Self::Indexed(index) => ThemeValue::Int(i64::from(index)),
            Self::Rgb(red, green, blue) => {
                ThemeValue::Text(format!("#{red:02x}{green:02x}{blue:02x}"))
            }
        }
    }
}

/// The style of one part. If the part adds to the cells under it, a field that is not set keeps
/// the field of those cells. For each other part, a color that is not set is the color of the
/// terminal, and an attribute that is not set is off.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Style {
    /// The foreground color.
    pub fg: Option<Color>,
    /// The background color.
    pub bg: Option<Color>,
    /// Bold.
    pub bold: Option<bool>,
    /// Dim.
    pub dim: Option<bool>,
    /// Italic.
    pub italic: Option<bool>,
    /// Underlined.
    pub underline: Option<bool>,
    /// The color of the underline. It turns on no underline. If no part of a cell sets it, the
    /// underline has the color of the text.
    pub underline_color: Option<Color>,
    /// Reversed foreground and background.
    pub reverse: Option<bool>,
    /// The text in front of each line of the part. Only the parts of
    /// [`Part::has_leader`] take it.
    pub leader: Option<String>,
}

impl Style {
    fn attribute(&mut self, field: &str) -> Option<&mut Option<bool>> {
        match field {
            "bold" => Some(&mut self.bold),
            "dim" => Some(&mut self.dim),
            "italic" => Some(&mut self.italic),
            "underline" => Some(&mut self.underline),
            "reverse" => Some(&mut self.reverse),
            _ => None,
        }
    }

    /// Sets `field` of the style of `part` to `value`.
    ///
    /// # Errors
    ///
    /// What is wrong with the field or the value.
    fn set(&mut self, part: Part, field: &str, value: &ThemeValue) -> Result<(), FieldError> {
        if field == "leader" {
            self.leader = Some(leader(part, value)?);
            return Ok(());
        }
        self.set_look(field, value)
    }

    /// Sets the color or the attribute `field` to `value`.
    ///
    /// # Errors
    ///
    /// What is wrong with the field or the value.
    pub(crate) fn set_look(&mut self, field: &str, value: &ThemeValue) -> Result<(), FieldError> {
        match field {
            "fg" => self.fg = Some(Color::parse(value)?),
            "bg" => self.bg = Some(Color::parse(value)?),
            "underline-color" => self.underline_color = Some(Color::parse(value)?),
            _ => {
                let slot = self.attribute(field).ok_or_else(|| FieldError {
                    reason: format!(
                        "{field} is no field of a style: the fields are {}",
                        crate::listed(&FIELDS)
                    ),
                })?;
                let ThemeValue::Bool(on) = value else {
                    return Err(FieldError {
                        reason: format!("{field} takes true or false"),
                    });
                };
                *slot = Some(*on);
            }
        }
        Ok(())
    }

    /// Each field that is set, with its value, in the order of [`FIELDS`].
    #[must_use]
    pub fn values(&self) -> Vec<(&'static str, ThemeValue)> {
        let color = |color: Option<Color>| color.map(Color::value);
        let attribute = |on: Option<bool>| on.map(ThemeValue::Bool);
        [
            ("fg", color(self.fg)),
            ("bg", color(self.bg)),
            ("bold", attribute(self.bold)),
            ("dim", attribute(self.dim)),
            ("italic", attribute(self.italic)),
            ("underline", attribute(self.underline)),
            ("underline-color", color(self.underline_color)),
            ("reverse", attribute(self.reverse)),
            ("leader", self.leader.clone().map(ThemeValue::Text)),
        ]
        .into_iter()
        .filter_map(|(field, value)| value.map(|value| (field, value)))
        .collect()
    }
}

/// The table `[theme]` of a layer: each part and the fields of its style.
pub type ThemeTable = BTreeMap<String, BTreeMap<String, ThemeValue>>;

/// A style for each part of the chrome.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Theme {
    styles: [Style; Part::ALL.len()],
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            styles: std::array::from_fn(|_| Style::default()),
        }
    }
}

impl Theme {
    /// The built-in theme.
    #[must_use]
    pub fn builtin() -> Self {
        let rgb = |text: &str| Color::parse_text(text);
        let style = |fg: &str, bold: bool, italic: bool| Style {
            fg: rgb(fg),
            bold: bold.then_some(true),
            italic: italic.then_some(true),
            ..Style::default()
        };
        let led = |fg: &str, bold: bool, leader: &str| Style {
            leader: Some(leader.to_owned()),
            ..style(fg, bold, false)
        };
        let marked = |reverse: bool| Style {
            bold: Some(true),
            reverse: reverse.then_some(true),
            ..Style::default()
        };
        let on_band = |fg: &str| Style {
            bg: rgb("#342c42"),
            ..style(fg, false, false)
        };
        let reversed = |style: Style| Style {
            reverse: Some(true),
            ..style
        };
        let mut theme = Self::default();
        for (part, each) in [
            (Part::Tab, style("#a89d8d", false, false)),
            (Part::TabFocus, style("#61afef", true, false)),
            (Part::TabUnseen, style("#e5c07b", true, false)),
            (Part::Rule, style("#5c6370", false, false)),
            (Part::RuleActive, style("#61afef", true, false)),
            (Part::Title, style("#a89d8d", false, false)),
            (Part::TitleFront, style("#61afef", true, false)),
            (Part::TitleScroll, reversed(style("#61afef", true, false))),
            (Part::WorldTabRow, on_band("#a89d8d")),
            (
                Part::PaneTabRow,
                Style {
                    underline: Some(true),
                    underline_color: rgb("#5c6370"),
                    ..on_band("#a89d8d")
                },
            ),
            (Part::ScrollUnseen, style("#e5c07b", true, false)),
            (Part::SourceBar, style("#c678dd", false, false)),
            (
                Part::Link,
                Style {
                    underline: Some(true),
                    ..style("#56b6c2", false, false)
                },
            ),
            (Part::TimeDivider, style("#7f848e", false, false)),
            (Part::Statusline, on_band("#9da5b4")),
            (Part::Hint, style("#7f848e", false, true)),
            (Part::NoticeInfo, led("#61afef", false, "💬")),
            (Part::NoticeWarning, led("#e5c07b", false, "🔶")),
            (Part::NoticeError, led("#e06c75", true, "⛔")),
            (Part::System, led("#7f848e", false, "🔌")),
            (Part::Modal, style("#9da5b4", false, false)),
            (Part::ModalFrame, style("#61afef", false, false)),
            (Part::ModalTitle, style("#61afef", true, false)),
            (Part::ModalHeading, style("#c678dd", true, false)),
            (Part::ModalKey, style("#e5c07b", false, false)),
            (Part::ModalMatch, style("#61afef", true, false)),
            (Part::ModalSelected, reversed(Style::default())),
            (Part::ModalMarked, style("#e5c07b", true, false)),
            (Part::ModalFilter, style("#5c6370", false, false)),
            (Part::ModalName, style("#abb2bf", true, false)),
            (Part::ModalArgument, style("#5c6370", false, false)),
            (Part::ModalDescription, style("#7f848e", false, false)),
            (Part::CompletionGhost, style("#5c6370", false, false)),
            (Part::ArrangePane1, style("#61afef", false, false)),
            (Part::ArrangePane2, style("#e5c07b", false, false)),
            (Part::ArrangePane3, style("#c678dd", false, false)),
            (Part::ArrangePane4, style("#98c379", false, false)),
            (Part::ArrangePane5, style("#56b6c2", false, false)),
            (Part::ArrangePane6, style("#e06c75", false, false)),
            (Part::ArrangeBadge, marked(true)),
            (Part::ArrangePicked, marked(true)),
            (
                Part::ArrangeContent,
                Style {
                    dim: Some(true),
                    ..Style::default()
                },
            ),
            (Part::ArrangeDrop, reversed(Style::default())),
            (Part::ArrangeTouch, marked(false)),
            (Part::ArrangeTouchActive, marked(true)),
            (Part::ArrangeRow, style("#9da5b4", false, false)),
            (Part::ArrangeKey, style("#e5c07b", false, false)),
        ] {
            *theme.style_mut(part) = each;
        }
        theme
    }

    /// The style of `part`.
    #[must_use]
    pub const fn style(&self, part: Part) -> &Style {
        &self.styles[part.index()]
    }

    /// The style of `part`, to change.
    pub const fn style_mut(&mut self, part: Part) -> &mut Style {
        &mut self.styles[part.index()]
    }

    /// The theme of the table `[theme]` of a layer. A field that the table does not set is
    /// not set.
    ///
    /// # Errors
    ///
    /// The path of the first bad part or field, such as `theme.tab.blink`, and what is wrong
    /// with it.
    pub fn from_table(table: &ThemeTable) -> Result<Self, (String, FieldError)> {
        let mut theme = Self::default();
        for (name, fields) in table {
            let part = Part::named(name).ok_or_else(|| {
                (
                    path(name, None),
                    FieldError {
                        reason: format!(
                            "{name} is no part of the theme: the parts are {}",
                            crate::listed(&Part::ALL.map(Part::name))
                        ),
                    },
                )
            })?;
            for (field, value) in fields {
                theme
                    .style_mut(part)
                    .set(part, field, value)
                    .map_err(|error| (path(name, Some(field)), error))?;
            }
        }
        Ok(theme)
    }

    /// The table `[theme]` that gives this theme.
    #[must_use]
    pub fn to_table(&self) -> ThemeTable {
        Part::ALL
            .iter()
            .filter_map(|part| {
                let values = self.style(*part).values();
                (!values.is_empty()).then(|| {
                    let fields = values
                        .into_iter()
                        .map(|(field, value)| (field.to_owned(), value))
                        .collect();
                    (part.name().to_owned(), fields)
                })
            })
            .collect()
    }

    /// The theme as the reply of the server carries it: the key `<part>.<field>` and the TOML
    /// text of the value.
    #[must_use]
    pub fn to_reply(&self) -> BTreeMap<String, String> {
        Part::ALL
            .iter()
            .flat_map(|part| {
                self.style(*part)
                    .values()
                    .into_iter()
                    .map(|(field, value)| (format!("{}.{field}", part.name()), value.to_reply()))
            })
            .collect()
    }

    /// The theme of the map of a reply, which [`Theme::to_reply`] writes.
    ///
    /// The server of the reply can be newer than this client. So an entry of a part or of a field
    /// that this client does not know is skipped, also a `leader` of a part that takes none here.
    /// [`Theme::from_table`] refuses each of them, because in a layer it is a typing error.
    ///
    /// # Errors
    ///
    /// The path of the first entry that names no field, or whose value is bad for a field that
    /// this client knows, and what is wrong with it.
    pub fn from_reply(reply: &BTreeMap<String, String>) -> Result<Self, (String, FieldError)> {
        let mut theme = Self::default();
        for (key, text) in reply {
            let (name, field) = key.split_once('.').ok_or_else(|| {
                (
                    path(key, None),
                    FieldError {
                        reason: format!("{key} names no field of a part"),
                    },
                )
            })?;
            let Some(part) = Part::named(name) else {
                continue;
            };
            if !FIELDS.contains(&field) || (field == "leader" && !part.has_leader()) {
                continue;
            }
            let value =
                ThemeValue::from_reply(text).map_err(|error| (path(name, Some(field)), error))?;
            theme
                .style_mut(part)
                .set(part, field, &value)
                .map_err(|error| (path(name, Some(field)), error))?;
        }
        Ok(theme)
    }
}

/// The leader of `part` in `value`.
///
/// # Errors
///
/// The part takes no leader, or the value is not a string of at most
/// [`LEADER_GRAPHEMES`] graphemes with no control character.
fn leader(part: Part, value: &ThemeValue) -> Result<String, FieldError> {
    let bad = |reason: String| Err(FieldError { reason });
    if !part.has_leader() {
        return bad(format!(
            "{} takes no leader: only {} take one",
            part.name(),
            crate::listed(
                &Part::ALL
                    .into_iter()
                    .filter(|part| part.has_leader())
                    .map(Part::name)
                    .collect::<Vec<_>>()
            )
        ));
    }
    let ThemeValue::Text(text) = value else {
        return bad("a leader is a string".to_owned());
    };
    if !crate::filter::STORE.keeps(text) {
        return bad("a leader holds no control character".to_owned());
    }
    if text.graphemes(true).count() > LEADER_GRAPHEMES {
        return bad(format!(
            "{text:?} is too long: a leader holds at most {LEADER_GRAPHEMES} graphemes"
        ));
    }
    Ok(text.clone())
}

/// The path `theme.<part>` or `theme.<part>.<field>`.
fn path(part: &str, field: Option<&str>) -> String {
    match field {
        Some(field) => format!("{THEME_TABLE}.{part}.{field}"),
        None => format!("{THEME_TABLE}.{part}"),
    }
}
