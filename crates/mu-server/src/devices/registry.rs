//! The host, the paired devices, their open connections and their surfaces, under one lock.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use futures::future::join_all;
use mu_config::DeviceName;
use mu_identity::endpoint::Close;
use mu_identity::key::KeyHash;
use mu_identity::private_file::{CopiesStay, PrivateFileError};
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;
use tokio_util::task::task_tracker::TaskTrackerToken;

use super::id::DeviceId;
use super::store::{Device, DeviceFile, Host, NewDevice};
use super::surface::{Running, SurfaceId};

/// How long a revoke waits for the end of the connections.
const END_MAX: Duration = Duration::from_secs(5);

/// Closes one connection for a reason, at once and with no wait.
pub(crate) type Closer = Box<dyn Fn(Close) + Send>;

/// The file of the devices, each open connection of a device, and the client of each surface that
/// runs.
pub(crate) struct Registry {
    inner: Mutex<Inner>,
    /// The host name of the machine, for the first name of the host.
    host_name: String,
    /// Changes after each pairing, rename and revoke, and when the host becomes a device or gets
    /// another name.
    changed: watch::Sender<()>,
    /// Changes after each start, end, rename and remove of a surface. A revoke of its device changes
    /// `changed` instead.
    pub(super) surfaces: watch::Sender<()>,
}

pub(super) struct Inner {
    /// The path of the file, or none for a server with a journal in memory.
    path: Option<PathBuf>,
    /// The open file, or the same tables in memory for a server with no path.
    file: Option<DeviceFile>,
    open: HashMap<DeviceId, Vec<Open>>,
    /// The client of each surface that runs.
    pub(super) running: HashMap<SurfaceId, Running>,
    /// The number of the last connection or open of a surface.
    pub(super) last_id: u64,
}

/// One open connection of a device.
struct Open {
    id: u64,
    /// The name of the device, which a rename changes.
    name: watch::Sender<DeviceName>,
    stop: CancellationToken,
    close: Closer,
    task: TaskTracker,
}

/// The place of one connection in the registry. A drop frees it.
pub(crate) struct Registered {
    /// The device as the file held it at the start of the connection. After a rename its name is
    /// old, so read [`Self::name`].
    pub(crate) device: Device,
    /// The name of the device, also after a rename.
    pub(crate) name: watch::Receiver<DeviceName>,
    /// Turns on when the connection must end.
    pub(crate) stop: CancellationToken,
    registry: Arc<Registry>,
    id: u64,
    _running: TaskTrackerToken,
}

/// What a pairing did.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Paired {
    /// The file holds the device.
    Done,
    /// The server has no file for its devices, so it stored nothing.
    NoFile,
    /// Another device has the name, so the server stored nothing.
    Taken,
}

/// What a revoke did.
#[derive(Debug)]
pub(crate) enum Revoked {
    /// No device has the id.
    Unknown,
    /// The device is the host, which stays.
    Host(DeviceName),
    /// The device is the caller of the revoke, which stays.
    Caller(DeviceName),
    /// The device is gone.
    Gone {
        name: DeviceName,
        /// The surfaces that the device had.
        surfaces: Vec<SurfaceId>,
        /// Whether each copy of the file is gone too.
        copies: Result<(), CopiesStay>,
    },
}

/// What a rename did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Renamed {
    /// The device or the surface has the new name.
    Done,
    /// No device or no surface has the id.
    Unknown,
    /// Another device, or another surface of the device, has the new name.
    Taken,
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
        let device = self.device.id;
        if let Some(open) = inner.open.get_mut(&device) {
            open.retain(|open| open.id != self.id);
            if open.is_empty() {
                inner.open.remove(&device);
                inner.gauge();
            }
        }
    }
}

impl Registry {
    /// The registry of the file at `path`, on the machine with the name `host_name`. This opens no
    /// file.
    pub(crate) fn new(path: Option<PathBuf>, host_name: &str) -> Self {
        Self {
            inner: Mutex::new(Inner {
                path,
                file: None,
                open: HashMap::new(),
                running: HashMap::new(),
                last_id: 0,
            }),
            host_name: host_name.to_lowercase(),
            changed: watch::Sender::new(()),
            surfaces: watch::Sender::new(()),
        }
    }

    /// Changes after each change of a device or of its name that comes from now on.
    pub(crate) fn changes(&self) -> watch::Receiver<()> {
        self.changed.subscribe()
    }

