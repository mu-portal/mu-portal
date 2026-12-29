//! The default keys of the client: the bindings that each key context has before a client layer
//! changes them.

use std::sync::LazyLock;

use toml::{Table, Value};

use crate::entries::KeyContext;
use crate::key::KeySequence;
use crate::layer::{Binding, KEYS_TABLE, check_keys, context_of_table};

/// One default key: its key context, its key, the name of its entry and the argument of the entry.
type Row = (KeyContext, KeySequence, &'static str, Option<String>);

/// The bindings of a file of default keys, in the order of the file.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DefaultKeys(Vec<Row>);

impl DefaultKeys {
    /// Each key of `context`, the name of the entry that it runs and the argument that it gives
    /// the entry, in the order of the file.
    pub fn of(
        &self,
        context: KeyContext,
    ) -> impl Iterator<Item = (&KeySequence, &'static str, Option<&str>)> {
        self.0
            .iter()
            .filter(move |(each, ..)| *each == context)
            .map(|(_, sequence, entry, arg)| (sequence, *entry, arg.as_deref()))
    }
}

/// Reads `text` as a file of default keys: the table `[keys]` of a client layer, with the table
/// of each other key context in it.
///
/// # Errors
///
/// What is wrong with the text: a TOML syntax error, no table `[keys]`, a key beside it, a table
/// that is no key context, a value that is no text, a key bound to `none`, or a binding that
/// [`check_keys`] refuses.
pub fn parse_default_keys(text: &str) -> Result<DefaultKeys, String> {
    let mut file: Table = text.parse().map_err(|error| format!("{error}"))?;
    let Some(Value::Table(keys)) = file.remove(KEYS_TABLE) else {
        return Err(format!("no table [{KEYS_TABLE}]"));
    };
    if let Some(other) = file.keys().next() {
        return Err(format!("{other}: the only table is [{KEYS_TABLE}]"));
    }
    let mut panes = Table::new();
    let mut tables = Vec::new();
    for (key, value) in keys {
        match value {
            Value::Table(table) => {
                let context = context_of_table(&key)
                    .map_err(|error| format!("{KEYS_TABLE}.{key}: {error}"))?;
                tables.push((context, table));
            }
            value => {
                panes.insert(key, value);
            }
        }
    }
    let mut rows = rows_of(KeyContext::Panes, panes)?;
    for (context, table) in tables {
        rows.extend(rows_of(context, table)?);
    }
    Ok(DefaultKeys(rows))
}

/// The checked bindings of `table`, the table of `context`.
fn rows_of(context: KeyContext, table: Table) -> Result<Vec<Row>, String> {
    let names: Vec<(String, String)> = table
        .into_iter()
        .map(|(key, value)| match value {
            Value::String(entry) => Ok((key, entry)),
            value => Err(format!(
                "{}: {value} is no name of an entry",
                context.path(&key)
            )),
        })
        .collect::<Result<_, _>>()?;
    let bindings = check_keys(context, names.iter().map(|(key, entry)| (key, entry)))
        .map_err(|error| format!("{}: {error}", context.path(&error.key)))?;
    bindings
        .into_iter()
        .map(|(sequence, binding)| match binding {
            Binding::Entry { name, arg } => Ok((context, sequence, name, arg)),
            Binding::None => Err(format!(
                "{}: a default key runs an entry, and not none",
                context.path(&sequence.to_string())
            )),
        })
        .collect()
}

/// The default keys of the client. The file is a part of the binary. The first call reads it, and
/// each later call returns the same value.
///
/// # Panics
///
/// If the file in the binary is bad. The tests of this crate read the whole file, so a build that
/// passes them does not panic.
#[must_use]
pub fn default_keys() -> &'static DefaultKeys {
    static KEYS: LazyLock<DefaultKeys> = LazyLock::new(|| {
        parse_default_keys(include_str!("default-keys.toml"))
            .unwrap_or_else(|error| panic!("default-keys.toml: {error}"))
    });
    &KEYS
}
