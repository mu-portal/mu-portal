//! The rule for a private path, and the open of a private SQLite file, which holds the keys of the
//! server or of a device, or the presence. Before the open moves a file to a later format, it
//! keeps a copy of the file in its old format.

use std::fs::{self, DirBuilder, File, Metadata};
use std::io;
use std::os::unix::fs::{DirBuilderExt as _, MetadataExt as _, OpenOptionsExt as _};
use std::path::{Path, PathBuf};
use std::time::Duration;

use mu_config::format_copy;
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
    /// Two processes can make the file at the same time, so the first migration accepts a table
    /// that exists.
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
        /// The path of the copy.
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

/// What is at the path of a private file.
enum Found {
    Nothing,
    /// A file with no byte: a stop between the create and the first write leaves one.
    Empty,
    Content,
}

/// Opens the file at `path`, and brings an older format to the format of this build. Before that
/// move, it keeps a copy of the file as `<path>.format-<n>`, with the old format `<n>`. With no
/// file, or with an empty one, it gives none.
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
        let format: i64 = conn
            .pragma_query_value(None, "user_version", |row| row.get(0))
            .map_err(sqlite)?;
        // A file of the format 0 holds no table of a format, so it has nothing to keep.
        let is_older = usize::try_from(format).is_ok_and(|format| format < kind.migrations.len());
        if format != 0 && is_older {
            keep_copy(&conn, path, kind, format)?;
        }
    }
    Migrations::from_slice(kind.migrations)
        .to_latest(&mut conn)
        .map_err(|error| match error {
            rusqlite_migration::Error::RusqliteError { err, .. } => sqlite(err),
            _ => PrivateFileError::OtherKind(path.to_owned()),
        })?;
    Ok(conn)
}

/// Keeps a copy of the file at `path`, which `conn` holds open and which has the older format
/// `format`, as `<path>.format-<format>`. A copy of the same kind and format from an earlier run
/// stays as it is.
fn keep_copy(
    conn: &Connection,
    path: &Path,
    kind: &Kind<'_>,
    format: i64,
) -> Result<(), PrivateFileError> {
    let copy = format_copy::copy_path(path, format);
    let failed = |reason: String| PrivateFileError::Copy {
        path: path.to_owned(),
        copy: copy.clone(),
        reason,
    };
    match look(&copy).map_err(|error| failed(error.to_string()))? {
        Found::Nothing => {}
        Found::Empty => return Err(failed("the path holds an empty file".to_owned())),
        Found::Content => {
            // A hard link to the file is no copy: the move would change both paths.
            let same = fs::metadata(path).and_then(|file| {
                let other = fs::metadata(&copy)?;
                Ok(file.dev() == other.dev() && file.ino() == other.ino())
            });
            if same.map_err(|error| failed(error.to_string()))? {
                return Err(failed("the path is a link to the file itself".to_owned()));
            }
            let header = sqlite_header(&copy).map_err(|error| failed(error.to_string()))?;
            let is_the_copy = header.is_some_and(|header| {
                header.application_id == i64::from(kind.application_id)
                    && header.user_version == format
            });
            return if is_the_copy {
                Ok(())
            } else {
                Err(failed(format!(
                    "the path holds another thing than a file of this kind with the format {format}"
                )))
            };
        }
    }
    let part = format_copy::part_path(&copy);
    let written = write_copy(conn, &part, &copy);
    if written.is_err() {
        // The next open removes a part that stays.
        let _ = fs::remove_file(&part);
    }
    written.map_err(failed)
}

/// Writes a whole copy of the file of `conn` to `part`, and then renames it to `copy`.
fn write_copy(conn: &Connection, part: &Path, copy: &Path) -> Result<(), String> {
    let at = |path: &Path| {
        let path = path.display().to_string();
        move |error: io::Error| format!("{path}: {error}")
    };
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
        .ok_or_else(|| format!("{}: the path is not UTF-8", part.display()))?;
    // SQLite writes a consistent copy, also while another process writes the file.
    conn.execute("VACUUM INTO ?1", [target])
        .map_err(|error| format!("{}: {error}", part.display()))?;
    format_copy::sync_and_rename(&file, part, copy).map_err(|step| at(&step.path)(step.source))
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
    fn a_copy_of_the_same_format_stays() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.db");
        let copy = dir.path().join("keys.db.format-1");
        format_1(&path, 7);
        format_1(&copy, 3);
        let before = fs::read(&copy).unwrap();
        open(&path, &KIND_2).unwrap().unwrap();
        assert_eq!(fs::read(&copy).unwrap(), before);
        assert_eq!(format_and_row(&path), (2, 7));
    }

    /// Makes a thing at the path of a copy.
    type Make = fn(&Path);

    #[test]
    fn another_thing_at_the_path_of_the_copy_stops_the_move() {
        let other = Kind {
            application_id: KIND.application_id + 1,
            ..KIND
        };
        let things: [(&str, Make); 4] = [
            ("a directory", |copy| fs::create_dir(copy).unwrap()),
            ("an empty file", |copy| write(copy, b"")),
            ("a text", |copy| write(copy, b"not a copy")),
            ("a file of the format 2", |copy| {
                open_or_create(copy, &KIND_2).unwrap();
            }),
        ];
        for (what, make) in things {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("keys.db");
            let copy = dir.path().join("keys.db.format-1");
            format_1(&path, 7);
            make(&copy);
            let before = fs::read(&path).unwrap();
            let error = open(&path, &KIND_2).unwrap_err();
            assert!(
                matches!(&error, PrivateFileError::Copy { copy: named, .. } if *named == copy),
                "{what}: {error}"
            );
            assert!(
                error.to_string().contains("keys.db.format-1"),
                "{what}: {error}"
            );
            assert_eq!(fs::read(&path).unwrap(), before, "{what}");
            assert_eq!(format_and_row(&path), (1, 7), "{what}");
        }

        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.db");
        format_1(&path, 7);
        open_or_create(&dir.path().join("keys.db.format-1"), &other).unwrap();
        let error = open(&path, &KIND_2).unwrap_err();
        assert!(matches!(error, PrivateFileError::Copy { .. }), "{error}");
        assert_eq!(format_and_row(&path), (1, 7));
    }

    #[test]
    fn a_link_to_the_file_is_no_copy() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("keys.db");
        let copy = dir.path().join("keys.db.format-1");
        format_1(&path, 7);
        fs::hard_link(&path, &copy).unwrap();
        let error = open(&path, &KIND_2).unwrap_err();
        assert!(
            matches!(&error, PrivateFileError::Copy { copy: named, .. } if *named == copy),
            "{error}"
        );
        assert_eq!(format_and_row(&path), (1, 7));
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

    /// Makes a file of the format 2, which `KIND` does not know.
    fn later(path: &Path) {
        let conn = open_or_create(path, &KIND).unwrap();
        conn.pragma_update(None, "user_version", 2).unwrap();
    }
}