    pub(super) fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs `read` on the file, or gives none if no file exists.
    pub(crate) fn read<T>(
        &self,
        read: impl FnOnce(&DeviceFile) -> Result<T, PrivateFileError>,
    ) -> Result<Option<T>, PrivateFileError> {
        self.lock().file()?.map(read).transpose()
    }

    /// Runs `write` on the file, which this makes if it is missing.
    pub(crate) fn write<T>(
        &self,
        write: impl FnOnce(&DeviceFile) -> Result<T, PrivateFileError>,
    ) -> Result<T, PrivateFileError> {
        write(self.lock().file_or_new()?)
    }

    /// The host, or none before its first use.
    pub(crate) fn host(&self) -> Result<Option<Host>, PrivateFileError> {
        Ok(self.read(DeviceFile::host)?.flatten())
    }

    /// The host, which becomes a device here if it is none yet.
    pub(crate) fn host_or_new(&self) -> Result<Host, PrivateFileError> {
        let host = {
            let mut inner = self.lock();
            let file = inner.file_or_new()?;
            if let Some(host) = file.host()? {
                return Ok(host);
            }
            let base = host_base(file.name()?, &self.host_name);
            let host = Host {
                id: DeviceId::generate(),
                name: first_name(base, &names_of(file)?),
            };
            file.add_host(&host)?;
            host
        };
        self.changed.send_replace(());
        Ok(host)
    }

    /// The name of the host, or the name that it gets at its first use. With a file that fails, it
    /// comes from the host name of the machine alone.
    pub(crate) fn name_of_host(&self) -> DeviceName {
        let name = self.read(|file| {
            if let Some(host) = file.host()? {
                return Ok(host.name);
            }
            let base = host_base(file.name()?, &self.host_name);
            Ok(first_name(base, &names_of(file)?))
        });
        name.ok()
            .flatten()
            .unwrap_or_else(|| first_name(host_base(None, &self.host_name), &HashSet::new()))
    }

    /// The name of the server for a link: `name`, or else the name of the host. This stores
    /// nothing. It gives an error if a paired device has `name`, and also with no `name` if nothing
    /// names the host.
    pub(crate) fn name_of_link(
        &self,
        name: Option<&DeviceName>,
    ) -> Result<Result<DeviceName, NoLinkName>, PrivateFileError> {
        let mut inner = self.lock();
        let file = inner.file_or_new()?;
        let host = file.host()?;
        if let Some(name) = name {
            let is_free = is_free_for(file, host.as_ref(), name)?;
            return Ok(is_free
                .then(|| name.clone())
                .ok_or_else(|| NoLinkName::Taken(name.clone())));
        }
        if let Some(host) = host {
            return Ok(Ok(host.name));
        }
        let Some(base) = host_base(file.name()?, &self.host_name) else {
            return Ok(Err(NoLinkName::Missing));
        };
        Ok(Ok(first_name(Some(base), &names_of(file)?)))
    }

    /// Gives the host the name `name`, or an error if a paired device has it. Before the first use
    /// of the host, the file keeps `name` for that use, and a device that pairs first can still
    /// take it.
    pub(crate) fn name_host(
        &self,
        name: &DeviceName,
    ) -> Result<Result<(), NoLinkName>, PrivateFileError> {
        {
            let mut inner = self.lock();
            let file = inner.file_or_new()?;
            let host = file.host()?;
            if !is_free_for(file, host.as_ref(), name)? {
                return Ok(Err(NoLinkName::Taken(name.clone())));
            }
            match host {
                Some(host) => drop(file.rename(host.id, name)?),
                None => file.set_name(name)?,
            }
        }
        self.changed.send_replace(());
        Ok(Ok(()))
    }

    /// Gives the device `id` the name `new`. Its connections stay, and they learn the name.
    pub(crate) fn rename(
        &self,
        id: DeviceId,
        new: &DeviceName,
    ) -> Result<Renamed, PrivateFileError> {
        {
            let mut inner = self.lock();
            let Some(file) = inner.file()? else {
                return Ok(Renamed::Unknown);
            };
            if file.id_of(new.as_str())?.is_some_and(|owner| owner != id) {
                let is_host = file.host()?.is_some_and(|host| host.id == id);
                let known = is_host || file.paired(id)?.is_some();
                return Ok(if known {
                    Renamed::Taken
                } else {
                    Renamed::Unknown
                });
            }
            if !file.rename(id, new)? {
                return Ok(Renamed::Unknown);
            }
            for open in inner.open.get(&id).into_iter().flatten() {
                open.name.send_replace(new.clone());
            }
        }
        self.changed.send_replace(());
        Ok(Renamed::Done)
    }

