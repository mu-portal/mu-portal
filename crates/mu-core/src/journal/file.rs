//! The journal in one SQLite file, with a SHA3-512 hash chain over its events.

use std::collections::{BTreeMap, HashMap};
use std::error::Error;
use std::fs::{self, File, Permissions};
use std::io;
use std::os::unix::fs::{OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use mu_config::ansi::{has_visible_text, plain};
use mu_config::matching::{Query, fold};
use mu_config::stream::{StreamName, Streams};
use rusqlite::OptionalExtension as _;
use rusqlite::config::DbConfig;
use rusqlite::{Connection, OpenFlags, Row, Statement, params};
use rusqlite_migration::{HookError, HookResult};
use sha3::{Digest as _, Sha3_512};
use thiserror::Error;
use tokio::sync::broadcast;
use ulid::Ulid;

use super::migrate::{self, Rekey, State};
use super::{
    Chain, DEFAULT_CAPACITY, Fingerprint, Head, Journal, JournalError, LineKinds, Opened, Page,
    Restore, RestoreError, Restored, SearchPage, SearchRequest, SearchRun, SearchStart,
    StoredEvent, StreamVersions, StreamsChange, by_id,
};
use crate::event::{Event, EventKind, NewEvent, Seq, Source};
use crate::metadata::Metadata;
use crate::world_name::WorldName;
use mu_config::lock::{FileLock, LockError, lock_file};

/// The `application_id` of a journal file: the bytes `mujl`.
pub const APPLICATION_ID: i64 = 0x6d75_6a6c;

/// The format of a journal file, as its `user_version`.
pub const FORMAT: i64 = 5;

/// The text at the start of the genesis hash.
pub const GENESIS_TAG: &[u8] = b"mu-journal-v3";

/// The text at the start of the genesis hash of the formats 2 to 4.
const GENESIS_TAG_V2: &[u8] = b"mu-journal-v2";

/// The text at the start of the genesis hash of the format 1.
const GENESIS_TAG_V1: &[u8] = b"mu-journal-v1";

/// A SHA3-512 hash.
pub type Hash = [u8; 64];

/// The most windows of 3 characters in one statement of the index.
const WINDOWS: usize = 32;

/// The columns of an event in a read of [`TABLES`]. The world is its current name, and
/// `world_key` is its id. Each column but `metadata` has the name that [`SELECT_V1`] gives it. The
/// column `streams` is null for an event that has only `main`, and for a reply, whose metadata gives
/// its streams.
const COLUMNS: &str = "e.seq AS seq, e.id AS id, w.name AS world, e.kind AS kind, \
    e.source AS source, e.text AS text, e.time_ns AS time_ns, e.depth AS depth, \
    e.metadata AS metadata, s.streams AS streams, e.world_key AS world_key";

/// The events with the name of their world and the row of their streams.
const TABLES: &str =
    "events e JOIN worlds w ON w.key = e.world_key LEFT JOIN line_streams s ON s.seq = e.seq";

/// Each event of a file of the format 1 with its origin and its hash, in order. A world of
/// the format 1 has no id, so `world_key` is null.
const SELECT_V1: &str = "SELECT seq, id, world, kind, source, text, time_ns, depth, \
    streams, NULL AS world_key, origin_journal, origin_seq, hash FROM events ORDER BY seq";

/// The origin and the hash of an event, after [`COLUMNS`] in a statement.
const STORED: &str =
    "e.origin_journal AS origin_journal, e.origin_seq AS origin_seq, e.hash AS hash";

/// The statement that reads each event of a file with the chain `chain`, in order, with its
/// origin, its hash and the id of its world. `range` limits the events of a chain after the
/// first one, whose table is `e`. The outer join keeps an event whose id has no row in `worlds`,
/// so a check names it.
pub(super) fn select_stored(chain: Chain, range: &str) -> String {
    let world = "LEFT JOIN worlds w ON w.key = e.world_key";
    match chain {
        Chain::V1 => SELECT_V1.to_owned(),
        Chain::V2 => format!(
            "SELECT e.seq AS seq, e.id AS id, w.name AS world, e.kind AS kind, \
             e.source AS source, e.text AS text, e.time_ns AS time_ns, e.depth AS depth, \
             e.streams AS streams, e.world_key AS world_key, {STORED} \
             FROM events e {world} {range}"
        ),
        Chain::V3 => format!(
            "SELECT {COLUMNS}, {STORED} FROM events e {world} \
             LEFT JOIN line_streams s ON s.seq = e.seq {range}"
        ),
    }
}

/// A journal file that cannot open. Each error names the file.
#[derive(Debug, Error)]
pub enum OpenError {
    /// Another open file holds the lock of the journal file.
    #[error("another server uses the journal {}", .0.display())]
    Held(PathBuf),
    /// A file operation failed.
    #[error("{}: {source}", path.display())]
    Io {
        /// The path of the failed operation.
        path: PathBuf,
        /// The error.
        source: io::Error,
    },
    /// SQLite refused the file or a statement.
    #[error("{}: {source}", path.display())]
    Sqlite {
        /// The journal file.
        path: PathBuf,
        /// The error.
        source: rusqlite::Error,
    },
    /// The path is a symbolic link.
    #[error("{} is a symbolic link: give the path of the file itself", .0.display())]
    Link(PathBuf),
    /// The path is a directory or another thing that is not a plain file.
    #[error("{} is not a file", .0.display())]
    NotAFile(PathBuf),
    /// A file of SQLite lies next to a journal file that holds no journal, or next to any
    /// journal file as a rollback journal. SQLite would copy its pages into the journal.
    #[error("{} lies next to the journal {}: move it away", file.display(), path.display())]
    Leftover {
        /// The journal file.
        path: PathBuf,
        /// The file next to it.
        file: PathBuf,
    },
    /// The file is a database of another application.
    #[error("{} is not a mu journal", .0.display())]
    NotAJournal(PathBuf),
    /// The file has a format that this build does not read.
    #[error("{} has the journal format {found}, and this build reads format {FORMAT}", path.display())]
    Format {
        /// The journal file.
        path: PathBuf,
        /// The format of the file.
        found: i64,
    },
    /// SQLite kept another mode than the journal needs.
    #[error("{}: SQLite keeps the {pragma} {found}, and the journal needs {wanted}", path.display())]
    Mode {
        /// The journal file.
        path: PathBuf,
        /// The pragma.
        pragma: &'static str,
        /// The mode that SQLite kept.
        found: String,
        /// The mode that the journal needs.
        wanted: &'static str,
    },
    /// A row of the table `meta` is missing or does not read.
    #[error("{}: the meta row {key} {reason}", path.display())]
    Meta {
        /// The journal file.
        path: PathBuf,
        /// The key of the row.
        key: &'static str,
        /// What is wrong with the row.
        reason: String,
    },
    /// A row of the table `events`, or its row of the table `line_streams`, does not read.
    #[error("{}: event {seq} does not read as an event: {reason}", path.display())]
    BadEvent {
        /// The journal file.
        path: PathBuf,
        /// The number that the row holds in the chain.
        seq: u64,
        /// What is wrong with the row.
        reason: String,
    },
    /// A migration of the schema failed. The journal file is as it was.
    #[error(
        "{}: the journal cannot get the schema of format {FORMAT}: {reason}",
        path.display()
    )]
    Migration {
        /// The journal file.
        path: PathBuf,
        /// The error of the migration library, with no SQL text.
        reason: String,
    },
    /// The new file of a migration or of a restore does not hold each event that it must keep, or
    /// it holds a prompt with no visible text, a wrong anchor or a wrong journal id.
    #[error("{}: the new journal does not match its source: {reason}", path.display())]
    Migrated {
        /// The new file.
        path: PathBuf,
        /// What differs.
        reason: String,
    },
    /// A copy of another journal file lies where a migration keeps its copy.
    #[error(
        "{} is not a copy of the journal {}: move it away, and start the server again",
        copy.display(),
        path.display()
    )]
    Copy {
        /// The journal file.
        path: PathBuf,
        /// The file at the place of the copy.
        copy: PathBuf,
    },
    /// A row of the table `worlds` does not read.
    #[error("{}: a row of the table worlds does not read: {reason}", path.display())]
    World {
        /// The file.
        path: PathBuf,
        /// What does not read.
        reason: String,
    },
    /// The hash chain of the file breaks.
    #[error("{}: the hash chain breaks at event {seq}", path.display())]
    Chain {
        /// The journal file.
        path: PathBuf,
        /// The first event that does not match.
        seq: u64,
    },
}

/// A row that does not read as an event.
#[derive(Debug, Error)]
#[error("event {seq} does not read as an event: {reason}")]
pub(super) struct BadRow {
    seq: i64,
    reason: String,
}

/// An error of a journal file after its open, with the path of the file.
#[derive(Debug, Error)]
#[error("{}: {source}", path.display())]
struct AtFile {
    path: PathBuf,
    source: Box<dyn Error + Send + Sync>,
}

/// The error `error` of the journal file at `path`.
fn at_file(path: &Path) -> impl Fn(Box<dyn Error + Send + Sync>) -> JournalError + '_ {
    move |source| {
        JournalError::Failed(Box::new(AtFile {
            path: path.to_owned(),
            source,
        }))
    }
}

/// `path` with `suffix` after its last character.
pub(super) fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// The genesis hash of the journal `id`: SHA3-512 of [`GENESIS_TAG`], a zero byte and the 16
/// bytes of the id.
#[must_use]
pub fn genesis(id: Ulid) -> Hash {
    genesis_with(GENESIS_TAG, id)
}

/// The genesis hash of the journal `id` in the chain `chain`.
pub(super) fn genesis_in(chain: Chain, id: Ulid) -> Hash {
    match chain {
        Chain::V1 => genesis_with(GENESIS_TAG_V1, id),
        Chain::V2 => genesis_with(GENESIS_TAG_V2, id),
        Chain::V3 => genesis(id),
    }
}

fn genesis_with(tag: &[u8], id: Ulid) -> Hash {
    let mut hasher = Sha3_512::new();
    hasher.update(tag);
    hasher.update([0]);
    hasher.update(id.to_bytes());
    hasher.finalize().into()
}

/// Where an event was first recorded: a journal and the number of the event in it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Origin {
    pub(super) journal: Ulid,
    pub(super) seq: Seq,
}

fn number(hasher: &mut Sha3_512, value: u64) {
    hasher.update(value.to_be_bytes());
}

fn bytes(hasher: &mut Sha3_512, value: &[u8]) {
    number(hasher, value.len() as u64);
    hasher.update(value);
}

/// The hash of `event` of the world with the id `key` and with the origin `origin`, after
/// the hash `previous`. The hash covers the id of the world, and not its name. It covers the
/// metadata of the event, and not its streams.
pub(super) fn link(previous: &Hash, event: &Event, key: Ulid, origin: Origin) -> Hash {
    link_in(Chain::V3, previous, event, key, origin)
}

/// The hash of `event` in the chain `chain`. The chain of the format 1 covers the name of the
/// world and not its id `key`, and each chain before the format 5 covers the streams.
pub(super) fn link_in(
    chain: Chain,
    previous: &Hash,
    event: &Event,
    key: Ulid,
    origin: Origin,
) -> Hash {
    let mut hasher = Sha3_512::new();
    hasher.update(previous);
    number(&mut hasher, event.seq.0);
    event_fields(&mut hasher, event, origin, |hasher| match chain {
        Chain::V1 => bytes(hasher, event.world.to_string().as_bytes()),
        Chain::V2 | Chain::V3 => hasher.update(key.to_bytes()),
    });
    match chain {
        Chain::V1 | Chain::V2 => {
            let names = event.streams.names();
            number(&mut hasher, names.len() as u64);
            for name in names {
                bytes(&mut hasher, name.as_str().as_bytes());
            }
        }
        Chain::V3 => hasher.update(event.metadata.hashed()),
    }
    hasher.finalize().into()
}

/// Adds the fields of `event` that each format stores to `hasher`, but not its number, with
/// `world` in the place of its world.
fn event_fields(
    hasher: &mut Sha3_512,
    event: &Event,
    origin: Origin,
    world: impl FnOnce(&mut Sha3_512),
) {
    hasher.update(event.id.to_bytes());
    hasher.update(origin.journal.to_bytes());
    number(hasher, origin.seq.0);
    world(hasher);
    bytes(hasher, event.kind.name().as_bytes());
    bytes(hasher, event.source.name().as_bytes());
    bytes(hasher, event.text.as_bytes());
    hasher.update(time_ns(event.time).to_be_bytes());
    number(hasher, u64::from(event.depth));
}

/// Nanoseconds since the Unix epoch, negative before it, saturated at the bounds of `i64`.
#[must_use]
pub fn time_ns(time: SystemTime) -> i64 {
    match time.duration_since(SystemTime::UNIX_EPOCH) {
        Ok(after) => i64::try_from(after.as_nanos()).unwrap_or(i64::MAX),
        Err(before) => i64::try_from(before.duration().as_nanos()).map_or(i64::MIN, |ns| -ns),
    }
}

/// The time `ns` nanoseconds after the Unix epoch, before it for a negative `ns`.
#[must_use]
pub fn time_of(ns: i64) -> SystemTime {
    let span = Duration::from_nanos(ns.unsigned_abs());
    if ns >= 0 {
        SystemTime::UNIX_EPOCH + span
    } else {
        SystemTime::UNIX_EPOCH - span
    }
}

pub(super) fn sql_seq(seq: Seq) -> i64 {
    i64::try_from(seq.0).unwrap_or(i64::MAX)
}

pub(super) fn hash_of(value: &[u8]) -> Result<Hash, String> {
    value
        .try_into()
        .map_err(|_| format!("a hash has {} bytes", value.len()))
}

pub(super) fn ulid_of(value: &[u8]) -> Result<Ulid, String> {
    let bytes: [u8; 16] = value
        .try_into()
        .map_err(|_| format!("an id has {} bytes", value.len()))?;
    Ok(Ulid::from_bytes(bytes))
}

/// Reads one event from a row of [`COLUMNS`].
fn event_of(row: &Row<'_>) -> rusqlite::Result<Result<Event, BadRow>> {
    event_in(Chain::V3, row)
}

/// Reads one event from a row of a file with the chain `chain`. A world that is null is an id
/// with no row in the table `worlds`. The id of the world is the column `world_key`, and a null
/// there gives an event with no id of its world. An event of a file before the format 5 has its
/// stored streams and the metadata that they give.
pub(super) fn event_in(chain: Chain, row: &Row<'_>) -> rusqlite::Result<Result<Event, BadRow>> {
    let seq: i64 = row.get("seq")?;
    let id: Vec<u8> = row.get("id")?;
    let Some(world) = row.get::<_, Option<String>>("world")? else {
        return Ok(Err(BadRow {
            seq,
            reason: "the id of its world has no row in the table worlds".to_owned(),
        }));
    };
    let kind: String = row.get("kind")?;
    let source: String = row.get("source")?;
    let text: String = row.get("text")?;
    let time: i64 = row.get("time_ns")?;
    let depth: i64 = row.get("depth")?;
    let streams: Option<String> = row.get("streams")?;
    let metadata: Option<String> = match chain {
        Chain::V1 | Chain::V2 => None,
        Chain::V3 => row.get("metadata")?,
    };
    let key: Option<Vec<u8>> = row.get("world_key")?;
    Ok(build(
        seq,
        &id,
        &world,
        key.as_deref(),
        &kind,
        &source,
        text,
        time,
        depth,
        streams.as_deref(),
        chain,
        metadata.as_deref(),
    )
    .map_err(|reason| BadRow { seq, reason }))
}

