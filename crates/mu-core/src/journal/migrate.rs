//! The migrations of a journal file, and the move of a file of an older format to the format
//! that this build reads.
//!
//! The list of the migrations is the only source of the schema: a new journal file runs each
//! migration on an empty file. The crate `rusqlite_migration` keeps the count of the applied
//! migrations in `user_version`, so the format of a journal file is that count.

use std::collections::HashMap;
use std::fs::{self, File};
use std::io::{self, Read as _};
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;

use mu_config::format_copy;
use mu_config::sqlite::sqlite_header;
use rusqlite::config::DbConfig;
use rusqlite::{Connection, OptionalExtension as _, Transaction, params};
use rusqlite_migration::{HookError, HookResult, M, MigrationHook, Migrations};
use ulid::Ulid;

use super::Chain;
use super::file::{
    self, APPLICATION_ID, FORMAT, Hash, OpenError, Origin, beside, genesis_in, hash_of,
    is_empty_prompt, leftover, link_in, open_flags, plain_file, pragma, private, remove,
    remove_new, sql_seq, streams_text, sync_dir,
};
use crate::event::{Event, Seq};
use crate::world_name::WorldName;
use mu_config::lock::FileLock;
use mu_config::stream::Streams;

/// The schema of the format 1.
const FORMAT_1: &str = "
CREATE TABLE meta (key TEXT PRIMARY KEY, value ANY NOT NULL) STRICT;
CREATE TABLE events (
    seq INTEGER PRIMARY KEY,
    id BLOB NOT NULL UNIQUE,
    origin_journal BLOB NOT NULL,
    origin_seq INTEGER NOT NULL,
    world TEXT NOT NULL,
    kind TEXT NOT NULL,
    source TEXT NOT NULL,
    text TEXT NOT NULL,
    time_ns INTEGER NOT NULL,
    depth INTEGER NOT NULL,
    streams TEXT NOT NULL,
    hash BLOB NOT NULL
) STRICT;
CREATE INDEX events_world ON events (world, seq);
";

/// The tables of the format 2, before the hook moves the rows: the worlds, and the events with
/// the id of their world in the place of its name.
const FORMAT_2: &str = "
CREATE TABLE worlds (
    key BLOB PRIMARY KEY NOT NULL CHECK (length(key) = 16),
    name TEXT NOT NULL UNIQUE
) STRICT, WITHOUT ROWID;
CREATE TABLE events_2 (
    seq INTEGER PRIMARY KEY,
    id BLOB NOT NULL UNIQUE,
    origin_journal BLOB NOT NULL,
    origin_seq INTEGER NOT NULL,
    world_key BLOB NOT NULL,
    kind TEXT NOT NULL,
    source TEXT NOT NULL,
    text TEXT NOT NULL,
    time_ns INTEGER NOT NULL,
    depth INTEGER NOT NULL,
    streams TEXT NOT NULL,
    hash BLOB NOT NULL
) STRICT;
";

/// The end of the move to the format 2, after the hook moved the rows.
const FORMAT_2_END: &str = "
DROP TABLE events;
ALTER TABLE events_2 RENAME TO events;
CREATE INDEX events_world ON events (world_key, seq);
";

/// The table of the format 3, before the hook fills it: the index of the lines. Its row id is
/// the number of an event, and it stores the index only, with no text.
const FORMAT_3: &str = "
CREATE VIRTUAL TABLE line_index USING fts5(
    text,
    content = '',
    columnsize = 0,
    detail = none,
    tokenize = 'trigram case_sensitive 1'
);
";

/// The SQL of the format 4, which has the schema of the format 3. The hook removes the prompts
/// with no visible text.
const FORMAT_4: &str = "-- The format 4 changes no table.";

/// The tables of the format 5, before the hook moves the rows: the events with their metadata in
/// the place of their streams, the streams of the lines that are not in `main` alone, and the rules
/// that gave them. The chain and a backup hold only the events.
const FORMAT_5: &str = "
CREATE TABLE events_5 (
    seq INTEGER PRIMARY KEY,
    id BLOB NOT NULL UNIQUE,
    origin_journal BLOB NOT NULL,
    origin_seq INTEGER NOT NULL,
    world_key BLOB NOT NULL,
    kind TEXT NOT NULL,
    source TEXT NOT NULL,
    text TEXT NOT NULL,
    time_ns INTEGER NOT NULL,
    depth INTEGER NOT NULL,
    metadata TEXT,
    hash BLOB NOT NULL
) STRICT;
CREATE TABLE line_streams (
    seq INTEGER PRIMARY KEY,
    streams TEXT NOT NULL
) STRICT;
CREATE TABLE stream_rules (
    world_key BLOB PRIMARY KEY NOT NULL CHECK (length(world_key) = 16),
    rules BLOB NOT NULL
) STRICT, WITHOUT ROWID;
";

/// The end of the move to the format 5, after the hook moved the rows.
const FORMAT_5_END: &str = "
DROP TABLE events;
ALTER TABLE events_5 RENAME TO events;
CREATE INDEX events_world ON events (world_key, seq);
";

/// The count of the events that [`remove_empty_prompts`] holds in memory at a time.
pub(super) const PAGE: usize = 1000;

/// The migrations of a journal file, one for each format.
pub(super) fn migrations() -> Migrations<'static> {
    migrations_with(|tx: &Transaction<'_>| remove_empty_prompts(tx, Chain::V2, PAGE))
}

/// The migrations with `removal` as the hook of the format 4. A test gives another one.
fn migrations_with(removal: impl MigrationHook + 'static) -> Migrations<'static> {
    Migrations::new(vec![
        M::up(FORMAT_1),
        M::up_with_hook(FORMAT_2, rekey_rows),
        M::up_with_hook(FORMAT_3, |tx: &Transaction<'_>| fill_index(tx, Chain::V2)),
        M::up_with_hook(FORMAT_4, removal),
        M::up_with_hook(FORMAT_5, take_streams_out),
    ])
}

/// Runs each migration that the file of `conn` lacks. An error names the journal file `path`.
pub(super) fn to_latest(conn: &mut Connection, path: &Path) -> Result<(), OpenError> {
    apply(&migrations(), conn, path)
}

fn apply(migrations: &Migrations<'_>, conn: &mut Connection, path: &Path) -> Result<(), OpenError> {
    migrations
        .to_latest(conn)
        .map_err(|error| OpenError::Migration {
            path: path.to_owned(),
            // The text of this variant holds the whole SQL of the migration.
            reason: match error {
                rusqlite_migration::Error::RusqliteError { err, .. } => err.to_string(),
                other => other.to_string(),
            },
        })
}

/// The migration state of a journal file.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    /// No file is at the path, or a file of zero bytes. The open sets up a new journal.
    Missing,
    /// The file has the format that this build reads.
    Current,
    /// The file has an older format, and the open moves it to the format of this build.
    Pending {
        /// The format of the file.
        from: i64,
        /// The format of this build.
        to: i64,
    },
    /// The file has a later format than this build reads.
    TooNew {
        /// The format of the file.
        found: i64,
        /// The format of this build.
        supported: i64,
    },
    /// The file is not a journal of mu.
    NotAJournal,
}

/// Reads the migration state of the journal file at `path` from its header, with no lock and
/// no write. The running server can hold the lock of the file.
///
/// # Errors
///
/// An [`OpenError`] that names the file, for a path that is not a plain file or does not read.
pub fn state(path: &Path) -> Result<State, OpenError> {
    if plain_file(path)?.is_none_or(|metadata| metadata.len() == 0) {
        return Ok(State::Missing);
    }
    let header = sqlite_header(path).map_err(|source| OpenError::Io {
        path: path.to_owned(),
        source,
    })?;
    let Some(header) = header.filter(|header| header.application_id == APPLICATION_ID) else {
        return Ok(State::NotAJournal);
    };
    Ok(match header.user_version {
        // No build writes a file with data and the format 0.
        ..=0 => State::NotAJournal,
        FORMAT => State::Current,
        found if found > FORMAT => State::TooNew {
            found,
            supported: FORMAT,
        },
        from => State::Pending { from, to: FORMAT },
    })
}

/// A migration that ran.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Migrated {
    /// The format of the file before the run.
    pub from: i64,
    /// The format of the file after the run.
    pub to: i64,
    /// The count of the prompts with no visible text that the run removed.
    pub dropped_prompts: u64,
}

