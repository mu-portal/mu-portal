//! The file of the presence. A lost file costs only the marks of the lines that a person saw, so
//! it stands beside the journal and not in it.

use std::path::{Path, PathBuf};
use std::time::Duration;

use mu_config::DeviceName;
use mu_config::stream::StreamName;
use mu_core::{Ulid, WorldName};
use mu_identity::key::KeyHash;
use mu_identity::private_file::{self, Kind, PrivateFileError};
use rusqlite::{Connection, OptionalExtension as _, params};
use rusqlite_migration::M;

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

/// How long a write waits for another process that locks the file, also a write that opens it. The
/// open at the start waits longer, because the presence stays in memory if it fails. The stop of the server can wait
/// for two writes, and `mu server stop` waits 5 seconds for the whole stop.
const BUSY_TIME: Duration = Duration::from_millis(500);

/// The kind of the file. The id is the bytes `mups`.
const KIND: Kind = Kind {
    application_id: 0x6d75_7073,
    migrations: &[M::up(FORMAT_1)],
    busy_time: private_file::BUSY_TIME,
};

/// The time of the last use and the current world of a device.
pub(super) type RecordRow = (i64, Option<WorldName>);

/// The state that a file holds.
#[derive(Debug, Default)]
pub(super) struct Saved {
    /// The journal of the positions, or none for a file with no write.
    pub(super) journal: Option<Ulid>,
    pub(super) records: Vec<(Key, i64, Option<WorldName>)>,
    pub(super) positions: Vec<(Owner, WorldName, StreamName, u64)>,
}

/// The rows of one write. A row with no value goes.
#[derive(Debug)]
pub(super) struct Changes {
    pub(super) journal: Ulid,
    pub(super) records: Vec<(Key, Option<RecordRow>)>,
    pub(super) positions: Vec<(Owner, WorldName, StreamName, Option<u64>)>,
}

/// The open file.
#[derive(Debug)]
pub(super) struct PresenceFile {
    path: PathBuf,
    conn: Connection,
}

/// Writes `changes` into `file`, which this makes at `path` if there is none.
pub(super) fn write(
    path: &Path,
    file: &mut Option<PresenceFile>,
    changes: &Changes,
) -> Result<(), PrivateFileError> {
    let open = match file {
        Some(open) => open,
        None => file.insert(PresenceFile::open_or_create(path)?),
    };
    open.write(changes)
}

impl PresenceFile {
    /// Opens the file at `path`, or gives none if it is missing.
    pub(super) fn open(path: &Path) -> Result<Option<Self>, PrivateFileError> {
        let conn = private_file::open(path, &KIND)?;
        conn.map(|conn| Self::new(path, conn)).transpose()
    }

    /// Opens the file at `path` for a write, and makes it if it is missing.
    fn open_or_create(path: &Path) -> Result<Self, PrivateFileError> {
        let kind = Kind {
            busy_time: BUSY_TIME,
            ..KIND
        };
        Self::new(path, private_file::open_or_create(path, &kind)?)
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

        let query = "SELECT kind, key, last_used_ms, current_world FROM records";
        let mut statement = self.conn.prepare(query).map_err(self.at())?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>("kind")?,
                    row.get::<_, String>("key")?,
                    row.get("last_used_ms")?,
                    row.get::<_, Option<String>>("current_world")?,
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

        let query = "SELECT kind, key, world, stream, seq FROM positions";
        let mut statement = self.conn.prepare(query).map_err(self.at())?;
        let rows = statement
            .query_map([], |row| {
                Ok((
                    row.get::<_, String>("kind")?,
                    row.get::<_, String>("key")?,
                    row.get::<_, String>("world")?,
                    row.get::<_, String>("stream")?,
                    row.get::<_, i64>("seq")?,
                ))
            })
            .map_err(self.at())?;
        let mut positions = Vec::new();
        for row in rows {
            let (kind, key, world, stream, seq) = row.map_err(self.at())?;
            let position = owner_of(&kind, &key)
                .zip(world.parse().ok())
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
                    "INSERT OR REPLACE INTO records (kind, key, last_used_ms, current_world)
                     VALUES (?1, ?2, ?3, ?4)",
                    params![
                        kind,
                        key,
                        last_used_ms,
                        world.as_ref().map(WorldName::as_str)
                    ],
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
            let (world, stream) = (world.as_str(), stream.as_str());
            match seq {
                // The numbers of a journal are the row ids of SQLite, so each one fits.
                Some(seq) => transaction.execute(
                    "INSERT OR REPLACE INTO positions (kind, key, world, stream, seq)
                     VALUES (?1, ?2, ?3, ?4, ?5)",
                    params![kind, key, world, stream, seq.cast_signed()],
                )?,
                None => transaction.execute(
                    "DELETE FROM positions
                     WHERE kind = ?1 AND key = ?2 AND world = ?3 AND stream = ?4",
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
