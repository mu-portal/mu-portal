//! The rule for a private path, and the open of a private SQLite file, which holds the keys of the
//! server or of a device, or the presence. Before the open moves a file to a later format, it
//! keeps a copy of the file in its old format, and [`delete_copies`] deletes these copies.

use std::fs::{self, DirBuilder, File, Metadata};
use std::io;
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use mu_config::format_copy::{self, CopyFile};
use mu_config::sqlite::sqlite_header;
use rusqlite::{Connection, OpenFlags};
use rusqlite_migration::{M, Migrations};
use thiserror::Error;

/// The usual [`Kind::busy_time`].
pub const BUSY_TIME: Duration = Duration::from_secs(5);

/// The user id of the process.
#[must_use]
pub fn current_uid() -> u32 {
    rustix::process::getuid().as_raw()
}

/// A path that is not private.
#[derive(Debug, Error)]
pub enum PrivatePathError {
    /// The path is not a directory.
    #[error("{} is not a directory", .0.display())]
    NotADirectory(PathBuf),
    /// Another user owns the path.
    #[error("{} belongs to the user id {owner}, not to {expected}", path.display())]
    Owner {
        /// The path.
        path: PathBuf,
        /// Its owner.
        owner: u32,
        /// The user id of the process.
        expected: u32,
    },
    /// The group or others have access.
    #[error("{} has the mode {mode:04o}; the group and others must have no access", path.display())]
    Open {
        /// The path.
        path: PathBuf,
        /// Its permission bits.
        mode: u32,
    },
    /// An I/O error on the path.
    #[error("{}: {source}", path.display())]
    Io {
        /// The path.
        path: PathBuf,
        /// The error.
        source: io::Error,
    },
}

/// Creates `dir` with mode 0700 if it is missing. Refuses a directory that `owner` does not
/// own, or whose mode gives access to the group or to others.
///
/// # Errors
///
/// A [`PrivatePathError`] that names `dir`.
pub fn private_dir(dir: &Path, owner: u32) -> Result<(), PrivatePathError> {
    let io = |source| PrivatePathError::Io {
        path: dir.to_owned(),
        source,
    };
    match fs::symlink_metadata(dir) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => {
            DirBuilder::new()
                .recursive(true)
                .mode(0o700)
                .create(dir)
                .map_err(io)?;
        }
        Err(error) => return Err(io(error)),
        Ok(_) => {}
    }
    checked_dir(dir, owner)
}

/// Checks that the directory `dir` is owned by `owner` and gives no access to the group or to
/// others. It creates nothing.
///
/// # Errors
///
/// A [`PrivatePathError`] that names `dir`.
pub fn checked_dir(dir: &Path, owner: u32) -> Result<(), PrivatePathError> {
    let io = |source| PrivatePathError::Io {
        path: dir.to_owned(),
        source,
    };
    let metadata = fs::symlink_metadata(dir).map_err(io)?;
    if !metadata.is_dir() {
        return Err(PrivatePathError::NotADirectory(dir.to_owned()));
    }
    only_for(dir, &metadata, owner)
}

/// Refuses a path that `owner` does not own, or whose mode gives access to the group or to others.
fn only_for(path: &Path, metadata: &Metadata, owner: u32) -> Result<(), PrivatePathError> {
    if metadata.uid() != owner {
        return Err(PrivatePathError::Owner {
            path: path.to_owned(),
            owner: metadata.uid(),
            expected: owner,
        });
    }
    let mode = metadata.mode() & 0o7777;
    if mode & 0o077 != 0 {
        return Err(PrivatePathError::Open {
            path: path.to_owned(),
            mode,
        });
    }
    Ok(())
}

/// A kind of private file. A caller whose migration reads a value of the run builds the list of
/// the migrations at the open, so the list has the lifetime `'m`.
#[derive(Clone, Copy, Debug)]
pub struct Kind<'m> {
    /// The `application_id`, which tells the kind from another SQLite file.
    pub application_id: i32,
    /// One migration for each format. The count of the migrations is the format of this build.
    pub migrations: &'m [M<'m>],
    /// How long each statement waits for another process that locks the file. The open runs more
    /// than one statement.
    pub busy_time: Duration,
}

