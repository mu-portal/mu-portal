//! One field of a client layer: its path, and the text form of its value on a command line.

use std::fmt;
use std::str::FromStr;

use toml::Value;

use crate::entries::KeyContext;
use crate::key::KeySequence;
use crate::label::FieldError;
use crate::layer::{ClientLayer, FIELD_PATHS, KEYS_TABLE, WORLD_LAYOUTS_TABLE};
use crate::theme::{FIELDS, Part, THEME_TABLE};
use crate::world_name::WorldKey;

/// The field of a style that takes any text.
const LEADER_FIELD: &str = "leader";

/// One field of a client layer. Its text is its path, as [`crate::FIELD_PATHS`] and
/// [`KeyContext::path`] write it. Two spellings of one key give the same field.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Field {
    /// A field of [`FIELD_PATHS`].
    Plain(&'static str),
    /// A field of the style of a part, from `[theme.<part>]`.
    Theme(Part, &'static str),
    /// The layout of a world or of a game, from `[world-layouts]`.
    WorldLayout(WorldKey),
    /// The binding of a key, from the table of its context.
    Key(KeyContext, KeySequence),
}

/// The error for a path that no field has.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BadField {
    path: String,
    reason: Option<String>,
}

impl fmt::Display for BadField {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.reason {
            Some(reason) => write!(f, "{}: {reason}", self.path),
            None => write!(f, "no field has the path {:?}", self.path),
        }
    }
}

impl std::error::Error for BadField {}

impl FromStr for Field {
    type Err = BadField;

    fn from_str(path: &str) -> Result<Self, Self::Err> {
        let bad = |reason: Option<String>| BadField {
            path: path.to_owned(),
            reason,
        };
        if let Some(plain) = FIELD_PATHS.iter().find(|each| **each == path) {
            return Ok(Self::Plain(plain));
        }
        // The text after the name of a table is the key as it is, so a key can hold a dot.
        let (table, key) = path.split_once('.').ok_or_else(|| bad(None))?;
        match table {
            THEME_TABLE => key
                .split_once('.')
                .and_then(|(part, field)| {
                    let part = Part::named(part)?;
                    let field = FIELDS.into_iter().find(|each| *each == field)?;
                    (field != LEADER_FIELD || part.has_leader()).then_some(Self::Theme(part, field))
                })
                .ok_or_else(|| bad(None)),
            WORLD_LAYOUTS_TABLE => key
                .parse()
                .map(Self::WorldLayout)
                .map_err(|error: crate::BadWorldKey| bad(Some(error.to_string()))),
            KEYS_TABLE => {
                let (context, key) = KeyContext::ALL
                    .into_iter()
                    .filter(|context| *context != KeyContext::Panes)
                    .find_map(|context| {
                        let key = path.strip_prefix(&context.table())?.strip_prefix('.')?;
                        Some((context, key))
                    })
                    .unwrap_or((KeyContext::Panes, key));
                KeySequence::parse(key)
                    .map(|sequence| Self::Key(context, sequence))
                    .map_err(|error| bad(Some(error.reason)))
            }
            _ => Err(bad(None)),
        }
    }
}

impl fmt::Display for Field {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (tables, key) = self.place();
        for table in tables {
            write!(f, "{table}.")?;
        }
        f.write_str(&key)
    }
}

impl Field {
    /// The names of the tables that hold the field, from the outer one to the inner one, and the
    /// key of the field in the last one.
    #[must_use]
    pub fn place(&self) -> (Vec<&str>, String) {
        match self {
            Self::Plain(path) => match path.split_once('.') {
                Some((table, key)) => (vec![table], key.to_owned()),
                None => (Vec::new(), (*path).to_owned()),
            },
            Self::Theme(part, field) => (vec![THEME_TABLE, part.name()], (*field).to_owned()),
            Self::WorldLayout(key) => (vec![WORLD_LAYOUTS_TABLE], key.as_str().to_owned()),
            Self::Key(context, sequence) => {
                let tables = std::iter::once(KEYS_TABLE).chain(context.name()).collect();
                (tables, sequence.to_string())
            }
        }
    }

    /// Whether `key`, a key of the table of the field, is the key of the field. A key of `[keys]`
    /// has more than one spelling.
    #[must_use]
    pub fn has_key(&self, key: &str) -> bool {
        match self {
            Self::Key(_, sequence) => KeySequence::parse(key).is_ok_and(|each| each == *sequence),
            _ => self.place().1 == key,
        }
    }