/// Reads one event with its origin and its hash, from a row that holds them in the columns
/// `origin_journal`, `origin_seq` and `hash` next to the columns of the event.
pub(super) fn stored_in(
    chain: Chain,
    row: &Row<'_>,
) -> rusqlite::Result<Result<(Event, Origin, Hash), String>> {
    let event = match event_in(chain, row)? {
        Ok(event) => event,
        Err(bad) => return Ok(Err(bad.reason)),
    };
    let origin_journal: Vec<u8> = row.get("origin_journal")?;
    let origin_seq: i64 = row.get("origin_seq")?;
    let hash: Vec<u8> = row.get("hash")?;
    let origin = match (ulid_of(&origin_journal), u64::try_from(origin_seq)) {
        (Ok(journal), Ok(seq)) => Origin {
            journal,
            seq: Seq(seq),
        },
        (Err(reason), _) => return Ok(Err(format!("the origin: {reason}"))),
        (_, Err(_)) => return Ok(Err(format!("the origin number {origin_seq}"))),
    };
    Ok(hash_of(&hash).map(|hash| (event, origin, hash)))
}

/// Writes the entry of `event` into the index, if the event is a line. The entry is the text of
/// the line as `plain` gives it, in lowercase, under the number of the event. Each path that
/// writes an event into a journal file with an index calls this in the transaction of the event.
/// The file stores what `fold` and `plain` give, so a change of one of them, or of the kinds of
/// line that get an entry, needs a new format of the journal whose move builds the index again.
pub(super) fn index_line(tx: &Connection, event: &Event) -> rusqlite::Result<()> {
    if LineKinds::BOTH.holds(event) {
        tx.prepare_cached("INSERT INTO line_index (rowid, text) VALUES (?1, ?2)")?
            .execute(params![sql_seq(event.seq), fold(&plain(&event.text))])?;
    }
    Ok(())
}

/// The expression of the index for `query`: the windows of 3 characters of each word in
/// lowercase, each one time, at most [`WINDOWS`] of them, and none if no word has a window. A
/// line that matches `query` holds each window, so the expression never leaves out a line that
/// matches.
fn index_expression(query: &Query) -> Option<String> {
    let mut windows: Vec<String> = Vec::new();
    for piece in query.pieces() {
        let chars: Vec<char> = piece.chars().collect();
        for window in chars.windows(3) {
            // The index skips the character NUL in a text, and an expression ends at it.
            if window.contains(&'\0') {
                continue;
            }
            let window: String = window.iter().collect();
            let quoted = format!("\"{}\"", window.replace('"', "\"\""));
            if windows.len() < WINDOWS && !windows.contains(&quoted) {
                windows.push(quoted);
            }
        }
    }
    (!windows.is_empty()).then(|| windows.join(" AND "))
}

/// The bound, the comparison and the order of a read from `start`.
const fn direction(start: SearchStart) -> (Seq, &'static str, &'static str) {
    match start {
        SearchStart::Newest => (Seq(u64::MAX), "<", "DESC"),
        SearchStart::Before(seq) => (seq, "<", "DESC"),
        SearchStart::After(seq) => (seq, ">", "ASC"),
    }
}

/// The statement that inserts one event into `table` of a file with the chain `chain`, which has
/// an id for each world.
pub(super) fn insert_sql(chain: Chain, table: &str) -> String {
    let last = match chain {
        Chain::V1 | Chain::V2 => "streams",
        Chain::V3 => "metadata",
    };
    format!(
        "INSERT INTO {table} (seq, id, origin_journal, origin_seq, world_key, kind, source, text, \
         time_ns, depth, {last}, hash) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)"
    )
}

/// The names of `streams` as a file stores them.
pub(super) fn streams_text(streams: &Streams) -> String {
    streams.to_wire().join(" ")
}

/// The metadata of an event as a file stores it: a JSON object, or null with no key.
fn metadata_text(metadata: &Metadata) -> rusqlite::Result<Option<String>> {
    if metadata.is_empty() {
        return Ok(None);
    }
    serde_json::to_string(metadata)
        .map(Some)
        .map_err(|error| rusqlite::Error::ToSqlConversionFailure(error.into()))
}

/// Inserts `event` of the world with the id `key` through the statement that [`insert_sql`]
/// gives for `chain`.
pub(super) fn insert_event(
    chain: Chain,
    insert: &mut Statement<'_>,
    event: &Event,
    key: Ulid,
    origin: Origin,
    hash: &Hash,
) -> rusqlite::Result<()> {
    let last = match chain {
        Chain::V1 | Chain::V2 => Some(streams_text(&event.streams)),
        Chain::V3 => metadata_text(&event.metadata)?,
    };
    insert.execute(params![
        sql_seq(event.seq),
        &event.id.to_bytes()[..],
        &origin.journal.to_bytes()[..],
        sql_seq(origin.seq),
        &key.to_bytes()[..],
        event.kind.name(),
        event.source.name(),
        event.text,
        time_ns(event.time),
        i64::from(event.depth),
        last,
        &hash[..],
    ])?;
    Ok(())
}

#[expect(
    clippy::too_many_arguments,
    reason = "one argument for each column of an event row"
)]
fn build(
    seq: i64,
    id: &[u8],
    world: &str,
    key: Option<&[u8]>,
    kind: &str,
    source: &str,
    text: String,
    time: i64,
    depth: i64,
    streams: Option<&str>,
    chain: Chain,
    metadata: Option<&str>,
) -> Result<Event, String> {
    let kept = match streams {
        None => Streams::main(),
        Some(names) => names
            .split(' ')
            .map(StreamName::stored)
            .collect::<Result<Vec<_>, _>>()
            .map_err(str::to_owned)
            .and_then(Streams::new)
            .map_err(|error| match chain {
                Chain::V1 | Chain::V2 => format!("its streams: {error}"),
                // The event can be good, because the chain does not cover this table.
                Chain::V3 => format!("its row of the table line_streams: {error}"),
            })?,
    };
    let metadata = match (chain, metadata) {
        // A file before the format 5 has no column for the metadata.
        (Chain::V1 | Chain::V2, _) => Metadata::of_old_streams(&kept),
        (Chain::V3, None) => Metadata::default(),
        (Chain::V3, Some(text)) => {
            serde_json::from_str(text).map_err(|error| format!("the metadata: {error}"))?
        }
    };
    Ok(Event {
        seq: Seq(u64::try_from(seq).map_err(|_| format!("the number {seq}"))?),
        id: ulid_of(id)?,
        world: world
            .parse::<WorldName>()
            .map_err(|error| error.to_string())?,
        world_id: key
            .map(ulid_of)
            .transpose()
            .map_err(|reason| format!("the id of its world: {reason}"))?,
        kind: EventKind::from_name(kind).ok_or_else(|| format!("the kind {kind}"))?,
        source: Source::from_name(source).ok_or_else(|| format!("the source {source}"))?,
        text,
        time: time_of(time),
        depth: u8::try_from(depth).map_err(|_| format!("the depth {depth}"))?,
        streams: metadata.streams(kept),
        metadata,
        ways: mu_config::Ways::NONE,
    })
}

struct Inner {
    conn: Connection,
    /// The id of the journal. A restore changes it.
    id: Ulid,
    live: broadcast::Sender<Event>,
    ids: ulid::Generator,
    /// The oldest number in the file, or 0 with no event.
    first: Seq,
    last: Seq,
    last_hash: Hash,
    last_id: Option<Ulid>,
    /// The id of each world that has a row in the table `worlds`, by its current name.
    worlds: HashMap<WorldName, Ulid>,
    /// The last number of the latest restore, or none with no restore.
    restored_last: Option<Seq>,
    /// The version of the streams.
    streams_version: Ulid,
}

impl Inner {
    /// A new id after the last id of the file, also when the clock went back.
    fn next_id(&mut self, time: SystemTime) -> Ulid {
        let id = match self.ids.generate_from_datetime(time) {
            Ok(id) => id,
            Err(overflow) => overflow.commit_overflow_increment(),
        };
        match self.last_id {
            // The last id of its millisecond moves on to the next millisecond.
            Some(last) if id <= last => last
                .increment()
                .unwrap_or_else(|_| Ulid::from_parts(last.timestamp_ms() + 1, 0)),
            _ => id,
        }
    }

    fn rows(
        &self,
        path: &Path,
        sql: &str,
        params: impl rusqlite::Params,
    ) -> Result<Vec<Event>, JournalError> {
        let failed = at_file(path);
        let mut statement = self
            .conn
            .prepare_cached(sql)
            .map_err(|error| failed(error.into()))?;
        let rows = statement
            .query_map(params, event_of)
            .map_err(|error| failed(error.into()))?;
        let mut events = Vec::new();
        for row in rows {
            let event = row
                .map_err(|error| failed(error.into()))?
                .map_err(|error| failed(error.into()))?;
            events.push(event);
        }
        Ok(events)
    }

    fn from(&self, path: &Path, from: Seq, limit: usize) -> Result<Vec<Event>, JournalError> {
        let sql =
            format!("SELECT {COLUMNS} FROM {TABLES} WHERE e.seq >= ?1 ORDER BY e.seq LIMIT ?2");
        self.rows(
            path,
            &sql,
            params![sql_seq(from.max(self.first)), limit_of(limit)],
        )
    }

    /// Gives `run` the rows of the world with the id `key`, or of each world, from `start`
    /// in its direction, while `run` is open. True if the rows ran out.
    fn read_in_steps(
        &self,
        path: &Path,
        key: Option<Ulid>,
        start: SearchStart,
        run: &mut SearchRun<'_>,
    ) -> Result<bool, JournalError> {
        let (bound, range, order) = direction(start);
        let world = if key.is_some() {
            "e.world_key = ?3 AND "
        } else {
            ""
        };
        let sql = format!(
            "SELECT {COLUMNS} FROM {TABLES} WHERE {world}e.seq {range} ?1 \
             ORDER BY e.seq {order} LIMIT ?2"
        );
        let bound = sql_seq(bound);
        let step = limit_of(run.step());
        let key = key.map(|key| key.to_bytes());
        match &key {
            Some(key) => self.examine(path, &sql, params![bound, step, &key[..]], run),
            None => self.examine(path, &sql, params![bound, step], run),
        }
    }

    /// Gives `run` the lines that the index holds for `expression`, of each world, from `start`
    /// in its direction, while `run` is open. True if the lines ran out.
    fn read_index(
        &self,
        path: &Path,
        expression: &str,
        start: SearchStart,
        run: &mut SearchRun<'_>,
    ) -> Result<bool, JournalError> {
        let (bound, range, order) = direction(start);
        let sql = format!(
            "SELECT {COLUMNS} FROM line_index i JOIN events e ON e.seq = i.rowid \
             JOIN worlds w ON w.key = e.world_key LEFT JOIN line_streams s ON s.seq = e.seq \
             WHERE line_index MATCH ?1 AND i.rowid {range} ?2 ORDER BY i.rowid {order} LIMIT ?3"
        );
        self.examine(
            path,
            &sql,
            params![expression, sql_seq(bound), limit_of(run.step())],
            run,
        )
    }

    /// Gives `run` the rows of the statement `sql`, in its order, while `run` is open. True
    /// if the rows ran out.
    fn examine(
        &self,
        path: &Path,
        sql: &str,
        params: impl rusqlite::Params,
        run: &mut SearchRun<'_>,
    ) -> Result<bool, JournalError> {
        let failed = at_file(path);
        let mut statement = self
            .conn
            .prepare_cached(sql)
            .map_err(|error| failed(error.into()))?;
        let mut rows = statement
            .query_map(params, event_of)
            .map_err(|error| failed(error.into()))?;
        while run.open() {
            let Some(row) = rows.next() else {
                return Ok(true);
            };
            let event = row
                .map_err(|error| failed(error.into()))?
                .map_err(|error| failed(error.into()))?;
            if run.examine(&event) {
                run.keep(event);
            }
        }
        Ok(false)
    }

    /// Inserts `event` and moves the end of the chain to it. A world with no id yet gets the
    /// row `fresh` first.
    fn insert(
        tx: &Connection,
        event: &Event,
        key: Ulid,
        fresh: bool,
        origin: Origin,
        hash: &Hash,
    ) -> rusqlite::Result<()> {
        if fresh {
            tx.prepare_cached("INSERT INTO worlds (key, name) VALUES (?1, ?2)")?
                .execute(params![&key.to_bytes()[..], event.world.to_string()])?;
        }
        let mut insert = tx.prepare_cached(&insert_sql(Chain::V3, "events"))?;
        insert_event(Chain::V3, &mut insert, event, key, origin, hash)?;
        drop(insert);
        index_line(tx, event)?;
        tx.prepare_cached("UPDATE meta SET value = ?1 WHERE key = 'last_seq'")?
            .execute(params![sql_seq(event.seq)])?;
        tx.prepare_cached("UPDATE meta SET value = ?1 WHERE key = 'last_hash'")?
            .execute(params![&hash[..]])?;
        Ok(())
    }
}

/// Stores `streams` as the streams of the event `seq`, whose metadata is `metadata`. Only streams
/// that the metadata does not give and that are not `main` alone have a row.
fn store_streams(
    tx: &Connection,
    seq: Seq,
    metadata: &Metadata,
    streams: &Streams,
) -> rusqlite::Result<()> {
    if metadata.is_reply() || *streams == Streams::main() {
        tx.prepare_cached("DELETE FROM line_streams WHERE seq = ?1")?
            .execute([sql_seq(seq)])?;
    } else {
        tx.prepare_cached("INSERT OR REPLACE INTO line_streams (seq, streams) VALUES (?1, ?2)")?
            .execute(params![sql_seq(seq), streams_text(streams)])?;
    }
    Ok(())
}

fn limit_of(limit: usize) -> i64 {
    i64::try_from(limit).unwrap_or(i64::MAX)
}

/// A journal in one SQLite file that keeps every event, with a hash chain over the events. A
/// restart of the server keeps it.
pub struct FileJournal {
    inner: Mutex<Inner>,
    path: PathBuf,
    versions: StreamVersions,
    /// Set while a restore is open, so a second restore is refused and leaves the `.new` file
    /// of the first alone.
    restoring: AtomicBool,
    // The connection in `inner` must close before the lock goes, so a second server cannot
    // open the file while this one still writes it. Fields drop in order: keep this one last.
    _lock: FileLock,
}

/// What the check of an existing file found.
struct Checked {
    id: Ulid,
    first: Seq,
    last: Seq,
    last_hash: Hash,
    last_id: Option<Ulid>,
    /// The id of each world of the table `worlds`. A file of the format 1 has none.
    worlds: HashMap<WorldName, Ulid>,
    /// The version of the streams. A file before the format 5 has none.
    streams_version: Option<Ulid>,
}

impl Checked {
    /// The version of the streams of the file at `path`, which has the format of this build.
    fn streams_version(&self, path: &Path) -> Result<Ulid, OpenError> {
        self.streams_version.ok_or_else(|| OpenError::Meta {
            path: path.to_owned(),
            key: "streams_version",
            reason: "is missing".to_owned(),
        })
    }
}

/// The flags of each connection to a journal file. The open refuses a link at the file
/// itself. `SQLITE_OPEN_NOFOLLOW` would also refuse a link among the directories, such as
/// `/var` on macOS.
pub(super) fn open_flags() -> OpenFlags {
    OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX
}

