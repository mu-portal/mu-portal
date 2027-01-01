//! The devices of the server: its host, the paired devices on other machines, how a new one pairs,
//! and the iroh endpoint that they reach the server through. The endpoint runs only for a paired
//! device or an open pairing.

pub(crate) mod api;
pub mod id;
pub(crate) mod listener;
pub(crate) mod pairing;
pub(crate) mod registry;
pub mod store;
pub mod surface;
pub(crate) mod surface_api;
#[cfg(test)]
mod test_door;

use std::collections::HashMap;
use std::future::Future;
use std::io;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::time::Duration;

use backon::{BackoffBuilder as _, ExponentialBackoff, ExponentialBuilder};
use futures::future::BoxFuture;
use futures::stream::BoxStream;
use futures::{Stream, StreamExt as _};
use iroh::endpoint::{Incoming, RecvStream, SendStream};
use iroh::{Endpoint, RelayUrl, SecretKey, Watcher as _};
use mu_config::{DeviceName, SurfaceName};
use mu_identity::endpoint::{self, Sockets, StartError};
use mu_identity::link::{Link, LinkError};
use mu_identity::message::Hello;
use mu_identity::private_file::PrivateFileError;
use mu_identity::relays::{RelayChoice, Relays};
use mu_identity::tls::{api_config, pairing_config};
use mu_identity::token::Token;
use secrecy::SecretString;
use thiserror::Error;
use tokio::io::Join;
use tokio::sync::{Notify, Semaphore, mpsc, oneshot, watch};
use tokio_util::sync::CancellationToken;
use tokio_util::task::TaskTracker;

use crate::access::{Caller, Scope};
use crate::listener::serve_on;
use crate::serve::stopped;
use crate::warnings::Warnings;
use id::DeviceId;
use listener::{DeviceListener, DeviceStream, Door, HANDSHAKES_MAX, other_error};
use pairing::{Opened, Pairings};
use registry::{Closer, NoLinkName, Registry, Renamed, Revoked};
use store::{Device, DeviceFile, Host};
use surface::{Existing, Opening, Removed, Surface, SurfaceId, SurfaceKey, Wish};

/// How long the link of a pairing waits for a relay.
pub const RELAY_MAX: Duration = Duration::from_secs(10);

/// How long the end of the endpoint waits for the open calls and the open handshakes together. A
/// device with no network holds them up. With [`DRAIN_MAX`], the whole end must stay clearly under
/// the 5 seconds that `mu server stop` and `mu server restart` wait by default.
const END_MAX: Duration = Duration::from_secs(2);

/// How long the end of the endpoint waits for the last packets of its connections. The devices
/// know of the end before that: iroh sends it at once.
const DRAIN_MAX: Duration = Duration::from_secs(1);

/// One stream of an iroh connection, for both directions.
type IrohStream = Join<RecvStream, SendStream>;

/// The function that starts the endpoint with the key, the relays and the last port.
pub type Bind = Box<
    dyn Fn(SecretKey, Relays, Option<u16>) -> BoxFuture<'static, Result<Endpoint, StartError>>
        + Send
        + Sync,
>;

/// The function that gives the connected relay of the endpoint after each change, or none.
pub type RelayStates = Box<dyn Fn(&Endpoint) -> BoxStream<'static, Option<RelayUrl>> + Send + Sync>;

/// The state of iroh that `GetServerStatus` reports.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Status {
    /// The server never uses iroh.
    Off,
    /// No device is paired, and no pairing is open.
    Idle,
    /// Iroh runs, or it starts now.
    On {
        /// The number of the paired devices.
        paired: usize,
        /// The number of the paired devices with an open connection.
        connected: usize,
    },
    /// Iroh cannot start, or the server cannot use the file of the devices.
    Failed,
}