    /// The id of the device with the name `name`, the host included.
    pub(crate) fn id_of(&self, name: &str) -> Result<Option<DeviceId>, PrivateFileError> {
        Ok(self.read(|file| file.id_of(name))?.flatten())
    }

    /// The name of each device by its id, the host included.
    pub(crate) fn names(&self) -> Result<HashMap<DeviceId, DeviceName>, PrivateFileError> {
        Ok(self.names_and_host()?.0)
    }

    /// The names of [`Self::names`] with the id of the host, from one read of the file.
    pub(crate) fn names_and_host(
        &self,
    ) -> Result<(HashMap<DeviceId, DeviceName>, Option<DeviceId>), PrivateFileError> {
        Ok(self.read(names_and_host)?.unwrap_or_default())
    }

    /// Whether the key with the hash `hash` is the key of a paired device.
    pub(crate) fn knows(&self, hash: &KeyHash) -> Result<bool, PrivateFileError> {
        Ok(self.lock().device(hash)?.is_some())
    }

    /// Whether another key than `hash` has the name `name`.
    pub(crate) fn is_taken(&self, name: &str, hash: &KeyHash) -> Result<bool, PrivateFileError> {
        let is_taken = self.read(|file| is_taken_in(file, name, hash))?;
        Ok(is_taken.unwrap_or(false))
    }

