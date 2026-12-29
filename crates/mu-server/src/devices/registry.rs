//! The paired devices and their open connections, under one lock.

use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use futures::future::join_all;
use mu_identity::endpoint::Close;
use mu_identity::key::KeyHash;
use mu_identity::private_file::{CopiesStay, PrivateFileError};
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use tokio_util::task::task_tracker::TaskTrackerToken;

use super::store::{Device, DeviceFile};

/// How long a revoke waits for the end of the connections.
const END_MAX: Duration = Duration::from_secs(5);

/// Closes one connection for a reason, at once and with no wait.
pub(crate) type Closer = Box<dyn Fn(Close) + Send>;

/// The file of the devices and each open connection of a device.
pub(crate) struct Registry {
    inner: Mutex<Inner>,
    /// Changes after each pairing, which can give a device another name.
    paired: watch::Sender<()>,
}

struct Inner {
    /// The path of the file, or none for a server with a journal in memory.
    path: Option<PathBuf>,
    /// The open file, after the first pairing made it.
    file: Option<DeviceFile>,
    open: HashMap<KeyHash, Vec<Open>>,
    last_id: u64,
}

/// One open connection of a device.
struct Open {
    id: u64,
    stop: CancellationToken,
    close: Closer,
    task: TaskTracker,
}

/// The place of one connection in the registry. A drop frees it.
pub(crate) struct Registered {
    /// The device of the connection, as the file holds it now.
    pub(crate) device: Device,
    /// Turns on when the connection must end.
    pub(crate) stop: CancellationToken,
    registry: Arc<Registry>,
    id: u64,
    _running: TaskTrackerToken,
}

/// What a revoke did.
#[derive(Debug)]
pub(crate) enum Revoked {
    /// No device has the name.
    Unknown,
    /// The device and each copy of the file are gone.
    Whole,
    /// The device is gone, and copies of the file stay.
    CopiesStay(CopiesStay),
}

/// A connection that the registry did not take.
pub(crate) struct Unregistered {
    pub(crate) close: Closer,
    /// The error of the file, or none for a key that no device has.
    pub(crate) error: Option<PrivateFileError>,
}

impl Drop for Registered {
    fn drop(&mut self) {
        let mut inner = self.registry.lock();
        let hash = self.device.key.hash();
        if let Some(open) = inner.open.get_mut(&hash) {
            open.retain(|open| open.id != self.id);
            if open.is_empty() {
                inner.open.remove(&hash);
                inner.gauge();
            }
        }
    }
}

impl Registry {
    /// The registry of the file at `path`. This opens no file.
    pub(crate) fn new(path: Option<PathBuf>) -> Self {
        Self {
            inner: Mutex::new(Inner {
                path,
                file: None,
                open: HashMap::new(),
                last_id: 0,
            }),
            paired: watch::Sender::new(()),
        }
    }