    /// The value that `text`, an argument of a command line, gives the field: a text with no
    /// quotes, a boolean, a whole number, or a list with a comma between its entries. This checks
    /// the kind alone. [`crate::check_fields`] and [`crate::check_keys`] check the layer.
    ///
    /// # Errors
    ///
    /// The reason, for a text that is no value of the kind of the field.
    pub fn value(&self, text: &str) -> Result<Value, FieldError> {
        let string = || Value::String(text.to_owned());
        match self {
            Self::Theme(_, LEADER_FIELD) | Self::WorldLayout(_) | Self::Key(..) => Ok(string()),
            Self::Theme(..) => Ok(text
                .parse()
                .map(Value::Boolean)
                .or_else(|_| text.parse().map(Value::Integer))
                .unwrap_or_else(|_| string())),
            Self::Plain(path) => match default_of(path) {
                Some(Value::Boolean(_)) => {
                    text.parse().map(Value::Boolean).map_err(|_| FieldError {
                        reason: format!("{text:?} is not true or false"),
                    })
                }
                Some(Value::Integer(_)) => {
                    text.parse().map(Value::Integer).map_err(|_| FieldError {
                        reason: format!("{text:?} is not a whole number"),
                    })
                }
                Some(Value::Array(_)) => Ok(Value::Array(if text.is_empty() {
                    Vec::new()
                } else {
                    text.split(',')
                        .map(|entry| Value::String(entry.to_owned()))
                        .collect()
                })),
                _ => Ok(string()),
            },
        }
    }
}

/// The text form of `value`, which [`Field::value`] reads back.
#[must_use]
pub fn field_text(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Array(entries) => entries.iter().map(field_text).collect::<Vec<_>>().join(","),
        value => value.to_string(),
    }
}

