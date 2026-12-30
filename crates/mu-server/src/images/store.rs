//! The file of the pictures: what the server keeps over a restart.
//!
//! The file is a cache, so a fault of it never stops a picture. The server replaces a damaged file
//! or one of an unknown format, one time in a run. With a file that it cannot open, read or write,
//! it keeps the pictures in memory alone. The functions of [`Store`] block, and they take the time
//! as an argument.

use std::fs::{self, DirBuilder, OpenOptions, Permissions};
use std::io;
use std::os::unix::fs::{DirBuilderExt as _, OpenOptionsExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::Duration;

use rusqlite::{
    Connection, ErrorCode, OpenFlags, OptionalExtension as _, TransactionBehavior, params,
};
use rusqlite_migration::{M, Migrations};
use sha2::{Digest as _, Sha256};

use super::Picture;

/// How long the server gives a picture after its fetch, in milliseconds: 30 days.
pub(super) const AGE_MAX_MS: i64 = 30 * 24 * 60 * 60 * 1000;

/// The `application_id` of the file: the bytes `muim`.
const APPLICATION_ID: i32 = 0x6d75_696d;

/// The schema of the format 1. Two servers can make the file at the same time, so a table that
/// exists is no error.
const FORMAT_1: &str = "
PRAGMA application_id = 1836411245;
CREATE TABLE IF NOT EXISTS pictures (
    content_id TEXT PRIMARY KEY NOT NULL,
    png BLOB NOT NULL,
    width INTEGER NOT NULL,
    height INTEGER NOT NULL,
    used_ms INTEGER NOT NULL
) STRICT;
CREATE TABLE IF NOT EXISTS urls (
    url TEXT PRIMARY KEY NOT NULL,
    content_id TEXT NOT NULL,
    fetched_ms INTEGER NOT NULL,
    used_ms INTEGER NOT NULL
) STRICT;
CREATE INDEX IF NOT EXISTS urls_content ON urls (content_id);
";

/// The format that this build reads and writes, as the `user_version` of the file.
const FORMAT: i64 = 1;

/// How long a read or a write waits for another server.
const BUSY_TIME: Duration = Duration::from_secs(1);

/// How much the file holds.
#[derive(Clone, Copy, Debug)]
pub(super) struct Limits {
    /// The bytes of all pictures together.
    pub(super) bytes: i64,
    /// The count of the URLs.
    pub(super) urls: i64,
}

impl Limits {
    /// The limits of the released server: 512 MiB and 10000 URLs.
    pub(super) const RELEASED: Self = Self {
        bytes: 512 * 1024 * 1024,
        urls: 10_000,
    };
}

/// A picture of the file, with the time of its fetch.
#[derive(Debug, PartialEq, Eq)]
pub(super) struct Stored {
    pub(super) picture: Picture,
    pub(super) fetched_ms: i64,
}

/// The file of the pictures at one path.
pub struct Store {
    path: PathBuf,
    limits: Limits,
    state: Mutex<State>,
}

#[derive(Default)]
struct State {
    conn: Option<Connection>,
    /// The server replaced the file in this run. It does so one time.
    is_replaced: bool,
    /// The server cannot use the file, so it works without it until its next start.
    is_off: bool,
}

/// Why a step on the file failed.
#[derive(Debug, thiserror::Error)]
enum Fault {
    /// Another server writes for a longer time. The file is good.
    #[error("another server uses the file")]
    Busy,
    /// The file is damaged, or it is no file of this build. A new one can take its place.
    #[error("{0}")]
    Bad(String),
    /// The server cannot open, read or write the file.
    #[error("{0}")]
    Unusable(String),
}

impl From<rusqlite::Error> for Fault {
    fn from(error: rusqlite::Error) -> Self {
        if is_busy(&error) {
            return Self::Busy;
        }
        match error.sqlite_error_code() {
            Some(
                ErrorCode::CannotOpen
                | ErrorCode::DiskFull
                | ErrorCode::PermissionDenied
                | ErrorCode::ReadOnly
                | ErrorCode::SystemIoFailure
                | ErrorCode::OutOfMemory,
            ) => Self::Unusable(error.to_string()),
            _ => Self::Bad(error.to_string()),
        }
    }
}

impl From<io::Error> for Fault {
    fn from(error: io::Error) -> Self {
        Self::Unusable(error.to_string())
    }
}

impl Store {
    /// The store in the file at `path`. This opens no file.
    #[must_use]
    pub fn new(path: PathBuf) -> Self {
        Self::with_limits(path, Limits::RELEASED)
    }

    pub(super) fn with_limits(path: PathBuf, limits: Limits) -> Self {
        Self {
            path,
            limits,
            state: Mutex::default(),
        }
    }

    /// The picture of `url`, unless it is too old at `now_ms`. This counts as a use.
    pub(super) fn get(&self, url: &str, now_ms: i64) -> Option<Stored> {
        let found = self.run(now_ms, false, |conn| {
            let found = read(conn, url, now_ms)?;
            if let Some(stored) = &found {
                let id = &stored.picture.content_id;
                if hex::encode(Sha256::digest(&stored.picture.png)) != *id {
                    forget(conn, id)?;
                    return Ok(None);
                }
                unless_busy(mark(conn, url, now_ms))?;
            }
            Ok(found)
        });
        found.flatten()
    }

    /// Counts a use of `url` at `now_ms`.
    pub(super) fn used(&self, url: &str, now_ms: i64) {
        self.run(now_ms, false, |conn| mark(conn, url, now_ms));
    }

    /// Adds `picture`, which the server fetched from `url` at `now_ms`, and drops what is too
    /// old or past the limits.
    pub fn add(&self, url: &str, picture: &Picture, now_ms: i64) {
        self.run(now_ms, true, |conn| {
            add(conn, url, picture, now_ms, self.limits)
        });
    }

    /// Runs `work` on the open file. A damaged file goes away one time, and then `work` runs
    /// again. With no file, `makes_file` says whether to make one. None stands for a file that
    /// is not there or that the server cannot use now.
    fn run<T>(
        &self,
        now_ms: i64,
        makes_file: bool,
        work: impl Fn(&mut Connection) -> rusqlite::Result<T>,
    ) -> Option<T> {
        let mut state = self.state.lock().unwrap_or_else(PoisonError::into_inner);
        loop {
            if state.is_off {
                return None;
            }
            let done = self
                .opened(&mut state, now_ms, makes_file)
                .and_then(|conn| conn.map(|conn| Ok(work(conn)?)).transpose());
            let fault = match done {
                Ok(done) => return done,
                Err(Fault::Busy) => return None,
                Err(Fault::Bad(cause)) if !state.is_replaced => {
                    state.is_replaced = true;
                    state.conn = None;
                    match self.remove() {
                        Ok(()) => {
                            tracing::warn!(
                                "the server starts a new file of the pictures at {}, because it \
                                 cannot use the old one: {cause}",
                                self.path.display()
                            );
                            continue;
                        }
                        Err(error) => error.into(),
                    }
                }
                Err(fault) => fault,
            };
            state.conn = None;
            state.is_off = true;
            tracing::warn!(
                "the server keeps its pictures in memory alone, because it cannot use {}: {fault}",
                self.path.display()
            );
        }
    }

    /// The connection of `state`, which this opens first if there is none.
    fn opened<'state>(
        &self,
        state: &'state mut State,
        now_ms: i64,
        makes_file: bool,
    ) -> Result<Option<&'state mut Connection>, Fault> {
        if state.conn.is_none() {
            if !self.has_file(makes_file)? {
                return Ok(None);
            }
            state.conn = Some(open(&self.path, now_ms)?);
        }
        Ok(state.conn.as_mut())
    }

    /// Whether there is a file, which only the user can read. `makes_file` makes one.
    fn has_file(&self, makes_file: bool) -> Result<bool, Fault> {
        match fs::symlink_metadata(&self.path) {
            Ok(metadata) if metadata.is_file() => {
                fs::set_permissions(&self.path, Permissions::from_mode(0o600))?;
                return Ok(true);
            }
            Ok(_) => return Err(Fault::Unusable("it is not a plain file".to_owned())),
            Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error.into()),
            Err(_) if !makes_file => return Ok(false),
            Err(_) => {}
        }
        if let Some(dir) = self.path.parent() {
            DirBuilder::new().recursive(true).mode(0o700).create(dir)?;
        }
        // SQLite would make the file with the permissions of the umask. The other server can make
        // it at the same time.
        OpenOptions::new()
            .write(true)
            .create(true)
            .truncate(false)
            .mode(0o600)
            .open(&self.path)?;
        Ok(true)
    }

    /// Removes the file and the files that SQLite keeps beside it.
    fn remove(&self) -> io::Result<()> {
        for end in ["-wal", "-shm", "-journal", ""] {
            let mut name = self.path.clone().into_os_string();
            name.push(end);
            match fs::remove_file(name) {
                Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(error),
                _ => {}
            }
        }
        Ok(())
    }
}