/// The words for `count` prompts that a move or a restore left out.
#[must_use]
pub fn empty_prompts(count: u64) -> String {
    let prompts = if count == 1 { "prompt" } else { "prompts" };
    format!("{count} {prompts} with no visible text")
}

/// Moves the journal file at `path` to the format of this build, if it has an older format.
/// The caller holds the lock of the file, and `lock` proves it.
///
/// The run checks the hash chain of the old file with no write. It then writes the new journal
/// to `<path>.new`, checks its chain and compares its events with the old ones. It keeps a copy of
/// the old file as `<path>.format-<n>` with the format `<n>` of the old file, and last puts the new
/// file in the place of the journal file with one rename. A failure before that rename leaves the journal file as it was.
///
/// # Errors
///
/// An [`OpenError`] that names the file.
pub fn run(path: &Path, lock: &FileLock) -> Result<Option<Migrated>, OpenError> {
    run_with(path, lock, &migrations())
}

/// [`run`] with the list `migrations`, so that a test can run a wrong one.
fn run_with(
    path: &Path,
    _lock: &FileLock,
    migrations: &Migrations<'_>,
) -> Result<Option<Migrated>, OpenError> {
    let State::Pending { from, to } = state(path)? else {
        // The open of the file refuses each other state that it cannot read.
        return Ok(None);
    };
    let span = tracing::info_span!(
        "journal.migration",
        mu.journal.format.from = from,
        mu.journal.format.to = to,
        otel.status_code = tracing::field::Empty,
    );
    let new = beside(path, ".new");
    let copy = format_copy::copy_path(path, from);
    let part = format_copy::part_path(&copy);
    let (dropped_prompts, not_synced) = span.in_scope(|| {
        let moved = migrate(path, from, &new, &copy, &part, migrations);
        if moved.is_err() {
            span.record("otel.status_code", "ERROR");
            // The next open removes what these calls leave.
            let _ = remove_new(&new);
            let _ = remove(&part);
        }
        moved
    })?;
    // Each notice names a path, so it is outside the span: an event inside a span goes to
    // the collector with that span.
    let removed = if dropped_prompts == 0 {
        String::new()
    } else {
        format!(" the move removed {},", empty_prompts(dropped_prompts))
    };
    tracing::warn!(
        "the journal {} moved from format {from} to format {to},{removed} and the copy of the old file is {}",
        path.display(),
        copy.display()
    );
    if let Some(error) = not_synced {
        tracing::warn!("the moved journal is in place, but its directory did not sync: {error}");
    }
    Ok(Some(Migrated {
        from,
        to,
        dropped_prompts,
    }))
}

/// The steps of [`run_with`] for a file of the format `from`, with the copy `copy` of the old file.
/// Gives the count of the removed prompts. After the new file is in the place of the journal file,
/// an error of the sync of the directory is a value, not a failure.
fn migrate(
    path: &Path,
    from: i64,
    new: &Path,
    copy: &Path,
    part: &Path,
    migrations: &Migrations<'_>,
) -> Result<(u64, Option<OpenError>), OpenError> {
    let sqlite = |at: &Path| {
        let at = at.to_owned();
        move |source| OpenError::Sqlite {
            path: at.clone(),
            source,
        }
    };
    let io = |at: &Path| {
        let at = at.to_owned();
        move |source: io::Error| OpenError::Io {
            path: at.clone(),
            source,
        }
    };
    // The WAL that SQLite makes takes the permissions of the file.
    private(path)?;
    let old = Connection::open_with_flags(path, open_flags()).map_err(sqlite(path))?;
    pragma(&old, path, "locking_mode", "EXCLUSIVE", "exclusive")?;
    // A refused file keeps its bytes: its close copies no WAL into it.
    old.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)
        .map_err(sqlite(path))?;
    file::check_chain(&old, path, from)?;
    let before = file::content_of(&old, path, from)?;
    // A copy of another file refuses the move here, before the WAL goes into the file, so the
    // file and its WAL keep their bytes. A file whose WAL holds frames is not the file of a copy.
    let kept = match fs::symlink_metadata(copy) {
        Ok(_) if wal_is_empty(path)? && same_bytes(path, copy)? => true,
        Ok(_) => {
            return Err(OpenError::Copy {
                path: path.to_owned(),
                copy: copy.to_owned(),
            });
        }
        Err(error) if error.kind() == io::ErrorKind::NotFound => false,
        Err(source) => return Err(io(copy)(source)),
    };
    // The file must hold each page before its copy, so this close copies the WAL into it.
    old.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, false)
        .map_err(sqlite(path))?;
    let busy: i64 = old
        .query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |row| row.get(0))
        .map_err(sqlite(path))?;
    if busy != 0 {
        return Err(OpenError::Leftover {
            path: path.to_owned(),
            file: beside(path, "-wal"),
        });
    }
    old.close().map_err(|(_, source)| sqlite(path)(source))?;
    leftover(path, "-wal")?;

    remove_new(new)?;
    remove(part)?;

    fs::copy(path, new).map_err(io(new))?;
    let mut conn = Connection::open_with_flags(new, open_flags()).map_err(sqlite(new))?;
    pragma(&conn, new, "locking_mode", "EXCLUSIVE", "exclusive")?;
    apply(migrations, &mut conn, path)?;
    file::check_chain(&conn, new, FORMAT)?;
    // The chain proves that the new file agrees with itself, not that it lost no event.
    let after = file::content_of(&conn, new, FORMAT)?;
    let dropped_prompts = file::compare(&before, &after, new)?;
    // The close copies the WAL into the file and removes the WAL.
    conn.close().map_err(|(_, source)| sqlite(new)(source))?;
    leftover(new, "-wal")?;

    if !kept {
        let mut from = File::open(path).map_err(io(path))?;
        let mut to = File::options()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(part)
            .map_err(io(part))?;
        io::copy(&mut from, &mut to).map_err(io(part))?;
        format_copy::sync_and_rename(&to, part, copy)
            .map_err(|step| io(&step.path)(step.source))?;
    }
    fs::rename(new, path).map_err(io(path))?;
    // The journal file has the new format from here on, so a directory that does not sync is
    // no failure of the migration.
    Ok((dropped_prompts, sync_dir(path).err()))
}

