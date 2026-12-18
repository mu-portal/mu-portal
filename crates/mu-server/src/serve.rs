//! The steps of the server process after the secrets and the socket directory: the lock,
//! the socket, the `Portal` and the stop.

use crate::secrets::SecretRouter;
use std::fs;
use std::future::Future;
use std::io::{self, Write as _};
use std::os::unix::fs::{FileTypeExt as _, PermissionsExt as _};
use std::path::{Path, PathBuf};
use std::sync::Arc;

use mu_core::journal::DEFAULT_CAPACITY;
use mu_core::lock::{FileLock, LockError, lock_file};
use mu_core::{Handler, Journal, MemoryJournal, Portal, WorldSetup};
use thiserror::Error;
use tokio::net::UnixListener;
use tokio::sync::{oneshot, watch};

use crate::control::{Control, Ending, Kind, records};
use crate::host::WorldRecipe;
use crate::images::Images;
use crate::service::{PortalApi, Shown};
use crate::store::Store;

/// The start of the line that the server writes to stderr when it serves. The line goes on
/// with the socket path and `(process <id>)`.
pub const SERVING: &str = "mu server: serving the API on";

/// A start of the server that failed. Each error names the path.
#[derive(Debug, Error)]
pub enum ServeError {
    /// Another server holds the lock of the socket.
    #[error("a server already serves {}", .0.display())]
    Already(PathBuf),
    /// A file that is not a socket is at the socket path.
    #[error("{} exists and is not a socket, so the server keeps it and does not start", .0.display())]
    NotASocket(PathBuf),
    /// The server is to wait for a restore, and its journal cannot take one.
    #[error("the server cannot wait for a restore: {0}")]
    NoRestore(mu_core::RestoreError),
    /// An I/O error on a path.
    #[error("{}: {source}", path.display())]
    Io {
        /// The path of the failed step.
        path: PathBuf,
        /// The error.
        source: io::Error,
    },
}

fn at(path: &Path) -> impl FnOnce(io::Error) -> ServeError + '_ {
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
/// [`ServeError::Already`] if another process holds it.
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

/// The journal of the server: a memory journal that keeps the last `MEMORY_LIMIT` events, with
/// a live channel of `DEFAULT_CAPACITY` events.
#[must_use]
pub(crate) fn server_journal() -> MemoryJournal {
    MemoryJournal::new(DEFAULT_CAPACITY)
        .unwrap_or_else(|_| unreachable!("the default capacity is valid"))
}

/// The parts of a server that a [`crate::Host`] gives to [`serve`].
pub(crate) struct Parts {
    /// The setup of each world at the start.
    pub worlds: Vec<WorldSetup>,
    /// The configuration store.
    pub store: Arc<Store>,
    /// The setup of a configured world that a reload or an add makes.
    pub recipe: Arc<WorldRecipe>,
    /// The journal of the events.
    pub journal: Arc<dyn Journal>,
    /// The server handlers, in order.
    pub handlers: Vec<Arc<dyn Handler>>,
    /// The texts that the API reports.
    pub shown: Shown,
    /// Whether the watcher of the scripts runs.
    pub script_watch: bool,
    /// The stores of the secrets.
    pub secrets: Arc<SecretRouter>,
    /// Whether the server waits for a restore before any world connects or records.
    pub wait_for_restore: bool,
    /// The file of the pictures, or none to keep them in memory alone.
    pub picture_file: Option<PathBuf>,
}

