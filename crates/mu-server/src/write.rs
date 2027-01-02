//! The writes of the configuration store, and the edits of the texts that it writes. Each write goes to a temporary file in the target directory, and a rename puts it in
//! place, so a reader never sees a part of a file.

use std::fs::{self, OpenOptions};
use std::io::{self, Read as _, Write as _};
use std::ops::Range;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};

use mu_config::{Field, KEYS_TABLE, WorldPattern, world_of_binding};
use rustix::fs::OFlags;
use toml_edit::{
    Document, DocumentMut, InlineTable, Item, Key, RawString, Table, TableLike, Value,
};

/// Why a directory of the store is not there for a write.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DirError {
    /// The path exists and is no directory.
    NotADirectory(String),
    /// The server could not read the path or make the directory.
    Failed(String),
}

/// Whether the directory `dir` exists. This makes nothing.
///
/// # Errors
///
/// A [`DirError`] for a path that exists and is no directory, for a link to nothing, and for a
/// path that the server cannot read. Its text names `shown`, the path relative to the
/// configuration directory.
pub fn is_dir(dir: &Path, shown: &str) -> Result<bool, DirError> {
    let failed = |error: &dyn std::fmt::Display| DirError::Failed(format!("{shown}: {error}"));
    // A link to a directory is a directory here, as it is for the reader of the layers.
    match fs::metadata(dir) {
        Ok(found) if found.is_dir() => Ok(true),
        Ok(_) => Err(DirError::NotADirectory(format!(
            "{shown} is not a directory"
        ))),
        Err(error) if error.kind() == io::ErrorKind::NotFound => match fs::symlink_metadata(dir) {
            Ok(_) => Err(failed(&"is a link to nothing")),
            Err(_) => Ok(false),
        },
        Err(error) => Err(failed(&error)),
    }
}

/// Makes `dir` if it is missing. Only its owner can write it, whatever the umask is, because the
/// watcher of the scripts refuses another directory.
///
/// # Errors
///
/// The errors of [`is_dir`], and a [`DirError`] for a directory that the server cannot make.
pub fn ensure_dir(dir: &Path, shown: &str) -> Result<(), DirError> {
    if is_dir(dir, shown)? {
        return Ok(());
    }
    fs::DirBuilder::new()
        .recursive(true)
        .mode(0o755)
        .create(dir)
        .map_err(|error| DirError::Failed(format!("{shown}: {error}")))
}

/// The file that a write to `target` replaces: the file that a link names, or `target`. The
/// write follows a link only to a regular file.
///
/// The error is the text of the reason, with no path of the file system in it.
fn resolved(target: &Path) -> Result<PathBuf, String> {
    match fs::symlink_metadata(target) {
        Ok(found) if found.file_type().is_symlink() => {
            let named = fs::canonicalize(target)
                .map_err(|_| "is a link to nothing, so the server does not write it".to_owned())?;
            match fs::metadata(&named) {
                Ok(found) if found.is_file() => Ok(named),
                _ => Err(
                    "is a link to something that is no regular file, so the server does not write it"
                        .to_owned(),
                ),
            }
        }
        _ => Ok(target.to_path_buf()),
    }
}

/// The bytes of the file that a write to `target` replaces, or none if no file is there.
///
/// # Errors
///
/// The text of the error of the read, with `shown`, the path relative to the configuration
/// directory. Something at `target` that is no regular file is an error too, and nothing of it is
/// read.
pub fn read_whole(target: &Path, shown: &str) -> Result<Option<Vec<u8>>, String> {
    let failed = |error: &dyn std::fmt::Display| format!("{shown}: {error}");
    // With a file in place of a directory of the path, no file is at `target`.
    let missing = |error: &io::Error| {
        matches!(
            error.kind(),
            io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
        )
    };
    let target = resolved(target).map_err(|error| failed(&error))?;
    let not_regular = || failed(&"is no regular file, so the server does not write it");
    // The check is of the open file, so no other file can take its place before the read.
    // Without `NONBLOCK`, the open of a FIFO with no writer waits for one.
    let opened = OpenOptions::new()
        .read(true)
        .custom_flags(OFlags::NONBLOCK.bits().cast_signed())
        .open(&target);
    let mut file = match opened {
        Ok(file) => file,
        Err(error) if missing(&error) => return Ok(None),
        // A socket cannot be opened, so its type gives the reason.
        Err(error) => {
            return Err(match fs::metadata(&target) {
                Ok(found) if !found.is_file() => not_regular(),
                _ => failed(&error),
            });
        }
    };
    if !file.metadata().map_err(|error| failed(&error))?.is_file() {
        return Err(not_regular());
    }
    let mut bytes = Vec::new();
    file.read_to_end(&mut bytes)
        .map_err(|error| failed(&error))?;
    Ok(Some(bytes))
}