    /// Each paired device in the order of the names, with whether it has an open connection.
    pub(crate) fn devices(&self) -> Result<Vec<(Device, bool)>, PrivateFileError> {
        let mut inner = self.lock();
        let devices = inner.file()?.map(DeviceFile::devices).transpose()?;
        Ok(devices
            .unwrap_or_default()
            .into_iter()
            .map(|device| {
                let is_open = inner.open.contains_key(&device.id);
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
        let (name, received) = watch::channel(device.name.clone());
        let of_device = device.id;
        let registered = Registered {
            device,
            name: received,
            stop: stop.clone(),
            registry: Arc::clone(self),
            id,
            _running: task.token(),
        };
        inner.open.entry(of_device).or_default().push(Open {
            id,
            name,
            stop,
            close,
            task,
        });
        inner.gauge();
        Ok(registered)
    }

    /// Stores `device`, and ends each connection that its key has.
    pub(crate) async fn pair(&self, device: &NewDevice) -> Result<Paired, PrivateFileError> {
        let (device, ending) = {
            let mut inner = self.lock();
            let Some(file) = inner.file()? else {
                return Ok(Paired::NoFile);
            };
            if is_taken_in(file, device.name.as_str(), &device.key.hash())? {
                return Ok(Paired::Taken);
            }
            let device = file.put(device)?;
            let ending = inner.end(device.id, Close::PairedAgain);
            (device, ending)
        };
        self.changed.send_replace(());
        ended(ending, &device).await;
        Ok(Paired::Done)
    }

    /// Runs `before`, removes the paired device `id` with its surfaces, ends the stream of each one
    /// that runs, runs `removed`, and ends each of the connections of the device. With no such device, and for the device `caller`, neither of
    /// the two runs. The first poll does all but the wait for the end of the connections, and in
    /// that wait the machine can pair again.
    ///
    /// The copies of the file go first, and `before` deletes those of another file. So after a stop
    /// or an error before the removal, the device is still paired, and a second revoke does all of
    /// it. If a copy stays, the device goes too. `before` runs under the lock of the registry.
    pub(crate) async fn revoke(
        &self,
        id: DeviceId,
        caller: Option<DeviceId>,
        before: impl FnOnce(),
        removed: impl FnOnce(),
    ) -> Result<Revoked, PrivateFileError> {
        let (ending, device, surfaces, copies) = {
            let mut inner = self.lock();
            let Some(file) = inner.file()? else {
                return Ok(Revoked::Unknown);
            };
            let Some(device) = file.paired(id)? else {
                let host = file.host()?.filter(|host| host.id == id);
                return Ok(host.map_or(Revoked::Unknown, |host| Revoked::Host(host.name)));
            };
            if caller == Some(id) {
                return Ok(Revoked::Caller(device.name));
            }
            let copies = file.delete_copies();
            before();
            let mut surfaces = file.surfaces()?;
            surfaces.retain(|surface| surface.device == id);
            file.remove(&device.key.hash())?;
            for surface in &surfaces {
                if let Some(running) = inner.running.remove(&surface.id) {
                    running.end();
                }
            }
            let ending = inner.end(id, Close::NotAccepted);
            (ending, device, surfaces, copies)
        };
        if let Err(copies) = &copies {
            // The caller can leave during the wait, and a second revoke finds no device.
            tracing::warn!("the device {} is revoked, but {copies}", device.name);
        }
        removed();
        self.changed.send_replace(());
        ended(ending, &device).await;
        Ok(Revoked::Gone {
            name: device.name,
            surfaces: surfaces.into_iter().map(|surface| surface.id).collect(),
            copies,
        })
    }
}

/// The name of each device of `file` by its id, and the id of the host.
pub(super) fn names_and_host(
    file: &DeviceFile,
) -> Result<(HashMap<DeviceId, DeviceName>, Option<DeviceId>), PrivateFileError> {
    let host = file.host()?;
    let id = host.as_ref().map(|host| host.id);
    let host = host.map(|host| (host.id, host.name));
    let paired = file.devices()?.into_iter();
    let paired = paired.map(|device| (device.id, device.name));
    Ok((host.into_iter().chain(paired).collect(), id))
}

/// Why a link gets no name of the server.
#[derive(Debug)]
pub(crate) enum NoLinkName {
    /// Nothing names the host.
    Missing,
    /// A paired device has the name.
    Taken(DeviceName),
}

/// The name that the host gets if it is free: `kept`, which a person gave, or the host name of the
/// machine. It gives none for a host name that is no device name.
fn host_base(kept: Option<DeviceName>, host_name: &str) -> Option<DeviceName> {
    kept.or_else(|| DeviceName::new(host_name).ok())
}

/// The first name of the host: `base` or `host`, with a number if `taken` holds it.
fn first_name(base: Option<DeviceName>, taken: &HashSet<String>) -> DeviceName {
    base.unwrap_or_else(DeviceName::host)
        .free(|name| taken.contains(name))
}

/// Whether the host `host` can have the name `name` in `file`: no paired device has it.
fn is_free_for(
    file: &DeviceFile,
    host: Option<&Host>,
    name: &DeviceName,
) -> Result<bool, PrivateFileError> {
    let owner = file.id_of(name.as_str())?;
    Ok(owner.is_none() || owner == host.map(|host| host.id))
}

/// Whether another device than the one with the key hash `hash` has the name `name` in `file`.
fn is_taken_in(file: &DeviceFile, name: &str, hash: &KeyHash) -> Result<bool, PrivateFileError> {
    let own = file.device(hash)?.map(|device| device.id);
    Ok(file.id_of(name)?.is_some_and(|owner| Some(owner) != own))
}

/// The names of the paired devices in `file`.
fn names_of(file: &DeviceFile) -> Result<HashSet<String>, PrivateFileError> {
    let devices = file.devices()?.into_iter();
    Ok(devices.map(|device| device.name.to_string()).collect())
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
    pub(super) fn file(&mut self) -> Result<Option<&DeviceFile>, PrivateFileError> {
        if self.file.is_none()
            && let Some(path) = &self.path
        {
            self.file = DeviceFile::open(path)?;
        }
        Ok(self.file.as_ref())
    }

    /// The open file, which this makes if it is missing.
    fn file_or_new(&mut self) -> Result<&DeviceFile, PrivateFileError> {
        self.file()?;
        let file = match (self.file.take(), &self.path) {
            (Some(file), _) => file,
            (None, Some(path)) => DeviceFile::open_or_create(path)?,
            (None, None) => DeviceFile::in_memory()?,
        };
        Ok(self.file.insert(file))
    }

    fn device(&mut self, hash: &KeyHash) -> Result<Option<Device>, PrivateFileError> {
        Ok(self
            .file()?
            .map(|file| file.device(hash))
            .transpose()?
            .flatten())
    }

    /// Closes each connection of the device `id`, and gives the tasks that still run.
    fn end(&mut self, id: DeviceId, reason: Close) -> Vec<TaskTracker> {
        let open = self.open.remove(&id).unwrap_or_default();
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
    use mu_config::{DeviceName, SurfaceName};
    use mu_core::Ulid;
    use mu_identity::key::PrivateKey;
    use mu_identity::tls::{self, Protocol, api_config, client_config};
    use tokio::time::Instant;
    use tracing::instrument::WithSubscriber as _;

    use super::*;
    use crate::access::Scope;
    use crate::devices::listener::other_error;
    use crate::devices::surface::{OpenSurface, Opening, Removed, SurfaceId, Wish};
    use crate::devices::test_door::{Closes, TestDoor};
    use crate::test_api::Logs;

    #[tokio::test]
    async fn a_revoke_during_a_handshake() {
        let test = TestDoor::new();
        let (key, device) = test.paired("laptop", Scope::Play);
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

        let revoked = test.registry.revoke(device.id, None, || (), || ()).await;
        assert!(matches!(
            revoked.unwrap(),
            Revoked::Gone { copies: Ok(()), .. }
        ));
        let closes = Closes::default();
        let refused = test.registry.register(&hash, closes.closer()).err();
        assert!(refused.unwrap().error.is_none());
    }

    #[tokio::test]
    async fn a_revoke_leaves_other_devices() {
        let test = TestDoor::new();
        let (laptop, device) = test.paired("laptop", Scope::Play);
        let (tablet, _) = test.paired("tablet", Scope::Read);
        let (of_laptop, of_tablet) = (Closes::default(), Closes::default());
        let register = |hash, closes: &Closes| test.registry.register(&hash, closes.closer());
        let first = register(laptop.public().hash(), &of_laptop).ok().unwrap();
        let second = register(tablet.public().hash(), &of_tablet).ok().unwrap();
        let stop = first.stop.clone();
        tokio::spawn(async move { first.stop.clone().cancelled_owned().await });

        let revoked = test.registry.revoke(device.id, None, || (), || ()).await;
        assert!(matches!(
            revoked.unwrap(),
            Revoked::Gone { copies: Ok(()), .. }
        ));
        assert!(stop.is_cancelled());
        assert_eq!(of_laptop.seen(), [Close::NotAccepted]);
        assert!(!second.stop.is_cancelled());
        assert_eq!(of_tablet.seen(), []);
        assert_eq!(test.stored(), [("tablet".to_owned(), Scope::Read)]);
    }

    #[tokio::test]
    async fn a_revoke_waits_for_the_end_of_each_connection() {
        let test = TestDoor::new();
        let (key, device) = test.paired("laptop", Scope::Play);
        let hash = key.public().hash();
        let register = || test.registry.register(&hash, Closes::default().closer());
        let (first, second) = (register().ok().unwrap(), register().ok().unwrap());
        let mut revoke = Box::pin(test.registry.revoke(device.id, None, || (), || ()));
        assert!(poll!(&mut revoke).is_pending());
        drop(first);
        assert!(poll!(&mut revoke).is_pending());
        drop(second);
        assert!(matches!(
            revoke.await.unwrap(),
            Revoked::Gone { copies: Ok(()), .. }
        ));
    }

    #[tokio::test(start_paused = true)]
    async fn a_revoke_at_its_time_limit() {
        let test = TestDoor::new();
        let (key, device) = test.paired("laptop", Scope::Play);
        let closer = Closes::default().closer();
        let endless = test.registry.register(&key.public().hash(), closer);
        let (logs, start) = (Logs::default(), Instant::now());
        let revoke = test.registry.revoke(device.id, None, || (), || ());
        let revoked = revoke.with_subscriber(logs.dispatch()).await;
        assert!(matches!(
            revoked.unwrap(),
            Revoked::Gone { copies: Ok(()), .. }
        ));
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
        let device = NewDevice {
            name: DeviceName::new("notebook").unwrap(),
            key: device.key,
            scope: Scope::Read,
            paired_ms: device.paired_ms,
        };
        assert_eq!(test.registry.pair(&device).await.unwrap(), Paired::Done);
        let new = Registry::new(None, "desk");
        assert_eq!(new.pair(&device).await.unwrap(), Paired::NoFile);
        assert_eq!(closes.seen(), [Close::PairedAgain]);
        assert_eq!(closes.seen()[0].name(), "paired-again");
        assert_eq!(test.stored(), [("notebook".to_owned(), Scope::Read)]);
        let again = test
            .registry
            .register(&key.public().hash(), closes.closer());
        assert_eq!(again.ok().unwrap().device.scope, Scope::Read);
    }

    /// The wish of a new client for the surface `name`.
    fn wish(name: &str) -> Wish {
        Wish {
            name: name.to_owned(),
            id: None,
            client: Ulid::generate(),
        }
    }

    /// Opens the surface of `wish`, which must be free.
    async fn open(registry: &Arc<Registry>, device: DeviceId, wish: &Wish) -> OpenSurface {
        match registry.open_surface(device, wish).await.unwrap() {
            Opening::Open(open) => open,
            Opening::InUse(name) => panic!("the surface {name} is in use"),
            Opening::NoDevice => panic!("the device is not paired"),
            Opening::BadName(error) => panic!("{error}"),
        }
    }

    #[tokio::test(start_paused = true)]
    async fn a_surface_opens_one_time() {
        let test = TestDoor::new();
        let (_, laptop) = test.paired("laptop", Scope::Play);
        let first = open(&test.registry, laptop.id, &wish("chat")).await;
        assert!(first.is_new);
        let start = Instant::now();
        let second = test.registry.open_surface(laptop.id, &wish("chat")).await;
        assert!(matches!(second.unwrap(), Opening::InUse(name) if name.as_str() == "chat"));
        assert_eq!(start.elapsed(), Duration::from_millis(500));
        // Another surface and another device are free.
        let (_, tablet) = test.paired("tablet", Scope::Play);
        open(&test.registry, laptop.id, &wish("main")).await;
        open(&test.registry, tablet.id, &wish("chat")).await;
    }

    #[tokio::test(start_paused = true)]
    async fn an_open_waits_for_the_end_of_the_client_before() {
        let test = TestDoor::new();
        let (_, laptop) = test.paired("laptop", Scope::Play);
        let first = open(&test.registry, laptop.id, &wish("chat")).await;
        let id = first.surface.id;
        let next = wish("chat");
        let mut second = Box::pin(open(&test.registry, laptop.id, &next));
        assert!(poll!(&mut second).is_pending());
        tokio::time::advance(Duration::from_millis(499)).await;
        assert!(poll!(&mut second).is_pending());
        drop(first);
        let second = second.await;
        assert_eq!((second.surface.id, second.is_new), (id, false));
    }

    #[tokio::test(start_paused = true)]
    async fn the_end_of_an_old_stream_frees_nothing() {
        let test = TestDoor::new();
        let (_, laptop) = test.paired("laptop", Scope::Play);
        let wish_of_client = wish("chat");
        let old = open(&test.registry, laptop.id, &wish_of_client).await;
        let stop = old.stop.clone();
        // The same client opens its surface again, for example over a new connection.
        let new = open(&test.registry, laptop.id, &wish_of_client).await;
        assert!(stop.is_cancelled() && !new.stop.is_cancelled());
        assert_eq!(new.surface, old.surface);
        drop(old);
        let other = test.registry.open_surface(laptop.id, &wish("chat")).await;
        assert!(matches!(other.unwrap(), Opening::InUse(_)));
    }

    #[tokio::test]
    async fn an_id_finds_a_surface_with_a_new_name() {
        let test = TestDoor::new();
        let (_, laptop) = test.paired("laptop", Scope::Play);
        let (_, tablet) = test.paired("tablet", Scope::Play);
        let first = open(&test.registry, laptop.id, &wish("chat")).await;
        let surface = first.surface.clone();
        drop(first);
        let new = SurfaceName::new("side").unwrap();
        let renamed = test.registry.rename_surface(surface.id, &new).unwrap();
        assert!(matches!(renamed, Renamed::Done));
        let known = Wish {
            id: Some(surface.id),
            ..wish("chat")
        };
        let again = open(&test.registry, laptop.id, &known).await;
        assert_eq!((again.surface.id, &again.surface.name), (surface.id, &new));
        // The id of a surface of another device finds nothing, so the name counts.
        let other = open(&test.registry, tablet.id, &known).await;
        assert!(other.is_new);
        assert_eq!(
            (other.surface.device, other.surface.name.as_str()),
            (tablet.id, "chat")
        );
        assert_ne!(other.surface.id, surface.id);
    }

    #[tokio::test]
    async fn a_client_learns_the_new_name_of_its_surface() {
        let test = TestDoor::new();
        let (_, laptop) = test.paired("laptop", Scope::Play);
        let mut chat = open(&test.registry, laptop.id, &wish("chat")).await;
        let main = open(&test.registry, laptop.id, &wish("main")).await;
        let rename = |id, name: &str| {
            let name = SurfaceName::new(name).unwrap();
            test.registry.rename_surface(id, &name).unwrap()
        };
        assert!(matches!(rename(chat.surface.id, "main"), Renamed::Taken));
        assert!(!chat.name.has_changed().unwrap());
        assert!(matches!(rename(chat.surface.id, "side"), Renamed::Done));
        assert_eq!(chat.name.borrow_and_update().as_str(), "side");
        assert!(!main.name.has_changed().unwrap());
        assert!(matches!(
            rename(SurfaceId::generate(), "gone"),
            Renamed::Unknown
        ));
    }

    #[tokio::test]
    async fn a_remove_waits_for_the_end_of_the_client() {
        let test = TestDoor::new();
        let (_, laptop) = test.paired("laptop", Scope::Play);
        let chat = open(&test.registry, laptop.id, &wish("chat")).await;
        let surface = chat.surface.clone();
        let remove = || test.registry.remove_surface(surface.id).unwrap();
        assert_eq!(remove(), Removed::Running(surface.name.clone()));
        assert!(test.registry.surface(surface.id).unwrap().is_some());
        drop(chat);
        assert_eq!(remove(), Removed::Gone(surface.clone()));
        assert_eq!(remove(), Removed::Unknown);
        let new = open(&test.registry, laptop.id, &wish("chat")).await;
        assert!(new.is_new && new.surface.id != surface.id);
    }

    #[tokio::test]
    async fn a_revoke_ends_the_surfaces_of_the_device() {
        let test = TestDoor::new();
        let (_, laptop) = test.paired("laptop", Scope::Play);
        let (_, tablet) = test.paired("tablet", Scope::Play);
        let chat = open(&test.registry, laptop.id, &wish("chat")).await;
        let other = open(&test.registry, tablet.id, &wish("chat")).await;
        let revoked = test.registry.revoke(laptop.id, None, || (), || ()).await;
        let Revoked::Gone { surfaces, .. } = revoked.unwrap() else {
            panic!("the device is still there");
        };
        assert_eq!(surfaces, [chat.surface.id]);
        assert!(chat.stop.is_cancelled() && !other.stop.is_cancelled());
        let left = test.registry.surfaces().unwrap();
        assert_eq!(left, [(other.surface.clone(), true)]);
        let again = test.registry.open_surface(laptop.id, &wish("chat")).await;
        assert!(matches!(again.unwrap(), Opening::NoDevice));
    }

    /// A registry on a machine with the name `host_name` and the paired devices `names`.
    fn on_host(host_name: &str, names: &[&str]) -> Registry {
        let registry = Registry::new(None, host_name);
        for name in names {
            let device = NewDevice {
                name: DeviceName::new(name).unwrap(),
                key: PrivateKey::generate().unwrap().public().clone(),
                scope: Scope::Play,
                paired_ms: 1,
            };
            registry.write(|file| file.put(&device)).unwrap();
        }
        registry
    }

    #[test]
    fn the_first_name_of_each_host_name() {
        let long = "a".repeat(64);
        let cut = format!("{}-2", "a".repeat(62));
        let cases: [(&str, &[&str], &str); 7] = [
            ("Desk", &[], "desk"),
            ("my desk!", &[], "host"),
            ("", &[], "host"),
            ("my desk!", &["host"], "host-2"),
            ("desk", &["desk"], "desk-2"),
            ("desk", &["desk", "desk-2"], "desk-3"),
            (&long, &[&long], &cut),
        ];
        for (host_name, paired, expected) in cases {
            let registry = on_host(host_name, paired);
            // A link and a new layout give this name before the first client runs on the host.
            assert_eq!(registry.name_of_host().as_str(), expected);
            assert_eq!(registry.host().unwrap(), None);
            assert_eq!(registry.host_or_new().unwrap().name.as_str(), expected);
        }
    }

    #[test]
    fn the_host_stays_the_same_device() {
        let registry = on_host("desk", &[]);
        let host = registry.host_or_new().unwrap();
        assert_eq!(registry.host_or_new().unwrap(), host);
        assert_eq!(registry.host().unwrap(), Some(host));
        assert_eq!(registry.devices().unwrap(), []);
    }

    #[test]
    fn a_link_with_a_name_names_the_host() {
        let registry = on_host("desk", &["laptop"]);
        let name = |text: &str| DeviceName::new(text).unwrap();
        for is_device in [false, true] {
            let before = registry.name_of_host();
            let taken = registry.name_of_link(Some(&name("laptop"))).unwrap();
            assert!(matches!(taken, Err(NoLinkName::Taken(_))), "{is_device}");
            let taken = registry.name_host(&name("laptop")).unwrap();
            assert!(matches!(taken, Err(NoLinkName::Taken(_))), "{is_device}");
            let new = name(if is_device { "attic" } else { "cellar" });
            let given = registry.name_of_link(Some(&new)).unwrap();
            assert_eq!(given.unwrap(), new);
            assert_eq!(registry.name_of_host(), before);
            registry.name_host(&new).unwrap().unwrap();
            assert_eq!(registry.name_of_link(None).unwrap().unwrap(), new);
            assert_eq!(registry.host_or_new().unwrap().name, new);
        }
    }

    #[test]
    fn a_link_of_a_host_with_no_name() {
        let registry = on_host("my desk!", &[]);
        let link = registry.name_of_link(None).unwrap();
        assert!(matches!(link, Err(NoLinkName::Missing)));
    }

    #[tokio::test]
    async fn a_rename_keeps_the_connection_and_the_files() {
        let test = TestDoor::new();
        let (key, device) = test.paired("laptop", Scope::Play);
        let closes = Closes::default();
        let open = test
            .registry
            .register(&key.public().hash(), closes.closer())
            .ok()
            .unwrap();
        let mut changes = test.registry.changes();
        let new = DeviceName::new("tablet").unwrap();
        assert_eq!(
            test.registry.rename(device.id, &new).unwrap(),
            Renamed::Done
        );
        assert_eq!(*open.name.borrow(), new);
        assert!(!open.stop.is_cancelled());
        assert_eq!(closes.seen(), []);
        assert!(changes.has_changed().unwrap());
        changes.mark_unchanged();
        assert_eq!(test.registry.id_of("tablet").unwrap(), Some(device.id));
        assert_eq!(test.registry.id_of("laptop").unwrap(), None);
    }

    #[test]
    fn a_rename_that_is_refused_changes_nothing() {
        let registry = on_host("desk", &["laptop"]);
        let desk = registry.host_or_new().unwrap().id;
        let laptop = registry.id_of("laptop").unwrap().unwrap();
        let before = registry.names().unwrap();
        let rename = |id: DeviceId, new: &str| {
            let new = DeviceName::new(new).unwrap();
            registry.rename(id, &new).unwrap()
        };
        assert_eq!(rename(laptop, "desk"), Renamed::Taken);
        assert_eq!(rename(desk, "laptop"), Renamed::Taken);
        assert_eq!(rename(DeviceId::generate(), "cellar"), Renamed::Unknown);
        assert_eq!(rename(DeviceId::generate(), "laptop"), Renamed::Unknown);
        assert_eq!(registry.names().unwrap(), before);
    }

    #[tokio::test]
    async fn a_revoke_of_the_host_or_of_the_caller() {
        let registry = on_host("desk", &["laptop"]);
        let desk = registry.host_or_new().unwrap().id;
        let laptop = registry.id_of("laptop").unwrap().unwrap();
        let before = registry.names().unwrap();
        let never = || panic!("the device stays");
        let host = registry.revoke(desk, None, || (), never).await.unwrap();
        assert!(matches!(host, Revoked::Host(name) if name.as_str() == "desk"));
        let caller = registry.revoke(laptop, Some(laptop), || (), never).await;
        assert!(matches!(caller.unwrap(), Revoked::Caller(name) if name.as_str() == "laptop"));
        let no_device = DeviceId::generate();
        let unknown = registry.revoke(no_device, None, || (), never).await;
        assert!(matches!(unknown.unwrap(), Revoked::Unknown));
        assert_eq!(registry.names().unwrap(), before);
    }
}