/// A private file that `mu` does not open. `mu` leaves its bytes as they are.
#[derive(Debug, Error)]
pub enum PrivateFileError {
    /// The path is not private, or a read of it failed.
    #[error(transparent)]
    Path(#[from] PrivatePathError),
    /// The path is a symbolic link, a directory or another thing that is no file.
    #[error("{} is not a regular file", .0.display())]
    NotAFile(PathBuf),
    /// The content is not of the expected kind.
    #[error("{} is damaged, or it is no file of this kind", .0.display())]
    OtherKind(PathBuf),
    /// A later build wrote the file.
    #[error("{} has the format {found}, and this build of mu reads up to the format {supported}", path.display())]
    Later {
        /// The file.
        path: PathBuf,
        /// The format of the file.
        found: i64,
        /// The format of this build.
        supported: usize,
    },
    /// No key could be made for the file.
    #[error("{}: no new key could be made", .0.display())]
    NoKey(PathBuf),
    /// The file has an older format, and the copy of it could not be made. The file keeps its
    /// format and its bytes.
    #[error("{}: the copy of the old format, {}, could not be made: {reason}", path.display(), copy.display())]
    Copy {
        /// The file.
        path: PathBuf,
        /// The first path of a copy of this format. The copy itself can have a number after it.
        copy: PathBuf,
        /// Why the copy could not be made.
        reason: String,
    },
    /// SQLite cannot read or change the file.
    #[error("{}: {source}", path.display())]
    Sqlite {
        /// The file.
        path: PathBuf,
        /// The error.
        source: rusqlite::Error,
    },
}

/// Why copies of an older format can stay after [`delete_copies`].
#[derive(Debug, Error)]
pub enum CopiesStay {
    /// The path of each copy that could not be read or deleted, with the reason.
    #[error("these copies of an older format could not be deleted: {}", .0.join("; "))]
    Copies(Vec<String>),
    /// The directory of the file could not be read, so no copy went.
    #[error(
        "the directory {} could not be read, so copies of an older format can stay in it: {source}",
        .dir.display()
    )]
    Directory {
        /// The directory.
        dir: PathBuf,
        /// The error of the read.
        source: io::Error,
    },
}

/// What is at the path of a private file.
enum Found {
    Nothing,
    /// A file with no byte: a stop between the create and the first write leaves one.
    Empty,
    Content,
}

/// Opens the file at `path`, and brings an older format to the format of this build. Before that
/// move, it keeps a copy of the file as `<path>.format-<n>`, with the old format `<n>`, or at the
/// next free name. Another open of the file waits for the end of the move, up to
/// [`Kind::busy_time`]. With no file, or with an empty one, it gives none.
///
/// # Errors
///
/// A [`PrivateFileError`] that names `path`.
pub fn open(path: &Path, kind: &Kind<'_>) -> Result<Option<Connection>, PrivateFileError> {
    match look(path)? {
        Found::Nothing | Found::Empty => Ok(None),
        Found::Content => connect(path, kind).map(Some),
    }
}

/// Opens the file at `path` as [`open`] does, and makes it with the mode 0600 if it is missing.
/// The directory must exist.
///
/// # Errors
///
/// A [`PrivateFileError`] that names `path`.
pub fn open_or_create(path: &Path, kind: &Kind<'_>) -> Result<Connection, PrivateFileError> {
    if matches!(look(path)?, Found::Nothing) {
        let made = File::options()
            .create_new(true)
            .write(true)
            .mode(0o600)
            .open(path);
        match made {
            // Another process made the file after the look.
            Err(error) if error.kind() == io::ErrorKind::AlreadyExists => {
                look(path)?;
            }
            made => {
                made.map_err(|source| PrivatePathError::Io {
                    path: path.to_owned(),
                    source,
                })?;
            }
        }
    }
    connect(path, kind)
}

/// Checks the file at `path` with no open, so a refused file keeps its bytes.
fn look(path: &Path) -> Result<Found, PrivateFileError> {
    let metadata = match fs::symlink_metadata(path) {
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(Found::Nothing),
        metadata => metadata.map_err(|source| PrivatePathError::Io {
            path: path.to_owned(),
            source,
        })?,
    };
    if !metadata.is_file() {
        return Err(PrivateFileError::NotAFile(path.to_owned()));
    }
    only_for(path, &metadata, current_uid())?;
    Ok(if metadata.len() == 0 {
        Found::Empty
    } else {
        Found::Content
    })
}