/// Whether the `-wal` file of `path` has no byte or does not exist.
fn wal_is_empty(path: &Path) -> Result<bool, OpenError> {
    let wal = beside(path, "-wal");
    match fs::metadata(&wal) {
        Ok(metadata) => Ok(metadata.len() == 0),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(true),
        Err(source) => Err(OpenError::Io { path: wal, source }),
    }
}

/// Whether the plain files `one` and `other` hold the same bytes. A thing at `other` that is
/// not a plain file does not.
fn same_bytes(one: &Path, other: &Path) -> Result<bool, OpenError> {
    let io = |at: &Path| {
        let at = at.to_owned();
        move |source| OpenError::Io {
            path: at.clone(),
            source,
        }
    };
    let metadata = fs::symlink_metadata(other).map_err(io(other))?;
    let size = fs::metadata(one).map_err(io(one))?.len();
    if !metadata.is_file() || metadata.len() != size {
        return Ok(false);
    }
    let mut one_file = io::BufReader::new(File::open(one).map_err(io(one))?);
    let mut other_file = io::BufReader::new(File::open(other).map_err(io(other))?);
    let mut one_block = [0_u8; 8192];
    let mut other_block = [0_u8; 8192];
    loop {
        let read = one_file.read(&mut one_block).map_err(io(one))?;
        if read == 0 {
            return Ok(true);
        }
        other_file
            .read_exact(&mut other_block[..read])
            .map_err(io(other))?;
        if one_block[..read] != other_block[..read] {
            return Ok(false);
        }
    }
}

/// The hook of the migration to the format 2. It gives each world an id, writes each event
/// with the hash of the format 2, and puts the new table in the place of the old one.
fn rekey_rows(tx: &Transaction<'_>) -> HookResult {
    let mut world = tx.prepare("INSERT INTO worlds (key, name) VALUES (?1, ?2)")?;
    copy_rows(tx, (Chain::V1, Chain::V2), "events_2", |event, rekeyed| {
        if rekeyed.fresh {
            world.execute(params![
                &rekeyed.key.to_bytes()[..],
                event.world.to_string()
            ])?;
        }
        Ok(())
    })?;
    drop(world);
    tx.execute_batch(FORMAT_2_END)?;
    Ok(())
}

/// The hook of the migration to the format 5. It writes each event with its metadata and the hash
/// of the format 5, and puts the new table in the place of the old one. Each line that is not a
/// reply and not in `main` alone keeps its old streams in the table beside the events. The name of
/// the rules of each world is empty, as no real one is, so the server judges each line again.
fn take_streams_out(tx: &Transaction<'_>) -> HookResult {
    let mut streams = tx.prepare("INSERT INTO line_streams (seq, streams) VALUES (?1, ?2)")?;
    let moved = copy_rows(tx, (Chain::V2, Chain::V3), "events_5", |event, _| {
        if event.metadata.is_empty() && event.streams != Streams::main() {
            streams.execute(params![sql_seq(event.seq), streams_text(&event.streams)])?;
        }
        Ok(())
    })?;
    drop(streams);
    if moved {
        tx.execute("INSERT INTO stream_rules SELECT key, x'' FROM worlds", [])?;
        tx.execute(
            "INSERT INTO meta (key, value) VALUES ('streams_version', ?1)",
            [Ulid::generate().to_string()],
        )?;
    }
    tx.execute_batch(FORMAT_5_END)?;
    Ok(())
}

/// Copies each event of the file from the table `events` to `table`, from the first chain of
/// `chains` to the second one, gives it to `beside`, and moves the hashes of `meta`. False for a
/// new journal file, which has no `meta` row yet, and no event.
fn copy_rows(
    tx: &Transaction<'_>,
    chains: (Chain, Chain),
    table: &str,
    mut beside: impl FnMut(&Event, &Rekeyed) -> HookResult,
) -> Result<bool, HookError> {
    let bad = |reason: String| HookError::Hook(reason);
    let meta = |key: &str| {
        tx.query_row("SELECT value FROM meta WHERE key = ?1", [key], |row| {
            row.get::<_, rusqlite::types::Value>(0)
        })
        .optional()
    };
    let Some(rusqlite::types::Value::Text(id)) = meta("journal_id")? else {
        return Ok(false);
    };
    let id = Ulid::from_string(&id).map_err(|error| bad(format!("the journal id: {error}")))?;
    let Some(rusqlite::types::Value::Integer(anchor_seq)) = meta("anchor_seq")? else {
        return Err(bad("the meta row anchor_seq does not read".to_owned()));
    };
    let Some(rusqlite::types::Value::Blob(anchor_hash)) = meta("anchor_hash")? else {
        return Err(bad("the meta row anchor_hash does not read".to_owned()));
    };
    let anchor_seq =
        u64::try_from(anchor_seq).map_err(|_| bad(format!("the anchor number {anchor_seq}")))?;
    let mut rekey = Rekey::new(
        chains,
        id,
        Seq(anchor_seq),
        hash_of(&anchor_hash).map_err(bad)?,
    );
    let set = |key: &str, hash: Hash| {
        tx.execute(
            "UPDATE meta SET value = ?1 WHERE key = ?2",
            params![&hash[..], key],
        )
    };
    set("anchor_hash", rekey.hash())?;
    let (from, to) = chains;
    let mut select = tx.prepare(&file::select_stored(from, "ORDER BY e.seq"))?;
    let mut insert = tx.prepare(&file::insert_sql(to, table))?;
    let mut rows = select.query([])?;
    while let Some(row) = rows.next()? {
        let (event, origin, stored) = file::stored_in(from, row)?.map_err(bad)?;
        let rekeyed = rekey
            .next(&event, event.world_id, origin, &stored)
            .map_err(bad)?;
        beside(&event, &rekeyed)?;
        file::insert_event(to, &mut insert, &event, rekeyed.key, origin, &rekeyed.hash)?;
    }
    set("last_hash", rekey.hash())?;
    Ok(true)
}

/// Writes the entry of each line that the file holds into the index, which must be empty. The
/// hook of the migration to the format 3 and [`remove_events`] use it.
fn fill_index(tx: &Connection, chain: Chain) -> HookResult {
    let mut select = tx.prepare(&file::select_stored(chain, "ORDER BY e.seq"))?;
    let mut rows = select.query([])?;
    while let Some(row) = rows.next()? {
        let event = file::event_in(chain, row)?.map_err(|bad| HookError::Hook(bad.to_string()))?;
        file::index_line(tx, &event)?;
    }
    Ok(())
}

/// Removes each prompt of a game with no visible text from the journal of `conn`, `page` events at
/// a time. If one goes, the other events get numbers with no gap and new hashes, and the journal
/// gets a new id, so a client that read the old numbers starts again. The caller holds a
/// transaction, and the file has the chain `chain`. The hook of the migration to the format 4 and
/// the restore of a backup use it. No row of `line_streams` moves, because neither of them has one.
pub(super) fn remove_empty_prompts(conn: &Connection, chain: Chain, page: usize) -> HookResult {
    remove_events(conn, chain, page, is_empty_prompt)
}

