//! The copy that a migration keeps of a file of an older format: its name, and the step that puts
//! it in its place. Each crate that moves a stored file to a later format uses these.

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

/// The path where the copy `copy` is written first: `<copy>.part`. A stopped run can leave it.
#[must_use]
pub fn part_path(copy: &Path) -> PathBuf {
    beside(copy, ".part")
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
    fn a_part_becomes_the_copy() {
        let dir = tempfile::tempdir().unwrap();
        let copy = copy_path(&dir.path().join("f.db"), 2);
        let part = part_path(&copy);
        fs::write(&part, b"whole").unwrap();
        sync_and_rename(&File::open(&part).unwrap(), &part, &copy).unwrap();
        assert_eq!(
            (fs::read(&copy).unwrap(), part.exists()),
            (b"whole".to_vec(), false)
        );
    }
}