/// Writes `text` to `target` as a whole.
///
/// # Errors
///
/// The text of the error of the write, with `shown`, the path relative to the configuration
/// directory.
pub fn write_whole(target: &Path, shown: &str, text: &str) -> Result<(), String> {
    let failed = |error: &dyn std::fmt::Display| format!("{shown}: {error}");
    // A link stays a link: the write replaces the file that it names.
    let target = resolved(target).map_err(|error| failed(&error))?;
    let dir = target
        .parent()
        .ok_or_else(|| failed(&"the path has no directory"))?;
    // The error of `tempfile` holds the path of the directory, which can be outside the
    // configuration directory for a linked file. The kind of the error says enough.
    let mut file = tempfile::NamedTempFile::new_in(dir)
        .map_err(|error| failed(&io::Error::from(error.kind())))?;
    file.write_all(text.as_bytes())
        .map_err(|error| failed(&error))?;
    // A file that the write replaces keeps its permissions.
    if let Ok(old) = fs::metadata(&target) {
        fs::set_permissions(file.path(), old.permissions()).map_err(|error| failed(&error))?;
    }
    // The text is on the disk before the rename, so a crash leaves the old file or the new one.
    file.as_file().sync_all().map_err(|error| failed(&error))?;
    file.persist(&target)
        .map_err(|error| failed(&error.error))?;
    Ok(())
}

/// What [`replace_whole`] found at its target.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[must_use]
pub enum Replaced {
    /// The old bytes. The file holds the new text now.
    Written,
    /// The new text already. The function wrote nothing.
    Same,
    /// Other bytes, or no file. The function wrote nothing.
    Other,
}

/// Writes `new` to `target` as a whole, if the file there still holds `old`. So it keeps what
/// another writer wrote since the read of `old`. The check and the write are two steps with no lock
/// between them, so a write of another process between the two is lost.
///
/// # Errors
///
/// The errors of [`read_whole`] and of [`write_whole`].
pub fn replace_whole(
    target: &Path,
    shown: &str,
    old: &[u8],
    new: &str,
) -> Result<Replaced, String> {
    match read_whole(target, shown)? {
        Some(found) if found == old => write_whole(target, shown, new).map(|()| Replaced::Written),
        Some(found) if found == new.as_bytes() => Ok(Replaced::Same),
        _ => Ok(Replaced::Other),
    }
}

/// Writes `text` to `target` as a new file. It never replaces a file, a link or a directory at
/// `target`.
///
/// # Errors
///
/// The reason, with `shown`, the path relative to the configuration directory, in front. A file,
/// a link or a directory at `target` gives `<shown>: something is at the path`.
pub fn write_new(target: &Path, shown: &str, text: &str) -> Result<(), String> {
    new_file(target, shown, text, None)
}

/// Writes `text` to `target` as a new file with the permissions `mode`, as [`write_new`] does.
/// A copy of a file keeps the mode of the file, which the temporary file does not have.
///
/// # Errors
///
/// The errors of [`write_new`].
pub fn write_copy(
    target: &Path,
    shown: &str,
    text: &str,
    mode: fs::Permissions,
) -> Result<(), String> {
    new_file(target, shown, text, Some(mode))
}

fn new_file(
    target: &Path,
    shown: &str,
    text: &str,
    mode: Option<fs::Permissions>,
) -> Result<(), String> {
    let failed = |error: &dyn std::fmt::Display| format!("{shown}: {error}");
    let dir = target
        .parent()
        .ok_or_else(|| failed(&"the path has no directory"))?;
    let mut file = tempfile::NamedTempFile::new_in(dir)
        .map_err(|error| failed(&io::Error::from(error.kind())))?;
    file.write_all(text.as_bytes())
        .map_err(|error| failed(&error))?;
    if let Some(mode) = mode {
        fs::set_permissions(file.path(), mode).map_err(|error| failed(&error))?;
    }
    file.as_file().sync_all().map_err(|error| failed(&error))?;
    file.persist_noclobber(target).map_err(|error| {
        if error.error.kind() == io::ErrorKind::AlreadyExists {
            failed(&"something is at the path")
        } else {
            failed(&error.error)
        }
    })?;
    Ok(())
}