impl FileJournal {
    /// Opens the journal file at `path`. A missing file, or a file of zero bytes, is set up as a
    /// new journal first. A file of an older format moves to the format of this build first,
    /// as [`migrate::run`] says. The open takes the lock `<path>.lock`, gives the file the
    /// permissions 0600, checks the format and the hash chain of the file with no write, and
    /// then sets `journal_mode` to WAL. The WAL file gets the permissions 0600 too.
    ///
    /// # Errors
    ///
    /// An [`OpenError`] that names the file.
    pub fn open(path: &Path) -> Result<Self, OpenError> {
        let lock_path = beside(path, ".lock");
        let lock = lock_file(&lock_path).map_err(|error| match error {
            LockError::Held => OpenError::Held(path.to_owned()),
            LockError::Io(source) => OpenError::Io {
                path: lock_path.clone(),
                source,
            },
        })?;
        let fresh = plain_file(path)?.is_none_or(|metadata| metadata.len() == 0);
        // A journal file is always in WAL mode, so a rollback journal next to it is not ours.
        // A WAL file is ours only next to a journal with data.
        leftover(path, "-journal")?;
        // A restore that stopped before its swap leaves its file. The lock is held, so no
        // restore runs.
        remove_new(&beside(path, ".new"))?;
        if fresh {
            leftover(path, "-wal")?;
            let id = Ulid::generate();
            let created_ms = i64::try_from(id.timestamp_ms()).unwrap_or(i64::MAX);
            let new = beside(path, ".new");
            let conn = make_new(&new, id, created_ms)?;
            // The close copies the WAL into the file and removes the WAL.
            conn.close().map_err(|(_, source)| OpenError::Sqlite {
                path: new.clone(),
                source,
            })?;
            swap_in(&new, path)?;
        } else {
            migrate::run(path, &lock)?;
        }
        let (conn, checked) = connect(path)?;
        let streams_version = checked.streams_version(path)?;
        let (live, _) = broadcast::channel(DEFAULT_CAPACITY);
        Ok(Self {
            inner: Mutex::new(Inner {
                conn,
                id: checked.id,
                live,
                ids: ulid::Generator::new(),
                first: checked.first,
                last: checked.last,
                last_hash: checked.last_hash,
                last_id: checked.last_id,
                worlds: checked.worlds,
                restored_last: None,
                streams_version,
            }),
            path: path.to_owned(),
            versions: StreamVersions::new(streams_version),
            restoring: AtomicBool::new(false),
            _lock: lock,
        })
    }

    /// The check of a restart: reads the header of the file at `path` with no lock, and checks
    /// that it is a journal that this build opens. A missing file or a file of zero bytes
    /// passes, because the open sets it up. A file of an older format passes, because the open
    /// moves it to the format of this build. The running server can hold the lock of the file.
    ///
    /// # Errors
    ///
    /// An [`OpenError`] that names the file.
    pub fn check_header(path: &Path) -> Result<(), OpenError> {
        match migrate::state(path)? {
            State::Missing | State::Current | State::Pending { .. } => Ok(()),
            State::TooNew { found, .. } => Err(OpenError::Format {
                path: path.to_owned(),
                found,
            }),
            State::NotAJournal => Err(OpenError::NotAJournal(path.to_owned())),
        }
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        // A panic under the lock leaves the connection and the counters as the last commit
        // left them, so the data stays usable.
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

/// Sets the pragma `name` to `value`, and refuses the file if SQLite keeps another mode than
/// `wanted`.
pub(super) fn pragma(
    conn: &Connection,
    path: &Path,
    name: &'static str,
    value: &str,
    wanted: &'static str,
) -> Result<(), OpenError> {
    let found: String = conn
        .pragma_update_and_check(None, name, value, |row| row.get(0))
        .map_err(|source| OpenError::Sqlite {
            path: path.to_owned(),
            source,
        })?;
    if found.eq_ignore_ascii_case(wanted) {
        Ok(())
    } else {
        Err(OpenError::Mode {
            path: path.to_owned(),
            pragma: name,
            found,
            wanted,
        })
    }
}

/// Refuses a file `<path><suffix>` that holds data.
pub(super) fn leftover(path: &Path, suffix: &str) -> Result<(), OpenError> {
    let file = beside(path, suffix);
    match fs::symlink_metadata(&file) {
        Ok(metadata) if metadata.is_symlink() || metadata.len() > 0 => Err(OpenError::Leftover {
            path: path.to_owned(),
            file,
        }),
        Ok(_) => Ok(()),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(source) => Err(OpenError::Io { path: file, source }),
    }
}

/// The metadata of the plain file at `path`, or none if nothing is there. A link, a directory
/// or another thing that is not a plain file is refused, so the open changes none of them.
pub(super) fn plain_file(path: &Path) -> Result<Option<fs::Metadata>, OpenError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_symlink() => Err(OpenError::Link(path.to_owned())),
        Ok(metadata) if !metadata.is_file() => Err(OpenError::NotAFile(path.to_owned())),
        Ok(metadata) => Ok(Some(metadata)),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(None),
        Err(source) => Err(OpenError::Io {
            path: path.to_owned(),
            source,
        }),
    }
}

pub(super) fn private(path: &Path) -> Result<(), OpenError> {
    fs::set_permissions(path, Permissions::from_mode(0o600)).map_err(|source| OpenError::Io {
        path: path.to_owned(),
        source,
    })
}

/// Removes the file or the link at `path`, if there is one.
pub(super) fn remove(path: &Path) -> Result<(), OpenError> {
    match fs::remove_file(path) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => Err(OpenError::Io {
            path: path.to_owned(),
            source: error,
        }),
        _ => Ok(()),
    }
}

/// Opens the journal file at `path` with the pragmas of the journal, and checks it. The
/// caller holds the lock of `path`.
fn connect(path: &Path) -> Result<(Connection, Checked), OpenError> {
    let sqlite = |source| OpenError::Sqlite {
        path: path.to_owned(),
        source,
    };
    // The WAL that SQLite makes takes the permissions of the file.
    private(path)?;
    let conn = Connection::open_with_flags(path, open_flags()).map_err(sqlite)?;
    // Before the first read, so SQLite keeps the WAL index in memory and makes no `-shm`.
    pragma(&conn, path, "locking_mode", "EXCLUSIVE", "exclusive")?;
    // A refused file keeps its bytes: its close copies no WAL into it.
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)
        .map_err(sqlite)?;
    let checked = check(&conn, path)?;
    pragma(&conn, path, "journal_mode", "WAL", "wal")?;
    conn.pragma_update(None, "synchronous", "NORMAL")
        .map_err(sqlite)?;
    conn.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, false)
        .map_err(sqlite)?;
    let wal = beside(path, "-wal");
    if plain_file(&wal)?.is_some() {
        private(&wal)?;
    }
    Ok((conn, checked))
}

/// Removes the file `new` with its `-journal` and `-wal` files.
/// Removes a stale `new` file with its side files, and logs a removal that fails: the caller
/// has no error to give.
fn remove_logged(new: &Path) {
    if let Err(error) = remove_new(new) {
        tracing::warn!("the journal cannot remove a stale restore file: {error}");
    }
}

pub(super) fn remove_new(new: &Path) -> Result<(), OpenError> {
    for stale in [new, &beside(new, "-journal"), &beside(new, "-wal")] {
        remove(stale)?;
    }
    Ok(())
}

/// Makes a new journal at `new` with the id `id` and the creation time `created_ms`, and gives
/// its connection in WAL mode. It first removes a stale file at `new` with its side files. The
/// caller holds the lock of the journal file that `new` replaces.
fn make_new(new: &Path, id: Ulid, created_ms: i64) -> Result<Connection, OpenError> {
    let sqlite = |source| OpenError::Sqlite {
        path: new.to_owned(),
        source,
    };
    remove_new(new)?;
    File::options()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(new)
        .map_err(|source| OpenError::Io {
            path: new.to_owned(),
            source,
        })?;
    let mut conn = Connection::open_with_flags(new, open_flags()).map_err(sqlite)?;
    pragma(&conn, new, "locking_mode", "EXCLUSIVE", "exclusive")?;
    conn.pragma_update(None, "application_id", APPLICATION_ID)
        .map_err(sqlite)?;
    // The migrations are the only source of the schema, and they set `user_version`.
    migrate::to_latest(&mut conn, new)?;
    write_meta(&mut conn, id, created_ms).map_err(sqlite)?;
    pragma(&conn, new, "journal_mode", "WAL", "wal")?;
    Ok(conn)
}

/// Renames the closed file `new` to `path` and syncs the directory. So a crash leaves no half
/// made journal at `path`, only a `new` file that the next open of the journal removes.
pub(super) fn swap_in(new: &Path, path: &Path) -> Result<(), OpenError> {
    fs::rename(new, path).map_err(|source| OpenError::Io {
        path: path.to_owned(),
        source,
    })?;
    sync_dir(path)
}

/// Syncs the directory of `path`, so a rename into it survives a crash.
pub(super) fn sync_dir(path: &Path) -> Result<(), OpenError> {
    let dir = path.parent().unwrap_or_else(|| Path::new("/"));
    File::open(dir)
        .and_then(|dir| dir.sync_all())
        .map_err(|source| OpenError::Io {
            path: dir.to_owned(),
            source,
        })
}

/// Writes the `meta` rows of a new journal with the id `id` in one transaction.
fn write_meta(conn: &mut Connection, id: Ulid, created_ms: i64) -> rusqlite::Result<()> {
    let genesis = genesis(id);
    let tx = conn.transaction()?;
    let mut insert = tx.prepare("INSERT INTO meta (key, value) VALUES (?1, ?2)")?;
    insert.execute(params!["journal_id", id.to_string()])?;
    insert.execute(params!["created_ms", created_ms])?;
    insert.execute(params!["anchor_seq", 0_i64])?;
    insert.execute(params!["anchor_hash", &genesis[..]])?;
    insert.execute(params!["last_seq", 0_i64])?;
    insert.execute(params!["last_hash", &genesis[..]])?;
    insert.execute(params!["streams_version", Ulid::generate().to_string()])?;
    drop(insert);
    tx.commit()
}

/// The rows of the table `meta` that the check of the chain reads.
pub(super) struct Meta {
    pub(super) id: Ulid,
    pub(super) anchor_seq: u64,
    pub(super) anchor_hash: Hash,
    last_seq: u64,
    last_hash: Hash,
}

/// Reads the rows of the table `meta`, and refuses a row that is missing or does not read.
pub(super) fn read_meta(conn: &Connection, path: &Path) -> Result<Meta, OpenError> {
    let sqlite = |source| OpenError::Sqlite {
        path: path.to_owned(),
        source,
    };
    let bad_meta = |key: &'static str, reason: &str| OpenError::Meta {
        path: path.to_owned(),
        key,
        reason: reason.to_owned(),
    };
    let meta = |key: &'static str| -> Result<rusqlite::types::Value, OpenError> {
        match conn.query_row("SELECT value FROM meta WHERE key = ?1", [key], |row| {
            row.get(0)
        }) {
            Err(rusqlite::Error::QueryReturnedNoRows) => Err(bad_meta(key, "is missing")),
            other => other.map_err(sqlite),
        }
    };
    let text = |key: &'static str| match meta(key)? {
        rusqlite::types::Value::Text(text) => Ok(text),
        _ => Err(bad_meta(key, "is not text")),
    };
    let integer = |key: &'static str| match meta(key)? {
        rusqlite::types::Value::Integer(value) => {
            u64::try_from(value).map_err(|_| bad_meta(key, "is negative"))
        }
        _ => Err(bad_meta(key, "is not an integer")),
    };
    let blob = |key: &'static str| match meta(key)? {
        rusqlite::types::Value::Blob(value) => {
            hash_of(&value).map_err(|reason| bad_meta(key, &format!("is not a hash: {reason}")))
        }
        _ => Err(bad_meta(key, "is not a hash")),
    };
    Ok(Meta {
        id: Ulid::from_string(&text("journal_id")?)
            .map_err(|error| bad_meta("journal_id", &format!("is not a ULID: {error}")))?,
        anchor_seq: integer("anchor_seq")?,
        anchor_hash: blob("anchor_hash")?,
        last_seq: integer("last_seq")?,
        last_hash: blob("last_hash")?,
    })
}

/// Checks the format and the hash chain of an existing file of this format, with no write.
fn check(conn: &Connection, path: &Path) -> Result<Checked, OpenError> {
    walk(conn, path, FORMAT)
}

/// The encoding of the hash chain of a journal file of the format `format`.
const fn chain_of(format: i64) -> Chain {
    match format {
        1 => Chain::V1,
        2..=4 => Chain::V2,
        _ => Chain::V3,
    }
}

/// Reads the row `streams_version` of the table `meta`.
fn read_streams_version(conn: &Connection, path: &Path) -> Result<Option<Ulid>, OpenError> {
    let text: Option<String> = conn
        .query_row(
            "SELECT value FROM meta WHERE key = 'streams_version'",
            [],
            |row| row.get(0),
        )
        .optional()
        .map_err(|source| OpenError::Sqlite {
            path: path.to_owned(),
            source,
        })?;
    text.map(|text| Ulid::from_string(&text))
        .transpose()
        .map_err(|error| OpenError::Meta {
            path: path.to_owned(),
            key: "streams_version",
            reason: format!("is not a ULID: {error}"),
        })
}

/// Makes sure that the file of `conn` is a journal of mu with the format `wanted`.
fn check_format(conn: &Connection, path: &Path, wanted: i64) -> Result<(), OpenError> {
    let sqlite = |source| OpenError::Sqlite {
        path: path.to_owned(),
        source,
    };
    let application: i64 = conn
        .pragma_query_value(None, "application_id", |row| row.get(0))
        .map_err(sqlite)?;
    if application != APPLICATION_ID {
        return Err(OpenError::NotAJournal(path.to_owned()));
    }
    let format: i64 = conn
        .pragma_query_value(None, "user_version", |row| row.get(0))
        .map_err(sqlite)?;
    if format == wanted {
        Ok(())
    } else {
        Err(OpenError::Format {
            path: path.to_owned(),
            found: format,
        })
    }
}

/// Checks the format and the hash chain of an existing file of the format `format`, with no
/// write.
pub(super) fn check_chain(conn: &Connection, path: &Path, format: i64) -> Result<(), OpenError> {
    walk(conn, path, format).map(|_| ())
}

fn walk(conn: &Connection, path: &Path, format: i64) -> Result<Checked, OpenError> {
    let chain = chain_of(format);
    let sqlite = |source| OpenError::Sqlite {
        path: path.to_owned(),
        source,
    };
    let breaks = |seq: u64| OpenError::Chain {
        path: path.to_owned(),
        seq,
    };
    check_format(conn, path, format)?;
    let Meta {
        id,
        anchor_seq,
        anchor_hash,
        last_seq,
        last_hash,
    } = read_meta(conn, path)?;
    // The genesis covers the journal id, so a changed id breaks the chain at its start.
    if anchor_seq == 0 && anchor_hash != genesis_in(chain, id) {
        return Err(breaks(1));
    }
    let select = select_stored(chain, "ORDER BY e.seq");
    let mut statement = conn.prepare(&select).map_err(sqlite)?;
    let mut rows = statement.query([]).map_err(sqlite)?;
    let mut seq = anchor_seq;
    let mut hash = anchor_hash;
    let mut last_id = None;
    while let Some(row) = rows.next().map_err(sqlite)? {
        let expected = seq + 1;
        let bad_event = |reason: String| OpenError::BadEvent {
            path: path.to_owned(),
            seq: expected,
            reason,
        };
        let (event, origin, stored) = stored_in(chain, row).map_err(sqlite)?.map_err(bad_event)?;
        if event.seq.0 != expected {
            return Err(breaks(expected));
        }
        let key = match chain {
            // The chain of the format 1 covers no id.
            Chain::V1 => Ulid::nil(),
            Chain::V2 | Chain::V3 => event
                .world_id
                .ok_or_else(|| bad_event("the event has no id of its world".to_owned()))?,
        };
        let computed = link_in(chain, &hash, &event, key, origin);
        if stored != computed {
            return Err(breaks(expected));
        }
        seq = expected;
        hash = computed;
        last_id = Some(event.id);
    }
    if seq != last_seq {
        return Err(breaks(seq.min(last_seq) + 1));
    }
    if hash != last_hash {
        return Err(if seq == anchor_seq {
            OpenError::Meta {
                path: path.to_owned(),
                key: "last_hash",
                reason: "is not the hash of the anchor".to_owned(),
            }
        } else {
            breaks(seq)
        });
    }
    drop(rows);
    drop(statement);
    let worlds = match chain {
        Chain::V1 => HashMap::new(),
        Chain::V2 | Chain::V3 => read_worlds(conn, path)?,
    };
    Ok(Checked {
        id,
        first: if seq > anchor_seq {
            Seq(anchor_seq + 1)
        } else {
            Seq(0)
        },
        last: Seq(seq),
        last_hash: hash,
        last_id,
        worlds,
        streams_version: read_streams_version(conn, path)?,
    })
}