/// The value of the field `path` of [`FIELD_PATHS`] in the defaults.
fn default_of(path: &str) -> Option<Value> {
    let mut value = Value::try_from(ClientLayer::defaults()).ok()?;
    for part in path.split('.') {
        value = value.get(part)?.clone();
    }
    Some(value)
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;
    use crate::keyed_path;
    use crate::theme::{Color, ThemeValue};

    fn field(path: &str) -> Field {
        path.parse()
            .unwrap_or_else(|error| panic!("{path}: {error}"))
    }

    #[test]
    fn each_plain_field_reads_its_own_text() {
        for path in FIELD_PATHS {
            let value = default_of(path).unwrap_or_else(|| panic!("{path} has no default"));
            let field = field(path);
            assert_eq!(field, Field::Plain(path));
            assert_eq!(field.to_string(), *path);
            assert_eq!(field.value(&field_text(&value)), Ok(value), "{path}");
        }
    }

    #[test]
    fn a_path_of_each_table_gives_its_place() {
        for (path, tables, key) in [
            ("theme.tab.bold", &["theme", "tab"][..], "bold"),
            ("theme.system.leader", &["theme", "system"], "leader"),
            ("world-layouts.alpha", &["world-layouts"], "alpha"),
            ("world-layouts.alpha/aria", &["world-layouts"], "alpha/aria"),
            ("keys.ctrl+t", &["keys"], "ctrl+t"),
            ("keys.leader w n", &["keys"], "leader w n"),
            ("keys.modal.esc", &["keys", "modal"], "esc"),
            ("keys.completion.tab", &["keys", "completion"], "tab"),
            ("keys.arrange.wheel-up", &["keys", "arrange"], "wheel-up"),
            ("keys.confirm.y", &["keys", "confirm"], "y"),
        ] {
            let field = field(path);
            assert_eq!(field.place(), (tables.to_vec(), key.to_owned()), "{path}");
            assert_eq!(field.to_string(), path);
        }
    }

    #[test]
    fn a_path_of_no_field_is_named() {
        for path in [
            "",
            "color",
            "seen",
            "seen.",
            "echo.x",
            "theme",
            "theme.tab",
            "theme.tab.size",
            "theme.tab.leader",
            "theme.nothing.bold",
            "world-layouts",
            "world-layouts.Alpha",
            "keys",
            "keys.",
            "keys.modal",
            "keys.modal.",
            "keys.hyper+n",
        ] {
            let error = path.parse::<Field>().expect_err(path).to_string();
            assert!(error.contains(path), "{error}");
        }
    }

    #[test]
    fn two_spellings_of_a_key_are_one_field() {
        for table in KeyContext::ALL.map(KeyContext::table) {
            let dot = field(&format!("{table}.alt+."));
            assert_eq!(dot, field(&format!("{table}.alt+period")));
            assert!(dot.has_key("alt+.") && dot.has_key("alt+period") && !dot.has_key("alt+x"));
        }
        assert!(field("keys.shift+ctrl+z").has_key("ctrl+shift+z"));
        assert!(!field("world-layouts.alpha").has_key("alpha/aria"));
    }

    #[test]
    fn a_text_takes_the_kind_of_its_field() {
        let text = |text: &str| Value::String(text.to_owned());
        for (path, given, value) in [
            ("game-blink", "true", Value::Boolean(true)),
            ("seen.idle-minutes", "15", Value::Integer(15)),
            ("statusline.left", "", Value::Array(Vec::new())),
            (
                "statusline.left",
                "world,state",
                Value::Array(vec![text("world"), text("state")]),
            ),
            ("echo", "true", text("true")),
            ("theme.tab.bold", "true", Value::Boolean(true)),
            ("theme.tab.fg", "244", Value::Integer(244)),
            ("theme.tab.fg", "#61afef", text("#61afef")),
            ("theme.system.leader", "12", text("12")),
            ("theme.system.leader", "true", text("true")),
            ("keys.f1", "world-switch 2", text("world-switch 2")),
            ("world-layouts.alpha", "7", text("7")),
        ] {
            assert_eq!(field(path).value(given), Ok(value), "{path} {given:?}");
        }
        for (path, given) in [
            ("game-blink", "yes"),
            ("game-blink", ""),
            ("seen.idle-minutes", "soon"),
            ("seen.idle-minutes", "1.5"),
        ] {
            let error = field(path).value(given).expect_err(given);
            assert!(
                error.reason.contains(&format!("{given:?}")),
                "{}",
                error.reason
            );
        }
    }

    /// A theme field and a good value of it.
    fn a_theme_value() -> impl Strategy<Value = (Field, Value)> {
        let color = prop_oneof![
            Just(Color::Default),
            (0_u8..16).prop_map(Color::Named),
            any::<u8>().prop_map(Color::Indexed),
            any::<(u8, u8, u8)>().prop_map(|(red, green, blue)| Color::Rgb(red, green, blue)),
        ]
        .prop_map(|color| match color.value() {
            ThemeValue::Int(index) => Value::Integer(index),
            ThemeValue::Text(text) => Value::String(text),
            other => panic!("{other:?} is no color"),
        });
        prop_oneof![
            (
                prop::sample::select(vec!["fg", "bg", "underline-color"]),
                color
            )
                .prop_map(|(field, value)| (Field::Theme(Part::Title, field), value)),
            (
                prop::sample::select(vec!["bold", "dim", "italic", "underline", "reverse"]),
                any::<bool>().prop_map(Value::Boolean)
            )
                .prop_map(|(field, value)| (Field::Theme(Part::Title, field), value)),
            "[a-z0-9!💬]{0,4}".prop_map(|text| (
                Field::Theme(Part::System, LEADER_FIELD),
                Value::String(text)
            )),
        ]
    }

    proptest! {
        #[test]
        fn a_value_reads_back_from_its_text(
            (theme, value) in a_theme_value(),
            label in any::<String>(),
            list in prop::collection::vec("[a-z-]{1,8}", 0..5),
        ) {
            prop_assert_eq!(theme.value(&field_text(&value)), Ok(value));
            let label = Value::String(label);
            prop_assert_eq!(field("tabs.label").value(&field_text(&label)), Ok(label));
            let list = Value::Array(list.into_iter().map(Value::String).collect());
            prop_assert_eq!(field("statusline.left").value(&field_text(&list)), Ok(list));
        }

        #[test]
        fn a_path_never_panics(path in any::<String>(), key in any::<String>()) {
            let _ = path.parse::<Field>();
            let _ = keyed_path(KEYS_TABLE, &key).parse::<Field>();
        }
    }
}