/// The text of the error for `text` that is no TOML: the line, the column and the reason. It
/// holds no part of `text`, because a line of a layer can hold what the player keeps private.
fn not_toml(text: &str, error: &toml_edit::TomlError) -> String {
    let Some(span) = error.span() else {
        return error.message().to_owned();
    };
    let before = text.get(..span.start).unwrap_or(text);
    let line = before.matches('\n').count() + 1;
    let column = before
        .rsplit('\n')
        .next()
        .map_or(0, |last| last.chars().count())
        + 1;
    format!("line {line}, column {column}: {}", error.message())
}

/// An entry of a layer: its key as the text writes it, its item, and whether it is in an inline
/// table.
struct Held<'a> {
    key: &'a Key,
    item: &'a Item,
    is_inline: bool,
}

/// The entry of `field` in the layer `root`, by any spelling of its key, or none.
///
/// # Errors
///
/// The text of the error for a layer that holds something else in the place of a table of `field`.
fn held<'a>(root: &'a Table, field: &Field) -> Result<Option<Held<'a>>, String> {
    let mut entries: &dyn TableLike = root;
    let mut is_inline = false;
    for name in field.place().0 {
        let Some(item) = entries.get(name) else {
            return Ok(None);
        };
        is_inline |= item.is_inline_table();
        entries = item.as_table_like().ok_or_else(|| not_a_table(name))?;
    }
    let found = entries.iter().find(|(key, _)| field.has_key(key));
    Ok(found
        .and_then(|(key, _)| entries.get_key_value(key))
        .map(|(key, item)| Held {
            key,
            item,
            is_inline,
        }))
}

fn not_a_table(name: &str) -> String {
    format!("{name} is not a table")
}

/// Whether the layer `text` holds a value of `field`.
///
/// # Errors
///
/// The errors of [`edit_field`].
pub fn has_field(text: &str, field: &Field) -> Result<bool, String> {
    let file = Document::parse(text).map_err(|error| not_toml(text, &error))?;
    Ok(held(file.as_table(), field)?.is_some())
}

/// The text of a layer after the entry `old` of the table `table` gets the key `new`. An entry
/// of `new` that the text holds is removed, and the comment lines above it stay. The entry of
/// `old` keeps its value and the comment lines above it, and goes to the end of the table. Each other line of `text` stays, also the header
/// of a table that holds no entry after the change. None when the text holds neither key.
///
/// # Errors
///
/// The text of the error for a text that is no TOML, and for a `table` that is neither a table
/// nor an inline table.
pub fn move_key(text: &str, table: &str, old: &str, new: &str) -> Result<Option<String>, String> {
    let mut file: DocumentMut = text.parse().map_err(|error| not_toml(text, &error))?;
    let Some(entry) = file.get_mut(table) else {
        return Ok(None);
    };
    let renamed = |key: &Key| Key::new(new).with_leaf_decor(key.leaf_decor().clone());
    let changed = match entry {
        Item::Table(entries) => {
            let had_new = remove_line(entries, new, old);
            match entries.remove_entry(old) {
                Some((key, item)) => {
                    entries.insert_formatted(&renamed(&key), item);
                    true
                }
                None => had_new,
            }
        }
        Item::Value(Value::InlineTable(entries)) => {
            let had_new = entries.remove(new).is_some();
            let moved = entries.remove_entry(old).map(|(key, item)| {
                entries.insert_formatted(&renamed(&key), item);
            });
            let changed = had_new || moved.is_some();
            if changed {
                // The spaces of a moved entry are those of its old place, so the table gets
                // the standard spaces of one line.
                entries.fmt();
            }
            changed
        }
        _ => return Err(format!("{table} is not a table")),
    };
    Ok(changed.then(|| file.to_string()))
}

