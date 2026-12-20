//! The step `command-names`: each binding of a client layer that names an entry by its old name
//! gets the new name.

use mu_config::{ARRANGE_TABLE, COMPLETION_TABLE, KEYS_TABLE, MODAL_TABLE, RENAMED_ENTRIES};
use toml_edit::{DocumentMut, Item, Value};

use super::{FileKind, Step};

/// The step that gives each entry of a keys table its new name.
pub const COMMAND_NAMES: Step = Step {
    name: "command-names",
    kind: FileKind::ClientLayer,
    find: has_old_name,
    apply: rename_entries,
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

/// The new name of the entry `name`, if `name` is an old name.
fn new_name(name: &str) -> Option<&'static str> {
    RENAMED_ENTRIES
        .iter()
        .find(|(old, _)| *old == name)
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

fn has_old_name(file: &DocumentMut) -> bool {
    let mut file = file.clone();
    bindings_mut(&mut file)
        .into_iter()
        .any(|value| value.as_str().and_then(new_name).is_some())
}

/// Replaces each old name with its new one, and keeps the comments around the value.
fn rename_entries(file: &mut DocumentMut) {
    for value in bindings_mut(file) {
        if let Some(new) = value.as_str().and_then(new_name) {
            let decor = value.decor().clone();
            *value = new.into();
            *value.decor_mut() = decor;
        }
    }
}