/// Runs steps 3 to 7 of the server: lock, clear, bind with mode 0600, write the line on
/// stderr, build the `Portal`, connect each world, and start the watcher of the scripts if
/// `script_watch` is set. The configuration calls of the API read
/// `store`, and a reload or an add makes the setup of a world with `recipe`. It serves until
/// `shutdown` resolves or the API accepts a stop or a restart through `control`, and returns
/// which ending that is.
/// Then it stops each world, ends each stream and removes the socket file. The API reports the
/// texts of `shown`.
///
/// The parent of `socket` must be a private directory: owned by this user, with mode 0700.
/// Only that directory keeps other users from the socket before its mode changes to 0600.
/// `mu-cli` makes sure of it with `private_dir` before it calls `Host::serve`.
///
/// # Errors
///
/// A [`ServeError`] that names the path.
pub(crate) async fn serve(
    socket: &Path,
    parts: Parts,
    control: Arc<Control>,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> Result<Ending, ServeError> {
    if parts.wait_for_restore {
        let head = parts.journal.head().map_err(ServeError::NoRestore)?;
        if head.last_seq > mu_core::Seq(0) {
            return Err(ServeError::NoRestore(mu_core::RestoreError::HoldsEvents));
        }
    }
    let _lock = lock(socket)?;
    clear(socket)?;
    let listener = UnixListener::bind(socket).map_err(at(socket))?;
    fs::set_permissions(socket, fs::Permissions::from_mode(0o600)).map_err(at(socket))?;
    // A closed stderr leaves nothing to report to.
    // One write for the line: servers that share a log append whole lines.
    let line = format!(
        "{SERVING} {} (process {})\n",
        socket.display(),
        std::process::id()
    );
    let _ = io::stderr().write_all(line.as_bytes());

    let Parts {
        worlds,
        store,
        recipe,
        journal,
        handlers,
        shown,
        script_watch,
        secrets,
        wait_for_restore,
        picture_file,
    } = parts;
    let portal = if wait_for_restore {
        // The release after a restore connects the worlds of the start.
        Portal::start_held(journal, worlds, handlers)
    } else {
        let portal = Portal::start(journal, worlds, handlers);
        // The API serves while the worlds of the start read their secrets and connect.
        tokio::spawn({
            let portal = portal.clone();
            async move { portal.connect_at_start().await }
        });
        portal
    };

    let (stopping, stop_receiver) = watch::channel(false);
    // The warning of a watcher that cannot start goes out before the socket serves.
    if script_watch {
        crate::watch::start(Arc::clone(&store), portal.clone(), stop_receiver.clone());
    }
    let api = PortalApi::new(
        portal.clone(),
        uuid::Uuid::new_v4().to_string(),
        stop_receiver,
        store,
        recipe,
        shown,
        Arc::clone(&control),
    )
    .with_secrets(secrets)
    .with_images(Images::new(picture_file));
    let (ending_sender, ending) = oneshot::channel();
    let served = axum::serve(listener, api.router())
        .with_graceful_shutdown(async move {
            let accepted = tokio::select! {
                biased;
                () = shutdown => None,
                kind = control.accepted() => Some(kind),
            };
            // The states of the worlds before the stop.
            let ending = match accepted {
                Some(Kind::Restart) => {
                    let worlds: Vec<_> = portal
                        .worlds()
                        .into_iter()
                        .map(|(id, status)| (id, status.state))
                        .collect();
                    Ending::Restart(records(&worlds))
                }
                Some(Kind::Stop) | None => Ending::Exit,
            };
            // The worlds stop first, and none can connect again, so each open stream gets
            // the disconnect events before it ends.
            portal.stop().await;
            // Then each open stream ends, so the graceful shutdown does not wait for it.
            stopping.send_replace(true);
            // The receiver lives until the server is done.
            let _ = ending_sender.send(ending);
        })
        .await;

    let removed = fs::remove_file(socket).map_err(at(socket));
    served.map_err(at(socket))?;
    removed?;
    Ok(ending.await.unwrap_or(Ending::Exit))
}

/// Resolves on the first SIGTERM or SIGINT.
///
/// # Errors
///
/// An I/O error if the process cannot listen for the signals.
pub fn signals() -> io::Result<impl Future<Output = ()> + Send + 'static> {
    use tokio::signal::unix::{SignalKind, signal};
    let mut term = signal(SignalKind::terminate())?;
    let mut int = signal(SignalKind::interrupt())?;
    Ok(async move {
        tokio::select! {
            _ = term.recv() => {}
            _ = int.recv() => {}
        }
    })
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