/// Removes the entry `key` of `entries`. The comment lines and the empty lines above the entry
/// stay in their place: they go behind the entry before it, or behind the header of the table.
/// The entry `moves` does not count as the entry before it, because it goes to the end of the
/// table. Whether the table held the entry.
fn remove_line(entries: &mut Table, key: &str, moves: &str) -> bool {
    let before = entries
        .iter()
        .take_while(|(name, _)| *name != key)
        .filter(|(name, item)| *name != moves && item.is_value())
        .last()
        .map(|(name, _)| name.to_owned());
    let Some((removed, _)) = entries.remove_entry(key) else {
        return false;
    };
    let above = removed
        .leaf_decor()
        .prefix()
        .and_then(RawString::as_str)
        .unwrap_or_default()
        .trim_end_matches([' ', '\t']);
    // Each line above the entry ends with a line end, and the line that takes them has its own.
    let Some(above) = above.strip_suffix('\n') else {
        return true;
    };
    let decor = match before.and_then(|name| entries.get_mut(&name)) {
        Some(Item::Value(value)) => value.decor_mut(),
        _ => entries.decor_mut(),
    };
    let held = decor
        .suffix()
        .and_then(RawString::as_str)
        .unwrap_or_default();
    decor.set_suffix(format!("{held}\n{above}"));
    true
}

/// The text of a character file with the secret reference `reference` in the place of the
/// value of `login.secret`. Each other part of `text` stays.
///
/// # Errors
///
/// The text of the error for a text that is no TOML, and for a text with no `login.secret`.
pub fn with_secret(text: &str, reference: &str) -> Result<String, String> {
    let mut file: DocumentMut = text.parse().map_err(|error| not_toml(text, &error))?;
    let held = file
        .get_mut("login")
        .and_then(|login| login.get_mut("secret"))
        .and_then(Item::as_value_mut)
        .ok_or_else(|| "login.secret is not set".to_owned())?;
    set_text(held, reference);
    Ok(file.to_string())
}

/// Gives `held` the value `text`. The spaces and the comments around the value stay.
fn set_text(held: &mut Value, text: &str) {
    let decor = held.decor().clone();
    *held = Value::from(text);
    *held.decor_mut() = decor;
}

/// The text of a layout file with the world name `new` in the place of each pattern of a list
/// `worlds` that is the world name `old`, also with upper-case letters. A pattern with `*` or `?`
/// stays, and so does each other part of `text`. None when no pattern is `old`.
///
/// # Errors
///
/// The text of the error for a text that is no TOML.
pub fn rename_in_worlds(text: &str, old: &str, new: &str) -> Result<Option<String>, String> {
    let mut file: DocumentMut = text.parse().map_err(|error| not_toml(text, &error))?;
    let Some(outputs) = file.get_mut("outputs").and_then(Item::as_table_like_mut) else {
        return Ok(None);
    };
    let is_old = |value: &Value| {
        value
            .as_str()
            .and_then(|text| WorldPattern::new(text).ok())
            .is_some_and(|pattern| pattern.as_str() == old)
    };
    let mut changed = false;
    for (_, output) in outputs.iter_mut() {
        let worlds = output
            .as_table_like_mut()
            .and_then(|table| table.get_mut("worlds"))
            .and_then(Item::as_array_mut);
        for pattern in worlds.into_iter().flat_map(|worlds| worlds.iter_mut()) {
            if is_old(pattern) {
                set_text(pattern, new);
                changed = true;
            }
        }
    }
    Ok(changed.then(|| file.to_string()))
}

/// The text of a client layer with the world name `new` in the place of `old` in each binding of
/// `[keys]` whose entry takes a world. The other tables of keys bind no such entry. A binding whose
/// entry takes another text stays, also if that text holds `old`, and so does each other part of
/// `text`. None when no binding names `old`.
///
/// # Errors
///
/// The text of the error for a text that is no TOML.
pub fn rename_in_keys(text: &str, old: &str, new: &str) -> Result<Option<String>, String> {
    let mut file: DocumentMut = text.parse().map_err(|error| not_toml(text, &error))?;
    let keys = file
        .get_mut(KEYS_TABLE)
        .and_then(Item::as_table_like_mut)
        .into_iter()
        .flat_map(|keys| keys.iter_mut());
    let mut changed = false;
    for held in keys.filter_map(|(_, item)| item.as_value_mut()) {
        let renamed = held
            .as_str()
            .filter(|binding| world_of_binding(binding) == Some(old))
            .map(|binding| binding.replacen(old, new, 1));
        if let Some(renamed) = renamed {
            set_text(held, &renamed);
            changed = true;
        }
    }
    Ok(changed.then(|| file.to_string()))
}