/// Whether `event` is a prompt of a game with no visible text, which a journal of the format 4 or
/// a later one does not hold.
pub(super) fn is_empty_prompt(event: &Event) -> bool {
    event.kind == EventKind::Prompt
        && event.source == Source::Game
        && !has_visible_text(&event.text)
}

/// What a journal file holds, apart from the numbers, the hashes, the ids of the worlds and the
/// streams of the lines, which a move can change.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Content {
    /// The journal id.
    pub(super) id: Ulid,
    /// The number before the first event.
    pub(super) anchor: Seq,
    /// The count of the prompts of a game with no visible text.
    pub(super) empty_prompts: u64,
    /// The count of the other events.
    pub(super) kept: u64,
    /// The hash of each field of the other events but their streams, in their order, with the
    /// metadata that the streams of an older format give.
    pub(super) digest: Hash,
}

/// Reads the content of a file of the format `format`, with no check of its chain.
pub(super) fn content_of(
    conn: &Connection,
    path: &Path,
    format: i64,
) -> Result<Content, OpenError> {
    let sqlite = |source| OpenError::Sqlite {
        path: path.to_owned(),
        source,
    };
    let meta = read_meta(conn, path)?;
    let chain = chain_of(format);
    let mut statement = conn
        .prepare(&select_stored(chain, "ORDER BY e.seq"))
        .map_err(sqlite)?;
    let mut rows = statement.query([]).map_err(sqlite)?;
    let mut hasher = Sha3_512::new();
    let mut empty_prompts = 0;
    let mut kept = 0;
    let mut seq = meta.anchor_seq;
    while let Some(row) = rows.next().map_err(sqlite)? {
        seq += 1;
        let (event, origin, _) =
            stored_in(chain, row)
                .map_err(sqlite)?
                .map_err(|reason| OpenError::BadEvent {
                    path: path.to_owned(),
                    seq,
                    reason,
                })?;
        if is_empty_prompt(&event) {
            empty_prompts += 1;
            continue;
        }
        kept += 1;
        event_fields(&mut hasher, &event, origin, |hasher| {
            bytes(hasher, event.world.to_string().as_bytes());
        });
        hasher.update(event.metadata.hashed());
    }
    Ok(Content {
        id: meta.id,
        anchor: Seq(meta.anchor_seq),
        empty_prompts,
        kept,
        digest: hasher.finalize().into(),
    })
}

/// Makes sure that the new file at `new` with the content `after` holds each event of its
/// source with the content `before`, but no prompt with no visible text. Gives the count of the
/// prompts that are gone.
pub(super) fn compare(before: &Content, after: &Content, new: &Path) -> Result<u64, OpenError> {
    let removed = before.empty_prompts;
    let reason = if after.empty_prompts > 0 {
        format!(
            "it holds {} prompts with no visible text",
            after.empty_prompts
        )
    } else if after.kept != before.kept {
        format!(
            "it holds {} other events, and the old one holds {}",
            after.kept, before.kept
        )
    } else if after.digest != before.digest {
        "an event has another field or another place".to_owned()
    } else if after.anchor != before.anchor {
        format!(
            "its events start after the number {}, and the old ones start after {}",
            after.anchor, before.anchor
        )
    } else if removed > 0 && after.id == before.id {
        format!("it lost {removed} prompts and kept the journal id")
    } else if removed == 0 && after.id != before.id {
        "it lost no prompt and has another journal id".to_owned()
    } else {
        return Ok(removed);
    };
    Err(OpenError::Migrated {
        path: new.to_owned(),
        reason,
    })
}

/// Reads the table `worlds`: the id of each world by its current name.
fn read_worlds(conn: &Connection, path: &Path) -> Result<HashMap<WorldName, Ulid>, OpenError> {
    let sqlite = |source| OpenError::Sqlite {
        path: path.to_owned(),
        source,
    };
    let bad = |reason: String| OpenError::World {
        path: path.to_owned(),
        reason,
    };
    let mut statement = conn
        .prepare("SELECT key, name FROM worlds")
        .map_err(sqlite)?;
    let mut rows = statement.query([]).map_err(sqlite)?;
    let mut worlds = HashMap::new();
    while let Some(row) = rows.next().map_err(sqlite)? {
        let key: Vec<u8> = row.get("key").map_err(sqlite)?;
        let name: String = row.get("name").map_err(sqlite)?;
        let key = ulid_of(&key).map_err(|reason| bad(format!("the id of {name}: {reason}")))?;
        let world: WorldName = name
            .parse()
            .map_err(|error| bad(format!("the name {name:?}: {error}")))?;
        worlds.insert(world, key);
    }
    Ok(worlds)
}

impl Journal for FileJournal {
    fn append(&self, event: &NewEvent) -> Result<Event, JournalError> {
        let failed = at_file(&self.path);
        let mut inner = self.lock();
        let time = SystemTime::now();
        let id = inner.next_id(time);
        // A world that nobody asked the id of gets its id here, and a rename keeps the id.
        let known = inner.worlds.get(&event.world).copied();
        let key = known.unwrap_or_else(Ulid::generate);
        let event = Event {
            seq: inner.last.next(),
            id,
            world: event.world.clone(),
            world_id: Some(key),
            kind: event.kind,
            source: event.source,
            text: event.text.clone(),
            time,
            depth: event.depth,
            metadata: event.metadata.clone(),
            streams: event.metadata.streams(event.streams.clone()),
            ways: event.ways,
        };
        let origin = Origin {
            journal: inner.id,
            seq: event.seq,
        };
        let hash = link(&inner.last_hash, &event, key, origin);
        let tx = inner
            .conn
            .transaction()
            .map_err(|error| failed(error.into()))?;
        Inner::insert(&tx, &event, key, known.is_none(), origin, &hash)
            .map_err(|error| failed(error.into()))?;
        // The number is new, so an event in `main` has no row to delete.
        if event.streams != Streams::main() {
            store_streams(&tx, event.seq, &event.metadata, &event.streams)
                .map_err(|error| failed(error.into()))?;
        }
        tx.commit().map_err(|error| failed(error.into()))?;
        if known.is_none() {
            inner.worlds.insert(event.world.clone(), key);
        }
        if inner.first == Seq(0) {
            inner.first = event.seq;
        }
        inner.last = event.seq;
        inner.last_hash = hash;
        inner.last_id = Some(id);
        // No receiver is not an error: the event stays in the journal.
        let _ = inner.live.send(event.clone());
        Ok(event)
    }

    fn read(&self, from: Seq, limit: usize) -> Result<Page, JournalError> {
        let inner = self.lock();
        Ok(Page {
            events: inner.from(&self.path, from, limit)?,
            first: inner.first,
            last: inner.last,
        })
    }

    fn read_world(
        &self,
        world: &WorldName,
        from: Seq,
        limit: usize,
    ) -> Result<Vec<Event>, JournalError> {
        let inner = self.lock();
        // A world with no id has no event.
        let Some(key) = inner.worlds.get(world) else {
            return Ok(Vec::new());
        };
        let sql = format!(
            "SELECT {COLUMNS} FROM {TABLES} WHERE e.world_key = ?1 AND e.seq >= ?2 \
             ORDER BY e.seq LIMIT ?3"
        );
        inner.rows(
            &self.path,
            &sql,
            params![
                &key.to_bytes()[..],
                sql_seq(from.max(inner.first)),
                limit_of(limit)
            ],
        )
    }

    fn search(&self, request: &SearchRequest) -> Result<SearchPage, JournalError> {
        let inner = self.lock();
        // A word of 3 characters or more lets the index choose the rows. The index holds only the
        // lines of the game and the sent lines, because an entry for another event would change
        // the format of the file.
        let expression = if request.kinds.typed || request.kinds.other {
            None
        } else {
            index_expression(&request.query)
        };
        let mut run = SearchRun::new(request, expression.is_some());
        let key = match &request.world {
            None => None,
            Some(world) => match inner.worlds.get(world) {
                Some(key) => Some(*key),
                // A world with no id has no event.
                None => return Ok(run.finish(true)),
            },
        };
        let ran_out = match &expression {
            Some(expression) => {
                inner.read_index(&self.path, expression, request.start, &mut run)?
            }
            None => inner.read_in_steps(&self.path, key, request.start, &mut run)?,
        };
        Ok(run.finish(ran_out))
    }

    fn rename_world(&self, old: &WorldName, new: &WorldName) -> Result<(), JournalError> {
        let failed = at_file(&self.path);
        let mut inner = self.lock();
        let taken = inner.worlds.get(new).copied();
        let moved = inner.worlds.get(old).copied();
        let tx = inner
            .conn
            .transaction()
            .map_err(|error| failed(error.into()))?;
        if let Some(taken) = taken {
            let has_events: bool = tx
                .query_row(
                    "SELECT EXISTS (SELECT 1 FROM events WHERE world_key = ?1)",
                    params![&taken.to_bytes()[..]],
                    |row| row.get(0),
                )
                .map_err(|error| failed(error.into()))?;
            if has_events {
                return Err(JournalError::WorldHasEvents(new.clone()));
            }
            if old == new {
                return Ok(());
            }
            // The row of a world with no event gives its name away.
            for table in [
                "DELETE FROM worlds WHERE key = ?1",
                "DELETE FROM stream_rules WHERE world_key = ?1",
            ] {
                tx.execute(table, params![&taken.to_bytes()[..]])
                    .map_err(|error| failed(error.into()))?;
            }
        }
        if let Some(moved) = moved {
            let changed = tx
                .execute(
                    "UPDATE worlds SET name = ?1 WHERE key = ?2",
                    params![new.to_string(), &moved.to_bytes()[..]],
                )
                .map_err(|error| failed(error.into()))?;
            if changed != 1 {
                return Err(failed(
                    format!("the table worlds has {changed} rows for the world {old}").into(),
                ));
            }
        }
        tx.commit().map_err(|error| failed(error.into()))?;
        inner.worlds.remove(new);
        if let Some(moved) = inner.worlds.remove(old) {
            inner.worlds.insert(new.clone(), moved);
        }
        Ok(())
    }

    fn world_id(&self, world: &WorldName) -> Result<Ulid, JournalError> {
        let mut inner = self.lock();
        if let Some(id) = inner.worlds.get(world) {
            return Ok(*id);
        }
        let id = Ulid::generate();
        inner
            .conn
            .execute(
                "INSERT INTO worlds (key, name) VALUES (?1, ?2)",
                params![&id.to_bytes()[..], world.to_string()],
            )
            .map_err(|error| at_file(&self.path)(error.into()))?;
        inner.worlds.insert(world.clone(), id);
        Ok(id)
    }

    fn worlds(&self) -> Result<BTreeMap<Ulid, WorldName>, JournalError> {
        Ok(by_id(&self.lock().worlds))
    }

    fn open(&self, from: Seq, limit: usize) -> Result<Opened, JournalError> {
        let inner = self.lock();
        Ok(Opened {
            first: inner.first,
            last: inner.last,
            live: inner.live.subscribe(),
            events: inner.from(&self.path, from, limit)?,
            streams_version: inner.streams_version,
        })
    }

    fn set_streams(&self, world: &WorldName, change: &StreamsChange) -> Result<(), JournalError> {
        let id = self.world_id(world)?.to_bytes();
        let failed = |error: rusqlite::Error| -> JournalError { at_file(&self.path)(error.into()) };
        let mut inner = self.lock();
        let tx = inner.conn.transaction().map_err(failed)?;
        for (seq, streams) in &change.lines {
            // No rule judges a reply, so no line of a change has metadata that overrules it.
            store_streams(&tx, *seq, &Metadata::default(), streams).map_err(failed)?;
        }
        match &change.rules {
            Some(rules) => tx.execute(
                "INSERT OR REPLACE INTO stream_rules (world_key, rules) VALUES (?1, ?2)",
                params![&id[..], rules.as_bytes()],
            ),
            None => tx.execute("DELETE FROM stream_rules WHERE world_key = ?1", [&id[..]]),
        }
        .map_err(failed)?;
        let holds_line: bool = tx
            .query_row(
                "SELECT EXISTS (SELECT 1 FROM events \
                 WHERE world_key = ?1 AND kind = ?2 AND source = ?3)",
                params![&id[..], EventKind::Line.name(), Source::Game.name()],
                |row| row.get(0),
            )
            .map_err(failed)?;
        let version = holds_line.then(Ulid::generate);
        if let Some(version) = version {
            tx.execute(
                "UPDATE meta SET value = ?1 WHERE key = 'streams_version'",
                [version.to_string()],
            )
            .map_err(failed)?;
        }
        tx.commit().map_err(failed)?;
        if let Some(version) = version {
            inner.streams_version = version;
            self.versions.announce(version);
        }
        Ok(())
    }

    fn stream_rules(&self, world: &WorldName) -> Result<Option<Fingerprint>, JournalError> {
        let inner = self.lock();
        let Some(id) = inner.worlds.get(world) else {
            return Ok(None);
        };
        let rules: Option<Vec<u8>> = inner
            .conn
            .query_row(
                "SELECT rules FROM stream_rules WHERE world_key = ?1",
                [&id.to_bytes()[..]],
                |row| row.get(0),
            )
            .optional()
            .map_err(|error| at_file(&self.path)(error.into()))?;
        Ok(rules.map(Fingerprint::stored))
    }

    fn stream_versions(&self) -> &StreamVersions {
        &self.versions
    }

    fn last(&self) -> Seq {
        self.lock().last
    }

    fn journal_id(&self) -> Ulid {
        self.lock().id
    }

    fn file(&self) -> Option<&Path> {
        Some(&self.path)
    }

    fn restored_last(&self) -> Option<Seq> {
        self.lock().restored_last
    }

    fn head(&self) -> Result<Head, RestoreError> {
        let inner = self.lock();
        let failed =
            |error: rusqlite::Error| RestoreError::Journal(at_file(&self.path)(error.into()));
        let meta = |key: &str| -> Result<rusqlite::types::Value, RestoreError> {
            inner
                .conn
                .query_row("SELECT value FROM meta WHERE key = ?1", [key], |row| {
                    row.get(0)
                })
                .map_err(failed)
        };
        let bad = |key: &str| {
            RestoreError::Journal(at_file(&self.path)(
                format!("the meta row {key} does not read").into(),
            ))
        };
        let rusqlite::types::Value::Integer(created_ms) = meta("created_ms")? else {
            return Err(bad("created_ms"));
        };
        let rusqlite::types::Value::Integer(anchor_seq) = meta("anchor_seq")? else {
            return Err(bad("anchor_seq"));
        };
        let rusqlite::types::Value::Blob(anchor_hash) = meta("anchor_hash")? else {
            return Err(bad("anchor_hash"));
        };
        Ok(Head {
            journal_id: inner.id,
            created_ms,
            anchor_seq: Seq(u64::try_from(anchor_seq).map_err(|_| bad("anchor_seq"))?),
            anchor_hash: hash_of(&anchor_hash).map_err(|_| bad("anchor_hash"))?,
            last_seq: inner.last.max(Seq(
                u64::try_from(anchor_seq).map_err(|_| bad("anchor_seq"))?
            )),
            last_hash: inner.last_hash,
            worlds: by_id(&inner.worlds),
        })
    }