/// Opens the checked file at `path`, after its header shows the kind and a known format.
fn connect(path: &Path, kind: &Kind<'_>) -> Result<Connection, PrivateFileError> {
    let sqlite = |source| PrivateFileError::Sqlite {
        path: path.to_owned(),
        source,
    };
    let is_empty = matches!(look(path)?, Found::Empty);
    if !is_empty {
        let header = sqlite_header(path)
            .map_err(|source| PrivatePathError::Io {
                path: path.to_owned(),
                source,
            })?
            .filter(|header| header.application_id == i64::from(kind.application_id))
            .ok_or_else(|| PrivateFileError::OtherKind(path.to_owned()))?;
        let supported = kind.migrations.len();
        if usize::try_from(header.user_version).is_ok_and(|found| found > supported) {
            return Err(PrivateFileError::Later {
                path: path.to_owned(),
                found: header.user_version,
                supported,
            });
        }
    }
    let flags = OpenFlags::SQLITE_OPEN_READ_WRITE | OpenFlags::SQLITE_OPEN_NO_MUTEX;
    let mut conn = Connection::open_with_flags(path, flags).map_err(sqlite)?;
    conn.busy_timeout(kind.busy_time).map_err(sqlite)?;
    if is_empty {
        conn.pragma_update(None, "application_id", kind.application_id)
            .map_err(sqlite)?;
    } else {
        let state: String = conn
            .pragma_query_value(None, "quick_check", |row| row.get(0))
            .map_err(sqlite)?;
        if state != "ok" {
            return Err(PrivateFileError::OtherKind(path.to_owned()));
        }
    }
    let supported = kind.migrations.len();
    let format_of = |conn: &Connection| {
        conn.pragma_query_value(None, "user_version", |row| row.get::<_, i64>(0))
            .map_err(sqlite)
    };
    let is_older = |format| usize::try_from(format).is_ok_and(|format| format < supported);
    let moves = is_older(format_of(&conn)?);
    if moves {
        lock(&conn).map_err(sqlite)?;
        // Another process can have moved the file before this one got the lock.
        let format = format_of(&conn)?;
        if usize::try_from(format).is_ok_and(|found| found > supported) {
            return Err(PrivateFileError::Later {
                path: path.to_owned(),
                found: format,
                supported,
            });
        }
        // A file of the format 0 holds no table of a format, so it has nothing to keep.
        if format != 0 && is_older(format) {
            keep_copy(&conn, path, format)?;
        }
    }
    Migrations::from_slice(kind.migrations)
        .to_latest(&mut conn)
        .map_err(|error| match error {
            rusqlite_migration::Error::RusqliteError { err, .. } => sqlite(err),
            _ => PrivateFileError::OtherKind(path.to_owned()),
        })?;
    if moves {
        conn.pragma_update(Some("main"), "locking_mode", "NORMAL")
            .map_err(sqlite)?;
        // SQLite frees the lock at the next read.
        format_of(&conn)?;
    }
    Ok(conn)
}

/// Takes the lock of the file of `conn` for more than one transaction. It lasts until the first
/// read after the mode is `NORMAL` again, or until `conn` closes.
fn lock(conn: &Connection) -> rusqlite::Result<()> {
    // The mode comes after the wait for the lock. In the mode EXCLUSIVE, each connection that
    // waits keeps a shared lock, so two of them would block each other.
    conn.execute_batch("BEGIN EXCLUSIVE")?;
    conn.pragma_update(Some("main"), "locking_mode", "EXCLUSIVE")?;
    conn.execute_batch("COMMIT")
}

/// Keeps a copy of the file at `path`, whose lock `conn` holds and which has the older format
/// `format`, as `<path>.format-<format>`. If something is at that path, the copy gets the first
/// free path with a number. A copy with the same bytes stays, and then this makes no other one.
fn keep_copy(conn: &Connection, path: &Path, format: i64) -> Result<(), PrivateFileError> {
    let copy = format_copy::copy_path(path, format);
    let part = format_copy::part_path(&copy);
    write_part(conn, &part)
        .and_then(|file| place(&file, &part, path, format))
        .map_err(|reason| {
            // The file keeps its format, so the next open replaces a part that stays.
            let _ = fs::remove_file(&part);
            PrivateFileError::Copy {
                path: path.to_owned(),
                copy,
                reason,
            }
        })
}