/// The value of `login.secret` of the character file `text`, if it is a string.
///
/// # Errors
///
/// The text of the error for a text that is no TOML.
pub fn secret_of(text: &str) -> Result<Option<String>, String> {
    let file: DocumentMut = text.parse().map_err(|error| not_toml(text, &error))?;
    Ok(file
        .get("login")
        .and_then(|login| login.get("secret"))
        .and_then(Item::as_str)
        .map(str::to_owned))
}

/// The text of a layer with the value `new` of `field`, or with no value of it for none. Each other
/// field stays, and so do each comment line, the comment behind a changed value, and the header of
/// a table that holds no entry after the change. None when the text holds `new` already, or holds
/// no value to remove.
///
/// # Errors
///
/// The text of the error for a text that is no TOML, and for a text that holds something else in
/// the place of a table of `field`.
pub fn edit_field(
    text: &str,
    field: &Field,
    new: Option<&toml::Value>,
) -> Result<Option<String>, String> {
    let file = Document::parse(text).map_err(|error| not_toml(text, &error))?;
    let found = held(file.as_table(), field)?;
    let no_place = || format!("{field}: the text gives the entry no place");
    Ok(match (found, new) {
        (None, None) => None,
        (None, Some(new)) => Some(with_entry(text, field, new)?),
        (Some(found), Some(new)) => {
            if found.item.as_value().is_some_and(|old| is_same(old, new)) {
                return Ok(None);
            }
            let place = found.item.span().ok_or_else(no_place)?;
            Some(replaced(text, place, &new.to_string()))
        }
        (Some(found), None) if found.is_inline => {
            Some(without_inline(text, file.as_table(), field, &found).ok_or_else(no_place)?)
        }
        (Some(found), None) => {
            let (key, item) = found
                .key
                .span()
                .zip(found.item.span())
                .ok_or_else(no_place)?;
            // Outside an inline table, an entry has its lines alone.
            let start = text[..key.start].rfind('\n').map_or(0, |at| at + 1);
            let end = text[item.end..]
                .find('\n')
                .map_or(text.len(), |at| item.end + at + 1);
            Some(replaced(text, start..end, ""))
        }
    })
}

/// `text` with `new` in the place of the bytes `place`.
fn replaced(text: &str, place: Range<usize>, new: &str) -> String {
    let mut text = text.to_owned();
    text.replace_range(place, new);
    text
}

/// Whether `old` is the value `new`, whatever its quotes are.
fn is_same(old: &Value, new: &toml::Value) -> bool {
    match (old, new) {
        (Value::String(old), toml::Value::String(new)) => old.value() == new,
        (Value::Integer(old), toml::Value::Integer(new)) => old.value() == new,
        (Value::Boolean(old), toml::Value::Boolean(new)) => old.value() == new,
        (Value::Array(old), toml::Value::Array(new)) => {
            old.len() == new.len() && old.iter().zip(new).all(|(old, new)| is_same(old, new))
        }
        _ => false,
    }
}

/// `text` with the new entry `field` behind the last entry of its table. A missing table goes behind the
/// others.
fn with_entry(text: &str, field: &Field, new: &toml::Value) -> Result<String, String> {
    let mut file: DocumentMut = text.parse().map_err(|error| not_toml(text, &error))?;
    let new: Value = new
        .to_string()
        .parse()
        .map_err(|error: toml_edit::TomlError| error.message().to_owned())?;
    let (tables, key) = field.place();
    // The comment lines at the end of the text stay above what goes to its end.
    let mut end = file.trailing().as_str().unwrap_or_default().to_owned();
    if !end.is_empty() && !end.ends_with('\n') {
        end.push('\n');
    }
    let was_empty = file.is_empty();
    let mut takes_end = false;
    let mut entries: &mut dyn TableLike = file.as_table_mut();
    let mut is_inline = false;
    for (at, name) in tables.iter().enumerate() {
        let is_dotted = entries.is_dotted();
        let item = entries.entry(name).or_insert_with(|| {
            if is_inline {
                return Item::Value(Value::InlineTable(InlineTable::new()));
            }
            let mut table = Table::new();
            table.set_dotted(is_dotted);
            // A table with only tables in it needs no header of its own.
            let is_last = at + 1 == tables.len();
            table.set_implicit(!is_last);
            if is_last && !is_dotted && end.contains('#') {
                table.decor_mut().set_prefix(end.as_str());
                takes_end = true;
            }
            Item::Table(table)
        });
        is_inline |= item.is_inline_table();
        entries = item.as_table_like_mut().ok_or_else(|| not_a_table(name))?;
    }
    entries.insert(&key, Item::Value(new));
    if was_empty
        && tables.is_empty()
        && let Some(mut key) = entries.key_mut(&key)
    {
        key.leaf_decor_mut().set_prefix(end.as_str());
        takes_end = true;
    }
    if takes_end {
        file.set_trailing("");
    }
    Ok(file.to_string())
}

