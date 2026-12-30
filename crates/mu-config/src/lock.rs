//! An advisory lock on a file, which one open file at a time can hold.

use std::fs::{self, File, TryLockError};
use std::io;
use std::os::unix::fs::OpenOptionsExt as _;
use std::path::Path;

/// A lock that [`lock_file`] could not take.
#[derive(Debug, thiserror::Error)]
pub enum LockError {
    /// Another open file, in this process or in another, holds the lock.
    #[error("another process holds the lock")]
    Held,
    /// The lock file could not be opened or locked.
    #[error(transparent)]
    Io(#[from] io::Error),
}

/// The lock that [`lock_file`] took. The lock lasts until the value is dropped.
#[derive(Debug)]
pub struct FileLock {
    _file: File,
}

/// Opens the file at `path`, or creates it with the mode 0600, and takes its lock. The file
/// keeps its content. A symbolic link at `path` is refused.
///
/// # Errors
///
/// [`LockError::Held`] if another open file holds the lock, and [`LockError::Io`] if the file
/// is a symbolic link, or cannot be opened or locked.
pub fn lock_file(path: &Path) -> Result<FileLock, LockError> {
    match fs::symlink_metadata(path) {
        Ok(metadata) if metadata.is_symlink() => {
            return Err(LockError::Io(io::Error::new(
                io::ErrorKind::InvalidInput,
                "the lock file is a symbolic link",
            )));
        }
        Ok(_) => {}
        Err(error) if error.kind() == io::ErrorKind::NotFound => {}
        Err(error) => return Err(LockError::Io(error)),
    }
    let file = File::options()
        .create(true)
        .truncate(false)
        .write(true)
        .mode(0o600)
        .open(path)?;
    match file.try_lock() {
        Ok(()) => Ok(FileLock { _file: file }),
        Err(TryLockError::WouldBlock) => Err(LockError::Held),
        Err(TryLockError::Error(error)) => Err(LockError::Io(error)),
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt as _;

    use super::*;

    #[test]
    fn a_second_lock_is_held() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.lock");
        let _first = lock_file(&path).unwrap();
        assert!(matches!(lock_file(&path), Err(LockError::Held)));
    }

    #[test]
    fn a_new_lock_file_is_private() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("a.lock");
        let _lock = lock_file(&path).unwrap();
        assert_eq!(
            fs::metadata(&path).unwrap().permissions().mode() & 0o777,
            0o600
        );
    }

    #[test]
    fn a_linked_lock_file_is_refused() {
        let dir = tempfile::tempdir().unwrap();
        let target = dir.path().join("target");
        let path = dir.path().join("a.lock");
        std::os::unix::fs::symlink(&target, &path).unwrap();
        let error = lock_file(&path).unwrap_err();
        assert!(error.to_string().contains("symbolic link"), "{error}");
        assert!(!target.exists());
    }
}