/// The state of a file of the pictures, as its header gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FileState {
    /// No file, or an empty one. The server makes it with the first picture.
    Missing,
    /// A file of the format of this build.
    Current,
    /// A file of an older format, which the server moves to the format of this build.
    Older {
        /// The format of the file.
        found: i64,
        /// The format of this build.
        supported: i64,
    },
    /// A file of a later format, which the server replaces.
    Later {
        /// The format of the file.
        found: i64,
        /// The format of this build.
        supported: i64,
    },
    /// A file that is no file of the pictures, which the server replaces.
    NotAPicturesFile,
}

/// Reads the state of the file of the pictures at `path` from its header, with no lock and no
/// write. A running server can use the file.
///
/// # Errors
///
/// The error of the read of the file.
pub fn state(path: &Path) -> io::Result<FileState> {
    match fs::metadata(path) {
        Ok(metadata) if metadata.len() == 0 => return Ok(FileState::Missing),
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(FileState::Missing),
        Err(error) => return Err(error),
    }
    let Some(header) = mu_config::sqlite::sqlite_header(path)?
        .filter(|header| header.application_id == i64::from(APPLICATION_ID))
    else {
        return Ok(FileState::NotAPicturesFile);
    };
    Ok(match header.user_version {
        FORMAT => FileState::Current,
        found if found > FORMAT => FileState::Later {
            found,
            supported: FORMAT,
        },
        found => FileState::Older {
            found,
            supported: FORMAT,
        },
    })
}