/// `text` with no entry `found` of `field`, which is in an inline table of `root`, and with no comma
/// of it. An entry that has its lines alone takes them with it, and with them the comment behind it.
/// Each other character stays.
fn without_inline(text: &str, root: &Table, field: &Field, found: &Held) -> Option<String> {
    let (key, value) = (found.key.span()?, found.item.span()?);
    // The innermost braces around the entry. The table of a dotted key has none.
    let mut braces = None;
    let mut tables: &dyn TableLike = root;
    for name in field.place().0 {
        let item = tables.get(name)?;
        tables = item.as_table_like()?;
        braces = item
            .as_inline_table()
            .filter(|table| !table.is_dotted())
            .or(braces);
    }
    let braces = braces?;
    let mut ends = Vec::new();
    add_ends(braces, &mut ends)?;
    // A dotted key starts before its last name, so the start is behind the entry before it.
    let before = ends.into_iter().filter(|end| *end <= key.start).max();
    let from = before.unwrap_or(braces.span()?.start + 1);
    let (comma_before, start) = skip_trivia(text, from);
    let (comma_behind, _) = skip_trivia(text, value.end);

    let line = text[..start].rfind('\n').map_or(0, |at| at + 1);
    let is_blank = |part: &str| part.trim().is_empty();
    let line_end = text[value.end..]
        .find('\n')
        .map(|at| value.end + at + 1)
        .filter(|end| {
            let behind = text[value.end..*end].trim_start();
            let behind = behind.strip_prefix(',').unwrap_or(behind).trim_start();
            is_blank(&text[line..start]) && (behind.is_empty() || behind.starts_with('#'))
        });
    let blanks_end = |at: usize| {
        let rest = &text[at..];
        at + rest.len() - rest.trim_start_matches([' ', '\t']).len()
    };
    let entry = match (line_end, comma_behind) {
        (Some(end), _) => line..end,
        (None, Some(comma)) if is_blank(&text[value.end..comma]) => start..blanks_end(comma + 1),
        (None, Some(_)) => start..value.end,
        (None, None) => text[..start].trim_end_matches([' ', '\t']).len()..value.end,
    };
    // The last entry has no comma behind it, so the one before it goes.
    let comma = comma_behind.or(comma_before);
    Some(
        text.char_indices()
            .filter(|(at, _)| !entry.contains(at) && Some(*at) != comma)
            .map(|(_, char)| char)
            .collect(),
    )
}

/// Adds the end of each value between the braces of `table` to `ends`.
fn add_ends(table: &InlineTable, ends: &mut Vec<usize>) -> Option<()> {
    for (_, value) in table {
        match value.as_inline_table().filter(|inner| inner.is_dotted()) {
            Some(inner) => add_ends(inner, ends)?,
            None => ends.push(value.span()?.end),
        }
    }
    Some(())
}