/// The text of an error at `path`.
fn at<E: std::fmt::Display>(path: &Path) -> impl Fn(E) -> String + '_ {
    move |error| format!("{}: {error}", path.display())
}

/// Writes a whole copy of the file of `conn` to `part`.
fn write_part(conn: &Connection, part: &Path) -> Result<File, String> {
    match fs::remove_file(part) {
        Err(error) if error.kind() != io::ErrorKind::NotFound => return Err(at(part)(error)),
        _ => {}
    }
    // SQLite writes into an empty file that exists, so the copy has the mode 0600 from its
    // first byte.
    let file = File::options()
        .create_new(true)
        .write(true)
        .mode(0o600)
        .open(part)
        .map_err(at(part))?;
    let target = part
        .to_str()
        .ok_or_else(|| at(part)("the path is not UTF-8"))?;
    conn.execute("VACUUM INTO ?1", [target]).map_err(at(part))?;
    Ok(file)
}

/// Puts `part`, which `file` has open, at the first free path of a copy of `path`. If a copy with
/// the same data exists, the part goes.
fn place(file: &File, part: &Path, path: &Path, format: i64) -> Result<(), String> {
    let copies = format_copy::copies_beside(path).map_err(at(path))?;
    let mut copies = copies
        .iter()
        .filter(|copy| copy.from == format && !copy.is_part);
    if copies.any(|copy| is_the_copy(&copy.path, part, path)) {
        return fs::remove_file(part).map_err(at(part));
    }
    let mut number = 1;
    let free = loop {
        let copy = format_copy::numbered_path(path, format, number);
        match fs::symlink_metadata(&copy) {
            Ok(_) => number += 1,
            Err(error) if error.kind() == io::ErrorKind::NotFound => break copy,
            Err(error) => return Err(at(&copy)(error)),
        }
    };
    format_copy::sync_and_rename(file, part, &free).map_err(|step| at(&step.path)(step.source))
}

/// Whether `copy` is a private file with the data of `part`. A hard link to the file at `path` is
/// no copy, because the move would change both. Nor is a file that cannot be read.
fn is_the_copy(copy: &Path, part: &Path, path: &Path) -> bool {
    let is_link = || {
        let (file, other) = (fs::metadata(path)?, fs::metadata(copy)?);
        io::Result::Ok(file.dev() == other.dev() && file.ino() == other.ino())
    };
    // The link is the first question. The close of a second descriptor of the file at `path` would
    // free the lock that SQLite holds on it.
    matches!(look(copy), Ok(Found::Content))
        && matches!(is_link(), Ok(false))
        && matches!(same_data(part, copy), Ok(true))
}

/// The place of the schema cookie in the header of a SQLite file.
const SCHEMA_COOKIE: std::ops::Range<usize> = 40..44;

/// Whether the SQLite files `one` and `other` hold the same bytes, but for the schema cookie.
/// `VACUUM INTO` adds one to it, so a copy of a copy differs from the copy only there.
fn same_data(one: &Path, other: &Path) -> io::Result<bool> {
    if fs::metadata(one)?.len() != fs::metadata(other)?.len() {
        return Ok(false);
    }
    let read = |path| {
        let mut bytes = fs::read(path)?;
        if let Some(cookie) = bytes.get_mut(SCHEMA_COOKIE) {
            cookie.fill(0);
        }
        io::Result::Ok(bytes)
    };
    Ok(read(one)? == read(other)?)
}