/// The steps of [`remove_empty_prompts`] for each event that `gone` names.
pub(super) fn remove_events(
    conn: &Connection,
    chain: Chain,
    page: usize,
    gone: fn(&Event) -> bool,
) -> HookResult {
    let bad = HookError::Hook;
    // A new journal file has no `meta` row yet, and no event.
    if !conn.prepare("SELECT 1 FROM meta")?.exists([])? {
        return Ok(());
    }
    if !holds(conn, chain, gone)? {
        return Ok(());
    }
    let path = conn.path().unwrap_or_default().to_owned();
    let meta = file::read_meta(conn, Path::new(&path)).map_err(|error| bad(error.to_string()))?;
    let id = Ulid::generate();
    let anchor_hash = if meta.anchor_seq == 0 {
        genesis_in(chain, id)
    } else {
        meta.anchor_hash
    };
    let mut select = conn.prepare(&file::select_stored(
        chain,
        "WHERE e.seq > ?1 ORDER BY e.seq LIMIT ?2",
    ))?;
    let mut delete = conn.prepare("DELETE FROM events WHERE seq = ?1")?;
    let mut update = conn.prepare("UPDATE events SET seq = ?1, hash = ?2 WHERE seq = ?3")?;
    let limit = i64::try_from(page).unwrap_or(i64::MAX);
    let mut read = Seq(meta.anchor_seq);
    let mut last = read;
    let mut hash = anchor_hash;
    loop {
        // The rows are in memory before the first change, so no change moves the read.
        let mut events = Vec::new();
        let mut rows = select.query(params![sql_seq(read), limit])?;
        while let Some(row) = rows.next()? {
            let (event, origin, _) = file::stored_in(chain, row)?.map_err(bad)?;
            let key = event
                .world_id
                .ok_or_else(|| bad(format!("event {} has no id of its world", event.seq)))?;
            events.push((event, origin, key));
        }
        drop(rows);
        let Some((end, ..)) = events.last() else {
            break;
        };
        read = end.seq;
        for (mut event, origin, key) in events {
            let old = event.seq;
            if gone(&event) {
                delete.execute([sql_seq(old)])?;
                continue;
            }
            // The new number is at most the old one, and each event before it moved already.
            last = last.next();
            event.seq = last;
            hash = link_in(chain, &hash, &event, key, origin);
            update.execute(params![sql_seq(last), &hash[..], sql_seq(old)])?;
        }
    }
    let mut set = conn.prepare("UPDATE meta SET value = ?2 WHERE key = ?1")?;
    set.execute(params!["journal_id", id.to_string()])?;
    set.execute(params!["anchor_hash", &anchor_hash[..]])?;
    set.execute(params!["last_seq", sql_seq(last)])?;
    set.execute(params!["last_hash", &hash[..]])?;
    // The index holds the old numbers. It stores no text, so it deletes no single entry.
    conn.execute(
        "INSERT INTO line_index (line_index) VALUES ('delete-all')",
        [],
    )?;
    fill_index(conn, chain)
}

/// Whether the journal of `conn` holds an event that `gone` names.
fn holds(conn: &Connection, chain: Chain, gone: fn(&Event) -> bool) -> Result<bool, HookError> {
    let mut select = conn.prepare(&file::select_stored(chain, "ORDER BY e.seq"))?;
    let mut rows = select.query([])?;
    while let Some(row) = rows.next()? {
        let event = file::event_in(chain, row)?.map_err(|bad| HookError::Hook(bad.to_string()))?;
        if gone(&event) {
            return Ok(true);
        }
    }
    Ok(false)
}

/// The move of a hash chain to another encoding, one event at a time. It checks each event against
/// the old chain and computes the new one. The chain of the format 1 names no id of a world, so
/// each world of it gets a new one. The migrations of a journal file and the restore of a backup
/// use it, also for a backup that has the chain of this format.
pub(super) struct Rekey {
    from: Chain,
    to: Chain,
    keys: HashMap<WorldName, Ulid>,
    names: HashMap<Ulid, WorldName>,
    old: Hash,
    new: Hash,
}

/// What [`Rekey::next`] gives for one event.
pub(super) struct Rekeyed {
    /// The id of the world of the event.
    pub key: Ulid,
    /// Whether this event is the first of its world.
    pub fresh: bool,
    /// The hash of the event in the new chain.
    pub hash: Hash,
}

impl Rekey {
    /// The move of the chain of the journal `journal` from the first encoding of `chains` to the
    /// second one. The chain starts after `anchor_seq` with the hash `anchor_hash`. An anchor above
    /// 0 keeps its hash.
    pub(super) fn new(
        (from, to): (Chain, Chain),
        journal: Ulid,
        anchor_seq: Seq,
        anchor_hash: Hash,
    ) -> Self {
        Self {
            from,
            to,
            keys: HashMap::new(),
            names: HashMap::new(),
            old: anchor_hash,
            new: if anchor_seq == Seq(0) {
                genesis_in(to, journal)
            } else {
                anchor_hash
            },
        }
    }

    /// The hash of the new chain at the last event, or at the anchor before the first.
    pub(super) const fn hash(&self) -> Hash {
        self.new
    }

    /// The hash of the old chain at the last event, or at the anchor before the first.
    pub(super) const fn old_hash(&self) -> Hash {
        self.old
    }