/// The place of the comma in the spaces, the line ends and the comments of `text` from `at`, and
/// the place of what comes behind them.
fn skip_trivia(text: &str, mut at: usize) -> (Option<usize>, usize) {
    let mut comma = None;
    while let Some(next) = text[at..].chars().next() {
        match next {
            '#' => at += text[at..].find('\n').unwrap_or(text.len() - at),
            ',' if comma.is_none() => {
                comma = Some(at);
                at += 1;
            }
            space if space.is_whitespace() => at += space.len_utf8(),
            _ => break,
        }
    }
    (comma, at)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The text after `edit_field` with the text form `new` of the value, or after a removal.
    fn edited(text: &str, path: &str, new: Option<&str>) -> Option<String> {
        let field: Field = path.parse().unwrap();
        let new = new.map(|new| field.value(new).unwrap());
        edit_field(text, &field, new.as_ref()).unwrap()
    }

    #[test]
    fn an_edit_keeps_each_comment() {
        let text = "# mine\necho = \"show\" # loud\n";
        let set = edited(text, "echo", Some("hide")).unwrap();
        let removed = edited(text, "echo", None).unwrap();
        assert_eq!(
            (set.as_str(), removed.as_str()),
            ("# mine\necho = \"hide\" # loud\n", "# mine\n")
        );
    }

    #[test]
    fn a_removal_leaves_the_lines_around_the_entry() {
        for (text, path, left) in [
            (
                "# a\necho = \"show\"\n# b\ngame-blink = true\n",
                "echo",
                "# a\n# b\ngame-blink = true\n",
            ),
            (
                "# a\necho = \"show\"\n\n# b\n[keys]\nf1 = \"none\"\n# end\n",
                "echo",
                "# a\n\n# b\n[keys]\nf1 = \"none\"\n# end\n",
            ),
            ("# a\necho = \"show\"", "echo", "# a\n"),
            (
                "[keys]\n# next\n\"ctrl+t\" = \"none\" # t\n[tabs]\n",
                "keys.ctrl+t",
                "[keys]\n# next\n[tabs]\n",
            ),
            (
                "# a\nkeys.modal.\"f2\" = \"none\"\nkeys.f3 = \"none\"\n",
                "keys.modal.f2",
                "# a\nkeys.f3 = \"none\"\n",
            ),
            (
                "statusline.left = [\n  \"world\", # w\n]\n# b\n",
                "statusline.left",
                "# b\n",
            ),
            (
                "# a\r\necho = \"show\"\r\n# b\r\n",
                "echo",
                "# a\r\n# b\r\n",
            ),
        ] {
            assert_eq!(edited(text, path, None).as_deref(), Some(left), "{text}");
        }
    }

    #[test]
    fn a_removal_from_an_inline_table_keeps_its_comment_lines() {
        let text = "keys = {\n  # one\n  f1 = \"none\",\n  # two\n  f2 = \"none\",\n}\n";
        for (path, kept) in [("keys.f1", "f2"), ("keys.f2", "f1")] {
            let left = edited(text, path, None).unwrap();
            let file: toml::Table = left
                .parse()
                .unwrap_or_else(|error| panic!("{error}: {left}"));
            let keys: Vec<&String> = file["keys"].as_table().unwrap().keys().collect();
            assert_eq!(keys, [kept], "{left}");
            assert!(
                left.contains("# one\n") && left.contains("# two\n"),
                "{left}"
            );
        }
        assert_eq!(
            edited("keys = { f1 = \"none\" }\n", "keys.f1", None)
                .unwrap()
                .parse::<toml::Table>()
                .unwrap()["keys"],
            toml::Value::Table(toml::Table::new())
        );
    }

    #[test]
    fn a_removal_of_a_dotted_key_in_an_inline_table_keeps_its_comment_line() {
        for (text, left) in [
            (
                "keys = {\n  f1 = \"none\",\n  # two\n  modal.f2 = \"none\",\n}\n",
                "keys = {\n  f1 = \"none\",\n  # two\n}\n",
            ),
            (
                "keys = {\n  # two\n  modal.f2 = \"none\",\n  f1 = \"none\",\n}\n",
                "keys = {\n  # two\n  f1 = \"none\",\n}\n",
            ),
            (
                "keys = {\n  # two\n  modal.f2 = \"none\",\n}\n",
                "keys = {\n  # two\n}\n",
            ),
        ] {
            let removed = edited(text, "keys.modal.f2", None).unwrap();
            assert_eq!(removed, left, "{text}");
            assert!(removed.parse::<toml::Table>().is_ok(), "{removed}");
        }
    }

    #[test]
    fn a_removal_from_an_inline_table_keeps_each_comment_line_at_each_place() {
        let paths = ["f1", "modal.f2", "f3", "modal.f4"];
        for (removed, commas, end) in (0..paths.len())
            .flat_map(|at| (0..3).map(move |commas| (at, commas)))
            .flat_map(|(at, commas)| ["\n", "\r\n"].map(|end| (at, commas, end)))
        {
            let mut text = format!("keys = {{ # open, here{end}");
            for (at, path) in paths.iter().enumerate() {
                let comma = match commas {
                    // No comma behind the last entry, one behind each entry, or one on its own line.
                    0 if at + 1 == paths.len() => "",
                    0 | 1 => ",",
                    _ => &format!("{end}  # comma {at}, here{end}  ,"),
                };
                text = format!("{text}  # above {at}, here{end}  {path} = \"none\"{comma}{end}");
            }
            text = format!("{text}  # end, here{end}}}{end}");
            let left = edited(&text, &format!("keys.{}", paths[removed]), None).unwrap();

            let comments = |text: &str| -> Vec<String> {
                let lines = text.lines().filter(|line| line.contains('#'));
                lines.map(str::to_owned).collect()
            };
            assert_eq!(comments(&left), comments(&text), "{text}{left}");
            for (at, path) in paths.iter().enumerate() {
                let field: Field = format!("keys.{path}").parse().unwrap();
                assert_eq!(has_field(&left, &field), Ok(at != removed), "{text}{left}");
            }
        }
    }

    #[test]
    fn a_removal_from_an_inline_table_on_one_line_cuts_one_comma() {
        for (text, path, left) in [
            (
                "keys = { f1 = \"none\", f2 = \"none\" } # k\n",
                "keys.f1",
                "keys = { f2 = \"none\" } # k\n",
            ),
            (
                "keys = { f1 = \"none\", f2 = \"none\" } # k\n",
                "keys.f2",
                "keys = { f1 = \"none\" } # k\n",
            ),
            ("keys = { f1 = \"none\" }\n", "keys.f1", "keys = { }\n"),
            (
                "keys = { modal = { f2 = \"none\" }, f1 = \"none\" }\n",
                "keys.modal.f2",
                "keys = { modal = { }, f1 = \"none\" }\n",
            ),
            (
                "keys = {\n  # two\n  f2 = \"none\", # goes\n  f3 = \"none\" # stays\n}\n",
                "keys.f2",
                "keys = {\n  # two\n  f3 = \"none\" # stays\n}\n",
            ),
        ] {
            assert_eq!(edited(text, path, None).as_deref(), Some(left), "{text}");
        }
    }

    #[test]
    fn a_new_entry_goes_into_its_table() {
        for (text, path, new, wanted) in [
            ("", "echo", "hide", "echo = \"hide\"\n"),
            ("", "keys.modal.f2", "none", "[keys.modal]\nf2 = \"none\"\n"),
            ("", "theme.tab.bold", "true", "[theme.tab]\nbold = true\n"),
            ("# a", "echo", "hide", "# a\necho = \"hide\"\n"),
            (
                "f = 1\n# a\n",
                "theme.tab.bold",
                "true",
                "f = 1\n# a\n[theme.tab]\nbold = true\n",
            ),
            (
                "[keys]\n# next\n\n[tabs]\n",
                "keys.alt+.",
                "none",
                "[keys]\n\"alt+period\" = \"none\"\n# next\n\n[tabs]\n",
            ),
            (
                "keys.f1 = \"none\"\n",
                "keys.modal.f2",
                "none",
                "keys.f1 = \"none\"\nkeys.modal.f2 = \"none\"\n",
            ),
            (
                "keys = { f1 = \"none\" }\n",
                "keys.modal.f2",
                "none",
                "keys = { f1 = \"none\" , modal = { f2 = \"none\" } }\n",
            ),
        ] {
            assert_eq!(
                edited(text, path, Some(new)).as_deref(),
                Some(wanted),
                "{text}"
            );
        }
    }

    #[test]
    fn a_change_finds_another_spelling_and_keeps_it() {
        let text = "[keys]\n\"alt+.\" = 'none' # dot\r\n";
        assert_eq!(edited(text, "keys.alt+period", Some("none")), None);
        assert_eq!(
            edited(text, "keys.alt+period", Some("help-toggle")).as_deref(),
            Some("[keys]\n\"alt+.\" = \"help-toggle\" # dot\r\n")
        );
        assert_eq!(edited(text, "keys.alt+x", None), None);
    }

    #[test]
    fn a_value_in_the_place_of_a_table_is_an_error() {
        let field: Field = "keys.modal.f2".parse().unwrap();
        for new in [None, Some(&toml::Value::from("none"))] {
            let error = edit_field("keys = 1\n", &field, new).unwrap_err();
            assert!(error.contains("keys"), "{error}");
        }
    }

    // A umask of 022 hides a wrong mode, so this fails only under a umask such as 002.
    #[test]
    fn a_made_directory_is_only_for_its_owner_to_write() {
        use std::os::unix::fs::PermissionsExt as _;
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("config/scripts");
        ensure_dir(&dir, "scripts").unwrap();
        for made in [dir.parent().unwrap(), dir.as_path()] {
            let mode = fs::metadata(made).unwrap().permissions().mode();
            assert_eq!(mode & 0o022, 0, "{}", made.display());
        }
    }
}