    fn stored(&self, from: Seq, limit: usize) -> Result<Vec<StoredEvent>, RestoreError> {
        let inner = self.lock();
        let failed =
            |error: Box<dyn Error + Send + Sync>| RestoreError::Journal(at_file(&self.path)(error));
        let sql = format!(
            "SELECT {COLUMNS}, {STORED} FROM {TABLES} \
             WHERE e.seq >= ?1 ORDER BY e.seq LIMIT ?2"
        );
        let mut statement = inner
            .conn
            .prepare_cached(&sql)
            .map_err(|error| failed(error.into()))?;
        let mut rows = statement
            .query(params![sql_seq(from.max(inner.first)), limit_of(limit)])
            .map_err(|error| failed(error.into()))?;
        let mut stored = Vec::new();
        while let Some(row) = rows.next().map_err(|error| failed(error.into()))? {
            let (event, origin, hash) = stored_in(Chain::V3, row)
                .map_err(|error| failed(error.into()))?
                .map_err(|error| failed(error.into()))?;
            let world_id = event.world_id;
            stored.push(StoredEvent {
                event,
                origin_journal: origin.journal,
                origin_seq: origin.seq,
                hash,
                world_id,
            });
        }
        Ok(stored)
    }

    fn restore(&self, head: &Head, chain: Chain) -> Result<Box<dyn Restore + '_>, RestoreError> {
        Ok(Box::new(self.start_restore(head, chain)?))
    }
}

impl FileJournal {
    /// Checks the header of a backup, and makes the new file of its restore.
    fn start_restore(&self, head: &Head, chain: Chain) -> Result<FileRestore<'_>, RestoreError> {
        if head.anchor_seq == Seq(0) && head.anchor_hash != genesis_in(chain, head.journal_id) {
            return Err(RestoreError::BadHead(
                "the anchor hash is not the genesis hash of the journal id".to_owned(),
            ));
        }
        if head.last_seq < head.anchor_seq {
            return Err(RestoreError::BadHead(format!(
                "the last event {} is before the anchor {}",
                head.last_seq, head.anchor_seq
            )));
        }
        // SQLite keeps a number as a signed 64-bit integer.
        if i64::try_from(head.last_seq.0).is_err() {
            return Err(RestoreError::BadHead(format!(
                "the last event {} is past the largest number of a journal",
                head.last_seq
            )));
        }
        if head.last_seq == head.anchor_seq && head.last_hash != head.anchor_hash {
            return Err(RestoreError::BadHead(
                "the header has no event, and its last hash is not its anchor hash".to_owned(),
            ));
        }
        if self.lock().last > Seq(0) {
            return Err(RestoreError::HoldsEvents);
        }
        if self.restoring.swap(true, Ordering::AcqRel) {
            return Err(RestoreError::Busy);
        }
        // An older backup gets the chain of this format, and so its anchor hash.
        let rekey = Rekey::new(
            (chain, Chain::V3),
            head.journal_id,
            head.anchor_seq,
            head.anchor_hash,
        );
        let anchor_hash = rekey.hash();
        let new = beside(&self.path, ".new");
        let started = make_new(&new, head.journal_id, head.created_ms).and_then(|conn| {
            let sqlite = |source| OpenError::Sqlite {
                path: new.clone(),
                source,
            };
            conn.execute(
                "UPDATE meta SET value = ?1 WHERE key = 'anchor_seq'",
                params![sql_seq(head.anchor_seq)],
            )
            .map_err(sqlite)?;
            conn.execute(
                "UPDATE meta SET value = ?1 WHERE key = 'anchor_hash'",
                params![&anchor_hash[..]],
            )
            .map_err(sqlite)?;
            conn.execute(
                "UPDATE meta SET value = ?1 WHERE key = 'last_seq'",
                params![sql_seq(head.anchor_seq)],
            )
            .map_err(sqlite)?;
            conn.execute(
                "UPDATE meta SET value = ?1 WHERE key = 'last_hash'",
                params![&anchor_hash[..]],
            )
            .map_err(sqlite)?;
            conn.execute_batch("BEGIN").map_err(sqlite)?;
            Ok(conn)
        });
        let conn = match started {
            Ok(conn) => conn,
            Err(error) => {
                remove_logged(&new);
                self.restoring.store(false, Ordering::Release);
                return Err(opened(error));
            }
        };
        Ok(FileRestore {
            journal: self,
            conn,
            new,
            head: head.clone(),
            seq: head.anchor_seq,
            chain,
            rekey,
            remove: |conn| migrate::remove_empty_prompts(conn, Chain::V3, migrate::PAGE),
        })
    }
}

/// An [`OpenError`] of a restore as a [`RestoreError`].
fn opened(error: OpenError) -> RestoreError {
    RestoreError::Journal(JournalError::Failed(Box::new(error)))
}

/// A restore into a [`FileJournal`]: a new file beside the journal file, in one transaction.
struct FileRestore<'a> {
    journal: &'a FileJournal,
    /// The connection to `new`. `finish` closes it and leaves one in memory in its place.
    conn: Connection,
    new: PathBuf,
    head: Head,
    /// The number of the last event that the restore took.
    seq: Seq,
    /// The chain of the backup.
    chain: Chain,
    /// The move of the chain of the backup to the chain of this format.
    rekey: Rekey,
    /// What removes the prompts with no visible text from the new file. A test gives a wrong one.
    remove: fn(&Connection) -> HookResult,
}

impl FileRestore<'_> {
    fn sqlite(&self) -> impl Fn(rusqlite::Error) -> RestoreError + '_ {
        |source| {
            opened(OpenError::Sqlite {
                path: self.new.clone(),
                source,
            })
        }
    }
}

impl Restore for FileRestore<'_> {
    fn event(&mut self, stored: &StoredEvent) -> Result<(), RestoreError> {
        let expected = self.seq.next();
        let bad = |reason: String| RestoreError::BadEvent {
            seq: stored.event.seq,
            reason,
        };
        if stored.event.seq != expected {
            return Err(bad(format!(
                "the event has the number {}, and the chain needs {expected}",
                stored.event.seq
            )));
        }
        if expected > self.head.last_seq {
            return Err(bad(format!(
                "event {expected} is past the last event {} of the header",
                self.head.last_seq
            )));
        }
        let origin = Origin {
            journal: stored.origin_journal,
            seq: stored.origin_seq,
        };
        let event = &stored.event;
        if self.chain == Chain::V1 && stored.world_id.is_some() {
            return Err(bad(
                "an event of a backup of the version 1 has an id of its world".to_owned(),
            ));
        }
        // An event of an older backup has the metadata that its streams give.
        let older = (self.chain != Chain::V3).then(|| Event {
            metadata: Metadata::of_old_streams(&event.streams),
            ..event.clone()
        });
        let event = older.as_ref().unwrap_or(event);
        let rekeyed = self
            .rekey
            .next(event, stored.world_id, origin, &stored.hash)
            .map_err(bad)?;
        // The file has no row for the streams, because the rules in use judge each line again.
        Inner::insert(
            &self.conn,
            event,
            rekeyed.key,
            rekeyed.fresh,
            origin,
            &rekeyed.hash,
        )
        .map_err(self.sqlite())?;
        self.seq = expected;
        Ok(())
    }

    fn finish(mut self: Box<Self>) -> Result<Restored, RestoreError> {
        if self.seq < self.head.last_seq {
            return Err(RestoreError::EndsEarly(self.head.last_seq));
        }
        if self.rekey.old_hash() != self.head.last_hash {
            return Err(RestoreError::BadHead(format!(
                "the last hash of the header is not the hash of event {}",
                self.seq
            )));
        }
        let memory = Connection::open_in_memory().map_err(self.sqlite())?;
        let conn = std::mem::replace(&mut self.conn, memory);
        let before = content_of(&conn, &self.new, FORMAT).map_err(opened)?;
        (self.remove)(&conn).map_err(|error| match error {
            HookError::RusqliteError(source) => self.sqlite()(source),
            HookError::Hook(reason) => RestoreError::Journal(at_file(&self.new)(reason.into())),
            other => RestoreError::Journal(at_file(&self.new)(format!("{other:?}").into())),
        })?;
        let after = content_of(&conn, &self.new, FORMAT).map_err(opened)?;
        let dropped_prompts = compare(&before, &after, &self.new).map_err(opened)?;
        conn.execute_batch("COMMIT").map_err(self.sqlite())?;
        // The check of the open, so the reopen after the rename cannot fail on the content.
        check(&conn, &self.new).map_err(opened)?;
        // The close copies the WAL into the file and removes the WAL.
        conn.close().map_err(|(_, source)| self.sqlite()(source))?;
        self.journal.swap(&self.new)?;
        // The head of the journal now: an older backup got the chain of this format, and
        // a removal of prompts gave a new id, new numbers and new hashes.
        let head = self
            .journal
            .head()
            .map_err(|error| RestoreError::Swapped(error.to_string()))?;
        Ok(Restored {
            head,
            dropped_prompts,
        })
    }
}

impl Drop for FileRestore<'_> {
    fn drop(&mut self) {
        // The connection to `new` closes before the removal of the file.
        if let Ok(memory) = Connection::open_in_memory() {
            drop(std::mem::replace(&mut self.conn, memory));
        }
        // A swap renamed the file away, so only a refused or dropped restore removes one.
        remove_logged(&self.new);
        self.journal.restoring.store(false, Ordering::Release);
    }
}

impl FileJournal {
    /// Puts the checked file `new` in the place of the journal file under the lock of `append`,
    /// opens it, and ends each live receiver. The rename is the point of no return: an error
    /// before it opens the old file again, and an error after it is [`RestoreError::Swapped`].
    fn swap(&self, new: &Path) -> Result<(), RestoreError> {
        let mut inner = self.lock();
        if inner.last > Seq(0) {
            return Err(RestoreError::HoldsEvents);
        }
        let sqlite = |source| {
            opened(OpenError::Sqlite {
                path: self.path.clone(),
                source,
            })
        };
        // The old connection must close before the rename, and `inner` needs a connection
        // in the meantime.
        let memory = Connection::open_in_memory().map_err(sqlite)?;
        let old = std::mem::replace(&mut inner.conn, memory);
        if let Err((old, source)) = old.close() {
            inner.conn = old;
            return Err(sqlite(source));
        }
        if let Err(source) = fs::rename(new, &self.path) {
            let renamed = OpenError::Io {
                path: self.path.clone(),
                source,
            };
            return match connect(&self.path) {
                Ok((conn, _)) => {
                    inner.conn = conn;
                    Err(opened(renamed))
                }
                Err(reopen) => Err(RestoreError::Journal(JournalError::Failed(
                    format!("{renamed}, and the journal file does not open again: {reopen}").into(),
                ))),
            };
        }
        if let Err(error) = sync_dir(&self.path) {
            tracing::warn!("the restored journal is in place, but its directory: {error}");
        }
        let (conn, checked) =
            connect(&self.path).map_err(|error| RestoreError::Swapped(error.to_string()))?;
        let streams_version = checked
            .streams_version(&self.path)
            .map_err(|error| RestoreError::Swapped(error.to_string()))?;
        inner.conn = conn;
        inner.id = checked.id;
        inner.first = checked.first;
        inner.last = checked.last;
        inner.last_hash = checked.last_hash;
        inner.last_id = checked.last_id;
        inner.worlds = checked.worlds;
        inner.restored_last = Some(checked.last);
        inner.streams_version = streams_version;
        self.versions.announce(streams_version);
        // The old sender drops, so each open receiver ends.
        inner.live = broadcast::channel(DEFAULT_CAPACITY).0;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use proptest::prelude::*;
    use tempfile::TempDir;

    use super::*;
    use crate::journal::contract::{new_event, search_for, sent};

    /// A file journal that keeps its temporary directory as long as it lives.
    struct InTemp {
        journal: FileJournal,
        _dir: TempDir,
    }

    impl Journal for InTemp {
        fn append(&self, event: &NewEvent) -> Result<Event, JournalError> {
            self.journal.append(event)
        }

        fn read(&self, from: Seq, limit: usize) -> Result<Page, JournalError> {
            self.journal.read(from, limit)
        }

        fn read_world(
            &self,
            world: &WorldName,
            from: Seq,
            limit: usize,
        ) -> Result<Vec<Event>, JournalError> {
            self.journal.read_world(world, from, limit)
        }

        fn search(&self, request: &SearchRequest) -> Result<SearchPage, JournalError> {
            self.journal.search(request)
        }

        fn rename_world(&self, old: &WorldName, new: &WorldName) -> Result<(), JournalError> {
            self.journal.rename_world(old, new)
        }

        fn world_id(&self, world: &WorldName) -> Result<Ulid, JournalError> {
            self.journal.world_id(world)
        }

        fn worlds(&self) -> Result<BTreeMap<Ulid, WorldName>, JournalError> {
            self.journal.worlds()
        }

        fn open(&self, from: Seq, limit: usize) -> Result<Opened, JournalError> {
            self.journal.open(from, limit)
        }

        fn set_streams(
            &self,
            world: &WorldName,
            change: &crate::journal::StreamsChange,
        ) -> Result<(), JournalError> {
            self.journal.set_streams(world, change)
        }

        fn stream_rules(
            &self,
            world: &WorldName,
        ) -> Result<Option<crate::journal::Fingerprint>, JournalError> {
            self.journal.stream_rules(world)
        }

        fn stream_versions(&self) -> &crate::journal::StreamVersions {
            self.journal.stream_versions()
        }

        fn last(&self) -> Seq {
            self.journal.last()
        }

        fn journal_id(&self) -> Ulid {
            self.journal.journal_id()
        }
    }

    fn make() -> Arc<dyn Journal> {
        let dir = tempfile::tempdir().unwrap();
        let journal = FileJournal::open(&dir.path().join("j.db")).unwrap();
        Arc::new(InTemp { journal, _dir: dir })
    }

    // Each case makes a journal file, and its time is the time of the writes. With the 256 cases of
    // the default, a test passes 60 seconds on a disk that other programs use.
    crate::journal_contract!(make, proptest: ProptestConfig::with_cases(32));

    /// A directory with the journal file `j.db` that holds `count` events of `alpha/aria`.
    fn file_of(count: u64) -> (TempDir, PathBuf) {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("j.db");
        let journal = FileJournal::open(&path).unwrap();
        for i in 1..=count {
            journal
                .append(&new_event("alpha/aria", &i.to_string()))
                .unwrap();
        }
        (dir, path)
    }

    /// Runs `sql` on the file at `path` through a plain connection, as a hand edit does.
    fn edit(path: &Path, sql: &str) {
        Connection::open(path).unwrap().execute_batch(sql).unwrap();
    }

    /// Opens `path`, expects the refusal of the chain at `seq`, and expects the bytes of the
    /// file to stay the same.
    fn refused_at(path: &Path, seq: u64) {
        let before = fs::read(path).unwrap();
        let error = FileJournal::open(path).err().expect("the open is refused");
        assert!(
            matches!(error, OpenError::Chain { seq: at, .. } if at == seq),
            "{error}"
        );
        let text = error.to_string();
        assert!(text.contains(&format!("event {seq}")), "{text}");
        assert_eq!(fs::read(path).unwrap(), before);
    }

    #[test]
    fn events_outlive_a_reopen() {
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        let written: Vec<Event> = (1..=5)
            .map(|i| {
                journal
                    .append(&new_event("alpha/aria", &i.to_string()))
                    .unwrap()
            })
            .collect();
        let id = journal.journal_id();
        drop(journal);
        let journal = FileJournal::open(&path).unwrap();
        let page = journal.read(Seq(1), 10).unwrap();
        assert_eq!(page.events, written);
        assert_eq!((page.first, page.last), (Seq(1), Seq(5)));
        assert_eq!(journal.journal_id(), id);
        let next = journal.append(&new_event("alpha/aria", "6")).unwrap();
        assert_eq!(next.seq, Seq(6));
    }

    #[test]
    fn an_internal_stream_outlives_a_reopen() {
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        let mut event = new_event("alpha/aria", "Bob");
        event.metadata = Metadata::player_names();
        let written = journal.append(&event).unwrap();
        drop(journal);
        let journal = FileJournal::open(&path).unwrap();
        assert_eq!(journal.read(Seq(1), 10).unwrap().events, [written]);
    }

    fn pages() -> Streams {
        Streams::new([StreamName::new("pages").unwrap()]).unwrap()
    }

    /// The change that puts the event `seq` in the stream `pages`.
    fn into_pages(seq: u64) -> StreamsChange {
        StreamsChange {
            lines: vec![(Seq(seq), pages())],
            rules: Some(Fingerprint::new([1; 32])),
        }
    }

    #[test]
    fn a_failed_change_of_the_streams_changes_nothing() {
        let (_dir, path) = file_of(2);
        let journal = FileJournal::open(&path).unwrap();
        let world: WorldName = "alpha/aria".parse().unwrap();
        // The write of the rules comes after the write of the lines.
        let stop = "CREATE TEMP TRIGGER stop BEFORE INSERT ON stream_rules \
                    BEGIN SELECT RAISE(ABORT, 'the disk is full'); END";
        journal.lock().conn.execute_batch(stop).unwrap();
        let state = || {
            let opened = journal.open(Seq(1), 10).unwrap();
            let rules = journal.stream_rules(&world).unwrap();
            (opened.events, opened.streams_version, rules)
        };
        let before = state();
        let announced = journal.stream_versions().subscribe();
        let error = journal.set_streams(&world, &into_pages(1)).unwrap_err();
        assert!(error.cause().contains("the disk is full"), "{error:?}");
        assert_eq!(state(), before);
        assert!(!announced.has_changed().unwrap());
    }

    #[test]
    fn a_change_of_the_streams_keeps_the_chain() {
        let (_dir, path) = file_of(2);
        let journal = FileJournal::open(&path).unwrap();
        let world: WorldName = "alpha/aria".parse().unwrap();
        let before = (journal.head().unwrap(), journal.stored(Seq(1), 10).unwrap());
        journal.set_streams(&world, &into_pages(1)).unwrap();
        let hashes = |rows: &[StoredEvent]| rows.iter().map(|row| row.hash).collect::<Vec<_>>();
        let after = journal.stored(Seq(1), 10).unwrap();
        assert_eq!(journal.head().unwrap(), before.0);
        assert_eq!(hashes(&after), hashes(&before.1));
        let version = journal.open(Seq(1), 10).unwrap().streams_version;
        drop(journal);
        // The open checks the chain, and the streams and their version outlive it.
        let journal = FileJournal::open(&path).unwrap();
        let opened = journal.open(Seq(1), 10).unwrap();
        let streams: Vec<_> = opened
            .events
            .into_iter()
            .map(|event| event.streams)
            .collect();
        assert_eq!(streams, [pages(), Streams::main()]);
        assert_eq!(opened.streams_version, version);
        assert_eq!(
            journal.stream_rules(&world).unwrap(),
            Some(Fingerprint::new([1; 32]))
        );
    }

    #[test]
    fn a_read_of_one_world_after_a_restart() {
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        journal.append(&new_event("alpha/aria", "a1")).unwrap();
        journal.append(&new_event("beta/bryn", "b1")).unwrap();
        drop(journal);
        let journal = FileJournal::open(&path).unwrap();
        let events = journal
            .read_world(&"alpha/aria".parse().unwrap(), Seq(1), 10)
            .unwrap();
        let texts: Vec<&str> = events.iter().map(|event| event.text.as_str()).collect();
        assert_eq!(texts, ["a1"]);
    }

    #[test]
    fn ids_after_a_reopen_sort_after_the_file() {
        let (_dir, path) = file_of(3);
        let journal = FileJournal::open(&path).unwrap();
        let last = journal.read(Seq(3), 1).unwrap().events[0].clone();
        let earlier = last.time - Duration::from_secs(3600);
        let id = journal.lock().next_id(earlier);
        assert!(id > last.id, "{id} {}", last.id);
    }

    #[test]
    fn a_changed_first_row_is_refused() {
        let (_dir, path) = file_of(5);
        edit(&path, "UPDATE events SET text = 'x' WHERE seq = 1");
        refused_at(&path, 1);
    }

    #[test]
    fn a_changed_middle_row_is_refused() {
        let (_dir, path) = file_of(5);
        edit(&path, "UPDATE events SET text = 'x' WHERE seq = 3");
        refused_at(&path, 3);
    }

    #[test]
    fn a_changed_last_row_is_refused() {
        let (_dir, path) = file_of(5);
        edit(&path, "UPDATE events SET text = 'x' WHERE seq = 5");
        refused_at(&path, 5);
    }

    #[test]
    fn a_changed_journal_id_is_refused() {
        let (_dir, path) = file_of(5);
        edit(
            &path,
            &format!(
                "UPDATE meta SET value = '{}' WHERE key = 'journal_id'",
                Ulid::generate()
            ),
        );
        refused_at(&path, 1);
    }

    #[test]
    fn a_deleted_middle_row_is_refused() {
        let (_dir, path) = file_of(5);
        edit(&path, "DELETE FROM events WHERE seq = 3");
        refused_at(&path, 3);
    }

    #[test]
    fn a_deleted_last_row_is_refused() {
        let (_dir, path) = file_of(5);
        edit(&path, "DELETE FROM events WHERE seq = 5");
        refused_at(&path, 5);
    }

    #[test]
    fn another_application_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("j.db");
        edit(
            &path,
            "PRAGMA application_id = 7; CREATE TABLE t (x INTEGER);",
        );
        let before = fs::read(&path).unwrap();
        let error = FileJournal::open(&path).err().expect("the open is refused");
        assert!(matches!(error, OpenError::NotAJournal(_)), "{error}");
        assert_eq!(fs::read(&path).unwrap(), before);
    }

