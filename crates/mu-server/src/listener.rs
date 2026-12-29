//! The listeners of the API: the Unix socket of the server, and the loop that serves the API on
//! one listener.

use std::fmt::Debug;
use std::fs;
use std::future::Future;
use std::io;
use std::os::unix::fs::{FileTypeExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};

use axum::extract::connect_info::Connected;
use axum::serve::{IncomingStream, Listener};
use mu_config::lock::{FileLock, LockError, lock_file};
use tokio::net::UnixListener;

use crate::access::Caller;
use crate::serve::ServeError;

pub(crate) fn at(path: &Path) -> impl FnOnce(io::Error) -> ServeError + '_ {
    move |source| ServeError::Io {
        path: path.to_owned(),
        source,
    }
}

/// The path of the lock of `socket`: `<socket>.lock`.
#[must_use]
pub fn lock_path(socket: &Path) -> PathBuf {
    let mut name = socket.as_os_str().to_owned();
    name.push(".lock");
    PathBuf::from(name)
}

/// Takes the lock of `socket`. The lock lasts until the value is dropped.
///
/// # Errors
///
/// [`ServeError::Already`] if the lock is held, and [`ServeError::Io`] if the lock file cannot be
/// opened or locked.
pub fn lock(socket: &Path) -> Result<FileLock, ServeError> {
    let path = lock_path(socket);
    lock_file(&path).map_err(|error| match error {
        LockError::Held => ServeError::Already(socket.to_owned()),
        LockError::Io(source) => ServeError::Io { path, source },
    })
}

/// Removes a stale socket file at `socket`, and refuses any other file.
fn clear(socket: &Path) -> Result<(), ServeError> {
    match fs::symlink_metadata(socket) {
        Ok(metadata) if metadata.file_type().is_socket() => {
            // The lock makes sure that no other server serves this socket.
            fs::remove_file(socket).map_err(at(socket))
        }
        Ok(_) => Err(ServeError::NotASocket(socket.to_owned())),
        Err(error) if error.kind() == io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(at(socket)(error)),
    }
}

/// The Unix socket of a server, bound with mode 0600. A drop removes the socket file and then
/// releases the lock of the socket.
#[derive(Debug)]
pub struct UnixSocket {
    listener: UnixListener,
    file: SocketFile,
}

impl UnixSocket {
    /// Takes the lock of the socket at `path`, removes a stale socket file, and binds the socket
    /// with mode 0600.
    ///
    /// The parent of `path` must be a private directory: owned by this user, with mode 0700.
    /// Only that directory keeps other users from the socket before its mode changes to 0600.
    ///
    /// # Errors
    ///
    /// A [`ServeError`] that names the path.
    ///
    /// # Panics
    ///
    /// If it runs outside a Tokio runtime.
    pub fn bind(path: &Path) -> Result<Self, ServeError> {
        let lock = lock(path)?;
        clear(path)?;
        let listener = UnixListener::bind(path).map_err(at(path))?;
        let file = SocketFile {
            path: path.to_owned(),
            _lock: lock,
        };
        fs::set_permissions(path, fs::Permissions::from_mode(0o600)).map_err(at(path))?;
        Ok(Self { listener, file })
    }

    /// The listener for [`serve_on`], and the file that must live until the server ends.
    pub(crate) fn into_parts(self) -> (UnixListener, SocketFile) {
        (self.listener, self.file)
    }
}

/// The file of a bound socket, with the lock of the socket.
#[derive(Debug)]
pub(crate) struct SocketFile {
    path: PathBuf,
    // `drop` runs before the fields drop, so the lock outlives the file.
    _lock: FileLock,
}

impl SocketFile {
    pub(crate) fn path(&self) -> &Path {
        &self.path
    }

    /// Removes the socket file, and then releases the lock.
    pub(crate) fn remove(self) -> Result<(), ServeError> {
        fs::remove_file(&self.path).map_err(at(&self.path))
    }
}

impl Drop for SocketFile {
    fn drop(&mut self) {
        // After `remove`, no file is left.
        let _ = fs::remove_file(&self.path);
    }
}

/// Serves `router` on `listener` until `stopped` resolves and each open call ended. Each request
/// gets the [`Caller`] of its connection.
pub(crate) async fn serve_on<L>(
    listener: L,
    router: axum::Router,
    stopped: impl Future<Output = ()> + Send + 'static,
) -> io::Result<()>
where
    L: Listener,
    L::Addr: Debug,
    Caller: for<'a> Connected<IncomingStream<'a, L>>,
{
    let service = router.into_make_service_with_connect_info::<Caller>();
    axum::serve(listener, service)
        .with_graceful_shutdown(stopped)
        .await
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_held_lock_is_already() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("s.sock");
        let _first = lock(&socket).unwrap();
        let error = lock(&socket).unwrap_err();
        assert!(matches!(error, ServeError::Already(_)));
        assert!(error.to_string().contains(&socket.display().to_string()));
    }

    #[test]
    fn a_regular_file_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let socket = dir.path().join("s.sock");
        fs::write(&socket, "keep").unwrap();
        assert!(matches!(clear(&socket), Err(ServeError::NotASocket(_))));
        assert_eq!(fs::read_to_string(&socket).unwrap(), "keep");
    }
}