    /// The id of the world and the new hash of `event`, whose world has the id `world_id` and whose
    /// hash in the old chain is `stored`.
    ///
    /// # Errors
    ///
    /// The reason that the event does not fit into the old chain.
    pub(super) fn next(
        &mut self,
        event: &Event,
        world_id: Option<Ulid>,
        origin: Origin,
        stored: &Hash,
    ) -> Result<Rekeyed, String> {
        let known = self.keys.get(&event.world).copied();
        let key = match self.from {
            Chain::V1 => known.unwrap_or_else(Ulid::generate),
            Chain::V2 | Chain::V3 => {
                world_id.ok_or_else(|| "the event has no id of its world".to_owned())?
            }
        };
        let old = link_in(self.from, &self.old, event, key, origin);
        if old != *stored {
            return Err(format!(
                "the hash of event {} does not match the chain",
                event.seq
            ));
        }
        match (known, self.names.get(&key)) {
            (Some(known), _) if known != key => {
                return Err(format!("the world {} has two ids", event.world));
            }
            (None, Some(other)) => {
                return Err(format!(
                    "the id {key} names the worlds {other} and {}",
                    event.world
                ));
            }
            (Some(_), _) => {}
            (None, None) => {
                self.keys.insert(event.world.clone(), key);
                self.names.insert(key, event.world.clone());
            }
        }
        self.old = old;
        self.new = link_in(self.to, &self.new, event, key, origin);
        Ok(Rekeyed {
            key,
            fresh: known.is_none(),
            hash: self.new,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;
    use std::time::{Duration, SystemTime};

    use proptest::prelude::*;
    use tempfile::TempDir;

    use super::*;
    use crate::event::NewEvent;
    use crate::event::{EventKind, Source};
    use crate::journal::contract::new_event;
    use crate::journal::file::{Content, compare, content_of, time_ns};
    use crate::journal::{FileJournal, Journal, LineKinds, StoredEvent};
    use crate::metadata::Metadata;
    use mu_config::lock::lock_file;
    use mu_config::stream::StreamName;

    /// What [`format_1`] wrote.
    struct Old {
        _dir: TempDir,
        path: PathBuf,
        id: Ulid,
        events: Vec<Event>,
    }

    /// The events `events` of a file of the format 1, each with the id that its world has in
    /// `journal` after the move of the file.
    fn with_ids(journal: &FileJournal, events: &[Event]) -> Vec<Event> {
        let worlds = journal.worlds().unwrap();
        let id_of = |world: &WorldName| worlds.iter().find(|(_, name)| *name == world);
        events
            .iter()
            .map(|event| Event {
                world_id: id_of(&event.world).map(|(id, _)| *id),
                ..event.clone()
            })
            .collect()
    }

    /// A journal file of the format 1 with one event for each world and text of `events`,
    /// after the anchor `anchor_seq`. The file comes from the first migration alone and from
    /// the hash of the format 1. The events from the index `in_wal` on stay in the `-wal` file.
    fn format_1(anchor_seq: u64, events: &[(&str, &str)], in_wal: usize) -> Old {
        let lines: Vec<_> = events
            .iter()
            .map(|(world, text)| (*world, EventKind::Line, *text))
            .collect();
        format_1_of(anchor_seq, &lines, in_wal)
    }

    /// Names `seq` with `hash` as the last event of a file.
    fn set_last(conn: &Connection, seq: Seq, hash: &Hash) {
        let seq = i64::try_from(seq.0).unwrap();
        for (key, value) in [
            ("last_seq", params![seq]),
            ("last_hash", params![&hash[..]]),
        ] {
            conn.execute(
                &format!("UPDATE meta SET value = ?1 WHERE key = '{key}'"),
                value,
            )
            .unwrap();
        }
    }

    /// The file of [`format_1`] with events of any kind of the game.
    fn format_1_of(anchor_seq: u64, events: &[(&str, EventKind, &str)], in_wal: usize) -> Old {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("j.db");
        let mut conn = Connection::open(&path).unwrap();
        conn.pragma_update(None, "application_id", APPLICATION_ID)
            .unwrap();
        Migrations::new(vec![M::up(FORMAT_1)])
            .to_latest(&mut conn)
            .unwrap();
        let id = Ulid::generate();
        let anchor_hash = if anchor_seq == 0 {
            genesis_in(Chain::V1, id)
        } else {
            [7; 64]
        };
        let anchor = i64::try_from(anchor_seq).unwrap();
        for (key, value) in [
            ("journal_id", rusqlite::types::Value::Text(id.to_string())),
            ("created_ms", rusqlite::types::Value::Integer(1)),
            ("anchor_seq", rusqlite::types::Value::Integer(anchor)),
            (
                "anchor_hash",
                rusqlite::types::Value::Blob(anchor_hash.to_vec()),
            ),
            ("last_seq", rusqlite::types::Value::Integer(anchor)),
            (
                "last_hash",
                rusqlite::types::Value::Blob(anchor_hash.to_vec()),
            ),
        ] {
            conn.execute(
                "INSERT INTO meta (key, value) VALUES (?1, ?2)",
                params![key, value],
            )
            .unwrap();
        }
        conn.pragma_update(None, "journal_mode", "WAL").unwrap();
        let mut hash = anchor_hash;
        let mut written = Vec::new();
        for (index, (world, kind, text)) in events.iter().enumerate() {
            if index == in_wal {
                conn.query_row("PRAGMA wal_checkpoint(TRUNCATE)", [], |_| Ok(()))
                    .unwrap();
                conn.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)
                    .unwrap();
            }
            let new = new_event(world, text);
            let seq = Seq(anchor_seq + 1 + index as u64);
            let event = Event {
                seq,
                id: Ulid::generate(),
                world: new.world,
                world_id: None,
                kind: *kind,
                source: Source::Game,
                text: new.text,
                time: SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000 + seq.0),
                depth: 0,
                metadata: new.metadata,
                streams: new.streams,
                ways: mu_config::Ways::NONE,
            };
            let origin = Origin { journal: id, seq };
            hash = link_in(Chain::V1, &hash, &event, Ulid::nil(), origin);
            conn.execute(
                "INSERT INTO events (seq, id, origin_journal, origin_seq, world, kind, source, \
                 text, time_ns, depth, streams, hash) \
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
                params![
                    i64::try_from(seq.0).unwrap(),
                    &event.id.to_bytes()[..],
                    &id.to_bytes()[..],
                    i64::try_from(seq.0).unwrap(),
                    event.world.to_string(),
                    event.kind.name(),
                    event.source.name(),
                    event.text,
                    time_ns(event.time),
                    0_i64,
                    event.streams.to_wire().join(" "),
                    &hash[..],
                ],
            )
            .unwrap();
            set_last(&conn, seq, &hash);
            written.push(event);
        }
        conn.close().unwrap();
        Old {
            _dir: dir,
            path,
            id,
            events: written,
        }
    }

    const EVENTS: &[(&str, &str)] = &[
        ("alpha/aria", "a1"),
        ("beta/bryn", "b1"),
        ("alpha/aria", "a2"),
        ("beta/bryn", "b2"),
        ("alpha/aria", "a3"),
    ];

    /// The schema of the file at `path`, as SQLite keeps it.
    fn schema(path: &Path) -> Vec<(String, String, Option<String>)> {
        let conn = Connection::open(path).unwrap();
        let mut statement = conn
            .prepare("SELECT type, name, sql FROM sqlite_schema ORDER BY type, name")
            .unwrap();
        statement
            .query_map([], |row| {
                Ok((row.get("type")?, row.get("name")?, row.get("sql")?))
            })
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    fn format_of(path: &Path) -> i64 {
        Connection::open(path)
            .unwrap()
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap()
    }

    #[test]
    fn a_new_file_and_a_migrated_file_have_one_schema() {
        let old = format_1(0, EVENTS, EVENTS.len());
        drop(FileJournal::open(&old.path).unwrap());
        let dir = tempfile::tempdir().unwrap();
        let new = dir.path().join("j.db");
        drop(FileJournal::open(&new).unwrap());
        assert_eq!(schema(&old.path), schema(&new));
        assert_eq!((format_of(&old.path), format_of(&new)), (FORMAT, FORMAT));
        let (_dir, path, ..) = old_file(4, 0, &[line("1")]);
        drop(FileJournal::open(&path).unwrap());
        assert_eq!(schema(&path), schema(&new));
    }

    #[test]
    fn a_migrated_chain_passes_the_check() {
        let old = format_1(0, EVENTS, EVENTS.len());
        let before = fs::read(&old.path).unwrap();
        assert_eq!(
            state(&old.path).unwrap(),
            State::Pending {
                from: 1,
                to: FORMAT
            }
        );
        let journal = FileJournal::open(&old.path).unwrap();
        assert_eq!(journal.journal_id(), old.id);
        assert_eq!(
            journal.read(Seq(1), 100).unwrap().events,
            with_ids(&journal, &old.events)
        );
        let alpha = journal
            .read_world(&"alpha/aria".parse().unwrap(), Seq(1), 100)
            .unwrap();
        assert_eq!(
            alpha.iter().map(|event| event.seq.0).collect::<Vec<_>>(),
            [1, 3, 5]
        );
        assert_eq!(journal.head().unwrap().worlds.len(), 2);
        drop(journal);
        assert_eq!(state(&old.path).unwrap(), State::Current);
        assert_eq!(
            fs::read(format_copy::copy_path(&old.path, 1)).unwrap(),
            before
        );
        // The second open checks the chain again, and migrates nothing.
        assert_eq!(FileJournal::open(&old.path).unwrap().last(), Seq(5));
    }

    #[test]
    fn an_anchor_above_zero_keeps_its_hash() {
        let old = format_1(3, EVENTS, EVENTS.len());
        let journal = FileJournal::open(&old.path).unwrap();
        let head = journal.head().unwrap();
        assert_eq!((head.anchor_seq, head.anchor_hash), (Seq(3), [7; 64]));
        assert_eq!(
            journal.read(Seq(1), 100).unwrap().events,
            with_ids(&journal, &old.events)
        );
        assert_eq!((head.last_seq, journal.last()), (Seq(8), Seq(8)));

        let (_dir, path, _, stored) = old_file(4, 3, &[line("1"), line("2")]);
        let journal = FileJournal::open(&path).unwrap();
        let head = journal.head().unwrap();
        assert_eq!((head.anchor_seq, head.anchor_hash), (Seq(3), [7; 64]));
        let kept: Vec<_> = stored.into_iter().map(|row| row.event).collect();
        assert_eq!(journal.read(Seq(1), 100).unwrap().events, kept);
    }

    #[test]
    fn a_format_1_file_with_a_wal_migrates_each_event() {
        let old = format_1(0, EVENTS, 2);
        let wal = beside(&old.path, "-wal");
        assert!(fs::metadata(&wal).unwrap().len() > 0);
        let journal = FileJournal::open(&old.path).unwrap();
        assert_eq!(
            journal.read(Seq(1), 100).unwrap().events,
            with_ids(&journal, &old.events)
        );
        drop(journal);
        let copy = Connection::open(format_copy::copy_path(&old.path, 1)).unwrap();
        let kept: i64 = copy
            .query_row("SELECT count(*) FROM events", [], |row| row.get(0))
            .unwrap();
        assert_eq!(kept, 5);
    }

    #[test]
    fn a_migration_of_a_changed_event_writes_nothing() {
        let old = format_1(0, EVENTS, EVENTS.len());
        Connection::open(&old.path)
            .unwrap()
            .execute("UPDATE events SET text = 'changed' WHERE seq = 3", [])
            .unwrap();
        let before = fs::read(&old.path).unwrap();
        let error = FileJournal::open(&old.path)
            .err()
            .expect("the open is refused");
        assert!(matches!(error, OpenError::Chain { seq: 3, .. }), "{error}");
        assert_eq!(fs::read(&old.path).unwrap(), before);
        assert!(!format_copy::copy_path(&old.path, 1).exists());
        assert!(!beside(&old.path, ".new").exists());
    }

    #[test]
    fn the_state_of_each_file() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(state(&dir.path().join("none.db")).unwrap(), State::Missing);
        let text = dir.path().join("text.db");
        fs::write(&text, b"not a database").unwrap();
        assert_eq!(state(&text).unwrap(), State::NotAJournal);
        let current = dir.path().join("j.db");
        drop(FileJournal::open(&current).unwrap());
        assert_eq!(state(&current).unwrap(), State::Current);
        let set = |version: i64| {
            Connection::open(&current)
                .unwrap()
                .pragma_update(None, "user_version", version)
                .unwrap();
        };
        set(FORMAT + 1);
        assert_eq!(
            state(&current).unwrap(),
            State::TooNew {
                found: FORMAT + 1,
                supported: FORMAT
            }
        );
        set(0);
        assert_eq!(state(&current).unwrap(), State::NotAJournal);
    }

    /// The keepalive of a game.
    const RESET: &str = "\u{1b}[0m";

    fn event_with(kind: EventKind, source: Source, text: &str) -> NewEvent {
        NewEvent {
            kind,
            source,
            ..new_event("alpha/aria", text)
        }
    }

    fn line(text: &str) -> NewEvent {
        event_with(EventKind::Line, Source::Game, text)
    }

    fn prompt(text: &str) -> NewEvent {
        event_with(EventKind::Prompt, Source::Game, text)
    }

    /// A journal file of the format `format`, which is 2, 3 or 4, with `events` after the anchor
    /// `anchor_seq`, and its stored events. The file comes from the migrations up to its format
    /// and from the chain of the format 2.
    fn old_file(
        format: usize,
        anchor_seq: u64,
        events: &[NewEvent],
    ) -> (TempDir, PathBuf, Ulid, Vec<StoredEvent>) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("j.db");
        let mut conn = Connection::open(&path).unwrap();
        conn.pragma_update(None, "application_id", APPLICATION_ID)
            .unwrap();
        migrations().to_version(&mut conn, format).unwrap();
        let id = Ulid::generate();
        let anchor_hash = if anchor_seq == 0 {
            genesis_in(Chain::V2, id)
        } else {
            [7; 64]
        };
        let mut hash = anchor_hash;
        let mut worlds: HashMap<WorldName, Ulid> = HashMap::new();
        let mut stored = Vec::new();
        for (new, number) in events.iter().zip(anchor_seq + 1..) {
            let key = *worlds.entry(new.world.clone()).or_insert_with(|| {
                let key = Ulid::generate();
                conn.execute(
                    "INSERT INTO worlds (key, name) VALUES (?1, ?2)",
                    params![&key.to_bytes()[..], new.world.to_string()],
                )
                .unwrap();
                key
            });
            let seq = Seq(number);
            let event = Event {
                seq,
                id: Ulid::generate(),
                world: new.world.clone(),
                world_id: Some(key),
                kind: new.kind,
                source: new.source,
                text: new.text.clone(),
                time: SystemTime::UNIX_EPOCH + Duration::from_secs(1_700_000_000 + number),
                depth: new.depth,
                metadata: Metadata::of_old_streams(&new.streams),
                streams: new.streams.clone(),
                ways: mu_config::Ways::NONE,
            };
            let origin = Origin { journal: id, seq };
            hash = link_in(Chain::V2, &hash, &event, key, origin);
            let mut insert = conn
                .prepare(&file::insert_sql(Chain::V2, "events"))
                .unwrap();
            file::insert_event(Chain::V2, &mut insert, &event, key, origin, &hash).unwrap();
            if format > 2 {
                file::index_line(&conn, &event).unwrap();
            }
            stored.push(StoredEvent {
                event,
                origin_journal: id,
                origin_seq: seq,
                hash,
                world_id: Some(key),
            });
        }
        let last = anchor_seq + events.len() as u64;
        for (key, value) in [
            ("journal_id", rusqlite::types::Value::Text(id.to_string())),
            ("created_ms", rusqlite::types::Value::Integer(1)),
            ("anchor_seq", sql_seq(Seq(anchor_seq)).into()),
            ("anchor_hash", anchor_hash.to_vec().into()),
            ("last_seq", sql_seq(Seq(last)).into()),
            ("last_hash", hash.to_vec().into()),
        ] {
            conn.execute(
                "INSERT INTO meta (key, value) VALUES (?1, ?2)",
                params![key, value],
            )
            .unwrap();
        }
        conn.pragma_update(None, "journal_mode", "WAL").unwrap();
        conn.close().unwrap();
        (dir, path, id, stored)
    }