/// Deletes each copy of the file at `path` that a move to a later format left. A copy has the
/// `application_id` of the file, so another file at the path of a copy stays. The part of a stopped
/// copy goes by its name alone, because it can have no header.
///
/// # Errors
///
/// [`CopiesStay`] names each copy that could not be read or deleted, and the others are gone. If
/// the directory could not be read, it names the directory, and nothing is gone.
pub fn delete_copies(path: &Path, application_id: i32) -> Result<(), CopiesStay> {
    let copies = match format_copy::copies_beside(path) {
        Ok(copies) => copies,
        Err(error) if error.kind() == io::ErrorKind::NotFound => return Ok(()),
        Err(source) => {
            let dir = path.parent().unwrap_or(path).to_owned();
            return Err(CopiesStay::Directory { dir, source });
        }
    };
    let delete = |copy: &CopyFile| {
        let is_ours = copy.is_part
            || sqlite_header(&copy.path)?
                .is_some_and(|header| header.application_id == i64::from(application_id));
        if is_ours {
            fs::remove_file(&copy.path)?;
        }
        io::Result::Ok(())
    };
    let stay: Vec<String> = copies
        .iter()
        .filter_map(|copy| match delete(copy) {
            Err(error) if error.kind() != io::ErrorKind::NotFound => Some(at(&copy.path)(error)),
            _ => None,
        })
        .collect();
    if stay.is_empty() {
        Ok(())
    } else {
        Err(CopiesStay::Copies(stay))
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::{PermissionsExt as _, symlink};

    use super::*;

    const KIND: Kind = Kind {
        application_id: 0x6d75_7473,
        migrations: &[M::up("CREATE TABLE IF NOT EXISTS t (x INTEGER) STRICT;")],
        busy_time: BUSY_TIME,
    };

    /// The kind of `KIND` with a format 2, which adds the column `y`.
    const KIND_2: Kind = Kind {
        migrations: &[
            M::up("CREATE TABLE IF NOT EXISTS t (x INTEGER) STRICT;"),
            M::up("ALTER TABLE t ADD COLUMN y INTEGER;"),
        ],
        ..KIND
    };

    fn mode(path: &Path) -> u32 {
        fs::metadata(path).unwrap().mode() & 0o777
    }

    fn write(path: &Path, bytes: &[u8]) {
        fs::write(path, bytes).unwrap();
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).unwrap();
    }

    #[test]
    fn private_dir_creates_mode_0700() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("run");
        private_dir(&dir, current_uid()).unwrap();
        assert_eq!(fs::metadata(&dir).unwrap().mode() & 0o777, 0o700);
    }

    #[test]
    fn private_dir_refuses_another_owner() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("run");
        DirBuilder::new().mode(0o700).create(&dir).unwrap();
        let owner = fs::metadata(&dir).unwrap().uid();
        let error = private_dir(&dir, owner + 1).unwrap_err();
        assert!(matches!(error, PrivatePathError::Owner { .. }));
        assert!(error.to_string().contains(&dir.display().to_string()));
    }

    #[test]
    fn private_dir_refuses_group_access() {
        let root = tempfile::tempdir().unwrap();
        let dir = root.path().join("run");
        DirBuilder::new().mode(0o700).create(&dir).unwrap();
        fs::set_permissions(&dir, fs::Permissions::from_mode(0o750)).unwrap();
        let error = private_dir(&dir, current_uid()).unwrap_err();
        assert!(matches!(error, PrivatePathError::Open { mode: 0o750, .. }));
    }

    #[test]
    fn a_new_file_has_the_mode_0600() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.db");
        assert!(open(&path, &KIND).unwrap().is_none());
        assert!(!path.exists());
        open_or_create(&path, &KIND).unwrap();
        assert_eq!(mode(&path), 0o600);
        assert!(open(&path, &KIND).unwrap().is_some());
    }

    #[test]
    fn an_open_mode_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.db");
        open_or_create(&path, &KIND).unwrap();
        for bits in [0o644, 0o620] {
            fs::set_permissions(&path, fs::Permissions::from_mode(bits)).unwrap();
            let error = open(&path, &KIND).unwrap_err().to_string();
            assert!(error.contains("keys.db"), "{error}");
            assert!(error.contains(&format!("{bits:04o}")), "{error}");
        }
    }

    #[test]
    fn a_symbolic_link_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target.db");
        open_or_create(&target, &KIND).unwrap();
        let path = dir.path().join("keys.db");
        symlink(&target, &path).unwrap();
        let error = open(&path, &KIND).unwrap_err();
        assert!(matches!(error, PrivateFileError::NotAFile(_)), "{error}");
    }

    #[test]
    fn a_later_format_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.db");
        later(&path);
        let error = open(&path, &KIND).unwrap_err();
        assert!(
            matches!(
                error,
                PrivateFileError::Later {
                    found: 2,
                    supported: 1,
                    ..
                }
            ),
            "{error}"
        );
    }

    #[test]
    fn an_empty_file_is_new() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.db");
        write(&path, b"");
        assert!(open(&path, &KIND).unwrap().is_none());
        let conn = open_or_create(&path, &KIND).unwrap();
        conn.execute("INSERT INTO t VALUES (1)", []).unwrap();
    }

    #[test]
    fn a_file_that_does_not_open_keeps_its_bytes() {
        let dir = tempfile::tempdir().unwrap();
        let path = |name: &str| dir.path().join(name);
        write(&path("noise.db"), &[0xa5; 4096]);
        later(&path("later.db"));
        let other = Kind {
            application_id: KIND.application_id + 1,
            ..KIND
        };
        open_or_create(&path("other.db"), &other).unwrap();
        open_or_create(&path("page.db"), &KIND).unwrap();
        let mut bytes = fs::read(path("page.db")).unwrap();
        bytes[4096..].fill(0xa5);
        write(&path("page.db"), &bytes);

        for name in ["noise.db", "later.db", "other.db", "page.db"] {
            let before = fs::read(path(name)).unwrap();
            open(&path(name), &KIND).unwrap_err();
            open_or_create(&path(name), &KIND).unwrap_err();
            assert_eq!(fs::read(path(name)).unwrap(), before, "{name}");
        }
    }

    /// Makes a file of the format 1 at `path`, with the one row `x`.
    fn format_1(path: &Path, x: i64) {
        let conn = open_or_create(path, &KIND).unwrap();
        conn.execute("INSERT INTO t (x) VALUES (?1)", [x]).unwrap();
    }

    /// The format of the SQLite file at `path`, and the value `x` of its one row.
    fn format_and_row(path: &Path) -> (i64, i64) {
        let conn = Connection::open(path).unwrap();
        let format = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .unwrap();
        let x = conn
            .query_row("SELECT x FROM t", [], |row| row.get("x"))
            .unwrap();
        (format, x)
    }

    /// The names of the files of `dir`, in order.
    fn names_in(dir: &Path) -> Vec<String> {
        let mut names: Vec<String> = fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        names.sort();
        names
    }

    #[test]
    fn a_file_of_an_older_format_gets_a_copy() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.db");
        format_1(&path, 7);
        open(&path, &KIND_2).unwrap().unwrap();
        let copy = dir.path().join("keys.db.format-1");
        assert_eq!(names_in(dir.path()), ["keys.db", "keys.db.format-1"]);
        assert_eq!(mode(&copy), 0o600);
        assert_eq!(
            (format_and_row(&copy), format_and_row(&path)),
            ((1, 7), (2, 7))
        );
        // The copy is a file of the kind, so an open of it works.
        open(&copy, &KIND).unwrap().unwrap();
    }

    #[test]
    fn four_opens_make_one_copy() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.db");
        format_1(&path, 7);
        // Each connection stands for a process, because SQLite locks the file for each one. The
        // second migration of the kind fails if it runs two times.
        let start = std::sync::Barrier::new(4);
        std::thread::scope(|scope| {
            for _ in 0..4 {
                scope.spawn(|| {
                    start.wait();
                    open(&path, &KIND_2).unwrap().unwrap();
                });
            }
        });
        assert_eq!(names_in(dir.path()), ["keys.db", "keys.db.format-1"]);
        assert_eq!(format_and_row(&dir.path().join("keys.db.format-1")), (1, 7));
        assert_eq!(format_and_row(&path), (2, 7));
    }

    #[test]
    fn another_copy_gets_the_next_name() {
        let dir = tempfile::tempdir().unwrap();
        let file = |name: &str| dir.path().join(name);
        let older = ["keys.db.format-1", "keys.db.format-1.2"].map(file);
        format_1(&file("keys.db"), 7);
        format_1(&older[0], 3);
        format_1(&older[1], 4);
        let before = older.each_ref().map(|path| fs::read(path).unwrap());
        open(&file("keys.db"), &KIND_2).unwrap().unwrap();
        assert_eq!(older.map(|path| fs::read(path).unwrap()), before);
        let copy = file("keys.db.format-1.3");
        assert_eq!((format_and_row(&copy), mode(&copy)), ((1, 7), 0o600));
        assert_eq!(format_and_row(&file("keys.db")), (2, 7));
        assert_eq!(names_in(dir.path()).len(), 4);
    }

    #[test]
    fn a_copy_with_the_same_data_stays() {
        let dir = tempfile::tempdir().unwrap();
        let file = |name: &str| dir.path().join(name);
        format_1(&file("keys.db"), 7);
        fs::copy(file("keys.db"), file("old.db")).unwrap();
        open(&file("keys.db"), &KIND_2).unwrap().unwrap();
        // The equal copy stands after a gap in the numbers.
        fs::rename(file("keys.db.format-1"), file("keys.db.format-1.3")).unwrap();
        fs::copy(file("old.db"), file("keys.db")).unwrap();
        open(&file("keys.db"), &KIND_2).unwrap().unwrap();
        assert_eq!(
            names_in(dir.path()),
            ["keys.db", "keys.db.format-1.3", "old.db"]
        );

        // The copy itself, put back as the file, gets no second copy.
        fs::copy(file("keys.db.format-1.3"), file("keys.db")).unwrap();
        open(&file("keys.db"), &KIND_2).unwrap().unwrap();
        assert_eq!(names_in(dir.path()).len(), 3);

        // An equal copy that others can read does not count.
        let open_to_all = fs::Permissions::from_mode(0o644);
        fs::set_permissions(file("keys.db.format-1.3"), open_to_all).unwrap();
        fs::copy(file("old.db"), file("keys.db")).unwrap();
        open(&file("keys.db"), &KIND_2).unwrap().unwrap();
        assert_eq!(mode(&file("keys.db.format-1")), 0o600);
        assert_eq!(format_and_row(&file("keys.db.format-1")), (1, 7));
    }

    /// Makes a thing at the path of a copy.
    type Make = fn(&Path);

    #[test]
    fn another_thing_keeps_its_name() {
        let things: [(&str, Make); 5] = [
            ("a directory", |copy| fs::create_dir(copy).unwrap()),
            ("an empty file", |copy| write(copy, b"")),
            ("a text", |copy| write(copy, b"not a copy")),
            ("a file of the format 2", |copy| {
                open_or_create(copy, &KIND_2).unwrap();
            }),
            ("a file that nobody can read", |copy| {
                write(copy, b"x");
                fs::set_permissions(copy, fs::Permissions::from_mode(0o000)).unwrap();
            }),
        ];
        for (what, make) in things {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("keys.db");
            let thing = dir.path().join("keys.db.format-1");
            format_1(&path, 7);
            make(&thing);
            let id = |path: &Path| {
                let metadata = fs::symlink_metadata(path).unwrap();
                (metadata.ino(), metadata.len(), metadata.mode())
            };
            let before = id(&thing);
            open(&path, &KIND_2).unwrap().unwrap();
            assert_eq!(id(&thing), before, "{what}");
            let copy = dir.path().join("keys.db.format-1.2");
            assert_eq!(format_and_row(&copy), (1, 7), "{what}");
            assert_eq!(format_and_row(&path), (2, 7), "{what}");
        }
    }

    #[test]
    fn a_link_to_the_file_is_no_copy() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.db");
        format_1(&path, 7);
        // The file has the data of its own copy, so only the link tells them apart.
        let conn = Connection::open(&path).unwrap();
        let whole = dir.path().join("whole.db");
        conn.execute("VACUUM INTO ?1", [whole.to_str().unwrap()])
            .unwrap();
        drop(conn);
        write(&path, &fs::read(&whole).unwrap());
        fs::hard_link(&path, dir.path().join("keys.db.format-1")).unwrap();
        open(&path, &KIND_2).unwrap().unwrap();
        let copy = dir.path().join("keys.db.format-1.2");
        assert_eq!(format_and_row(&copy), (1, 7));
    }

    #[test]
    fn a_copy_that_fails_stops_the_move() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.db");
        format_1(&path, 7);
        fs::create_dir(dir.path().join("keys.db.format-1.part")).unwrap();
        let before = fs::read(&path).unwrap();
        let error = open(&path, &KIND_2).unwrap_err();
        assert!(matches!(error, PrivateFileError::Copy { .. }), "{error}");
        assert!(error.to_string().contains("keys.db.format-1"), "{error}");
        assert_eq!(fs::read(&path).unwrap(), before);
        // The failed open keeps no lock.
        assert_eq!(format_and_row(&path), (1, 7));
    }

    #[test]
    fn only_a_copy_of_the_kind_is_deleted() {
        let dir = tempfile::tempdir().unwrap();
        let file = |name: &str| dir.path().join(name);
        let other = Kind {
            application_id: KIND.application_id + 1,
            ..KIND
        };
        for name in [
            "keys.db",
            "keys.db.format-1",
            "keys.db.format-1.12",
            "keys.db.format-2",
            "keys.db.format-1.old",
            "keys.db.old",
        ] {
            format_1(&file(name), 7);
        }
        write(&file("keys.db.format-3.part"), b"a part of a copy");
        open_or_create(&file("keys.db.format-4"), &other).unwrap();
        write(&file("keys.db.format-5"), b"a text");
        fs::create_dir(file("keys.db.format-6")).unwrap();
        symlink(file("keys.db.old"), file("keys.db.format-7")).unwrap();
        delete_copies(&file("keys.db"), KIND.application_id).unwrap();
        assert_eq!(
            names_in(dir.path()),
            [
                "keys.db",
                "keys.db.format-1.old",
                "keys.db.format-4",
                "keys.db.format-5",
                "keys.db.format-6",
                "keys.db.format-7",
                "keys.db.old",
            ]
        );
    }

    #[test]
    fn each_copy_that_stays_is_named() {
        let dir = tempfile::tempdir().unwrap();
        let file = |name: &str| dir.path().join(name);
        for (name, mode) in [
            ("keys.db.format-1", 0o000),
            ("keys.db.format-1.2", 0o600),
            ("keys.db.format-1.3", 0o000),
        ] {
            format_1(&file(name), 7);
            fs::set_permissions(file(name), fs::Permissions::from_mode(mode)).unwrap();
        }
        let error = delete_copies(&file("keys.db"), KIND.application_id)
            .unwrap_err()
            .to_string();
        assert!(error.contains("keys.db.format-1:"), "{error}");
        assert!(error.contains("keys.db.format-1.3:"), "{error}");
        assert!(!error.contains("keys.db.format-1.2"), "{error}");
        assert_eq!(
            names_in(dir.path()),
            ["keys.db.format-1", "keys.db.format-1.3"]
        );
    }

    #[test]
    fn a_part_of_a_stopped_run_is_replaced() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.db");
        format_1(&path, 7);
        write(
            &dir.path().join("keys.db.format-1.part"),
            b"a part of a copy",
        );
        open(&path, &KIND_2).unwrap().unwrap();
        assert_eq!(names_in(dir.path()), ["keys.db", "keys.db.format-1"]);
        assert_eq!(format_and_row(&dir.path().join("keys.db.format-1")), (1, 7));
    }

    #[test]
    fn a_file_of_the_current_format_gets_no_copy() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.db");
        open_or_create(&path, &KIND_2).unwrap();
        open(&path, &KIND_2).unwrap().unwrap();
        open_or_create(&dir.path().join("new.db"), &KIND_2).unwrap();
        assert_eq!(names_in(dir.path()), ["keys.db", "new.db"]);
    }

    #[test]
    fn a_directory_that_cannot_be_read_is_named() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.db");
        format_1(&path, 7);
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o300)).unwrap();
        let error = delete_copies(&path, KIND.application_id).unwrap_err();
        fs::set_permissions(dir.path(), fs::Permissions::from_mode(0o700)).unwrap();
        assert!(matches!(error, CopiesStay::Directory { .. }), "{error}");
        // The text must not look like advice to delete the file itself.
        assert!(!error.to_string().contains("keys.db"), "{error}");
    }

    /// Makes a file of the format 2, which `KIND` does not know.
    fn later(path: &Path) {
        let conn = open_or_create(path, &KIND).unwrap();
        conn.pragma_update(None, "user_version", 2).unwrap();
    }
}