/// Opens the file at `path`, brings an empty one to the format of this build, and drops the
/// pictures that are too old at `now_ms`.
fn open(path: &Path, now_ms: i64) -> Result<Connection, Fault> {
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let mut conn = Connection::open_with_flags(path, flags)?;
    conn.busy_timeout(BUSY_TIME)?;
    let pragma = |name| conn.pragma_query_value(None, name, |row| row.get::<_, i64>(0));
    let format = pragma("user_version")?;
    let is_empty = format == 0
        && conn.query_row("SELECT count(*) = 0 FROM sqlite_schema", [], |row| {
            row.get(0)
        })?;
    let is_ours = pragma("application_id")? == i64::from(APPLICATION_ID) && format <= FORMAT;
    if !(is_ours || is_empty) {
        return Err(Fault::Bad("it has an unknown format".to_owned()));
    }
    // A write does not wait for the disk. A crash of the machine can lose the last pictures, but
    // it does not damage the file.
    conn.pragma_update_and_check(None, "journal_mode", "wal", |_| Ok(()))?;
    conn.pragma_update(None, "synchronous", "normal")?;
    Migrations::new(vec![M::up(FORMAT_1)])
        .to_latest(&mut conn)
        .map_err(|error| match error {
            rusqlite_migration::Error::RusqliteError { err, .. } => err.into(),
            error => Fault::Bad(error.to_string()),
        })?;
    unless_busy(clear_older(&mut conn, now_ms))?;
    Ok(conn)
}

/// `done`, but with no error for a write that another server held up. The file is good without
/// that write.
fn unless_busy(done: rusqlite::Result<()>) -> rusqlite::Result<()> {
    done.or_else(|error| if is_busy(&error) { Ok(()) } else { Err(error) })
}

fn is_busy(error: &rusqlite::Error) -> bool {
    matches!(
        error.sqlite_error_code(),
        Some(
            ErrorCode::DatabaseBusy
                | ErrorCode::DatabaseLocked
                | ErrorCode::FileLockingProtocolFailed
        )
    )
}

fn read(conn: &Connection, url: &str, now_ms: i64) -> rusqlite::Result<Option<Stored>> {
    conn.query_row(
        "SELECT content_id, png, width, height, fetched_ms
         FROM urls JOIN pictures USING (content_id)
         WHERE url = ?1 AND fetched_ms > ?2",
        params![url, now_ms - AGE_MAX_MS],
        |row| {
            Ok(Stored {
                picture: Picture {
                    content_id: row.get("content_id")?,
                    png: row.get("png")?,
                    width: row.get("width")?,
                    height: row.get("height")?,
                },
                fetched_ms: row.get("fetched_ms")?,
            })
        },
    )
    .optional()
}