    /// Changes after each pairing that comes from now on.
    pub(crate) fn pairings(&self) -> watch::Receiver<()> {
        self.paired.subscribe()
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs `read` on the file, or gives none if no file exists.
    pub(crate) fn read<T>(
        &self,
        read: impl FnOnce(&DeviceFile) -> Result<T, PrivateFileError>,
    ) -> Result<Option<T>, PrivateFileError> {
        self.lock().file()?.map(read).transpose()
    }

    /// Runs `write` on the file, which this makes if it is missing. A server with a journal in
    /// memory has no file, and this gives none.
    pub(crate) fn write<T>(
        &self,
        write: impl FnOnce(&DeviceFile) -> Result<T, PrivateFileError>,
    ) -> Result<Option<T>, PrivateFileError> {
        let mut inner = self.lock();
        if inner.file()?.is_none()
            && let Some(path) = &inner.path
        {
            inner.file = Some(DeviceFile::open_or_create(path)?);
        }
        inner.file.as_ref().map(write).transpose()
    }

    /// Whether the key with the hash `hash` is the key of a paired device.
    pub(crate) fn knows(&self, hash: &KeyHash) -> Result<bool, PrivateFileError> {
        Ok(self.lock().device(hash)?.is_some())
    }

    /// Whether another key than `hash` has the name `name`.
    pub(crate) fn is_taken(&self, name: &str, hash: &KeyHash) -> Result<bool, PrivateFileError> {
        let owner = self.read(|file| file.device_named(name))?.flatten();
        Ok(owner.is_some_and(|device| device.key.hash() != *hash))
    }

    /// Each device in the order of the names, with whether it has an open connection.
    pub(crate) fn devices(&self) -> Result<Vec<(Device, bool)>, PrivateFileError> {
        let mut inner = self.lock();
        let devices = inner.file()?.map(DeviceFile::devices).transpose()?;
        Ok(devices
            .unwrap_or_default()
            .into_iter()
            .map(|device| {
                let is_open = inner.open.contains_key(&device.key.hash());
                (device, is_open)
            })
            .collect())
    }

    /// Takes a connection whose handshake proved the key with the hash `hash`. The file decides
    /// again under the lock, so after a revoke during the handshake this gives the closer back.
    pub(crate) fn register(
        self: &Arc<Self>,
        hash: &KeyHash,
        close: Closer,
    ) -> Result<Registered, Unregistered> {
        let mut inner = self.lock();
        let device = match inner.device(hash) {
            Ok(Some(device)) => device,
            Ok(None) => return Err(Unregistered { close, error: None }),
            Err(error) => {
                let error = Some(error);
                return Err(Unregistered { close, error });
            }
        };
        inner.last_id += 1;
        let id = inner.last_id;
        let (stop, task) = (CancellationToken::new(), TaskTracker::new());
        let registered = Registered {
            device,
            stop: stop.clone(),
            registry: Arc::clone(self),
            id,
            _running: task.token(),
        };
        inner.open.entry(*hash).or_default().push(Open {
            id,
            stop,
            close,
            task,
        });
        inner.gauge();
        Ok(registered)
    }

    /// Stores `device`, and ends each connection that its key has. It gives false if no file
    /// exists, and then it stores nothing.
    pub(crate) async fn pair(&self, device: &Device) -> Result<bool, PrivateFileError> {
        let ending = {
            let mut inner = self.lock();
            let Some(file) = inner.file()? else {
                return Ok(false);
            };
            file.put(device)?;
            inner.end(&device.key.hash(), Close::PairedAgain)
        };
        self.paired.send_replace(());
        ended(ending, device).await;
        Ok(true)
    }

    /// Runs `before`, removes the device with the name `name`, runs `removed` with its key hash, and
    /// ends each of its connections. With no such device, neither of the two runs. The first poll does all but the wait for the end of the connections, and in
    /// that wait the device can pair again.
    ///
    /// The copies of the file go first, and `before` deletes those of another file. So after a stop
    /// or an error before the removal, the device is still paired, and a second revoke does all of
    /// it. If a copy stays, the device goes too. `before` runs under the lock of the registry.
    pub(crate) async fn revoke(
        &self,
        name: &str,
        before: impl FnOnce(),
        removed: impl FnOnce(&KeyHash),
    ) -> Result<Revoked, PrivateFileError> {
        let (ending, device, copies) = {
            let mut inner = self.lock();
            let Some(file) = inner.file()? else {
                return Ok(Revoked::Unknown);
            };
            let Some(device) = file.device_named(name)? else {
                return Ok(Revoked::Unknown);
            };
            let copies = file.delete_copies();
            before();
            file.remove(&device.key.hash())?;
            let ending = inner.end(&device.key.hash(), Close::NotAccepted);
            (ending, device, copies)
        };
        if let Err(copies) = &copies {
            // The caller can leave during the wait, and a second revoke finds no device.
            tracing::warn!("the device {name:?} is revoked, but {copies}");
        }
        removed(&device.key.hash());
        ended(ending, &device).await;
        Ok(copies.map_or_else(Revoked::CopiesStay, |()| Revoked::Whole))
    }
}

impl Inner {
    /// Records the number of the connected devices.
    fn gauge(&self) {
        tracing::event!(
            target: mu_core::METRICS_TARGET,
            tracing::Level::INFO,
            "gauge.mu.devices.connected" = self.open.len() as u64,
        );
    }

    /// The open file. It opens a file that exists, so a repaired file works with no restart.
    fn file(&mut self) -> Result<Option<&DeviceFile>, PrivateFileError> {
        if self.file.is_none()
            && let Some(path) = &self.path
        {
            self.file = DeviceFile::open(path)?;
        }
        Ok(self.file.as_ref())
    }

    fn device(&mut self, hash: &KeyHash) -> Result<Option<Device>, PrivateFileError> {
        Ok(self
            .file()?
            .map(|file| file.device(hash))
            .transpose()?
            .flatten())
    }

    /// Closes each connection of the key `hash`, and gives the tasks that still run.
    fn end(&mut self, hash: &KeyHash, reason: Close) -> Vec<TaskTracker> {
        let open = self.open.remove(hash).unwrap_or_default();
        self.gauge();
        open.into_iter()
            .map(|open| {
                // The reason goes first, because the end of the task also closes the connection.
                (open.close)(reason);
                open.stop.cancel();
                open.task.close();
                open.task
            })
            .collect()
    }
}

/// Waits for the end of `tasks`, for at most [`END_MAX`]. No byte passes in that time.
async fn ended(tasks: Vec<TaskTracker>, device: &Device) {
    let all = join_all(tasks.iter().map(TaskTracker::wait));
    if tokio::time::timeout(END_MAX, all).await.is_err() {
        tracing::warn!(
            "a connection of the device {} is closed, and its task did not end in {} seconds",
            device.name,
            END_MAX.as_secs()
        );
    }
}

#[cfg(test)]
mod tests {
    use futures::poll;
    use mu_config::DeviceName;
    use mu_identity::tls::{self, Protocol, api_config, client_config};
    use tokio::time::Instant;
    use tracing::instrument::WithSubscriber as _;