    fn format_3(events: &[NewEvent]) -> (TempDir, PathBuf, Ulid, Vec<StoredEvent>) {
        old_file(3, 0, events)
    }

    /// The number of each entry of the index of the file at `path` that holds `window`.
    fn index_rows(path: &Path, window: &str) -> Vec<i64> {
        Connection::open(path)
            .unwrap()
            .prepare("SELECT rowid FROM line_index WHERE line_index MATCH ?1 ORDER BY rowid")
            .unwrap()
            .query_map([window], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    #[test]
    fn a_move_from_the_format_2_fills_the_index() {
        let events = [
            line("A D\u{1b}[31mRA\u{1b}[0mgon"),
            event_with(EventKind::Input, Source::Player, "look dragon"),
            prompt("dragon>"),
        ];
        let (_dir, path, ..) = old_file(2, 0, &events);
        drop(FileJournal::open(&path).unwrap());
        assert_eq!(index_rows(&path, "dra"), [1, 2]);
    }

    #[test]
    fn the_old_streams_become_rows() {
        let in_streams = |text: &str, names: &[&str]| NewEvent {
            streams: Streams::new(names.iter().map(|name| StreamName::new(name).unwrap())).unwrap(),
            ..line(text)
        };
        let events = [
            line("Bob waves."),
            in_streams("Bob pages: hi", &["pages"]),
            in_streams("Bob says hi", &["main", "talk"]),
            NewEvent {
                streams: Streams::player_names(),
                ..line("Bob")
            },
        ];
        let (_dir, path, _, old) = old_file(4, 0, &events);
        let journal = FileJournal::open(&path).unwrap();
        let read = journal.read(Seq(1), 10).unwrap().events;
        assert_eq!(
            read,
            old.into_iter().map(|row| row.event).collect::<Vec<_>>()
        );
        let metadata: Vec<_> = read.into_iter().map(|event| event.metadata).collect();
        let none = Metadata::default();
        assert_eq!(
            metadata,
            [none.clone(), none.clone(), none, Metadata::player_names()]
        );
        // No fingerprint of real rules is empty, so the server judges each line again.
        let rules = journal
            .stream_rules(&"alpha/aria".parse().unwrap())
            .unwrap();
        assert_eq!(rules.unwrap().as_bytes(), b"");
        drop(journal);
        let rows: Vec<(i64, String)> = Connection::open(&path)
            .unwrap()
            .prepare("SELECT seq, streams FROM line_streams ORDER BY seq")
            .unwrap()
            .query_map([], |row| Ok((row.get("seq")?, row.get("streams")?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap();
        assert_eq!(rows, [(2, "pages".to_owned()), (3, "main talk".to_owned())]);
    }

    /// Moves the file at `path` with `migrations`. Gives the count of the removed prompts.
    fn move_with(path: &Path, migrations: &Migrations<'_>) -> Result<u64, OpenError> {
        let lock = lock_file(&beside(path, ".lock")).unwrap();
        let moved = run_with(path, &lock, migrations)?;
        Ok(moved.expect("a move is pending").dropped_prompts)
    }

    /// A move that holds `page` events in memory at a time.
    fn paged(page: usize) -> Migrations<'static> {
        migrations_with(move |tx: &Transaction<'_>| remove_empty_prompts(tx, Chain::V2, page))
    }

    /// The texts of the journal at `path`, whose open checks the chain.
    fn texts(path: &Path) -> Vec<String> {
        let journal = FileJournal::open(path).unwrap();
        let events = journal.read(Seq(1), 1000).unwrap().events;
        events.into_iter().map(|event| event.text).collect()
    }

    fn content(path: &Path, format: i64) -> Content {
        content_of(&Connection::open(path).unwrap(), path, format).unwrap()
    }

    #[test]
    fn a_new_file_that_lacks_a_line_fails_the_comparison() {
        let events: Vec<_> = ["1", "2", "3", "4", "5"].map(line).into();
        let (_dir, path, ..) = format_3(&events);
        let old = content(&path, 3);
        let conn = Connection::open(&path).unwrap();
        remove_events(&conn, Chain::V2, PAGE, |event| event.text == "3").unwrap();
        drop(conn);
        assert_eq!(texts(&path), ["1", "2", "4", "5"]);
        let error = compare(&old, &content(&path, FORMAT), &path).unwrap_err();
        assert!(matches!(error, OpenError::Migrated { .. }), "{error}");
        assert!(
            error.to_string().contains(&path.display().to_string()),
            "{error}"
        );
    }

    #[test]
    fn each_field_changes_the_content() {
        let (_dir, path, ..) = format_3(&[line("1"), line("2")]);
        drop(FileJournal::open(&path).unwrap());
        let old = content(&path, FORMAT);
        let digest_after = |sql: &str| {
            let conn = Connection::open(&path).unwrap();
            conn.execute_batch(&format!("BEGIN; {sql}")).unwrap();
            let digest = content_of(&conn, &path, FORMAT).unwrap().digest;
            conn.execute_batch("ROLLBACK").unwrap();
            digest
        };
        for sql in [
            "UPDATE events SET id = zeroblob(16) WHERE seq = 1",
            "UPDATE events SET origin_journal = zeroblob(16) WHERE seq = 1",
            "UPDATE events SET origin_seq = 9 WHERE seq = 1",
            "UPDATE worlds SET name = 'beta/bryn'",
            "UPDATE events SET kind = 'echo' WHERE seq = 1",
            "UPDATE events SET source = 'script' WHERE seq = 1",
            "UPDATE events SET text = 'x' WHERE seq = 1",
            "UPDATE events SET time_ns = time_ns + 1 WHERE seq = 1",
            "UPDATE events SET depth = 1 WHERE seq = 1",
            "UPDATE events SET metadata = '{\"x.a\":\"1\"}' WHERE seq = 1",
            // Another order of the two events.
            "UPDATE events SET seq = 3 WHERE seq = 1",
        ] {
            assert_ne!(digest_after(sql), old.digest, "{sql}");
        }
        assert_eq!(
            digest_after("UPDATE events SET seq = seq + 10, hash = zeroblob(64)"),
            old.digest
        );
    }

    #[test]
    fn each_condition_of_the_comparison_refuses() {
        let id = Ulid::generate();
        let clean = Content {
            id,
            anchor: Seq(0),
            empty_prompts: 0,
            kept: 4,
            digest: [1; 64],
        };
        let with_prompts = Content {
            empty_prompts: 3,
            ..clean
        };
        let moved = Content {
            id: Ulid::generate(),
            ..clean
        };
        let new = Path::new("j.db.new");
        assert_eq!(compare(&clean, &clean, new).unwrap(), 0);
        assert_eq!(compare(&with_prompts, &moved, new).unwrap(), 3);
        let one_left = Content {
            empty_prompts: 1,
            ..moved
        };
        let other_anchor = Content {
            anchor: Seq(1),
            ..moved
        };
        let other_count = Content { kept: 3, ..moved };
        let other_digest = Content {
            digest: [2; 64],
            ..moved
        };
        for (case, old, after) in [
            ("an empty prompt stays", &with_prompts, &one_left),
            ("another anchor", &with_prompts, &other_anchor),
            ("another count", &with_prompts, &other_count),
            ("another digest", &with_prompts, &other_digest),
            ("a removal with the old id", &with_prompts, &clean),
            ("a new id with no removal", &clean, &moved),
        ] {
            assert!(
                matches!(compare(old, after, new), Err(OpenError::Migrated { .. })),
                "{case}"
            );
        }
    }

    #[test]
    fn a_move_that_loses_a_line_keeps_the_old_file() {
        let (_dir, path, ..) = format_3(&[line("1"), prompt(RESET), line("3"), line("4")]);
        let before = fs::read(&path).unwrap();
        let wrong = migrations_with(|tx: &Transaction<'_>| {
            remove_events(tx, Chain::V2, PAGE, |event| {
                is_empty_prompt(event) || event.text == "3"
            })
        });
        let error = move_with(&path, &wrong).unwrap_err();
        assert!(matches!(error, OpenError::Migrated { .. }), "{error}");
        assert_eq!(fs::read(&path).unwrap(), before);
        assert!(!format_copy::copy_path(&path, 3).exists());
        assert!(!beside(&path, ".new").exists());
        // The right removal then moves the same file.
        assert_eq!(texts(&path), ["1", "3", "4"]);
    }

    #[test]
    fn a_journal_of_only_empty_prompts_becomes_empty() {
        let (_dir, path, id, _) = format_3(&[prompt(RESET), prompt("  "), prompt("")]);
        let journal = FileJournal::open(&path).unwrap();
        assert_eq!(journal.read(Seq(1), 10).unwrap().events, []);
        assert_eq!(journal.last(), Seq(0));
        assert_ne!(journal.journal_id(), id);
        assert_eq!(journal.append(&line("next")).unwrap().seq, Seq(1));
        drop(journal);
        assert_eq!(texts(&path), ["next"]);
    }

    #[test]
    fn a_journal_of_the_format_1_loses_its_empty_prompts() {
        let events = [
            ("alpha/aria", EventKind::Line, "a1"),
            ("alpha/aria", EventKind::Prompt, RESET),
            ("beta/bryn", EventKind::Line, "b1"),
        ];
        let old = format_1_of(0, &events, events.len());
        let journal = FileJournal::open(&old.path).unwrap();
        let mut last = old.events[2].clone();
        last.seq = Seq(2);
        assert_eq!(
            journal.read(Seq(1), 10).unwrap().events,
            with_ids(&journal, &[old.events[0].clone(), last])
        );
        assert_ne!(journal.journal_id(), old.id);
    }

    #[test]
    fn a_removal_keeps_the_hash_of_an_anchor_above_zero() {
        let events = [
            ("alpha/aria", EventKind::Line, "a1"),
            ("alpha/aria", EventKind::Prompt, RESET),
            ("alpha/aria", EventKind::Line, "a2"),
        ];
        let old = format_1_of(3, &events, events.len());
        let journal = FileJournal::open(&old.path).unwrap();
        let head = journal.head().unwrap();
        assert_eq!((head.anchor_seq, head.anchor_hash), (Seq(3), [7; 64]));
        assert_ne!(head.journal_id, old.id);
        let kept = journal.stored(Seq(1), 10).unwrap();
        let numbers: Vec<_> = kept
            .iter()
            .map(|row| (row.event.seq.0, row.origin_seq.0, row.event.text.as_str()))
            .collect();
        assert_eq!(numbers, [(4, 4, "a1"), (5, 6, "a2")]);
    }

    #[test]
    fn a_removal_at_the_edges_of_a_page() {
        const FOUR: usize = 4;
        // `.` is an empty prompt, and each other character is a line.
        for events in ["a.b", "a.bc", "a.bcd", "abc.", "abc..d", "abcd.ef.", "...."] {
            let written: Vec<_> = events
                .chars()
                .map(|char| match char {
                    '.' => prompt(RESET),
                    text => line(&text.to_string()),
                })
                .collect();
            let (_dir, path, ..) = format_3(&written);
            move_with(&path, &paged(FOUR)).unwrap();
            assert_eq!(texts(&path).concat(), events.replace('.', ""), "{events}");
        }
    }

    #[test]
    fn the_words_of_the_count() {
        assert_eq!(empty_prompts(1), "1 prompt with no visible text");
        assert_eq!(empty_prompts(2), "2 prompts with no visible text");
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(32))]

        #[test]
        fn any_mix_of_events_moves_whole(
            events in prop::collection::vec(
                (
                    prop::sample::select(vec!["alpha/aria", "beta/bryn"]),
                    prop::sample::select(EventKind::ALL.to_vec()),
                    prop::sample::select(vec![Source::Game, Source::Player, Source::Script]),
                    // A text, and whether the screen shows a character of it.
                    prop::sample::select(vec![
                        ("", false),
                        ("  ", false),
                        (RESET, false),
                        ("Welcome, aria.", true),
                    ]),
                ),
                0..14,
            ),
            page in 1_usize..=4,
        ) {
            let written: Vec<_> = events
                .iter()
                .map(|(world, kind, source, (text, _))| NewEvent {
                    world: world.parse().unwrap(),
                    ..event_with(*kind, *source, text)
                })
                .collect();
            let (_dir, path, id, old) = format_3(&written);
            // The rule, written again here: it does not call the rule of the move.
            let kept: Vec<_> = old
                .iter()
                .zip(&events)
                .filter(|(_, (_, kind, source, (_, visible)))| {
                    *kind != EventKind::Prompt || *source != Source::Game || *visible
                })
                .zip(1..)
                .map(|((row, _), seq)| {
                    let event = Event { seq: Seq(seq), ..row.event.clone() };
                    (event, row.origin_journal, row.origin_seq, row.world_id)
                })
                .collect();
            let dropped = move_with(&path, &paged(page)).unwrap();
            prop_assert_eq!(dropped, (old.len() - kept.len()) as u64);

            // The open checks the chain.
            let journal = FileJournal::open(&path).unwrap();
            let moved: Vec<_> = journal
                .stored(Seq(1), 1000)
                .unwrap()
                .into_iter()
                .map(|row| (row.event, row.origin_journal, row.origin_seq, row.world_id))
                .collect();
            prop_assert_eq!(&moved, &kept);
            prop_assert_eq!(journal.journal_id() == id, dropped == 0);
            drop(journal);

            let found = index_rows(&path, "wel");
            let lines: Vec<i64> = kept
                .iter()
                .filter(|(event, ..)| LineKinds::BOTH.holds(event) && !event.text.trim().is_empty())
                .filter(|(event, ..)| event.text != RESET)
                .map(|(event, ..)| sql_seq(event.seq))
                .collect();
            prop_assert_eq!(found, lines);
        }
    }
}