    #[test]
    fn another_format_is_refused() {
        let (_dir, path) = file_of(1);
        let later = FORMAT + 1;
        edit(&path, &format!("PRAGMA user_version = {later}"));
        let before = fs::read(&path).unwrap();
        let error = FileJournal::open(&path).err().expect("the open is refused");
        assert!(
            matches!(error, OpenError::Format { found, .. } if found == later),
            "{error}"
        );
        let text = error.to_string();
        assert!(
            text.contains(&format!("format {later}")) && text.contains(&format!("format {FORMAT}")),
            "{text}"
        );
        assert_eq!(fs::read(&path).unwrap(), before);
    }

    /// The id and the name of each row of the table `worlds` of the file at `path`.
    fn world_rows(path: &Path) -> Vec<(Vec<u8>, String)> {
        let conn = Connection::open(path).unwrap();
        let mut statement = conn
            .prepare("SELECT key, name FROM worlds ORDER BY name")
            .unwrap();
        statement
            .query_map([], |row| Ok((row.get("key")?, row.get("name")?)))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    /// The id of the world of the event `seq` of the file at `path`.
    fn key_of(path: &Path, seq: i64) -> Vec<u8> {
        Connection::open(path)
            .unwrap()
            .query_row(
                "SELECT world_key FROM events WHERE seq = ?1",
                [seq],
                |row| row.get(0),
            )
            .unwrap()
    }

    #[test]
    fn the_id_outlives_a_close_of_the_file() {
        let (_dir, path) = file_of(0);
        let aria: WorldName = "alpha/aria".parse().unwrap();
        let journal = FileJournal::open(&path).unwrap();
        let id = journal.world_id(&aria).unwrap();
        drop(journal);
        assert_eq!(
            world_rows(&path),
            [(id.to_bytes().to_vec(), "alpha/aria".to_owned())]
        );
        let journal = FileJournal::open(&path).unwrap();
        assert_eq!(journal.world_id(&aria).unwrap(), id);
        assert_eq!(journal.worlds().unwrap(), [(id, aria.clone())].into());
        journal.append(&new_event("alpha/aria", "a1")).unwrap();
        drop(journal);
        assert_eq!(key_of(&path, 1), id.to_bytes());
        assert_eq!(world_rows(&path).len(), 1);
        let format: i64 = Connection::open(&path)
            .unwrap()
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        assert_eq!(format, FORMAT);
        // The open checks the chain.
        let journal = FileJournal::open(&path).unwrap();
        assert_eq!(journal.world_id(&aria).unwrap(), id);
    }

    #[test]
    fn the_first_append_makes_a_world_row() {
        let (_dir, path) = file_of(0);
        assert_eq!(world_rows(&path), []);
        let journal = FileJournal::open(&path).unwrap();
        for (world, text) in [
            ("alpha/aria", "a1"),
            ("beta/bryn", "b1"),
            ("alpha/aria", "a2"),
        ] {
            journal.append(&new_event(world, text)).unwrap();
        }
        drop(journal);
        let rows = world_rows(&path);
        let names: Vec<&str> = rows.iter().map(|(_, name)| name.as_str()).collect();
        assert_eq!(names, ["alpha/aria", "beta/bryn"]);
        assert_eq!((rows[0].0.len(), rows[1].0.len()), (16, 16));
        assert_ne!(rows[0].0, rows[1].0);
        assert_eq!(
            (key_of(&path, 1), key_of(&path, 2), key_of(&path, 3)),
            (rows[0].0.clone(), rows[1].0.clone(), rows[0].0.clone())
        );
    }

    #[test]
    fn an_event_with_no_world_row_fails_the_check() {
        let (_dir, path) = file_of(2);
        edit(&path, "DELETE FROM worlds");
        let before = fs::read(&path).unwrap();
        let error = FileJournal::open(&path).err().expect("the open is refused");
        assert!(
            matches!(error, OpenError::BadEvent { seq: 1, .. }),
            "{error}"
        );
        assert!(error.to_string().contains("worlds"), "{error}");
        assert_eq!(fs::read(&path).unwrap(), before);
    }

    #[test]
    fn a_rename_outlives_a_reopen() {
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        let recorded = journal.append(&new_event("alpha/aria", "a1")).unwrap();
        let hash = journal.head().unwrap().last_hash;
        journal
            .rename_world(
                &"alpha/aria".parse().unwrap(),
                &"gamma/gil".parse().unwrap(),
            )
            .unwrap();
        drop(journal);
        let journal = FileJournal::open(&path).unwrap();
        let events = journal
            .read_world(&"gamma/gil".parse().unwrap(), Seq(1), 10)
            .unwrap();
        assert_eq!(
            events,
            [Event {
                world: "gamma/gil".parse().unwrap(),
                ..recorded
            }]
        );
        assert_eq!(journal.head().unwrap().last_hash, hash);
    }

    #[test]
    fn the_id_of_an_event_is_the_key_of_its_row() {
        let (_dir, path) = file_of(0);
        let aria: WorldName = "alpha/aria".parse().unwrap();
        let gil: WorldName = "gamma/gil".parse().unwrap();
        let journal = FileJournal::open(&path).unwrap();
        let recorded = journal.append(&new_event("alpha/aria", "a1")).unwrap();
        let id = journal.world_id(&aria).unwrap();
        assert_eq!(recorded.world_id, Some(id));
        let read = |journal: &FileJournal| journal.read(Seq(1), 10).unwrap().events;
        assert_eq!(read(&journal), std::slice::from_ref(&recorded));
        journal.rename_world(&aria, &gil).unwrap();
        let renamed = Event {
            world: gil,
            ..recorded
        };
        assert_eq!(read(&journal), std::slice::from_ref(&renamed));
        drop(journal);
        assert_eq!(key_of(&path, 1), id.to_bytes());
        let journal = FileJournal::open(&path).unwrap();
        assert_eq!(read(&journal), std::slice::from_ref(&renamed));
        let stored = journal.stored(Seq(1), 10).unwrap().remove(0);
        assert_eq!((stored.event, stored.world_id), (renamed, Some(id)));
    }

    #[test]
    fn the_key_of_a_renamed_world_stays_at_the_next_append() {
        let (_dir, path) = file_of(1);
        let journal = FileJournal::open(&path).unwrap();
        journal
            .rename_world(
                &"alpha/aria".parse().unwrap(),
                &"gamma/gil".parse().unwrap(),
            )
            .unwrap();
        journal.append(&new_event("gamma/gil", "2")).unwrap();
        journal.append(&new_event("alpha/aria", "3")).unwrap();
        drop(journal);
        assert_eq!(key_of(&path, 1), key_of(&path, 2));
        assert_ne!(key_of(&path, 1), key_of(&path, 3));
        let names: Vec<String> = world_rows(&path)
            .into_iter()
            .map(|(_, name)| name)
            .collect();
        assert_eq!(names, ["alpha/aria", "gamma/gil"]);
        assert_eq!(FileJournal::open(&path).unwrap().last(), Seq(3));
    }

    #[test]
    fn a_held_lock_is_refused() {
        let (_dir, path) = file_of(1);
        let _first = FileJournal::open(&path).unwrap();
        let error = FileJournal::open(&path).err().expect("the open is refused");
        assert!(matches!(error, OpenError::Held(_)), "{error}");
    }

    #[test]
    fn a_failed_append_keeps_the_chain() {
        let (_dir, path) = file_of(2);
        let journal = FileJournal::open(&path).unwrap();
        let pages: i64 = journal
            .lock()
            .conn
            .pragma_query_value(None, "page_count", |row| row.get(0))
            .unwrap();
        journal
            .lock()
            .conn
            .pragma_update(None, "max_page_count", pages)
            .unwrap();
        let large = "x".repeat(64 * 1024);
        let error = journal
            .append(&new_event("alpha/aria", &large))
            .unwrap_err();
        let cause = error.cause();
        assert!(cause.contains(&path.display().to_string()), "{cause}");
        journal
            .lock()
            .conn
            .pragma_update(None, "max_page_count", 1_000_000_i64)
            .unwrap();
        assert_eq!(
            journal.append(&new_event("alpha/aria", "3")).unwrap().seq,
            Seq(3)
        );
        drop(journal);
        let journal = FileJournal::open(&path).unwrap();
        assert_eq!(journal.last(), Seq(3));
    }

    #[test]
    fn an_empty_file_reopens() {
        let (_dir, path) = file_of(0);
        let id = FileJournal::open(&path).unwrap().journal_id();
        let journal = FileJournal::open(&path).unwrap();
        assert_eq!((journal.last(), journal.journal_id()), (Seq(0), id));
        assert_eq!(
            journal.append(&new_event("alpha/aria", "1")).unwrap().seq,
            Seq(1)
        );
        drop(journal);
        assert_eq!(FileJournal::open(&path).unwrap().last(), Seq(1));
    }

    #[test]
    fn a_zero_byte_file_is_set_up() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("j.db");
        File::create(&path).unwrap();
        let journal = FileJournal::open(&path).unwrap();
        assert_eq!(
            journal.append(&new_event("alpha/aria", "1")).unwrap().seq,
            Seq(1)
        );
    }

    #[test]
    fn a_refused_file_keeps_its_wal() {
        let (_dir, path) = file_of(5);
        // A hand edit that ends with no checkpoint, as a crash of its process does.
        let conn = Connection::open(&path).unwrap();
        conn.set_db_config(DbConfig::SQLITE_DBCONFIG_NO_CKPT_ON_CLOSE, true)
            .unwrap();
        conn.execute_batch("UPDATE events SET text = 'x' WHERE seq = 3")
            .unwrap();
        drop(conn);
        let wal = beside(&path, "-wal");
        let wal_before = fs::read(&wal).unwrap();
        assert_ne!(wal_before.len(), 0, "the edit left a WAL");
        refused_at(&path, 3);
        assert_eq!(fs::read(&wal).unwrap(), wal_before);
    }

