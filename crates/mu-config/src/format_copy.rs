//! The copy that a migration keeps of a file of an older format: its name, the list of the copies
//! beside a file, and the step that puts a copy in its place. Each crate that moves a stored file
//! to a later format uses the parts that it needs.

use std::ffi::OsString;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};

/// A step of a copy that failed, with the path of the step.
#[derive(Debug)]
pub struct StepError {
    /// The path that the step read or wrote.
    pub path: PathBuf,
    /// The error.
    pub source: io::Error,
}

/// `path` with `suffix` after its last part.
fn beside(path: &Path, suffix: &str) -> PathBuf {
    let mut name = OsString::from(path);
    name.push(suffix);
    PathBuf::from(name)
}

/// The path of the copy of the file `path` of the format `from`: `<path>.format-<from>`.
#[must_use]
pub fn copy_path(path: &Path, from: i64) -> PathBuf {
    beside(path, &format!(".format-{from}"))
}

/// The path of the copy with the number `number` of the file `path` of the format `from`. The first
/// one has the number 1 and is [`copy_path`]. Each later one has its number at the end:
/// `<path>.format-<from>.2`.
#[must_use]
pub fn numbered_path(path: &Path, from: i64, number: u32) -> PathBuf {
    let first = copy_path(path, from);
    if number == 1 {
        first
    } else {
        beside(&first, &format!(".{number}"))
    }
}

/// The path where the copy `copy` is written first: `<copy>.part`. A stopped run can leave it.
#[must_use]
pub fn part_path(copy: &Path) -> PathBuf {
    beside(copy, ".part")
}

/// A regular file whose name is the one of a copy, or of the part of one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CopyFile {
    /// The path of the file.
    pub path: PathBuf,
    /// The format in the name.
    pub from: i64,
    /// Whether the name is the one of a part.
    pub is_part: bool,
}

/// The directory of the file at `path`, which is `.` for a bare name.
#[must_use]
pub fn dir_of(path: &Path) -> &Path {
    match path.parent() {
        Some(dir) if !dir.as_os_str().is_empty() => dir,
        _ => Path::new("."),
    }
}

/// Each regular file beside `path` that has the name of a copy of `path` or of its part, in the
/// order of the paths. The content is not checked.
///
/// # Errors
///
/// The error of the read of the directory.
pub fn copies_beside(path: &Path) -> io::Result<Vec<CopyFile>> {
    let mut copies = Vec::new();
    for entry in fs::read_dir(dir_of(path))? {
        let entry = entry?;
        if let Some(copy) = copy_file(path, &path.with_file_name(entry.file_name()))
            && entry.file_type()?.is_file()
        {
            copies.push(copy);
        }
    }
    copies.sort_by(|one, other| one.path.cmp(&other.path));
    Ok(copies)
}

/// What the name `found` says about a copy of `path`, or none for another name.
fn copy_file(path: &Path, found: &Path) -> Option<CopyFile> {
    let name = found.file_name()?.to_str()?;
    let end = name.strip_prefix(path.file_name()?.to_str()?)?;
    let mut fields = end.strip_prefix(".format-")?.split('.');
    let from = i64::from(
        fields
            .next()?
            .parse::<u32>()
            .ok()
            .filter(|from| *from > 0)?,
    );
    let field = fields.next();
    let is_part = field == Some("part");
    let whole = if is_part {
        part_path(&copy_path(path, from))
    } else {
        let number = field
            .map_or(Ok(1), str::parse)
            .ok()
            .filter(|number| *number > 0)?;
        numbered_path(path, from, number)
    };
    // A name such as `.format-01` or `.format-1.1` reads as a number, and no copy has it.
    (whole == found).then_some(CopyFile {
        path: whole,
        from,
        is_part,
    })
}

/// Syncs `file`, which is the whole copy at `part`, and renames it to `copy`. So the path `copy`
/// never holds a part of a file.
///
/// # Errors
///
/// A [`StepError`] that names `part` for the sync, or `copy` for the rename.
pub fn sync_and_rename(file: &File, part: &Path, copy: &Path) -> Result<(), StepError> {
    file.sync_all().map_err(|source| StepError {
        path: part.to_owned(),
        source,
    })?;
    fs::rename(part, copy).map_err(|source| StepError {
        path: copy.to_owned(),
        source,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_copy_has_the_format_in_its_name() {
        let copy = copy_path(Path::new("/data/j.db.presence"), 1);
        assert_eq!(copy, Path::new("/data/j.db.presence.format-1"));
        assert_eq!(
            part_path(&copy),
            Path::new("/data/j.db.presence.format-1.part")
        );
    }

    #[test]
    fn the_directory_of_a_file() {
        assert_eq!(dir_of(Path::new("/data/j.db")), Path::new("/data"));
        assert_eq!(dir_of(Path::new("j.db")), Path::new("."));
    }

    #[test]
    fn the_copies_beside_a_file() {
        let path = Path::new("/data/j.db");
        let copy = |name: &str| copy_file(path, &path.with_file_name(name));
        let copies = [
            ("j.db.format-1", 1, false),
            ("j.db.format-1.2", 1, false),
            ("j.db.format-1.12", 1, false),
            ("j.db.format-1.part", 1, true),
            ("j.db.format-10", 10, false),
        ];
        for (name, from, is_part) in copies {
            let expected = CopyFile {
                path: path.with_file_name(name),
                from,
                is_part,
            };
            assert_eq!(copy(name), Some(expected));
        }
        for name in [
            "j.db",
            "j.db.format-",
            "j.db.format-0",
            "j.db.format-01",
            "j.db.format-1.0",
            "j.db.format-1.1",
            "j.db.format-1.2.3",
            "j.db.format-1.2.part",
            "j.db.format-1.old",
            "j.db.format-x",
            "j.db.presence.format-1",
            "k.db.format-1",
        ] {
            assert_eq!(copy(name), None, "{name}");
        }
    }
}