/// Why no endpoint runs.
#[derive(Clone, Debug, Error)]
pub(crate) enum NoEndpoint {
    /// iroh opened no socket.
    #[error(transparent)]
    Socket(#[from] StartError),
    /// The file of the devices cannot be used.
    #[error(transparent)]
    File(#[from] Arc<PrivateFileError>),
    /// The file of the devices is gone.
    #[error("the server has no file for its devices")]
    NoFile,
    /// The library has no TLS 1.3.
    #[error(transparent)]
    Tls(#[from] rustls::Error),
    /// The server stops.
    #[error("the server stops")]
    Stopping,
}

/// Why no pairing opens.
#[derive(Debug, Error)]
pub(crate) enum PairingError {
    /// `server.toml` turns iroh off.
    #[error("iroh is off in server.toml, so no device can pair")]
    Off,
    /// The journal is in memory, so the server has no place for its keys.
    #[error("the server keeps its journal in memory, and a pairing needs a journal file")]
    Memory,
    /// Another pairing is open.
    #[error("a pairing is open")]
    Open,
    /// The server has no name for the link.
    #[error("the server needs a name for the link")]
    NoName,
    /// A paired device has the name for the host.
    #[error("the name {0} is in use by a paired device")]
    Taken(DeviceName),
    /// The file of the devices cannot be used.
    #[error(transparent)]
    File(#[from] PrivateFileError),
    /// No endpoint runs.
    #[error(transparent)]
    Start(#[from] NoEndpoint),
    /// The link has no text form, or no token could be made.
    #[error("the server could not make a link")]
    Link,
}

impl From<NoLinkName> for PairingError {
    fn from(error: NoLinkName) -> Self {
        match error {
            NoLinkName::Missing => Self::NoName,
            NoLinkName::Taken(name) => Self::Taken(name),
        }
    }
}

impl From<LinkError> for PairingError {
    fn from(_: LinkError) -> Self {
        Self::Link
    }
}

/// An open pairing with its link.
pub(crate) struct NewPairing {
    pub(crate) link: SecretString,
    /// The relays of the server, if none of them answered in time.
    pub(crate) silent: Vec<RelayUrl>,
    pub(crate) opened: Opened,
}

/// A running endpoint.
#[derive(Clone)]
struct Running {
    endpoint: Endpoint,
    relays: Relays,
}

/// The caller that waits for the endpoint.
type Start = oneshot::Sender<Result<Running, NoEndpoint>>;

/// The devices of one server.
pub struct Devices {
    registry: Arc<Registry>,
    pairings: Arc<Pairings>,
    /// The relays, or none for a server that never uses iroh.
    relays: Option<Relays>,
    has_file: bool,
    bind: Bind,
    relay_states: RelayStates,
    /// Tells the task of the endpoint to look again whether anybody needs it.
    changed: Arc<Notify>,
    starts: mpsc::UnboundedSender<Start>,
    waiting: Mutex<Option<mpsc::UnboundedReceiver<Start>>>,
    is_failed: watch::Sender<bool>,
    /// Whether the log has the failure that the file of the devices has now.
    has_warned: AtomicBool,
    /// The limit of the warnings about refused connections.
    warnings: Arc<Warnings>,
}

impl Devices {
    /// The devices in the file at `path`, over iroh with `relays`. A server with a journal in
    /// memory has no `path`, and one that turns iroh off has no `relays`. The endpoint opens
    /// `sockets`. `host_name` is the host name of the machine, for the first name of the host. This
    /// starts nothing.
    #[must_use]
    pub fn new(
        path: Option<PathBuf>,
        relays: Option<Relays>,
        sockets: Sockets,
        host_name: &str,
    ) -> Self {
        let has_file = path.is_some();
        let registry = Arc::new(Registry::new(path, host_name));
        let changed = Arc::new(Notify::new());
        let (starts, waiting) = mpsc::unbounded_channel();
        Self {
            pairings: Arc::new(Pairings::new(Arc::clone(&registry), Arc::clone(&changed))),
            registry,
            relays,
            has_file,
            bind: Box::new(move |key, relays, port| {
                Box::pin(async move { endpoint::serve(&key, &relays, port, sockets).await })
            }),
            relay_states: Box::new(|endpoint| relay_states(endpoint).boxed()),
            changed,
            starts,
            waiting: Mutex::new(Some(waiting)),
            is_failed: watch::channel(false).0,
            has_warned: AtomicBool::new(false),
            warnings: Arc::default(),
        }
    }

    /// Uses `states` to learn when the endpoint loses its relay.
    #[must_use]
    pub fn with_relay_states(mut self, states: RelayStates) -> Self {
        self.relay_states = states;
        self
    }

    /// Uses `bind` to start the endpoint.
    #[must_use]
    pub fn with_bind(mut self, bind: Bind) -> Self {
        self.bind = bind;
        self
    }

    /// The state of iroh.
    pub(crate) fn status(&self) -> Status {
        if self.relays.is_none() || !self.has_file {
            return Status::Off;
        }
        let Ok(devices) = self.registry.devices() else {
            return Status::Failed;
        };
        if devices.is_empty() && !self.pairings.is_open() {
            return Status::Idle;
        }
        if *self.is_failed.borrow() {
            return Status::Failed;
        }
        Status::On {
            paired: devices.len(),
            connected: devices.iter().filter(|(_, is_open)| *is_open).count(),
        }
    }

    /// The host, if it is a device, and each paired device in the order of the names.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub(crate) fn list(&self) -> Result<(Option<Host>, Vec<Device>), PrivateFileError> {
        let read = |file: &DeviceFile| Ok((file.host()?, file.devices()?));
        let devices = self.warned(self.registry.read(read));
        // A file that the user repaired can hold a device.
        self.changed.notify_one();
        Ok(devices?.unwrap_or_default())
    }

    /// The name of each device by its id, the host included.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file. The log then has one warning until the file
    /// works again.
    pub(crate) fn names(&self) -> Result<HashMap<DeviceId, DeviceName>, PrivateFileError> {
        self.warned(self.registry.names())
    }

    /// The names of [`Self::names`] with the id of the host, from one read of the file.
    ///
    /// # Errors
    ///
    /// The errors of [`Self::names`].
    pub(crate) fn names_and_host(
        &self,
    ) -> Result<(HashMap<DeviceId, DeviceName>, Option<DeviceId>), PrivateFileError> {
        self.warned(self.registry.names_and_host())
    }

    /// The id of the device with the name `name`, the host included.
    ///
    /// # Errors
    ///
    /// The errors of [`Self::names`].
    pub(crate) fn id_of(&self, name: &str) -> Result<Option<DeviceId>, PrivateFileError> {
        self.warned(self.registry.id_of(name))
    }

    /// Whether `id` is the id of a device, the host included.
    ///
    /// # Errors
    ///
    /// The errors of [`Self::names`].
    pub(crate) fn has(&self, id: DeviceId) -> Result<bool, PrivateFileError> {
        Ok(self.names()?.contains_key(&id))
    }

    /// The host, or none before its first use.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub fn host(&self) -> Result<Option<Host>, PrivateFileError> {
        self.warned(self.registry.host())
    }

    /// The host, which becomes a device here if it is none yet.
    ///
    /// # Errors
    ///
    /// The errors of [`Self::names`].
    pub(crate) fn host_or_new(&self) -> Result<Host, PrivateFileError> {
        self.warned(self.registry.host_or_new())
    }

    /// The name of each device and of each surface.
    ///
    /// # Errors
    ///
    /// The errors of [`Self::names`].
    pub(crate) fn existing(&self) -> Result<Existing, PrivateFileError> {
        self.warned(self.registry.existing())
    }

    /// Whether the device file holds the surface `key`.
    ///
    /// # Errors
    ///
    /// The errors of [`Self::names`].
    pub(crate) fn has_surface(&self, (device, id): SurfaceKey) -> Result<bool, PrivateFileError> {
        let surface = self.warned(self.registry.surface(id))?;
        Ok(surface.is_some_and(|surface| surface.device == device))
    }

    /// Each surface with whether a client runs it, in the order of the names of the devices and
    /// then of the surfaces.
    ///
    /// # Errors
    ///
    /// The errors of [`Self::names`].
    pub(crate) fn surfaces(&self) -> Result<Vec<(Surface, bool)>, PrivateFileError> {
        self.warned(self.registry.surfaces())
    }

    /// Opens a surface of `device`, as [`Registry::open_surface`] says.
    ///
    /// # Errors
    ///
    /// The errors of [`Self::names`].
    pub(crate) async fn open_surface(
        &self,
        device: DeviceId,
        wish: &Wish,
    ) -> Result<Opening, PrivateFileError> {
        self.warned(self.registry.open_surface(device, wish).await)
    }

    /// Gives the surface `id` the name `new`.
    ///
    /// # Errors
    ///
    /// The errors of [`Self::names`].
    pub(crate) fn rename_surface(
        &self,
        id: SurfaceId,
        new: &SurfaceName,
    ) -> Result<Renamed, PrivateFileError> {
        self.warned(self.registry.rename_surface(id, new))
    }

    /// Removes the surface `id`, unless a client runs it.
    ///
    /// # Errors
    ///
    /// The errors of [`Self::names`].
    pub(crate) fn remove_surface(&self, id: SurfaceId) -> Result<Removed, PrivateFileError> {
        self.warned(self.registry.remove_surface(id))
    }

    /// Changes after each start, end, rename and remove of a surface that comes from now on. A revoke
    /// of its device changes [`Self::changes`] instead.
    pub(crate) fn surface_changes(&self) -> watch::Receiver<()> {
        self.registry.surface_changes()
    }

    /// The name of the device of `caller`. For the host before its first use, it is the name that it
    /// gets then.
    pub(crate) fn name_of(&self, caller: Option<&Caller>) -> DeviceName {
        caller
            .and_then(Caller::device)
            .unwrap_or_else(|| self.registry.name_of_host())
    }

    /// Changes after each pairing, rename and revoke that comes from now on, and after the first use
    /// of the host.
    pub(crate) fn changes(&self) -> watch::Receiver<()> {
        self.registry.changes()
    }

    /// Gives the device `id` the name `new`, and ends no connection.
    ///
    /// # Errors
    ///
    /// The errors of [`Self::names`].
    pub(crate) fn rename(
        &self,
        id: DeviceId,
        new: &DeviceName,
    ) -> Result<Renamed, PrivateFileError> {
        self.warned(self.registry.rename(id, new))
    }

    /// `result` of a use of the file. After an error, the log has it, and the task of the endpoint
    /// looks at the file.
    fn warned<T>(&self, result: Result<T, PrivateFileError>) -> Result<T, PrivateFileError> {
        match &result {
            Ok(_) => self.has_warned.store(false, Ordering::Relaxed),
            Err(error) => {
                self.warn_once(error);
                self.changed.notify_one();
            }
        }
        result
    }

    /// Logs that the file of the devices fails, one time until a use of the file works again.
    fn warn_once(&self, error: &PrivateFileError) {
        if !self.has_warned.swap(true, Ordering::Relaxed) {
            tracing::warn!("the server cannot use the file of its devices: {error}");
        }
    }

    /// Runs `before`, removes the paired device `id` with its surfaces, ends the stream of each one
    /// that runs, runs `removed`, and ends the connections of the device. The host and the device `caller` stay.
    ///
    /// # Errors
    ///
    /// A [`PrivateFileError`] that names the file.
    pub(crate) async fn revoke(
        &self,
        id: DeviceId,
        caller: Option<DeviceId>,
        before: impl FnOnce(),
        removed: impl FnOnce(),
    ) -> Result<Revoked, PrivateFileError> {
        let removed = || {
            removed();
            // The endpoint can end now, and the rest waits for the end of the connections.
            self.changed.notify_one();
        };
        self.warned(self.registry.revoke(id, caller, before, removed).await)
    }

    /// Gives the answer of the user to the question `id` of the open pairing.
    pub(crate) fn answer(&self, id: &str, is_yes: bool) {
        self.pairings.answer(id, is_yes);
    }

    /// Opens a pairing for a device with `scope`, and makes its link. A given `name` becomes the name
    /// of the host after the endpoint runs, as [`Registry::name_host`] says.
    pub(crate) async fn open_pairing(
        &self,
        scope: Scope,
        name: Option<DeviceName>,
    ) -> Result<NewPairing, PairingError> {
        if !self.has_file {
            return Err(PairingError::Memory);
        }
        // A failure of the file comes first, also with iroh off.
        self.has_devices()?;
        if self.relays.is_none() {
            return Err(PairingError::Off);
        }
        if self.pairings.is_open() {
            return Err(PairingError::Open);
        }
        let link_name = self.registry.name_of_link(name.as_ref())??;
        let server = self
            .registry
            .write(|file| Ok(file.keys().key.public().hash()))?;
        let token = Token::generate().map_err(|_| PairingError::Link)?;
        let opened = self
            .pairings
            .open(scope, token.clone())
            .ok_or(PairingError::Open)?;
        let (start, started) = oneshot::channel();
        // Without its task, the server ends now, and `started` gives the error.
        let _ = self.starts.send(start);
        let Running { endpoint, relays } = started.await.map_err(|_| NoEndpoint::Stopping)??;
        if let Some(name) = &name {
            self.registry.name_host(name)??;
        }
        let silent = silent_relays(&relays, endpoint::reachable(&endpoint, &relays)).await;
        let link = Link {
            server,
            reach: endpoint::reach_of_link(&endpoint, &relays),
            token,
            name: link_name,
        };
        Ok(NewPairing {
            link: link.text()?,
            silent,
            opened,
        })
    }

    /// Serves `router` to the paired devices until `stopping` turns true and each call ended.
    pub(crate) async fn serve(
        &self,
        router: axum::Router,
        stopping: watch::Receiver<bool>,
    ) -> io::Result<()> {
        let waiting = self
            .waiting
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .take();
        let (Some(relays), true, Some(waiting)) = (&self.relays, self.has_file, waiting) else {
            if let Err(error) = self.has_devices() {
                self.warn_once(&error);
            }
            return Ok(());
        };
        let (ready, receiver) = mpsc::channel(HANDSHAKES_MAX);
        let served = CancellationToken::new();
        let serving = async {
            let listener = DeviceListener { ready: receiver };
            let result = serve_on(listener, router, stopped(stopping.clone())).await;
            served.cancel();
            result
        };
        let runner = Runner {
            devices: self,
            relays,
            ready,
            stopping: stopping.clone(),
            waiting,
            served: served.clone(),
        };
        let (result, ()) = tokio::join!(serving, runner.run());
        result
    }

    fn has_devices(&self) -> Result<bool, PrivateFileError> {
        Ok(!self.registry.devices()?.is_empty())
    }
}

/// The task of the endpoint: it starts and stops iroh, and it takes the connections.
struct Runner<'a> {
    devices: &'a Devices,
    relays: &'a Relays,
    ready: mpsc::Sender<(DeviceStream<IrohStream>, Caller)>,
    stopping: watch::Receiver<bool>,
    waiting: mpsc::UnboundedReceiver<Start>,
    /// Turns on after the server began to stop and the last call of a device ended.
    served: CancellationToken,
}

/// Why a wait of the [`Runner`] ended.
enum Wake {
    Stop,
    Look,
    Start(Start),
}

impl Runner<'_> {
    /// Waits for the stop of the server, a change, or a caller that needs the endpoint.
    async fn wake(&mut self) -> Wake {
        tokio::select! {
            biased;
            () = stopped(self.stopping.clone()) => Wake::Stop,
            Some(start) = self.waiting.recv() => Wake::Start(start),
            () = self.devices.changed.notified() => Wake::Look,
        }
    }

    /// Whether anybody needs the endpoint, or none if the file of the devices fails. A failure
    /// writes one warning until the file works again.
    fn need(&self) -> Option<bool> {
        if self.devices.pairings.is_open() {
            return Some(true);
        }
        match self.devices.has_devices() {
            Ok(has_devices) => {
                self.devices.has_warned.store(false, Ordering::Relaxed);
                Some(has_devices)
            }
            Err(error) => {
                self.devices.warn_once(&error);
                None
            }
        }
    }

    /// Waits for `delay`, or without an end for none, unless a [`Wake`] comes before.
    async fn pause(&mut self, delay: Option<Duration>) -> Option<Wake> {
        let end = async {
            match delay {
                Some(delay) => tokio::time::sleep(delay).await,
                None => std::future::pending().await,
            }
        };
        tokio::select! {
            () = end => None,
            wake = self.wake() => Some(wake),
        }
    }

    async fn run(mut self) {
        let mut starts: Vec<Start> = Vec::new();
        let mut delays = delays();
        loop {
            let need = self.need();
            if need != Some(true) {
                self.devices.is_failed.send_replace(need.is_none());
                // A file that fails can hold a device, so the server looks again.
                let delay = if need.is_none() {
                    delays.next()
                } else {
                    delays = self::delays();
                    None
                };
                // Their pairing ended, so nobody reads the answer.
                starts.clear();
                match self.pause(delay).await {
                    Some(Wake::Stop) => return,
                    Some(Wake::Start(start)) => starts.push(start),
                    Some(Wake::Look) | None => {}
                }
                continue;
            }
            match self.start().await {
                Ok((running, door)) => {
                    self.devices.is_failed.send_replace(false);
                    delays = self::delays();
                    for start in starts.drain(..) {
                        let _ = start.send(Ok(running.clone()));
                    }
                    if self.accept(&running, Arc::new(door)).await {
                        return;
                    }
                }
                Err(error) => {
                    self.devices.is_failed.send_replace(true);
                    tracing::warn!("iroh does not start, so no device can connect: {error}");
                    for start in starts.drain(..) {
                        let _ = start.send(Err(error.clone()));
                    }
                    let is_final = matches!(self.devices.has_devices(), Ok(false));
                    let delay = delays.next().filter(|_| !is_final);
                    match self.pause(delay).await {
                        Some(Wake::Stop) => return,
                        Some(Wake::Start(start)) => starts.push(start),
                        Some(Wake::Look) | None => {}
                    }
                }
            }
        }
    }

    /// Starts the endpoint with the keys of the file, and stores its port.
    async fn start(&self) -> Result<(Running, Door<IrohStream>), NoEndpoint> {
        let registry = &self.devices.registry;
        let (keys, port) = registry
            .read(|file| Ok((file.keys().clone(), file.port()?)))
            .map_err(Arc::new)?
            .ok_or(NoEndpoint::NoFile)?;
        let known = Arc::clone(registry);
        let api = api_config(&keys.key, move |hash| {
            known.knows(hash).map_err(other_error)
        })?;
        let pairing = pairing_config(&keys.key)?;
        let endpoint = (self.devices.bind)(keys.iroh, self.relays.clone(), port).await?;
        if let Some(new) = endpoint::port(&endpoint).filter(|new| port != Some(*new)) {
            if let Some(old) = port {
                tracing::warn!("the UDP port {old} is taken, so iroh uses the port {new}");
            }
            if let Err(error) = registry.write(|file| file.set_port(new)) {
                tracing::warn!("the server cannot store its UDP port: {error}");
            }
        }
        let running = Running {
            endpoint,
            relays: self.relays.clone(),
        };
        let door = Door {
            registry: Arc::clone(registry),
            pairings: Arc::clone(&self.devices.pairings),
            api: Arc::new(api),
            pairing: Arc::new(pairing),
            handshakes: Arc::new(Semaphore::new(HANDSHAKES_MAX)),
            closing: CancellationToken::new(),
            hello: Box::new({
                let Running { endpoint, relays } = running.clone();
                move || Hello {
                    reach: endpoint::reach(&endpoint, &relays),
                }
            }),
            ready: self.ready.clone(),
            warnings: Arc::clone(&self.devices.warnings),
        };
        Ok((running, door))
    }

    /// Takes the connections of `running` until nobody needs it, and then closes it. It gives
    /// true if the server stops.
    async fn accept(&mut self, running: &Running, door: Arc<Door<IrohStream>>) -> bool {
        let endpoint = &running.endpoint;
        let tasks = TaskTracker::new();
        let lost = warn_of_lost_relays((self.devices.relay_states)(endpoint));
        tokio::pin!(lost);
        let is_stopping = loop {
            tokio::select! {
                wake = self.wake() => match wake {
                    Wake::Stop => break true,
                    // A file that fails says nothing about a device, so its connections stay.
                    Wake::Look => {
                        if self.need() == Some(false) {
                            break false;
                        }
                    }
                    Wake::Start(start) => {
                        let _ = start.send(Ok(running.clone()));
                    }
                },
                () = &mut lost => {}
                incoming = endpoint.accept() => {
                    let Some(incoming) = incoming else {
                        break false;
                    };
                    let door = Arc::clone(&door);
                    tasks.spawn(async move { door.admit(opened(incoming)).await });
                }
            }
        };
        let served = async {
            if is_stopping {
                self.served.cancelled().await;
            }
        };
        ended(served, &door.closing, &tasks, endpoint.close()).await;
        is_stopping
    }
}

/// Ends the connections of an endpoint: it waits until `served` resolves, turns on `closing`,
/// waits for `tasks`, and then runs `close`. A device can go away with no word, and the server
/// learns it only from the silence, so the waits have the limits [`END_MAX`] and [`DRAIN_MAX`].
async fn ended(
    served: impl Future<Output = ()>,
    closing: &CancellationToken,
    tasks: &TaskTracker,
    close: impl Future<Output = ()>,
) {
    let end = tokio::time::Instant::now() + END_MAX;
    let _ = tokio::time::timeout_at(end, served).await;
    closing.cancel();
    tasks.close();
    let _ = tokio::time::timeout_at(end, tasks.wait()).await;
    let _ = tokio::time::timeout(DRAIN_MAX, close).await;
}

/// The delays between two starts of the endpoint: from one second to one minute.
fn delays() -> ExponentialBackoff {
    ExponentialBuilder::default()
        .with_min_delay(Duration::from_secs(1))
        .with_max_delay(Duration::from_secs(60))
        .without_max_times()
        .build()
}

/// The one stream of a new connection, and the function that closes the connection.
async fn opened(incoming: Incoming) -> io::Result<(IrohStream, Closer)> {
    let connection = incoming.await.map_err(io::Error::other)?;
    let (send, receive) = connection.accept_bi().await.map_err(io::Error::other)?;
    let close: Closer = Box::new(move |reason| reason.close(&connection));
    Ok((tokio::io::join(receive, send), close))
}

/// The relays of the server, if `reachable` does not resolve in time.
async fn silent_relays(relays: &Relays, reachable: impl Future<Output = ()>) -> Vec<RelayUrl> {
    let is_silent = tokio::time::timeout(RELAY_MAX, reachable).await.is_err();
    if is_silent && relays.choice() != RelayChoice::Off {
        relays.urls()
    } else {
        Vec::new()
    }
}

/// The connected relay of `endpoint` after each change, or none.
fn relay_states(endpoint: &Endpoint) -> impl Stream<Item = Option<RelayUrl>> + use<> {
    endpoint.home_relay_status().stream().map(|relays| {
        let connected = relays.iter().find(|relay| relay.is_connected());
        connected.map(|relay| relay.url().clone())
    })
}

/// Writes one warning each time that the connected relay goes away. It never resolves.
async fn warn_of_lost_relays(states: impl Stream<Item = Option<RelayUrl>>) {
    tokio::pin!(states);
    let mut connected: Option<RelayUrl> = None;
    while let Some(state) = states.next().await {
        match state {
            Some(relay) => connected = Some(relay),
            None => {
                if let Some(relay) = connected.take() {
                    tracing::warn!("the server lost its iroh relay {relay}, and it tries again");
                }
            }
        }
    }
    std::future::pending::<()>().await;
}

#[cfg(test)]
mod tests {
    use futures::FutureExt as _;
    use futures::stream;
    use tracing::instrument::WithSubscriber as _;

    use super::*;
    use crate::test_api::Logs;

    #[tokio::test(start_paused = true)]
    async fn a_silent_device_holds_up_the_end_for_three_seconds() {
        let (closing, tasks) = (CancellationToken::new(), TaskTracker::new());
        tasks.spawn(std::future::pending::<()>());
        let start = tokio::time::Instant::now();
        let never = std::future::pending::<()>;
        ended(never(), &closing, &tasks, never()).await;
        assert_eq!(start.elapsed(), Duration::from_secs(3));
        assert!(closing.is_cancelled());
    }

    #[test]
    fn a_lost_relay_gives_one_warning_each_time() {
        let relay: RelayUrl = "https://relay.example.org".parse().unwrap();
        let up = || Some(relay.clone());
        let states = [None, up(), None, None, None, up(), up(), None];
        let logs = Logs::default();
        let watch = warn_of_lost_relays(stream::iter(states)).with_subscriber(logs.dispatch());
        assert!(watch.now_or_never().is_none());
        assert_eq!(logs.with("https://relay.example.org/").len(), 2);
    }
}