    use super::*;
    use crate::access::Scope;
    use crate::devices::listener::other_error;
    use crate::devices::test_door::{Closes, TestDoor};
    use crate::test_api::Logs;

    #[tokio::test]
    async fn a_revoke_during_a_handshake() {
        let test = TestDoor::new();
        let (key, _) = test.paired("laptop", Scope::Play);
        let server = test
            .registry
            .read(|file| Ok(file.keys().key.clone()))
            .unwrap()
            .unwrap();
        let known = Arc::clone(&test.registry);
        let api = api_config(&server, move |hash| known.knows(hash).map_err(other_error)).unwrap();
        let client = client_config(&key, Protocol::Api, server.public().hash()).unwrap();
        let (near, far) = tokio::io::duplex(64 * 1024);
        let (accepted, connected) = tokio::join!(
            tls::accept(far, Arc::new(api), || None),
            tls::connect(near, Arc::new(client)),
        );
        connected.unwrap();
        let hash = accepted.unwrap().peer.hash();

        let revoked = test.registry.revoke("laptop", || (), |_| ()).await;
        assert!(matches!(revoked.unwrap(), Revoked::Whole));
        let closes = Closes::default();
        let refused = test.registry.register(&hash, closes.closer()).err();
        assert!(refused.unwrap().error.is_none());
    }

    #[tokio::test]
    async fn a_revoke_leaves_other_devices() {
        let test = TestDoor::new();
        let (laptop, _) = test.paired("laptop", Scope::Play);
        let (tablet, _) = test.paired("tablet", Scope::Read);
        let (of_laptop, of_tablet) = (Closes::default(), Closes::default());
        let register = |hash, closes: &Closes| test.registry.register(&hash, closes.closer());
        let first = register(laptop.public().hash(), &of_laptop).ok().unwrap();
        let second = register(tablet.public().hash(), &of_tablet).ok().unwrap();
        let stop = first.stop.clone();
        tokio::spawn(async move { first.stop.clone().cancelled_owned().await });

        let revoked = test.registry.revoke("laptop", || (), |_| ()).await;
        assert!(matches!(revoked.unwrap(), Revoked::Whole));
        assert!(stop.is_cancelled());
        assert_eq!(of_laptop.seen(), [Close::NotAccepted]);
        assert!(!second.stop.is_cancelled());
        assert_eq!(of_tablet.seen(), []);
        assert_eq!(test.stored(), [("tablet".to_owned(), Scope::Read)]);
    }

    #[tokio::test]
    async fn a_revoke_waits_for_the_end_of_each_connection() {
        let test = TestDoor::new();
        let (key, _) = test.paired("laptop", Scope::Play);
        let hash = key.public().hash();
        let register = || test.registry.register(&hash, Closes::default().closer());
        let (first, second) = (register().ok().unwrap(), register().ok().unwrap());
        let mut revoke = Box::pin(test.registry.revoke("laptop", || (), |_| ()));
        assert!(poll!(&mut revoke).is_pending());
        drop(first);
        assert!(poll!(&mut revoke).is_pending());
        drop(second);
        assert!(matches!(revoke.await.unwrap(), Revoked::Whole));
    }

    #[tokio::test(start_paused = true)]
    async fn a_revoke_at_its_time_limit() {
        let test = TestDoor::new();
        let (key, _) = test.paired("laptop", Scope::Play);
        let closer = Closes::default().closer();
        let endless = test.registry.register(&key.public().hash(), closer);
        let (logs, start) = (Logs::default(), Instant::now());
        let revoke = test.registry.revoke("laptop", || (), |_| ());
        let revoked = revoke.with_subscriber(logs.dispatch()).await;
        assert!(matches!(revoked.unwrap(), Revoked::Whole));
        assert_eq!(start.elapsed(), Duration::from_secs(5));
        assert_eq!(logs.with("laptop").len(), 1);
        drop(endless);
    }

    #[tokio::test]
    async fn a_new_pairing_ends_the_old_connections() {
        let test = TestDoor::new();
        let (key, device) = test.paired("laptop", Scope::Play);
        let closes = Closes::default();
        let old = test
            .registry
            .register(&key.public().hash(), closes.closer());
        let old = old.ok().unwrap();
        tokio::spawn(async move { old.stop.clone().cancelled_owned().await });
        let device = Device {
            name: DeviceName::new("notebook").unwrap(),
            scope: Scope::Read,
            ..device
        };
        assert!(test.registry.pair(&device).await.unwrap());
        assert!(!Registry::new(None).pair(&device).await.unwrap());
        assert_eq!(closes.seen(), [Close::PairedAgain]);
        assert_eq!(closes.seen()[0].name(), "paired-again");
        assert_eq!(test.stored(), [("notebook".to_owned(), Scope::Read)]);
        let again = test
            .registry
            .register(&key.public().hash(), closes.closer());
        assert_eq!(again.ok().unwrap().device.scope, Scope::Read);
    }
}