    #[test]
    fn a_wal_next_to_a_missing_file_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("j.db");
        fs::write(beside(&path, "-wal"), b"pages").unwrap();
        let error = FileJournal::open(&path).err().expect("the open is refused");
        assert!(matches!(error, OpenError::Leftover { .. }), "{error}");
        assert!(error.to_string().contains("j.db-wal"), "{error}");
        assert!(!path.exists());
    }

    #[test]
    fn a_rollback_journal_next_to_a_file_is_refused() {
        let (_dir, path) = file_of(1);
        fs::write(beside(&path, "-journal"), b"pages").unwrap();
        let before = fs::read(&path).unwrap();
        let error = FileJournal::open(&path).err().expect("the open is refused");
        assert!(matches!(error, OpenError::Leftover { .. }), "{error}");
        assert_eq!(fs::read(&path).unwrap(), before);
    }

    #[test]
    fn a_new_file_of_an_earlier_crash_is_made_again() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("j.db");
        let new = beside(&path, ".new");
        fs::write(&new, b"half").unwrap();
        fs::write(beside(&new, "-journal"), b"pages").unwrap();
        let journal = FileJournal::open(&path).unwrap();
        assert_eq!(
            journal.append(&new_event("alpha/aria", "1")).unwrap().seq,
            Seq(1)
        );
        assert!(!new.exists());
        assert!(!beside(&new, "-journal").exists());
    }

    #[test]
    fn a_linked_file_is_refused() {
        let (_dir, target) = file_of(1);
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("j.db");
        std::os::unix::fs::symlink(&target, &path).unwrap();
        let error = FileJournal::open(&path).err().expect("the open is refused");
        assert!(matches!(error, OpenError::Link(_)), "{error}");
    }

    #[test]
    fn a_directory_is_refused_and_keeps_its_mode() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("j.db");
        fs::create_dir(&path).unwrap();
        fs::set_permissions(&path, Permissions::from_mode(0o755)).unwrap();
        let error = FileJournal::open(&path).err().expect("the open is refused");
        assert!(matches!(error, OpenError::NotAFile(_)), "{error}");
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o755);
    }

    #[test]
    fn a_refused_file_is_private() {
        let (_dir, path) = file_of(2);
        edit(&path, "UPDATE events SET text = 'x' WHERE seq = 2");
        fs::set_permissions(&path, Permissions::from_mode(0o644)).unwrap();
        refused_at(&path, 2);
        let mode = fs::metadata(&path).unwrap().permissions().mode() & 0o777;
        assert_eq!(mode, 0o600);
    }

    #[test]
    fn a_bad_meta_row_names_its_key() {
        let cases = [
            (
                "UPDATE meta SET value = 'x' WHERE key = 'last_seq'",
                "last_seq",
            ),
            (
                "UPDATE meta SET value = 'x' WHERE key = 'journal_id'",
                "journal_id",
            ),
            ("DELETE FROM meta WHERE key = 'anchor_hash'", "anchor_hash"),
            (
                "UPDATE meta SET value = x'00' WHERE key = 'last_hash'",
                "last_hash",
            ),
        ];
        for (sql, key) in cases {
            let (_dir, path) = file_of(2);
            edit(&path, sql);
            let error = FileJournal::open(&path).err().expect("the open is refused");
            assert!(
                matches!(&error, OpenError::Meta { key: found, .. } if *found == key),
                "{sql}: {error}"
            );
            assert!(error.to_string().contains(key), "{error}");
        }
    }

    #[test]
    fn an_empty_journal_with_another_last_hash_names_the_row() {
        let (_dir, path) = file_of(0);
        edit(
            &path,
            "UPDATE meta SET value = zeroblob(64) WHERE key = 'last_hash'",
        );
        let error = FileJournal::open(&path).err().expect("the open is refused");
        assert!(
            matches!(
                error,
                OpenError::Meta {
                    key: "last_hash",
                    ..
                }
            ),
            "{error}"
        );
    }

    #[test]
    fn a_row_that_is_no_event_names_its_cause() {
        let (_dir, path) = file_of(3);
        edit(&path, "UPDATE events SET kind = 'nope' WHERE seq = 2");
        let error = FileJournal::open(&path).err().expect("the open is refused");
        assert!(
            matches!(error, OpenError::BadEvent { seq: 2, .. }),
            "{error}"
        );
        let text = error.to_string();
        assert!(
            text.contains("event 2") && text.contains("the kind nope"),
            "{text}"
        );
    }

    #[test]
    fn a_mode_that_sqlite_keeps_is_refused() {
        let conn = Connection::open_in_memory().unwrap();
        let error = pragma(&conn, Path::new("j.db"), "journal_mode", "WAL", "wal").unwrap_err();
        assert!(
            matches!(&error, OpenError::Mode { found, .. } if found == "memory"),
            "{error}"
        );
    }

    #[test]
    fn the_last_id_of_a_millisecond_moves_on() {
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        let now = SystemTime::now();
        let ms = u64::try_from(
            now.duration_since(SystemTime::UNIX_EPOCH)
                .unwrap()
                .as_millis(),
        )
        .unwrap();
        let last = Ulid::from_parts(ms, (1 << 80) - 1);
        journal.lock().last_id = Some(last);
        let id = journal.lock().next_id(now);
        assert!(id > last, "{id} {last}");
    }

    #[test]
    fn the_file_is_named() {
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        assert_eq!(journal.file(), Some(path.as_path()));
    }

    #[test]
    fn the_header_check_of_a_restart() {
        let dir = tempfile::tempdir().unwrap();
        assert!(FileJournal::check_header(&dir.path().join("none.db")).is_ok());
        let empty = dir.path().join("empty.db");
        File::create(&empty).unwrap();
        assert!(FileJournal::check_header(&empty).is_ok());
        let (_held_dir, held) = file_of(2);
        let _open = FileJournal::open(&held).unwrap();
        assert!(FileJournal::check_header(&held).is_ok());
        let (_format_dir, format) = file_of(1);
        edit(&format, &format!("PRAGMA user_version = {}", FORMAT + 1));
        assert!(matches!(
            FileJournal::check_header(&format),
            Err(OpenError::Format { found, .. }) if found == FORMAT + 1
        ));
        let (_older_dir, older) = file_of(1);
        edit(&older, "PRAGMA user_version = 1");
        assert!(FileJournal::check_header(&older).is_ok());
        let (_zero_dir, zero) = file_of(1);
        edit(&zero, "PRAGMA user_version = 0");
        assert!(matches!(
            FileJournal::check_header(&zero),
            Err(OpenError::NotAJournal(_))
        ));
        let other = dir.path().join("other.db");
        edit(
            &other,
            "PRAGMA application_id = 7; CREATE TABLE t (x INTEGER);",
        );
        assert!(matches!(
            FileJournal::check_header(&other),
            Err(OpenError::NotAJournal(_))
        ));
        let text = dir.path().join("text.db");
        fs::write(&text, b"not a database").unwrap();
        assert!(matches!(
            FileJournal::check_header(&text),
            Err(OpenError::NotAJournal(_))
        ));
    }

    /// The hash of an event, written again here from the byte layout of the decision page
    /// `docs/src/content/docs/decisions/journal-storage.md`, apart from [`link`].
    fn expected_hash(previous: &[u8], row: &rusqlite::Row<'_>) -> Vec<u8> {
        fn len(value: &[u8]) -> [u8; 8] {
            (value.len() as u64).to_be_bytes()
        }
        let seq: i64 = row.get("seq").unwrap();
        let id: Vec<u8> = row.get("id").unwrap();
        let origin_journal: Vec<u8> = row.get("origin_journal").unwrap();
        let origin_seq: i64 = row.get("origin_seq").unwrap();
        let time: i64 = row.get("time_ns").unwrap();
        let depth: i64 = row.get("depth").unwrap();
        let metadata: Option<String> = row.get("metadata").unwrap();
        let mut message = previous.to_vec();
        message.extend(seq.to_be_bytes());
        message.extend(&id);
        message.extend(&origin_journal);
        message.extend(origin_seq.to_be_bytes());
        let world_id: Vec<u8> = row.get("world_key").unwrap();
        message.extend(&world_id);
        for column in ["kind", "source", "text"] {
            let value: String = row.get(column).unwrap();
            message.extend(len(value.as_bytes()));
            message.extend(value.as_bytes());
        }
        message.extend(time.to_be_bytes());
        message.extend(depth.to_be_bytes());
        let metadata: BTreeMap<String, String> =
            metadata.map_or_else(BTreeMap::new, |text| serde_json::from_str(&text).unwrap());
        message.extend((metadata.len() as u64).to_be_bytes());
        for text in metadata.iter().flat_map(|(key, value)| [key, value]) {
            message.extend(len(text.as_bytes()));
            message.extend(text.as_bytes());
        }
        Sha3_512::digest(&message).to_vec()
    }

    fn new_events() -> impl Strategy<Value = Vec<NewEvent>> {
        let name = "[a-z]{2,6}".prop_filter_map("a stream name", |name| {
            StreamName::new(&format!("s{name}")).ok()
        });
        let event = (
            prop::sample::select(vec!["alpha/aria", "beta/bryn"]),
            prop::sample::select(EventKind::ALL.to_vec()),
            prop::sample::select(Source::ALL.to_vec()),
            any::<String>(),
            any::<u8>(),
            prop::collection::vec(name, 1..=8),
            prop::collection::btree_map("[a-z]{1,3}(\\.[a-z]{1,3})?", any::<String>(), 0..3),
        )
            .prop_filter_map(
                "streams",
                |(world, kind, source, text, depth, names, keys)| {
                    Some(NewEvent {
                        world: world.parse().ok()?,
                        kind,
                        source,
                        text,
                        depth,
                        metadata: Metadata::new(keys).ok()?,
                        streams: Streams::new(names).ok()?,
                        ways: mu_config::Ways::NONE,
                    })
                },
            );
        prop::collection::vec(event, 1..12)
    }

    /// The header and the stored events of the journal file at `path`.
    fn backup_of(path: &Path) -> (Head, Vec<StoredEvent>) {
        let journal = FileJournal::open(path).unwrap();
        (
            journal.head().unwrap(),
            journal.stored(Seq(1), 1000).unwrap(),
        )
    }

    fn restore_all(
        journal: &dyn Journal,
        head: &Head,
        events: &[StoredEvent],
    ) -> Result<Restored, RestoreError> {
        let mut restore = journal.restore(head, Chain::V3)?;
        for stored in events {
            restore.event(stored)?;
        }
        restore.finish()
    }

    /// The number of each entry of the index of the file at `path` that holds `window`.
    fn index_rows(path: &Path, window: &str) -> Vec<i64> {
        let conn = Connection::open(path).unwrap();
        let mut statement = conn
            .prepare("SELECT rowid FROM line_index WHERE line_index MATCH ?1 ORDER BY rowid")
            .unwrap();
        statement
            .query_map([format!("\"{window}\"")], |row| row.get(0))
            .unwrap()
            .collect::<Result<_, _>>()
            .unwrap()
    }

    /// The text of each line of `page`.
    fn lines(page: &SearchPage) -> Vec<&str> {
        page.events
            .iter()
            .map(|event| event.text.as_str())
            .collect()
    }

    #[test]
    fn each_path_into_the_file_fills_the_index() {
        // A record. The line of the game has a color code and uppercase letters, and the
        // prompt is no line.
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        journal
            .append(&new_event("alpha/aria", "A D\u{1b}[31mRA\u{1b}[0mgon"))
            .unwrap();
        journal.append(&sent("alpha/aria", "look dragon")).unwrap();
        let prompt = NewEvent {
            kind: EventKind::Prompt,
            ..new_event("alpha/aria", "dragon>")
        };
        journal.append(&prompt).unwrap();
        drop(journal);
        assert_eq!(index_rows(&path, "dra"), [1, 2]);

        // A restore of a backup.
        let (head, stored) = backup_of(&path);
        let (_target_dir, target) = file_of(0);
        let journal = FileJournal::open(&target).unwrap();
        restore_all(&journal, &head, &stored).unwrap();
        drop(journal);
        assert_eq!(index_rows(&target, "dra"), [1, 2]);
    }

    #[test]
    fn a_short_word_reads_in_steps() {
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        for text in ["The ox sleeps.", "The cow sleeps."] {
            journal.append(&new_event("alpha/aria", text)).unwrap();
        }
        let short = journal
            .search(&search_for(Some("alpha/aria"), "ox"))
            .unwrap();
        assert_eq!(
            (lines(&short), short.indexed, short.examined),
            (vec!["The ox sleeps."], false, 2)
        );
        let long = journal
            .search(&search_for(Some("alpha/aria"), "cow"))
            .unwrap();
        assert_eq!(
            (lines(&long), long.indexed, long.examined),
            (vec!["The cow sleeps."], true, 1)
        );
    }

    #[test]
    fn a_long_query_takes_at_most_32_windows() {
        let word = "abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJ";
        let expression = index_expression(&Query::new(word)).unwrap();
        assert_eq!(expression.matches(" AND ").count() + 1, WINDOWS);
        // The first 34 characters hold each window of the expression, and not the word.
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        for text in [&word[..34], word] {
            journal.append(&new_event("alpha/aria", text)).unwrap();
        }
        let page = journal
            .search(&search_for(Some("alpha/aria"), word))
            .unwrap();
        assert_eq!(
            (lines(&page), page.indexed, page.examined),
            (vec![word], true, 2)
        );
    }

    #[test]
    fn a_window_goes_into_the_expression_one_time() {
        assert_eq!(
            index_expression(&Query::new("bonbon Bonbon")).as_deref(),
            Some(r#""bon" AND "onb" AND "nbo""#)
        );
    }

    #[test]
    fn an_indexed_search_reads_after_a_number() {
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        for i in 1..=5 {
            journal
                .append(&new_event("alpha/aria", &format!("dragon {i}")))
                .unwrap();
        }
        let after = |seq: u64| {
            let request = SearchRequest {
                start: SearchStart::After(Seq(seq)),
                step: 2,
                ..search_for(Some("alpha/aria"), "dragon")
            };
            journal.search(&request).unwrap()
        };
        let first = after(2);
        assert_eq!(
            (lines(&first), first.next, first.indexed),
            (vec!["dragon 3", "dragon 4"], Some(Seq(4)), true)
        );
        let second = after(4);
        assert_eq!(
            (lines(&second), second.next, second.indexed),
            (vec!["dragon 5"], None, true)
        );
    }

    #[test]
    fn stored_rows_hold_origin_and_hash() {
        let (_dir, path) = file_of(3);
        let (head, stored) = backup_of(&path);
        assert_eq!(stored.len(), 3);
        for (i, row) in stored.iter().enumerate() {
            assert_eq!(row.event.seq, Seq(i as u64 + 1));
            assert_eq!(
                (row.origin_journal, row.origin_seq),
                (head.journal_id, row.event.seq)
            );
        }
        assert_eq!(stored[2].hash, head.last_hash);
    }

    #[test]
    fn stored_rows_start_at_from() {
        let (_dir, path) = file_of(5);
        let journal = FileJournal::open(&path).unwrap();
        let seqs: Vec<Seq> = journal
            .stored(Seq(4), 10)
            .unwrap()
            .iter()
            .map(|row| row.event.seq)
            .collect();
        assert_eq!(seqs, [Seq(4), Seq(5)]);
    }

    #[test]
    fn head_names_the_journal() {
        let (_dir, path) = file_of(2);
        let journal = FileJournal::open(&path).unwrap();
        let id = journal.journal_id();
        let head = journal.head().unwrap();
        assert_eq!(
            (
                head.journal_id,
                head.created_ms,
                head.anchor_seq,
                head.anchor_hash,
                head.last_seq
            ),
            (
                id,
                i64::try_from(id.timestamp_ms()).unwrap(),
                Seq(0),
                genesis(id),
                Seq(2)
            )
        );
    }

    #[test]
    fn an_empty_head_names_the_anchor() {
        let (_dir, path) = file_of(0);
        let head = FileJournal::open(&path).unwrap().head().unwrap();
        assert_eq!((head.last_seq, head.last_hash), (Seq(0), head.anchor_hash));
    }

    #[test]
    fn a_restore_copies_the_identity() {
        for count in [5, 0] {
            let (_source, from) = file_of(count);
            let (head, stored) = backup_of(&from);
            let (_dir, path) = file_of(0);
            let journal = FileJournal::open(&path).unwrap();
            assert_eq!(restore_all(&journal, &head, &stored).unwrap().head, head);
            assert_eq!(journal.journal_id(), head.journal_id);
            assert_eq!(journal.head().unwrap(), head);
            assert_eq!(journal.stored(Seq(1), 1000).unwrap(), stored);
            drop(journal);
            assert_eq!(backup_of(&path), (head, stored));
        }
    }

    #[test]
    fn the_journal_goes_on_after_a_restore() {
        let (_source, from) = file_of(5);
        let (head, stored) = backup_of(&from);
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        restore_all(&journal, &head, &stored).unwrap();
        let event = journal.append(&new_event("alpha/aria", "6")).unwrap();
        assert_eq!(event.seq, Seq(6));
        drop(journal);
        assert_eq!(FileJournal::open(&path).unwrap().last(), Seq(6));
    }

    #[test]
    fn a_refused_restore_keeps_the_journal() {
        let (_source, from) = file_of(5);
        let (head, stored) = backup_of(&from);
        let mut bad_hash = stored.clone();
        bad_hash[1].hash[0] ^= 1;
        let mut changed_text = stored.clone();
        changed_text[2].event.text = "changed".to_owned();
        let past = Head {
            last_seq: Seq(4),
            last_hash: stored[3].hash,
            ..head.clone()
        };
        let changed_last = Head {
            last_hash: stored[3].hash,
            ..head.clone()
        };
        let other_id = Head {
            journal_id: Ulid::generate(),
            ..head.clone()
        };
        let cases: [(&str, &Head, &[StoredEvent]); 6] = [
            ("a bad hash", &head, &bad_hash),
            ("a changed text", &head, &changed_text),
            ("a short chain", &head, &stored[..4]),
            ("a chain past its head", &past, &stored),
            ("a changed last hash", &changed_last, &stored),
            ("another journal id", &other_id, &stored),
        ];
        for (case, head, events) in cases {
            let (_dir, path) = file_of(0);
            let journal = FileJournal::open(&path).unwrap();
            let id = journal.journal_id();
            assert!(restore_all(&journal, head, events).is_err(), "{case}");
            assert_eq!(
                (journal.journal_id(), journal.last()),
                (id, Seq(0)),
                "{case}"
            );
            assert!(!beside(&path, ".new").exists(), "{case}");
            drop(journal);
            assert_eq!(FileJournal::open(&path).unwrap().journal_id(), id, "{case}");
        }
    }

    #[test]
    fn a_restore_into_a_journal_with_events_is_refused() {
        let (_source, from) = file_of(5);
        let (head, stored) = backup_of(&from);
        let (_dir, path) = file_of(3);
        let journal = FileJournal::open(&path).unwrap();
        let id = journal.journal_id();
        let error = restore_all(&journal, &head, &stored).unwrap_err();
        assert!(matches!(error, RestoreError::HoldsEvents), "{error}");
        assert_eq!((journal.journal_id(), journal.last()), (id, Seq(3)));
    }

    #[test]
    fn an_append_during_a_restore_refuses_it() {
        let (_source, from) = file_of(5);
        let (head, stored) = backup_of(&from);
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        let id = journal.journal_id();
        let mut restore = journal.restore(&head, Chain::V3).unwrap();
        for row in &stored {
            restore.event(row).unwrap();
        }
        journal.append(&new_event("alpha/aria", "late")).unwrap();
        let error = restore.finish().unwrap_err();
        assert!(matches!(error, RestoreError::HoldsEvents), "{error}");
        assert_eq!((journal.journal_id(), journal.last()), (id, Seq(1)));
    }

    #[tokio::test]
    async fn a_restore_closes_the_live_receivers() {
        let (_source, from) = file_of(5);
        let (head, stored) = backup_of(&from);
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        let mut live = journal.open(Seq(1), 10).unwrap().live;
        restore_all(&journal, &head, &stored).unwrap();
        assert!(matches!(
            live.recv().await,
            Err(broadcast::error::RecvError::Closed)
        ));
    }

    #[test]
    fn a_stale_restore_file_is_deleted() {
        let (_source, from) = file_of(2);
        let (head, stored) = backup_of(&from);
        let (_dir, path) = file_of(0);
        fs::write(beside(&path, ".new"), "stale").unwrap();
        fs::write(beside(&path, ".new-wal"), "stale").unwrap();
        let journal = FileJournal::open(&path).unwrap();
        assert_eq!(
            (
                beside(&path, ".new").exists(),
                beside(&path, ".new-wal").exists()
            ),
            (false, false)
        );
        restore_all(&journal, &head, &stored).unwrap();
        assert_eq!(journal.last(), Seq(2));
    }

    #[test]
    fn a_header_past_the_largest_number_is_refused() {
        let (_source, from) = file_of(0);
        let (head, _) = backup_of(&from);
        let past = Head {
            anchor_seq: Seq(1 << 63),
            last_seq: Seq(1 << 63),
            ..head
        };
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        let error = journal
            .restore(&past, Chain::V3)
            .err()
            .expect("the restore is refused");
        assert!(matches!(error, RestoreError::BadHead(_)), "{error}");
    }

    #[test]
    fn a_header_with_no_event_needs_its_anchor_hash_as_last_hash() {
        let (_source, from) = file_of(0);
        let (head, _) = backup_of(&from);
        let mut other = head.last_hash;
        other[0] ^= 1;
        let changed = Head {
            last_hash: other,
            ..head
        };
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        let error = journal
            .restore(&changed, Chain::V3)
            .err()
            .expect("the restore is refused");
        assert!(matches!(error, RestoreError::BadHead(_)), "{error}");
    }

    #[test]
    fn a_second_restore_is_refused_while_the_first_runs() {
        let (_source, from) = file_of(2);
        let (head, _) = backup_of(&from);
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        let first = journal.restore(&head, Chain::V3).unwrap();
        assert!(matches!(
            journal.restore(&head, Chain::V3),
            Err(RestoreError::Busy)
        ));
        drop(first);
        assert!(journal.restore(&head, Chain::V3).is_ok());
    }

    #[test]
    fn a_world_name_with_two_ids_is_refused() {
        let (_source, from) = file_of(2);
        let (head, mut stored) = backup_of(&from);
        let other = Ulid::generate();
        let before = stored[0].hash;
        let row = &mut stored[1];
        let origin = Origin {
            journal: row.origin_journal,
            seq: row.origin_seq,
        };
        // The hash fits the other id, so only the check of the ids finds this event.
        row.hash = link(&before, &row.event, other, origin);
        row.world_id = Some(other);
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        let error = restore_all(&journal, &head, &stored).unwrap_err();
        assert_eq!(error.to_string(), "the world alpha/aria has two ids");
    }

    fn prompt(text: &str) -> NewEvent {
        NewEvent {
            kind: EventKind::Prompt,
            ..new_event("alpha/aria", text)
        }
    }

    /// A journal file with `events`, as an older build could write it.
    fn file_with(events: &[NewEvent]) -> (TempDir, PathBuf) {
        let (dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        for event in events {
            journal.append(event).unwrap();
        }
        (dir, path)
    }

    /// The number, the origin and the text of each event of `journal`.
    fn numbers(journal: &FileJournal) -> Vec<(u64, u64, String)> {
        let stored = journal.stored(Seq(1), 1000).unwrap();
        stored
            .into_iter()
            .map(|row| (row.event.seq.0, row.origin_seq.0, row.event.text))
            .collect()
    }

    /// The backup of the version 1 that holds the events of the backup `head` and `stored`: the
    /// chain of the version 1 over the same events, and no id of a world.
    fn version_1(mut head: Head, mut stored: Vec<StoredEvent>) -> (Head, Vec<StoredEvent>) {
        head.anchor_hash = genesis_in(Chain::V1, head.journal_id);
        let mut hash = head.anchor_hash;
        for row in &mut stored {
            let origin = Origin {
                journal: row.origin_journal,
                seq: row.origin_seq,
            };
            hash = link_in(Chain::V1, &hash, &row.event, Ulid::nil(), origin);
            row.hash = hash;
            row.world_id = None;
            row.event.world_id = None;
        }
        head.last_hash = hash;
        (head, stored)
    }

    /// The id of the world that each event of `journal` holds, in a read and as a stored event.
    fn ids_of(journal: &FileJournal) -> Vec<(Option<Ulid>, Option<Ulid>)> {
        let events = journal.read(Seq(1), 1000).unwrap().events;
        let stored = journal.stored(Seq(1), 1000).unwrap();
        assert_eq!(events.len(), stored.len());
        events
            .iter()
            .zip(&stored)
            .map(|(event, row)| {
                assert_eq!(row.event, *event);
                (event.world_id, row.world_id)
            })
            .collect()
    }

    #[test]
    fn a_restored_event_holds_the_id_of_its_world() {
        let aria: WorldName = "alpha/aria".parse().unwrap();
        let (_source, from) = file_of(2);
        let (head, stored) = backup_of(&from);
        let old = stored[0].world_id;
        assert!(old.is_some());

        // A backup of the current version names the id of each world.
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        assert_ne!(Some(journal.world_id(&aria).unwrap()), old);
        restore_all(&journal, &head, &stored).unwrap();
        assert_eq!(Some(journal.world_id(&aria).unwrap()), old);
        assert_eq!(ids_of(&journal), [(old, old); 2]);

        // A backup of the version 1 names no id, so the restore makes one.
        let (head, stored) = version_1(head, stored);
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        let mut restore = journal.restore(&head, Chain::V1).unwrap();
        for row in &stored {
            restore.event(row).unwrap();
        }
        restore.finish().unwrap();
        let new = Some(journal.world_id(&aria).unwrap());
        assert_ne!(new, old);
        assert_eq!(ids_of(&journal), [(new, new); 2]);
    }

    #[test]
    fn a_version_1_backup_loses_its_empty_prompts() {
        let events = [
            new_event("alpha/aria", "1"),
            prompt("\u{1b}[0m"),
            new_event("alpha/aria", "3"),
        ];
        let (_source, from) = file_with(&events);
        let (head, stored) = backup_of(&from);
        let (head, stored) = version_1(head, stored);
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        let mut restore = journal.restore(&head, Chain::V1).unwrap();
        for row in &stored {
            restore.event(row).unwrap();
        }
        let restored = restore.finish().unwrap();
        assert_eq!(restored.dropped_prompts, 1);
        assert_ne!(restored.head.journal_id, head.journal_id);
        assert_eq!(
            numbers(&journal),
            [(1, 1, "1".to_owned()), (2, 3, "3".to_owned())]
        );
    }

    #[test]
    fn a_backup_with_no_empty_prompt_keeps_its_identity() {
        let events = [new_event("alpha/aria", "1"), prompt("HP 10> ")];
        let (_source, from) = file_with(&events);
        let (head, stored) = backup_of(&from);
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        let restored = restore_all(&journal, &head, &stored).unwrap();
        assert_eq!(
            restored,
            Restored {
                head,
                dropped_prompts: 0
            }
        );
        assert_eq!(journal.stored(Seq(1), 10).unwrap(), stored);
    }

    #[test]
    fn a_backup_of_only_empty_prompts_restores() {
        let (_source, from) = file_with(&["", "  ", "\u{1b}[0m"].map(prompt));
        let (head, stored) = backup_of(&from);
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        let restored = restore_all(&journal, &head, &stored).unwrap();
        assert_eq!((restored.dropped_prompts, journal.last()), (3, Seq(0)));
        let next = journal.append(&new_event("alpha/aria", "next")).unwrap();
        assert_eq!(next.seq, Seq(1));
        drop(journal);
        assert_eq!(FileJournal::open(&path).unwrap().last(), Seq(1));
    }

    #[test]
    fn a_restore_that_loses_a_line_is_refused() {
        let events = [
            new_event("alpha/aria", "1"),
            prompt("\u{1b}[0m"),
            new_event("alpha/aria", "3"),
        ];
        let (_source, from) = file_with(&events);
        let (head, stored) = backup_of(&from);
        let (_dir, path) = file_of(0);
        let journal = FileJournal::open(&path).unwrap();
        let id = journal.journal_id();
        let mut restore = Box::new(journal.start_restore(&head, Chain::V3).unwrap());
        restore.remove = |conn| {
            migrate::remove_events(conn, Chain::V3, migrate::PAGE, |event| {
                is_empty_prompt(event) || event.text == "3"
            })
        };
        for row in &stored {
            restore.event(row).unwrap();
        }
        let error = restore.finish().unwrap_err();
        assert!(error.to_string().contains("does not match"), "{error}");
        assert_eq!((journal.journal_id(), journal.last()), (id, Seq(0)));
        assert!(!beside(&path, ".new").exists());
        drop(journal);
        assert_eq!(FileJournal::open(&path).unwrap().journal_id(), id);
    }

    proptest! {
        #![proptest_config(ProptestConfig::with_cases(32))]

        #[test]
        fn chain_holds_for_any_events(events in new_events()) {
            let (_dir, path) = file_of(0);
            let journal = FileJournal::open(&path).unwrap();
            let id = journal.journal_id();
            let written: Vec<Event> =
                events.iter().map(|event| journal.append(event).unwrap()).collect();
            drop(journal);
            let conn = Connection::open(&path).unwrap();
            let mut previous = {
                let mut message = b"mu-journal-v3\0".to_vec();
                message.extend(id.to_bytes());
                Sha3_512::digest(&message).to_vec()
            };
            let mut statement = conn.prepare("SELECT * FROM events ORDER BY seq").unwrap();
            let mut rows = statement.query([]).unwrap();
            let mut count = 0;
            while let Some(row) = rows.next().unwrap() {
                let stored: Vec<u8> = row.get("hash").unwrap();
                let expected = expected_hash(&previous, row);
                prop_assert_eq!(&stored, &expected);
                let origin: Vec<u8> = row.get("origin_journal").unwrap();
                prop_assert_eq!(origin, id.to_bytes().to_vec());
                previous = stored;
                count += 1;
            }
            prop_assert_eq!(count, written.len());
            drop(rows);
            drop(statement);
            drop(conn);
            let journal = FileJournal::open(&path).unwrap();
            prop_assert_eq!(journal.read(Seq(1), 100).unwrap().events, written);
        }

        #[test]
        fn any_mix_of_events_restores_whole(
            events in prop::collection::vec(
                (
                    prop::sample::select(EventKind::ALL.to_vec()),
                    prop::sample::select(vec![Source::Game, Source::Player]),
                    // A text, and whether the screen shows a character of it.
                    prop::sample::select(vec![
                        ("", false),
                        ("  ", false),
                        ("\u{1b}[0m", false),
                        ("HP 10> ", true),
                    ]),
                ),
                0..14,
            ),
        ) {
            let written: Vec<_> = events
                .iter()
                .map(|(kind, source, (text, _))| NewEvent {
                    kind: *kind,
                    source: *source,
                    ..new_event("alpha/aria", text)
                })
                .collect();
            let (_source, from) = file_with(&written);
            let (head, stored) = backup_of(&from);
            // The rule, written again here: it does not call the rule of the restore.
            let kept: Vec<_> = stored
                .iter()
                .zip(&events)
                .filter(|(_, (kind, source, (_, visible)))| {
                    *kind != EventKind::Prompt || *source != Source::Game || *visible
                })
                .zip(1..)
                .map(|((row, _), seq)| {
                    let event = Event { seq: Seq(seq), ..row.event.clone() };
                    (event, row.origin_journal, row.origin_seq, row.world_id)
                })
                .collect();
            let (_dir, path) = file_of(0);
            let journal = FileJournal::open(&path).unwrap();
            let restored = restore_all(&journal, &head, &stored).unwrap();
            let dropped = stored.len() - kept.len();
            prop_assert_eq!(restored.dropped_prompts, dropped as u64);
            prop_assert_eq!(journal.journal_id() == head.journal_id, dropped == 0);
            drop(journal);
            // The open checks the chain.
            let journal = FileJournal::open(&path).unwrap();
            let now: Vec<_> = journal
                .stored(Seq(1), 1000)
                .unwrap()
                .into_iter()
                .map(|row| (row.event, row.origin_journal, row.origin_seq, row.world_id))
                .collect();
            prop_assert_eq!(now, kept);
        }
    }
}
