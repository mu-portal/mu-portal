//! The file of the presence. A lost file costs only the marks of the lines that a person saw, so
//! it stands beside the journal and not in it. The file names a world by its id, so a rename of a
//! world changes no row.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::Duration;

use mu_config::DeviceName;
use mu_config::sqlite::sqlite_header;
use mu_config::stream::StreamName;
use mu_core::{Ulid, WorldName};
use mu_identity::key::KeyHash;
use mu_identity::private_file::{self, Kind, PrivateFileError};
use rusqlite::{Connection, OptionalExtension as _, Transaction, params};
use rusqlite_migration::{HookResult, M};

use super::{Key, Owner};

/// The format 1.
const FORMAT_1: &str = "
CREATE TABLE IF NOT EXISTS journal (
    id INTEGER PRIMARY KEY NOT NULL CHECK (id = 1),
    journal_id TEXT NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS records (
    kind TEXT NOT NULL,
    key TEXT NOT NULL,
    last_used_ms INTEGER NOT NULL,
    current_world TEXT,
    PRIMARY KEY (kind, key)
) STRICT, WITHOUT ROWID;
CREATE TABLE IF NOT EXISTS positions (
    kind TEXT NOT NULL,
    key TEXT NOT NULL,
    world TEXT NOT NULL,
    stream TEXT NOT NULL,
    seq INTEGER NOT NULL,
    PRIMARY KEY (kind, key, world, stream)
) STRICT, WITHOUT ROWID;
";

/// The format 2, which names a world by its id. [`to_ids`] fills the new column and the new table,
/// and puts them in the place of the old ones.
const FORMAT_2: &str = "
ALTER TABLE records ADD COLUMN current_world_id TEXT;
CREATE TABLE positions_2 (
    kind TEXT NOT NULL,
    key TEXT NOT NULL,
    world_id TEXT NOT NULL,
    stream TEXT NOT NULL,
    seq INTEGER NOT NULL,
    PRIMARY KEY (kind, key, world_id, stream)
) STRICT, WITHOUT ROWID;
";

/// The id of each world that the journal holds, by its name.
pub(super) type Names = BTreeMap<WorldName, Ulid>;

/// Moves the rows of the format 1 to the format 2, in the transaction of the migration. Each
/// current world and each position gets the id that `names` holds for its name. A value whose name
/// is not in there goes, and its record stays. `gone` gets the count of the values that went.
fn to_ids(tx: &Transaction<'_>, names: &Names, gone: &AtomicU64) -> HookResult {
    let count = |query: &str| tx.query_row(query, [], |row| row.get::<_, i64>(0));
    let before = count("SELECT count(*) FROM records WHERE current_world IS NOT NULL")?
        + count("SELECT count(*) FROM positions")?;
    for (name, id) in names {
        let (name, id) = (name.as_str(), id.to_string());
        tx.execute(
            "UPDATE records SET current_world_id = ?1 WHERE current_world = ?2",
            params![id, name],
        )?;
        tx.execute(
            "INSERT INTO positions_2 (kind, key, world_id, stream, seq)
             SELECT kind, key, ?1, stream, seq FROM positions WHERE world = ?2",
            params![id, name],
        )?;
    }
    let after = count("SELECT count(*) FROM records WHERE current_world_id IS NOT NULL")?
        + count("SELECT count(*) FROM positions_2")?;
    tx.execute_batch(
        "ALTER TABLE records DROP COLUMN current_world;
         DROP TABLE positions;
         ALTER TABLE positions_2 RENAME TO positions;",
    )?;
    gone.store((before - after).cast_unsigned(), Ordering::Relaxed);
    Ok(())
}

/// How long a write waits for another process that locks the file, also a write that opens it. The
/// open at the start waits longer, because the presence stays in memory if it fails. The stop of the server can wait
/// for two writes, and `mu server stop` waits 5 seconds for the whole stop.
const BUSY_TIME: Duration = Duration::from_millis(500);

/// The `application_id` of the file: the bytes `mups`.
const APPLICATION_ID: i32 = 0x6d75_7073;

/// The format that this build writes.
const FORMAT: i64 = 2;

/// The time of the last use and the id of the current world of a device.
pub(super) type RecordRow = (i64, Option<Ulid>);

/// The state that a file holds.
#[derive(Debug, Default)]
pub(super) struct Saved {
    /// The journal of the positions, or none for a file with no write.
    pub(super) journal: Option<Ulid>,
    pub(super) records: Vec<(Key, i64, Option<Ulid>)>,
    pub(super) positions: Vec<(Owner, Ulid, StreamName, u64)>,
}

/// The rows of one write. A row with no value goes.
#[derive(Debug)]
pub(super) struct Changes {
    pub(super) journal: Ulid,
    pub(super) records: Vec<(Key, Option<RecordRow>)>,
    pub(super) positions: Vec<(Owner, Ulid, StreamName, Option<u64>)>,
}

/// The open file.
#[derive(Debug)]
pub(super) struct PresenceFile {
    path: PathBuf,
    conn: Connection,
}

/// Writes `changes` into `file`, which this makes at `path` if there is none. `names` is for a
/// file of the format 1 that this then finds there.
pub(super) fn write(
    path: &Path,
    file: &mut Option<PresenceFile>,
    names: &Arc<Names>,
    changes: &Changes,
) -> Result<(), PrivateFileError> {
    let open = match file {
        Some(open) => open,
        None => file.insert(PresenceFile::open_or_create(path, names)?),
    };
    open.write(changes)
}

/// Opens the file at `path` with `open`, which gets the kind of the file. The move of a file of
/// the format 1 reads the id of each world in `names`. After such a move, the log gets one line.
fn open_with<T>(
    path: &Path,
    names: &Arc<Names>,
    busy_time: Duration,
    open: impl FnOnce(&Kind<'_>) -> Result<T, PrivateFileError>,
) -> Result<T, PrivateFileError> {
    // A new file also runs the move, on tables with no row. It gets no line in the log.
    let from = sqlite_header(path)
        .ok()
        .flatten()
        .map(|header| header.user_version);
    let gone = Arc::new(AtomicU64::new(0));
    let to_ids = {
        let (names, gone) = (Arc::clone(names), Arc::clone(&gone));
        move |tx: &Transaction<'_>| to_ids(tx, &names, &gone)
    };
    let migrations = [M::up(FORMAT_1), M::up_with_hook(FORMAT_2, to_ids)];
    let opened = open(&Kind {
        application_id: APPLICATION_ID,
        migrations: &migrations,
        busy_time,
    })?;
    if let Some(from) = from.filter(|from| (1..FORMAT).contains(from)) {
        tracing::info!(
            "the presence file {} moved from the format {from} to the format {FORMAT}, and {} \
             values went, because the journal holds no world of their name",
            path.display(),
            gone.load(Ordering::Relaxed)
        );
    }
    Ok(opened)
}

impl PresenceFile {
    /// Opens the file at `path`, or gives none if it is missing. It moves a file of the format 1
    /// to the format of this build, with the id that `names` holds for each name of a world.
    pub(super) fn open(path: &Path, names: &Arc<Names>) -> Result<Option<Self>, PrivateFileError> {
        let conn = open_with(path, names, private_file::BUSY_TIME, |kind| {
            private_file::open(path, kind)
        })?;
        conn.map(|conn| Self::new(path, conn)).transpose()
    }

    /// Opens the file at `path` for a write, and makes it if it is missing.
    fn open_or_create(path: &Path, names: &Arc<Names>) -> Result<Self, PrivateFileError> {
        let conn = open_with(path, names, BUSY_TIME, |kind| {
            private_file::open_or_create(path, kind)
        })?;
        Self::new(path, conn)
    }

    fn new(path: &Path, conn: Connection) -> Result<Self, PrivateFileError> {
        let path = path.to_owned();
        let file = Self { path, conn };
        file.conn.busy_timeout(BUSY_TIME).map_err(file.at())?;
        Ok(file)
    }

    /// Reads each row. A value that this build does not write is damage.
    pub(super) fn load(&self) -> Result<Saved, PrivateFileError> {
        let damaged = || PrivateFileError::OtherKind(self.path.clone());
        let journal: Option<String> = self
            .conn
            .query_row("SELECT journal_id FROM journal", [], |row| row.get(0))
            .optional()
            .map_err(self.at())?;
        let journal = journal
            .map(|id| id.parse().map_err(|_| damaged()))
            .transpose()?;

        let query = "SELECT kind, key, last_used_ms, current_world_id FROM records";
        let mut statement = self.conn.prepare(query).map_err(self.at())?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>("kind")?,
                    row.get::<_, String>("key")?,
                    row.get("last_used_ms")?,
                    row.get::<_, Option<String>>("current_world_id")?,
                ))
            })
            .map_err(self.at())?;
        let mut records = Vec::new();
        for row in rows {
            let (kind, key, last_used_ms, world) = row.map_err(self.at())?;
            let Some(Owner::Device(key)) = owner_of(&kind, &key) else {
                return Err(damaged());
            };
            let world = world
                .map(|world| world.parse().map_err(|_| damaged()))
                .transpose()?;
            records.push((key, last_used_ms, world));
        }

        let query = "SELECT kind, key, world_id, stream, seq FROM positions";
        let mut statement = self.conn.prepare(query).map_err(self.at())?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>("kind")?,
                    row.get::<_, String>("key")?,
                    row.get::<_, String>("world_id")?,
                    row.get::<_, String>("stream")?,
                    row.get::<_, i64>("seq")?,
                ))
            })
            .map_err(self.at())?;
        let mut positions = Vec::new();
        for row in rows {
            let (kind, key, world, stream, seq) = row.map_err(self.at())?;
            let position = owner_of(&kind, &key)
                .zip(world.parse::<Ulid>().ok())
                .zip(StreamName::new(&stream).ok())
                .zip(u64::try_from(seq).ok())
                .map(|(((owner, world), stream), seq)| (owner, world, stream, seq));
            positions.push(position.ok_or_else(damaged)?);
        }
        Ok(Saved {
            journal,
            records,
            positions,
        })
    }

    fn write(&mut self, changes: &Changes) -> Result<(), PrivateFileError> {
        let path = self.path.clone();
        let at = |source| PrivateFileError::Sqlite {
            path: path.clone(),
            source,
        };
        self.write_rows(changes).map_err(at)
    }

    fn write_rows(&mut self, changes: &Changes) -> rusqlite::Result<()> {
        let transaction = self.conn.transaction()?;
        transaction.execute(
            "INSERT INTO journal (id, journal_id) VALUES (1, ?1)
             ON CONFLICT (id) DO UPDATE SET journal_id = excluded.journal_id
             WHERE journal_id <> excluded.journal_id",
            [changes.journal.to_string()],
        )?;
        for (key, row) in &changes.records {
            let (kind, key) = columns(key);
            match row {
                Some((last_used_ms, world)) => transaction.execute(
                    "INSERT OR REPLACE INTO records (kind, key, last_used_ms, current_world_id)
                     VALUES (?1, ?2, ?3, ?4)",
                    params![kind, key, last_used_ms, world.map(|id| id.to_string())],
                )?,
                None => transaction.execute(
                    "DELETE FROM records WHERE kind = ?1 AND key = ?2",
                    params![kind, key],
                )?,
            };
        }
        for (owner, world, stream, seq) in &changes.positions {
            let (kind, key) = match owner {
                Owner::Person => (PERSON, String::new()),
                Owner::Device(key) => columns(key),
            };
            let (world, stream) = (world.to_string(), stream.as_str());
            match seq {
                // The numbers of a journal are the row ids of SQLite, so each one fits.
                Some(seq) => transaction.execute(
                    "INSERT OR REPLACE INTO positions (kind, key, world_id, stream, seq)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![kind, key, world, stream, seq.cast_signed()],
                )?,
                None => transaction.execute(
                    "DELETE FROM positions
                     WHERE kind = ?1 AND key = ?2 AND world_id = ?3 AND stream = ?4",
                    params![kind, key, world, stream],
                )?,
            };
        }
        transaction.commit()
    }

    fn at(&self) -> impl Fn(rusqlite::Error) -> PrivateFileError + '_ {
        |source| PrivateFileError::Sqlite {
            path: self.path.clone(),
            source,
        }
    }
}

/// The column `kind` of a client on the host, of a paired device and of the person.
const HOST: &str = "host";
const PAIRED: &str = "paired";
const PERSON: &str = "person";

/// The columns `kind` and `key` of a device.
fn columns(key: &Key) -> (&'static str, String) {
    match key {
        Key::Host(name) => (HOST, name.to_string()),
        Key::Paired(hash) => (PAIRED, hash.to_string()),
    }
}

/// The owner with the columns `kind` and `key`.
fn owner_of(kind: &str, key: &str) -> Option<Owner> {
    match kind {
        HOST => DeviceName::new(key).ok().map(Key::Host).map(Owner::Device),
        PAIRED => {
            let bytes: [u8; 32] = hex::decode(key).ok()?.try_into().ok()?;
            Some(Owner::Device(Key::Paired(KeyHash::new(bytes))))
        }
        PERSON => key.is_empty().then_some(Owner::Person),
        _ => None,
    }
}
