//! The step `command-names`: each binding of a client layer that names an entry by its old name
//! gets the new name. The step `key-arguments` reads and writes the values of the keys tables
//! with [`holds_old_value`] and [`replace_values`] of this module.

use mu_config::{ARRANGE_TABLE, COMPLETION_TABLE, KEYS_TABLE, MODAL_TABLE, RENAMED_ENTRIES};
use toml_edit::{DocumentMut, Item, Value};

use super::{FileKind, Step};

/// The step that gives each entry of a keys table its new name.
pub const COMMAND_NAMES: Step = Step {
    name: "command-names",
    kind: FileKind::ClientLayer,
    find: |file| holds_old_value(file, RENAMED_ENTRIES),
    apply: |file| replace_values(file, RENAMED_ENTRIES),
    sample: SAMPLE,
};

/// A layer with an old name in each keys table, a leader sequence, and a `[world-layouts]` value
/// that is the name of an old entry, which the step leaves.
const SAMPLE: &str = r#"# my keys
[keys]
"alt+n" = "focus-next" # next world
"leader f n" = "focus-next"
"f5" = "ignore"

[keys.modal]
"ctrl+a" = "search-worlds"
"f1" = "help"

[keys.completion]
"ctrl+q" = "quit"

[keys.arrange]
"u" = "undo"

[world-layouts]
"alpha/aria" = "quit"
"#;

/// The old text and the new text of each value that a step replaces.
pub(super) type Values = [(&'static str, &'static str)];

/// The new text of `value` in `table`, if `value` is an old text.
fn new_value(table: &Values, value: &str) -> Option<&'static str> {
    table
        .iter()
        .find(|(old, _)| *old == value)
        .map(|(_, new)| *new)
}

/// The string value of each binding in `[keys]` and in its tables of the modal, the completion
/// menu and arrange mode.
fn bindings_mut(file: &mut DocumentMut) -> Vec<&mut Value> {
    let Some(keys) = file.get_mut(KEYS_TABLE).and_then(Item::as_table_like_mut) else {
        return Vec::new();
    };
    let tables = [MODAL_TABLE, COMPLETION_TABLE, ARRANGE_TABLE];
    let mut values = Vec::new();
    for (key, item) in keys.iter_mut() {
        let inner = tables.contains(&key.get());
        match (inner, item) {
            (true, Item::Value(Value::InlineTable(table))) => {
                values.extend(table.iter_mut().map(|(_, value)| value));
            }
            (true, Item::Table(table)) => {
                values.extend(table.iter_mut().filter_map(|(_, item)| item.as_value_mut()));
            }
            (_, Item::Value(value)) => values.push(value),
            _ => {}
        }
    }
    values.retain(|value| value.is_str());
    values
}

/// Whether a binding of a keys table of `file` has an old text of `table` as its value.
pub(super) fn holds_old_value(file: &DocumentMut, table: &Values) -> bool {
    let mut file = file.clone();
    bindings_mut(&mut file).into_iter().any(|value| {
        let old = value.as_str();
        old.and_then(|old| new_value(table, old)).is_some()
    })
}

/// The old and the new value of the first binding whose value differs between the texts `before`
/// and `after` of one layer, and whose new entry is a word of `reason`. The steps replace a value
/// in its place, so the bindings of both texts have the same order.
pub(super) fn replaced_value(before: &str, after: &str, reason: &str) -> Option<(String, String)> {
    let values = |text: &str| -> Option<Vec<String>> {
        let mut file: DocumentMut = text.parse().ok()?;
        let values = bindings_mut(&mut file).into_iter();
        Some(
            values
                .filter_map(|value| value.as_str().map(str::to_owned))
                .collect(),
        )
    };
    let in_reason = |value: &str| {
        let entry = value.split(' ').next();
        reason
            .split(|letter: char| !(letter.is_ascii_alphanumeric() || letter == '-'))
            .any(|word| entry == Some(word))
    };
    values(before)?
        .into_iter()
        .zip(values(after)?)
        .find(|(old, new)| old != new && in_reason(new))
}

/// Replaces each old text of `table` in a keys table of `file` with its new text, and keeps the
/// comments around the value.
pub(super) fn replace_values(file: &mut DocumentMut, table: &Values) {
    for value in bindings_mut(file) {
        let old = value.as_str();
        if let Some(new) = old.and_then(|old| new_value(table, old)) {
            let decor = value.decor().clone();
            *value = new.into();
            *value.decor_mut() = decor;
        }
    }
}
