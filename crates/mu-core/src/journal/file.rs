//! The journal in one SQLite file, with a SHA3-512 hash chain over its events.

use std::error::Error;
use std::fs::{self, File, Permissions};
use std::io::{self, Read as _};
use std::os::unix::fs::{OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use mu_config::stream::{StreamName, Streams};
use rusqlite::config::DbConfig;
use rusqlite::{Connection, OpenFlags, Row, params};
use sha3::{Digest as _, Sha3_512};
use thiserror::Error;
use tokio::sync::broadcast;
use ulid::Ulid;

use super::{
    DEFAULT_CAPACITY, Head, Journal, JournalError, Opened, Page, Restore, RestoreError, StoredEvent,
};
use crate::event::{Event, EventKind, NewEvent, Seq, Source};
use crate::id::WorldId;
use crate::lock::{FileLock, LockError, lock_file};

/// The `application_id` of a journal file: the bytes `mujl`.
pub const APPLICATION_ID: i64 = 0x6d75_6a6c;

/// The format of a journal file, as its `user_version`.
pub const FORMAT: i64 = 1;

/// The text at the start of the genesis hash.
pub const GENESIS_TAG: &[u8] = b"mu-journal-v1";

/// A SHA3-512 hash.
pub type Hash = [u8; 64];

const SCHEMA: &str = "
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

const COLUMNS: &str = "seq, id, world, kind, source, text, time_ns, depth, streams";

/// The first 16 bytes of each SQLite database file.
const SQLITE_MAGIC: &[u8; 16] = b"SQLite format 3\0";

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
    /// A row of the table `events` does not read as an event.
    #[error("{}: event {seq} does not read as an event: {reason}", path.display())]
    BadEvent {
        /// The journal file.
        path: PathBuf,
        /// The number that the row holds in the chain.
        seq: u64,
        /// What is wrong with the row.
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
struct BadRow {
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
fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = path.as_os_str().to_owned();
    name.push(suffix);
    PathBuf::from(name)
}

/// The genesis hash of the journal `id`: SHA3-512 of [`GENESIS_TAG`], a zero byte and the 16
/// bytes of the id.
#[must_use]
pub fn genesis(id: Ulid) -> Hash {
    let mut hasher = Sha3_512::new();
    hasher.update(GENESIS_TAG);
    hasher.update([0]);
    hasher.update(id.to_bytes());
    hasher.finalize().into()
}

/// Where an event was first recorded: a journal and the number of the event in it.
#[derive(Clone, Copy, Debug)]
struct Origin {
    journal: Ulid,
    seq: Seq,
}

fn number(hasher: &mut Sha3_512, value: u64) {
    hasher.update(value.to_be_bytes());
}

fn bytes(hasher: &mut Sha3_512, value: &[u8]) {
    number(hasher, value.len() as u64);
    hasher.update(value);
}

/// The hash of `event` with the origin `origin`, after the hash `previous`.
fn link(previous: &Hash, event: &Event, origin: Origin) -> Hash {
    let mut hasher = Sha3_512::new();
    hasher.update(previous);
    number(&mut hasher, event.seq.0);
    hasher.update(event.id.to_bytes());
    hasher.update(origin.journal.to_bytes());
    number(&mut hasher, origin.seq.0);
    bytes(&mut hasher, event.world.to_string().as_bytes());
    bytes(&mut hasher, event.kind.name().as_bytes());
    bytes(&mut hasher, event.source.name().as_bytes());
    bytes(&mut hasher, event.text.as_bytes());
    hasher.update(time_ns(event.time).to_be_bytes());
    number(&mut hasher, u64::from(event.depth));
    let names = event.streams.names();
    number(&mut hasher, names.len() as u64);
    for name in names {
        bytes(&mut hasher, name.as_str().as_bytes());
    }
    hasher.finalize().into()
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

fn sql_seq(seq: Seq) -> i64 {
    i64::try_from(seq.0).unwrap_or(i64::MAX)
}

fn hash_of(value: &[u8]) -> Result<Hash, String> {
    value
        .try_into()
        .map_err(|_| format!("a hash has {} bytes", value.len()))
}

fn ulid_of(value: &[u8]) -> Result<Ulid, String> {
    let bytes: [u8; 16] = value
        .try_into()
        .map_err(|_| format!("an id has {} bytes", value.len()))?;
    Ok(Ulid::from_bytes(bytes))
}

/// Reads one event from a row of [`COLUMNS`].
fn event_of(row: &Row<'_>) -> rusqlite::Result<Result<Event, BadRow>> {
    let seq: i64 = row.get(0)?;
    let id: Vec<u8> = row.get(1)?;
    let world: String = row.get(2)?;
    let kind: String = row.get(3)?;
    let source: String = row.get(4)?;
    let text: String = row.get(5)?;
    let time: i64 = row.get(6)?;
    let depth: i64 = row.get(7)?;
    let streams: String = row.get(8)?;
    Ok(build(
        seq, &id, &world, &kind, &source, text, time, depth, &streams,
    )
    .map_err(|reason| BadRow { seq, reason }))
}

#[expect(
    clippy::too_many_arguments,
    reason = "one argument for each column of an event row"
)]
fn build(
    seq: i64,
    id: &[u8],
    world: &str,
    kind: &str,
    source: &str,
    text: String,
    time: i64,
    depth: i64,
    streams: &str,
) -> Result<Event, String> {
    let names = streams
        .split(' ')
        .map(StreamName::stored)
        .collect::<Result<Vec<_>, _>>()
        .map_err(str::to_owned)?;
    Ok(Event {
        seq: Seq(u64::try_from(seq).map_err(|_| format!("the number {seq}"))?),
        id: ulid_of(id)?,
        world: world
            .parse::<WorldId>()
            .map_err(|error| error.to_string())?,
        kind: EventKind::from_name(kind).ok_or_else(|| format!("the kind {kind}"))?,
        source: Source::from_name(source).ok_or_else(|| format!("the source {source}"))?,
        text,
        time: time_of(time),
        depth: u8::try_from(depth).map_err(|_| format!("the depth {depth}"))?,
        streams: Streams::new(names)?,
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
    /// The last number of the latest restore, or none with no restore.
    restored_last: Option<Seq>,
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
        let sql = format!("SELECT {COLUMNS} FROM events WHERE seq >= ?1 ORDER BY seq LIMIT ?2");
        self.rows(
            path,
            &sql,
            params![sql_seq(from.max(self.first)), limit_of(limit)],
        )
    }

    fn insert(tx: &Connection, event: &Event, origin: Origin, hash: &Hash) -> rusqlite::Result<()> {
        tx.execute(
            "INSERT INTO events (seq, id, origin_journal, origin_seq, world, kind, source, text, \
             time_ns, depth, streams, hash) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12)",
            params![
                sql_seq(event.seq),
                &event.id.to_bytes()[..],
                &origin.journal.to_bytes()[..],
                sql_seq(origin.seq),
                event.world.to_string(),
                event.kind.name(),
                event.source.name(),
                event.text,
                time_ns(event.time),
                i64::from(event.depth),
                event.streams.to_wire().join(" "),
                &hash[..],
            ],
        )?;
        tx.execute(
            "UPDATE meta SET value = ?1 WHERE key = 'last_seq'",
            params![sql_seq(event.seq)],
        )?;
        tx.execute(
            "UPDATE meta SET value = ?1 WHERE key = 'last_hash'",
            params![&hash[..]],
        )?;
        Ok(())
    }
}

fn limit_of(limit: usize) -> i64 {
    i64::try_from(limit).unwrap_or(i64::MAX)
}

/// A journal in one SQLite file that keeps every event, with a hash chain over the events. A
/// restart of the server keeps it.
pub struct FileJournal {
    inner: Mutex<Inner>,
    path: PathBuf,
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
}

/// The flags of each connection to a journal file. The open refuses a link at the file
/// itself. `SQLITE_OPEN_NOFOLLOW` would also refuse a link among the directories, such as
/// `/var` on macOS.
fn open_flags() -> OpenFlags {
    OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX
}

impl FileJournal {
    /// Opens the journal file at `path`. A missing file, or a file of zero bytes, is set up as a
    /// new journal first. The open takes the lock `<path>.lock`, gives the file the permissions
    /// 0600, checks the format and the hash chain of the file with no write, and then sets
    /// `journal_mode` to WAL. The WAL file gets the permissions 0600 too.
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
        }
        let (conn, checked) = connect(path)?;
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
                restored_last: None,
            }),
            path: path.to_owned(),
            restoring: AtomicBool::new(false),
            _lock: lock,
        })
    }

    /// The check of a restart: reads the header of the file at `path` with no lock, and checks
    /// that it is a journal of this format. A missing file or a file of zero bytes passes,
    /// because the open sets it up. The running server can hold the lock of the file.
    ///
    /// # Errors
    ///
    /// An [`OpenError`] that names the file.
    pub fn check_header(path: &Path) -> Result<(), OpenError> {
        let io = |source| OpenError::Io {
            path: path.to_owned(),
            source,
        };
        if plain_file(path)?.is_none_or(|metadata| metadata.len() == 0) {
            return Ok(());
        }
        let mut header = Vec::with_capacity(100);
        File::open(path)
            .and_then(|file| file.take(100).read_to_end(&mut header))
            .map_err(io)?;
        let field = |at: usize| {
            header
                .get(at..at + 4)
                .and_then(|bytes| <[u8; 4]>::try_from(bytes).ok())
                .map(|bytes| i64::from(i32::from_be_bytes(bytes)))
        };
        // The header keeps `user_version` at byte 60 and `application_id` at byte 68.
        if !header.starts_with(SQLITE_MAGIC) || field(68) != Some(APPLICATION_ID) {
            return Err(OpenError::NotAJournal(path.to_owned()));
        }
        match field(60) {
            Some(FORMAT) => Ok(()),
            found => Err(OpenError::Format {
                path: path.to_owned(),
                found: found.unwrap_or(0),
            }),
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
fn pragma(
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
fn leftover(path: &Path, suffix: &str) -> Result<(), OpenError> {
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
fn plain_file(path: &Path) -> Result<Option<fs::Metadata>, OpenError> {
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

fn private(path: &Path) -> Result<(), OpenError> {
    fs::set_permissions(path, Permissions::from_mode(0o600)).map_err(|source| OpenError::Io {
        path: path.to_owned(),
        source,
    })
}

/// Removes the file or the link at `path`, if there is one.
fn remove(path: &Path) -> Result<(), OpenError> {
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

fn remove_new(new: &Path) -> Result<(), OpenError> {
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
    write_schema(&mut conn, id, created_ms).map_err(sqlite)?;
    pragma(&conn, new, "journal_mode", "WAL", "wal")?;
    Ok(conn)
}

/// Renames the closed file `new` to `path` and syncs the directory. So a crash leaves no half
/// made journal at `path`, only a `new` file that the next open of the journal removes.
fn swap_in(new: &Path, path: &Path) -> Result<(), OpenError> {
    fs::rename(new, path).map_err(|source| OpenError::Io {
        path: path.to_owned(),
        source,
    })?;
    sync_dir(path)
}

/// Syncs the directory of `path`, so a rename into it survives a crash.
fn sync_dir(path: &Path) -> Result<(), OpenError> {
    let dir = path.parent().unwrap_or_else(|| Path::new("/"));
    File::open(dir)
        .and_then(|dir| dir.sync_all())
        .map_err(|source| OpenError::Io {
            path: dir.to_owned(),
            source,
        })
}

/// Writes the format, the schema and the `meta` rows of a new journal with the id `id` in one
/// transaction.
fn write_schema(conn: &mut Connection, id: Ulid, created_ms: i64) -> rusqlite::Result<()> {
    let genesis = genesis(id);
    let tx = conn.transaction()?;
    tx.pragma_update(None, "application_id", APPLICATION_ID)?;
    tx.pragma_update(None, "user_version", FORMAT)?;
    tx.execute_batch(SCHEMA)?;
    let mut insert = tx.prepare("INSERT INTO meta (key, value) VALUES (?1, ?2)")?;
    insert.execute(params!["journal_id", id.to_string()])?;
    insert.execute(params!["created_ms", created_ms])?;
    insert.execute(params!["anchor_seq", 0_i64])?;
    insert.execute(params!["anchor_hash", &genesis[..]])?;
    insert.execute(params!["last_seq", 0_i64])?;
    insert.execute(params!["last_hash", &genesis[..]])?;
    drop(insert);
    tx.commit()
}

/// The rows of the table `meta` that the check reads.
struct Meta {
    id: Ulid,
    anchor_seq: u64,
    anchor_hash: Hash,
    last_seq: u64,
    last_hash: Hash,
}

/// Reads the rows of the table `meta`, and refuses a row that is missing or does not read.
fn read_meta(conn: &Connection, path: &Path) -> Result<Meta, OpenError> {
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

/// Checks the format and the hash chain of an existing file, with no write.
fn check(conn: &Connection, path: &Path) -> Result<Checked, OpenError> {
    let sqlite = |source| OpenError::Sqlite {
        path: path.to_owned(),
        source,
    };
    let chain = |seq: u64| OpenError::Chain {
        path: path.to_owned(),
        seq,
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
    if format != FORMAT {
        return Err(OpenError::Format {
            path: path.to_owned(),
            found: format,
        });
    }
    let Meta {
        id,
        anchor_seq,
        anchor_hash,
        last_seq,
        last_hash,
    } = read_meta(conn, path)?;
    // The genesis covers the journal id, so a changed id breaks the chain at its start.
    if anchor_seq == 0 && anchor_hash != genesis(id) {
        return Err(chain(1));
    }
    let mut statement = conn
        .prepare(&format!(
            "SELECT {COLUMNS}, origin_journal, origin_seq, hash FROM events ORDER BY seq"
        ))
        .map_err(sqlite)?;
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
        let event = event_of(row)
            .map_err(sqlite)?
            .map_err(|error| bad_event(error.reason))?;
        if event.seq.0 != expected {
            return Err(chain(expected));
        }
        let origin_journal: Vec<u8> = row.get(9).map_err(sqlite)?;
        let origin_seq: i64 = row.get(10).map_err(sqlite)?;
        let stored: Vec<u8> = row.get(11).map_err(sqlite)?;
        let origin = Origin {
            journal: ulid_of(&origin_journal)
                .map_err(|reason| bad_event(format!("the origin: {reason}")))?,
            seq: Seq(u64::try_from(origin_seq)
                .map_err(|_| bad_event(format!("the origin number {origin_seq}")))?),
        };
        let computed = link(&hash, &event, origin);
        if stored != computed {
            return Err(chain(expected));
        }
        seq = expected;
        hash = computed;
        last_id = Some(event.id);
    }
    if seq != last_seq {
        return Err(chain(seq.min(last_seq) + 1));
    }
    if hash != last_hash {
        return Err(if seq == anchor_seq {
            OpenError::Meta {
                path: path.to_owned(),
                key: "last_hash",
                reason: "is not the hash of the anchor".to_owned(),
            }
        } else {
            chain(seq)
        });
    }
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
    })
}

impl Journal for FileJournal {
    fn append(&self, event: &NewEvent) -> Result<Event, JournalError> {
        let failed = at_file(&self.path);
        let mut inner = self.lock();
        let time = SystemTime::now();
        let id = inner.next_id(time);
        let event = Event {
            seq: inner.last.next(),
            id,
            world: event.world.clone(),
            kind: event.kind,
            source: event.source,
            text: event.text.clone(),
            time,
            depth: event.depth,
            streams: event.streams.clone(),
        };
        let origin = Origin {
            journal: inner.id,
            seq: event.seq,
        };
        let hash = link(&inner.last_hash, &event, origin);
        let tx = inner
            .conn
            .transaction()
            .map_err(|error| failed(error.into()))?;
        Inner::insert(&tx, &event, origin, &hash).map_err(|error| failed(error.into()))?;
        tx.commit().map_err(|error| failed(error.into()))?;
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
        world: &WorldId,
        from: Seq,
        limit: usize,
    ) -> Result<Vec<Event>, JournalError> {
        let inner = self.lock();
        let sql = format!(
            "SELECT {COLUMNS} FROM events WHERE world = ?1 AND seq >= ?2 ORDER BY seq LIMIT ?3"
        );
        inner.rows(
            &self.path,
            &sql,
            params![
                world.to_string(),
                sql_seq(from.max(inner.first)),
                limit_of(limit)
            ],
        )
    }

    fn open(&self, from: Seq, limit: usize) -> Result<Opened, JournalError> {
        let inner = self.lock();
        Ok(Opened {
            first: inner.first,
            last: inner.last,
            live: inner.live.subscribe(),
            events: inner.from(&self.path, from, limit)?,
        })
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
        })
    }

    fn stored(&self, from: Seq, limit: usize) -> Result<Vec<StoredEvent>, RestoreError> {
        let inner = self.lock();
        let failed =
            |error: Box<dyn Error + Send + Sync>| RestoreError::Journal(at_file(&self.path)(error));
        let sql = format!(
            "SELECT {COLUMNS}, origin_journal, origin_seq, hash FROM events WHERE seq >= ?1 \
             ORDER BY seq LIMIT ?2"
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
            let event = event_of(row)
                .map_err(|error| failed(error.into()))?
                .map_err(|error| failed(error.into()))?;
            let origin_journal: Vec<u8> = row.get(9).map_err(|error| failed(error.into()))?;
            let origin_seq: i64 = row.get(10).map_err(|error| failed(error.into()))?;
            let hash: Vec<u8> = row.get(11).map_err(|error| failed(error.into()))?;
            stored.push(StoredEvent {
                event,
                origin_journal: ulid_of(&origin_journal).map_err(|error| failed(error.into()))?,
                origin_seq: Seq(u64::try_from(origin_seq)
                    .map_err(|_| failed(format!("the origin number {origin_seq}").into()))?),
                hash: hash_of(&hash).map_err(|error| failed(error.into()))?,
            });
        }
        Ok(stored)
    }

    fn restore(&self, head: &Head) -> Result<Box<dyn Restore + '_>, RestoreError> {
        if head.anchor_seq == Seq(0) && head.anchor_hash != genesis(head.journal_id) {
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
                params![&head.anchor_hash[..]],
            )
            .map_err(sqlite)?;
            conn.execute(
                "UPDATE meta SET value = ?1 WHERE key = 'last_seq'",
                params![sql_seq(head.anchor_seq)],
            )
            .map_err(sqlite)?;
            conn.execute(
                "UPDATE meta SET value = ?1 WHERE key = 'last_hash'",
                params![&head.anchor_hash[..]],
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
        Ok(Box::new(FileRestore {
            journal: self,
            conn,
            new,
            head: head.clone(),
            seq: head.anchor_seq,
            hash: head.anchor_hash,
        }))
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
    /// The number and the hash of the last event that the restore took.
    seq: Seq,
    hash: Hash,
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
        let computed = link(&self.hash, &stored.event, origin);
        if computed != stored.hash {
            return Err(bad(format!(
                "the hash of event {expected} does not match the chain"
            )));
        }
        Inner::insert(&self.conn, &stored.event, origin, &computed).map_err(self.sqlite())?;
        self.seq = expected;
        self.hash = computed;
        Ok(())
    }

    fn finish(mut self: Box<Self>) -> Result<Head, RestoreError> {
        if self.seq < self.head.last_seq {
            return Err(RestoreError::EndsEarly(self.head.last_seq));
        }
        if self.hash != self.head.last_hash {
            return Err(RestoreError::BadHead(format!(
                "the last hash of the header is not the hash of event {}",
                self.seq
            )));
        }
        let memory = Connection::open_in_memory().map_err(self.sqlite())?;
        let conn = std::mem::replace(&mut self.conn, memory);
        conn.execute_batch("COMMIT").map_err(self.sqlite())?;
        // The check of the open, so the reopen after the rename cannot fail on the content.
        check(&conn, &self.new).map_err(opened)?;
        // The close copies the WAL into the file and removes the WAL.
        conn.close().map_err(|(_, source)| self.sqlite()(source))?;
        self.journal.swap(&self.new)?;
        Ok(self.head.clone())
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
        inner.conn = conn;
        inner.id = checked.id;
        inner.first = checked.first;
        inner.last = checked.last;
        inner.last_hash = checked.last_hash;
        inner.last_id = checked.last_id;
        inner.restored_last = Some(checked.last);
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
    use crate::journal::contract::new_event;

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
            world: &WorldId,
            from: Seq,
            limit: usize,
        ) -> Result<Vec<Event>, JournalError> {
            self.journal.read_world(world, from, limit)
        }

        fn open(&self, from: Seq, limit: usize) -> Result<Opened, JournalError> {
            self.journal.open(from, limit)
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

    crate::journal_contract!(make);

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
        event.streams = Streams::player_names();
        let written = journal.append(&event).unwrap();
        drop(journal);
        let journal = FileJournal::open(&path).unwrap();
        assert_eq!(journal.read(Seq(1), 10).unwrap().events, [written]);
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
        edit(&path, "PRAGMA user_version = 2");
        let before = fs::read(&path).unwrap();
        let error = FileJournal::open(&path).err().expect("the open is refused");
        assert!(
            matches!(error, OpenError::Format { found: 2, .. }),
            "{error}"
        );
        assert_eq!(fs::read(&path).unwrap(), before);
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
        edit(&format, "PRAGMA user_version = 2");
        assert!(matches!(
            FileJournal::check_header(&format),
            Err(OpenError::Format { found: 2, .. })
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
        let streams: String = row.get("streams").unwrap();
        let mut message = previous.to_vec();
        message.extend(seq.to_be_bytes());
        message.extend(&id);
        message.extend(&origin_journal);
        message.extend(origin_seq.to_be_bytes());
        for column in ["world", "kind", "source", "text"] {
            let value: String = row.get(column).unwrap();
            message.extend(len(value.as_bytes()));
            message.extend(value.as_bytes());
        }
        message.extend(time.to_be_bytes());
        message.extend(depth.to_be_bytes());
        let names: Vec<&str> = streams.split(' ').collect();
        message.extend((names.len() as u64).to_be_bytes());
        for name in names {
            message.extend(len(name.as_bytes()));
            message.extend(name.as_bytes());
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
        )
            .prop_filter_map("streams", |(world, kind, source, text, depth, names)| {
                Some(NewEvent {
                    world: world.parse().ok()?,
                    kind,
                    source,
                    text,
                    depth,
                    streams: Streams::new(names).ok()?,
                })
            });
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
    ) -> Result<Head, RestoreError> {
        let mut restore = journal.restore(head)?;
        for stored in events {
            restore.event(stored)?;
        }
        restore.finish()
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
            assert_eq!(restore_all(&journal, &head, &stored).unwrap(), head);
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
            ..head
        };
        let changed_last = Head {
            last_hash: stored[3].hash,
            ..head
        };
        let other_id = Head {
            journal_id: Ulid::generate(),
            ..head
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
        let mut restore = journal.restore(&head).unwrap();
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
            .restore(&past)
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
            .restore(&changed)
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
        let first = journal.restore(&head).unwrap();
        assert!(matches!(journal.restore(&head), Err(RestoreError::Busy)));
        drop(first);
        assert!(journal.restore(&head).is_ok());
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
                let mut message = b"mu-journal-v1\0".to_vec();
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
    }
}
