//! The step `output-worlds`: the field `all_worlds` of the table of an output becomes the list
//! `worlds`.

use toml_edit::{Array, DocumentMut, Item, Key, TableLike, Value};

use super::{FileKind, Step};

/// The step that moves `all_worlds = true` to `worlds = ["*"]` and drops `all_worlds = false`. It
/// drops `all_worlds` of `main`, which takes no `worlds`, and of a table that already has `worlds`.
pub const OUTPUT_WORLDS: Step = Step {
    name: "output-worlds",
    kind: FileKind::Layout,
    find: has_all_worlds,
    apply: move_all_worlds,
    sample: SAMPLE,
};

/// A layout file with a comment, an output of every world, an output of the current world, an
/// inline table of an output, and the table of `main` with `all_worlds = false`.
const SAMPLE: &str = r#"place = [
  "output",
  "editor below main",
  "output as chat right of main",
  "output as log below chat",
  "output as pages below log",
]

# the channels of every game
[outputs.chat]
show = ["chat"]
all_worlds = true  # every world
omit = ["chat-ooc"]

[outputs.log]
all_worlds = false

[outputs.main]
all_worlds = false

[outputs]
pages = { show = ["pages"], all_worlds = true }
"#;

/// The table of the outputs of a layout file.
const OUTPUTS: &str = "outputs";

/// The old field.
const ALL_WORLDS: &str = "all_worlds";

/// The new field.
const WORLDS: &str = "worlds";

/// The output whose table takes no `worlds`, so the step drops its `all_worlds`.
const MAIN: &str = "main";

fn has_all_worlds(file: &DocumentMut) -> bool {
    file.get(OUTPUTS)
        .and_then(Item::as_table_like)
        .is_some_and(|outputs| {
            outputs.iter().any(|(_, item)| {
                item.as_table_like()
                    .and_then(|table| table.get(ALL_WORLDS))
                    .is_some_and(|value| value.as_bool().is_some())
            })
        })
}

/// Moves `all_worlds` of each table of an output, as a table or an inline table. A replacement
/// keeps the comments around the line, and a removal drops them with the line.
fn move_all_worlds(file: &mut DocumentMut) {
    let Some(outputs) = file.get_mut(OUTPUTS).and_then(Item::as_table_like_mut) else {
        return;
    };
    for (name, item) in outputs.iter_mut() {
        let Some(table) = item.as_table_like_mut() else {
            continue;
        };
        let Some(every) = table.get(ALL_WORLDS).map(Item::as_bool) else {
            continue;
        };
        match every {
            Some(_) if name.get() == MAIN => {
                table.remove(ALL_WORLDS);
            }
            Some(true) if !table.contains_key(WORLDS) => replace_with_every(table),
            Some(_) => {
                table.remove(ALL_WORLDS);
            }
            // A value of another type is no old form, and the file stays bad.
            None => {}
        }
    }
}

/// Writes `worlds = ["*"]` in place of `all_worlds` in `table`, at the same place and with the
/// same comments.
fn replace_with_every(table: &mut dyn TableLike) {
    let Some(place) = table.iter().position(|(key, _)| key == ALL_WORLDS) else {
        return;
    };
    let Some(old_key) = table.key(ALL_WORLDS).cloned() else {
        return;
    };
    let Some(old) = table.remove(ALL_WORLDS) else {
        return;
    };
    let mut every = Value::Array(Array::from_iter(["*"]));
    if let Some(old) = old.as_value() {
        *every.decor_mut() = old.decor().clone();
    }
    let key = Key::new(WORLDS)
        .with_leaf_decor(old_key.leaf_decor().clone())
        .with_dotted_decor(old_key.dotted_decor().clone());
    table.entry_format(&key).or_insert(Item::Value(every));
    // A new key goes at the end, so each key that followed the old one moves after it.
    let after: Vec<String> = table
        .iter()
        .skip(place)
        .map(|(key, _)| key.to_owned())
        .filter(|key| key != WORLDS)
        .collect();
    for name in after {
        let Some(key) = table.key(&name).cloned() else {
            continue;
        };
        if let Some(item) = table.remove(&name) {
            table.entry_format(&key).or_insert(item);
        }
    }
}