/// Sets the time of the last use of `url` and of its picture.
fn mark(conn: &mut Connection, url: &str, now_ms: i64) -> rusqlite::Result<()> {
    let transaction = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    transaction.execute(
        "UPDATE pictures SET used_ms = ?2
         WHERE content_id = (SELECT content_id FROM urls WHERE url = ?1)",
        params![url, now_ms],
    )?;
    transaction.execute(
        "UPDATE urls SET used_ms = ?2 WHERE url = ?1",
        params![url, now_ms],
    )?;
    transaction.commit()
}

/// Deletes the picture `content_id` and its URLs.
fn forget(conn: &mut Connection, content_id: &str) -> rusqlite::Result<()> {
    let transaction = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    transaction.execute("DELETE FROM urls WHERE content_id = ?1", [content_id])?;
    transaction.execute("DELETE FROM pictures WHERE content_id = ?1", [content_id])?;
    transaction.commit()
}

/// Runs [`drop_older`] in a transaction of its own.
fn clear_older(conn: &mut Connection, now_ms: i64) -> rusqlite::Result<()> {
    let transaction = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    drop_older(&transaction, now_ms)?;
    transaction.commit()
}

/// Deletes the URLs that are too old at `now_ms`, and then the pictures with no URL.
fn drop_older(conn: &Connection, now_ms: i64) -> rusqlite::Result<()> {
    conn.execute(
        "DELETE FROM urls WHERE fetched_ms <= ?1",
        [now_ms - AGE_MAX_MS],
    )?;
    drop_unnamed(conn)
}

fn drop_unnamed(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute(
        "DELETE FROM pictures WHERE content_id NOT IN (SELECT content_id FROM urls)",
        [],
    )?;
    Ok(())
}

fn add(
    conn: &mut Connection,
    url: &str,
    picture: &Picture,
    now_ms: i64,
    limits: Limits,
) -> rusqlite::Result<()> {
    let transaction = conn.transaction_with_behavior(TransactionBehavior::Immediate)?;
    transaction.execute(
        "INSERT INTO pictures (content_id, png, width, height, used_ms)
         VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT DO UPDATE SET png = excluded.png, width = excluded.width,
             height = excluded.height, used_ms = excluded.used_ms",
        params![
            picture.content_id,
            picture.png,
            picture.width,
            picture.height,
            now_ms
        ],
    )?;
    transaction.execute(
        "INSERT INTO urls (url, content_id, fetched_ms, used_ms) VALUES (?1, ?2, ?3, ?3)
         ON CONFLICT DO UPDATE SET content_id = excluded.content_id,
             fetched_ms = excluded.fetched_ms, used_ms = excluded.used_ms",
        params![url, picture.content_id, now_ms],
    )?;
    // The new one is the first of each order, also when another one has the same time.
    transaction.execute(
        "DELETE FROM urls WHERE url IN (
             SELECT url FROM urls ORDER BY url = ?1 DESC, used_ms DESC, url LIMIT -1 OFFSET ?2)",
        params![url, limits.urls],
    )?;
    drop_older(&transaction, now_ms)?;
    transaction.execute(
        "DELETE FROM pictures WHERE content_id IN (
             SELECT content_id FROM (
                 SELECT content_id, sum(length(png)) OVER (
                     ORDER BY content_id = ?1 DESC, used_ms DESC, content_id
                     ROWS UNBOUNDED PRECEDING) AS bytes
                 FROM pictures)
             WHERE bytes > ?2)",
        params![picture.content_id, limits.bytes],
    )?;
    transaction.execute(
        "DELETE FROM urls WHERE content_id NOT IN (SELECT content_id FROM pictures)",
        [],
    )?;
    transaction.commit()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_state_of_a_missing_file() {
        let dir = tempfile::tempdir().unwrap();
        assert_eq!(
            state(&dir.path().join("images.db")).unwrap(),
            FileState::Missing
        );
    }

    #[test]
    fn the_state_of_a_current_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("images.db");
        fs::File::create(&path).unwrap();
        drop(open(&path, 0).unwrap());
        assert_eq!(state(&path).unwrap(), FileState::Current);
    }

    #[test]
    fn the_state_of_a_later_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("images.db");
        fs::File::create(&path).unwrap();
        let conn = open(&path, 0).unwrap();
        conn.pragma_update(None, "user_version", FORMAT + 1)
            .unwrap();
        drop(conn);
        assert_eq!(
            state(&path).unwrap(),
            FileState::Later {
                found: FORMAT + 1,
                supported: FORMAT
            }
        );
    }

    #[test]
    fn the_state_of_a_text_file() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("images.db");
        fs::write(&path, "keep").unwrap();
        assert_eq!(state(&path).unwrap(), FileState::NotAPicturesFile);
    }
}
