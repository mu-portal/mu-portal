//! The steps of the server process after the bind of its socket: the `Portal`, the API and the
//! stop.

use crate::secrets::SecretRouter;
use std::future::Future;
use std::io::{self, Write as _};
use std::path::PathBuf;
use std::sync::Arc;

use mu_core::journal::DEFAULT_CAPACITY;
use mu_core::{Handler, Journal, MemoryJournal, Portal, WorldIds, WorldSetup};
use thiserror::Error;
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

use crate::control::{Control, Ending, Kind, records};
use crate::devices::Devices;
use crate::host::WorldRecipe;
use crate::images::Images;
use crate::listener::{UnixSocket, at, serve_on};
use crate::presence::Presence;
use crate::service::{PortalApi, Shown};
use crate::store::Store;

/// The start of the line that the server writes to stderr when it serves. The line goes on
/// with the socket path and `(process <id>)`.
pub const SERVING: &str = "mu server: serving the API on";

/// A start of the server that failed. [`ServeError::NoRestore`] names no path, and
/// [`ServeError::WorldId`] names the world. Each other error names the path.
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
    /// The journal cannot store the id of a world, and a world is listed only with an id.
    #[error("{world}: the journal cannot store the id of the world: {}", source.cause())]
    WorldId {
        /// The world with no id.
        world: mu_core::WorldName,
        /// The error of the journal.
        source: mu_core::JournalError,
    },
    /// An I/O error on a path.
    #[error("{}: {source}", path.display())]
    Io {
        /// The path of the failed step.
        path: PathBuf,
        /// The error.
        source: io::Error,
    },
}

/// The journal of the server: a memory journal that keeps the last `MEMORY_LIMIT` events, with
/// a live channel of `DEFAULT_CAPACITY` events.
#[must_use]
pub(crate) fn server_journal() -> MemoryJournal {
    MemoryJournal::new(DEFAULT_CAPACITY)
        .unwrap_or_else(|_| unreachable!("the default capacity is valid"))
}

/// Checks that `journal` can take a restore: it has a file, and the file holds no event.
///
/// # Errors
///
/// [`ServeError::NoRestore`] for a journal that cannot.
pub(crate) fn check_restore(journal: &dyn Journal) -> Result<(), ServeError> {
    let head = journal.head().map_err(ServeError::NoRestore)?;
    if head.last_seq > mu_core::Seq(0) {
        return Err(ServeError::NoRestore(mu_core::RestoreError::HoldsEvents));
    }
    Ok(())
}

/// The parts of a server that a [`crate::Host`] gives to [`serve`].
pub(crate) struct Parts {
    /// The setup of each world at the start.
    pub worlds: Vec<WorldSetup>,
    /// The configuration store.
    pub store: Arc<Store>,
    /// The setup of a configured world that a reload or an add makes.
    pub recipe: Arc<WorldRecipe>,
    /// The journal of the events, and the id of each world of `worlds`.
    pub ids: Arc<WorldIds>,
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
    /// The file of the presence, or none to keep it in memory alone.
    pub presence_file: Option<PathBuf>,
    /// The devices on other machines.
    pub devices: Arc<Devices>,
}

/// Runs the server on the bound `socket`: write the line on stderr, build the `Portal`, connect
/// each world, and start the watcher of the scripts if `script_watch` is set. The configuration
/// calls of the API read `store`, and a reload or an add makes the setup of a world with
/// `recipe`. It serves until `shutdown` resolves or the API accepts a stop or a restart through
/// `control`, and returns which ending that is.
/// Then it stops each world, ends each stream and removes the socket file. The API reports the
/// texts of `shown`.
///
/// # Errors
///
/// [`ServeError::Io`] with the path for an I/O error.
pub(crate) async fn serve(
    socket: UnixSocket,
    parts: Parts,
    control: Arc<Control>,
    shutdown: impl Future<Output = ()> + Send + 'static,
) -> Result<Ending, ServeError> {
    let (listener, file) = socket.into_parts();
    // A closed stderr leaves nothing to report to.
    // One write for the line: servers that share a log append whole lines.
    let line = format!(
        "{SERVING} {} (process {})\n",
        file.path().display(),
        std::process::id()
    );
    let _ = io::stderr().write_all(line.as_bytes());

    let Parts {
        worlds,
        store,
        recipe,
        ids,
        handlers,
        shown,
        script_watch,
        secrets,
        wait_for_restore,
        picture_file,
        presence_file,
        devices,
    } = parts;
    // A session can record an event at its start. So the check of the positions against the last
    // event of the journal comes first.
    let paired = devices.keys().ok();
    let (presence, saver) = Presence::open(presence_file, ids.journal().as_ref(), paired.as_ref());
    let presence = Arc::new(presence);
    let portal = Portal::start_with_ids(ids, worlds, handlers, wait_for_restore);
    // With a wait, nothing connects here: the release after the restore connects the worlds of
    // the start.
    if !wait_for_restore {
        // The API serves while the worlds of the start read their secrets and connect.
        tokio::spawn({
            let portal = portal.clone();
            async move { portal.connect_at_start().await }
        });
    }

    let (stopping, stop_receiver) = watch::channel(false);
    // The warning of a watcher that cannot start goes out before the socket serves.
    if script_watch {
        crate::watch::start(Arc::clone(&store), portal.clone(), stop_receiver.clone());
    }
    let api = PortalApi::new(
        portal.clone(),
        uuid::Uuid::new_v4().to_string(),
        stop_receiver.clone(),
        store,
        recipe,
        shown,
        Arc::clone(&control),
    )
    .with_secrets(secrets)
    .with_images(Images::new(picture_file))
    .with_devices(Arc::clone(&devices))
    .with_presence(Arc::clone(&presence));
    let stop = async {
        let accepted = tokio::select! {
            biased;
            () = shutdown => None,
            kind = control.accepted() => Some(kind),
        };
        // The states of the worlds before the stop.
        let ending = match accepted {
            // The hold of a restore keeps each world down, so a record of now would turn each
            // autoconnect off.
            Some(Kind::Restart) => {
                Ending::Restart(portal.to_connect().map_or_else(Vec::new, |to_connect| {
                    let worlds: Vec<_> = portal
                        .worlds()
                        .into_iter()
                        .map(|(world, status)| (world, status.state))
                        .collect();
                    records(&worlds, &to_connect)
                }))
            }
            Some(Kind::Stop) | None => Ending::Exit,
        };
        // The worlds stop first, and none can connect again, so each open stream gets
        // the disconnect events before it ends.
        portal.stop().await;
        // Then each open stream ends and the listener stops, so the listener waits for no stream.
        stopping.send_replace(true);
        Ok(ending)
    };
    let router = api.router();
    let served_devices = devices.serve(router.clone(), stop_receiver.clone());
    let served = serve_on(listener, router, stopped(stop_receiver));
    let done = CancellationToken::new();
    let serving = async {
        let result = tokio::try_join!(served, served_devices, stop);
        // The last call of a client ended, so the last write has its report.
        done.cancel();
        result
    };
    let saving = async {
        if let Some(saver) = saver {
            presence.save(saver, done.clone()).await;
        }
    };
    let (result, ()) = tokio::join!(serving, saving);

    let ended = result.map_err(at(file.path()));
    let removed = file.remove();
    let ((), (), ending) = ended?;
    removed?;
    Ok(ending)
}

/// Resolves when `stopping` holds true, or when its sender is gone.
pub(crate) async fn stopped(mut stopping: watch::Receiver<bool>) {
    let _ = stopping.wait_for(|stop| *stop).await;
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
