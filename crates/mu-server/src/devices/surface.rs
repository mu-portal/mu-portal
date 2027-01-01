//! The surfaces of the devices: the id of each one, and the client that runs it. The device file
//! holds the surfaces, and only the memory knows which of them run.

use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;
use std::time::Duration;

use mu_config::{DeviceName, NameError, SurfaceName};
use mu_core::Ulid;
use mu_identity::private_file::PrivateFileError;
use tokio::sync::watch;
use tokio::time::{Instant, timeout_at};
use tokio_util::sync::CancellationToken;

use super::id::DeviceId;
use super::registry::{Registry, Renamed, names_and_host};
use super::store::DeviceFile;

/// How long an open waits for a surface that another client runs. The server can see the end of a
/// client a moment after a person starts the next one.
const FREE_WAIT: Duration = Duration::from_millis(500);

/// The id of a surface: a ULID. It is a type of its own, so no code can take the id of a device for
/// it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SurfaceId(Ulid);

impl SurfaceId {
    /// A new id, which no other surface has.
    #[must_use]
    pub fn generate() -> Self {
        Self(Ulid::generate())
    }

    /// The id of `text`, or none for each text that is not the 26 upper-case characters that mu
    /// writes for an id.
    #[must_use]
    pub fn parse(text: &str) -> Option<Self> {
        mu_proto::written_ulid(text).map(Self)
    }
}

impl fmt::Display for SurfaceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.0.fmt(f)
    }
}

/// A surface of a device.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Surface {
    /// The id, which stays for the life of the surface.
    pub id: SurfaceId,
    /// The device that has the surface.
    pub device: DeviceId,
    /// The name, which no other surface of the device has.
    pub name: SurfaceName,
}

/// A surface by its id, with the device that has it.
pub type SurfaceKey = (DeviceId, SurfaceId);

impl Surface {
    /// The id of the surface with the one of its device.
    #[must_use]
    pub const fn key(&self) -> SurfaceKey {
        (self.device, self.id)
    }
}

/// The name of each device and of each surface that the device file holds.
#[derive(Clone, Debug, Default)]
pub struct Existing {
    /// The names of the devices, the host included.
    pub devices: HashMap<DeviceId, DeviceName>,
    /// The names of the surfaces.
    pub surfaces: HashMap<SurfaceKey, SurfaceName>,
}

/// What a client asks for when it opens a surface.
#[derive(Clone, Debug)]
pub(crate) struct Wish {
    /// The text of the name, which counts if the device has no surface with `id`.
    pub(crate) name: String,
    /// The surface that the client ran before.
    pub(crate) id: Option<SurfaceId>,
    /// The id of the running client. It takes a surface over from an older call of its own.
    pub(crate) client: Ulid,
}

/// The client that runs a surface.
pub(super) struct Running {
    client: Ulid,
    /// The number of the open, so that the end of an older call frees nothing.
    turn: u64,
    name: watch::Sender<SurfaceName>,
    stop: CancellationToken,
}

impl Running {
    /// Ends the call that keeps the surface open.
    pub(super) fn end(&self) {
        self.stop.cancel();
    }
}

/// A surface that a client runs. A drop frees it, if no newer call of the client took it over.
pub(crate) struct OpenSurface {
    /// The surface at the time of the open.
    pub(crate) surface: Surface,
    /// Whether this open made the surface.
    pub(crate) is_new: bool,
    /// The name, also after a rename.
    pub(crate) name: watch::Receiver<SurfaceName>,
    /// Turns on when the call must end.
    pub(crate) stop: CancellationToken,
    registry: Arc<Registry>,
    turn: u64,
}

impl Drop for OpenSurface {
    fn drop(&mut self) {
        {
            let mut inner = self.registry.lock();
            let running = inner.running.get(&self.surface.id);
            if running.is_none_or(|running| running.turn != self.turn) {
                return;
            }
            inner.running.remove(&self.surface.id);
        }
        self.registry.surfaces.send_replace(());
    }
}

/// What an open of a surface did.
pub(crate) enum Opening {
    /// The client runs the surface.
    Open(OpenSurface),
    /// Another client runs the surface with this name.
    InUse(SurfaceName),
    /// The device is not paired now.
    NoDevice,
    /// The name counts, and it is no name of a surface.
    BadName(NameError),
}

/// What a remove of a surface did.
#[derive(Debug, PartialEq, Eq)]
pub(crate) enum Removed {
    /// No surface has the id.
    Unknown,
    /// A client runs the surface with this name, so it stays.
    Running(SurfaceName),
    /// The surface is gone.
    Gone(Surface),
}

impl Registry {
    /// Changes after each start, end, rename and remove of a surface that comes from now on. A revoke
    /// of its device changes [`Self::changes`] instead.
    pub(crate) fn surface_changes(&self) -> watch::Receiver<()> {
        self.surfaces.subscribe()
    }

    /// Opens the surface of `wish` on the device `device`, and makes it if the device has none. For
    /// a surface that another client runs, it waits up to [`FREE_WAIT`].
    pub(crate) async fn open_surface(
        self: &Arc<Self>,
        device: DeviceId,
        wish: &Wish,
    ) -> Result<Opening, PrivateFileError> {
        let mut changes = self.surface_changes();
        let end = Instant::now() + FREE_WAIT;
        loop {
            let opening = self.try_open(device, wish)?;
            if !matches!(opening, Opening::InUse(_)) {
                return Ok(opening);
            }
            if timeout_at(end, changes.changed()).await.is_err() {
                return Ok(opening);
            }
        }
    }

    fn try_open(
        self: &Arc<Self>,
        device: DeviceId,
        wish: &Wish,
    ) -> Result<Opening, PrivateFileError> {
        let open = {
            let mut inner = self.lock();
            let Some(file) = inner.file()? else {
                return Ok(Opening::NoDevice);
            };
            if !file.has(device)? {
                return Ok(Opening::NoDevice);
            }
            let by_id = wish.id.map(|id| file.surface(id)).transpose()?.flatten();
            let by_id = by_id.filter(|surface| surface.device == device);
            let (surface, is_new) = if let Some(surface) = by_id {
                (surface, false)
            } else {
                let name = match SurfaceName::new(&wish.name) {
                    Ok(name) => name,
                    Err(error) => return Ok(Opening::BadName(error)),
                };
                if let Some(surface) = file.surface_named(device, &name)? {
                    (surface, false)
                } else {
                    let id = SurfaceId::generate();
                    let surface = Surface { id, device, name };
                    file.add_surface(&surface)?;
                    (surface, true)
                }
            };
            if let Some(running) = inner.running.get(&surface.id) {
                if running.client != wish.client {
                    return Ok(Opening::InUse(surface.name));
                }
                running.end();
            }
            inner.last_id += 1;
            let turn = inner.last_id;
            let (name, received) = watch::channel(surface.name.clone());
            let stop = CancellationToken::new();
            let running = Running {
                client: wish.client,
                turn,
                name,
                stop: stop.clone(),
            };
            inner.running.insert(surface.id, running);
            OpenSurface {
                surface,
                is_new,
                name: received,
                stop,
                registry: Arc::clone(self),
                turn,
            }
        };
        self.surfaces.send_replace(());
        Ok(Opening::Open(open))
    }

    /// Each surface with whether a client runs it, in the order of the names of the devices and
    /// then of the surfaces.
    pub(crate) fn surfaces(&self) -> Result<Vec<(Surface, bool)>, PrivateFileError> {
        let mut inner = self.lock();
        let surfaces = inner.file()?.map(DeviceFile::surfaces).transpose()?;
        let surfaces = surfaces.unwrap_or_default().into_iter();
        Ok(surfaces
            .map(|surface| {
                let is_open = inner.running.contains_key(&surface.id);
                (surface, is_open)
            })
            .collect())
    }

    /// The name of each device and of each surface, from one read of the file.
    pub(crate) fn existing(&self) -> Result<Existing, PrivateFileError> {
        let found = self.read(|file| {
            let (devices, _) = names_and_host(file)?;
            let surfaces = file.surfaces()?.into_iter();
            let surfaces = surfaces.map(|surface| (surface.key(), surface.name));
            Ok(Existing {
                devices,
                surfaces: surfaces.collect(),
            })
        })?;
        Ok(found.unwrap_or_default())
    }

    /// The surface `id`.
    pub(crate) fn surface(&self, id: SurfaceId) -> Result<Option<Surface>, PrivateFileError> {
        Ok(self.read(|file| file.surface(id))?.flatten())
    }

    /// Gives the surface `id` the name `new`. The client that runs it learns the name.
    pub(crate) fn rename_surface(
        &self,
        id: SurfaceId,
        new: &SurfaceName,
    ) -> Result<Renamed, PrivateFileError> {
        {
            let mut inner = self.lock();
            let Some(file) = inner.file()? else {
                return Ok(Renamed::Unknown);
            };
            let Some(surface) = file.surface(id)? else {
                return Ok(Renamed::Unknown);
            };
            let owner = file.surface_named(surface.device, new)?;
            if owner.is_some_and(|owner| owner.id != id) {
                return Ok(Renamed::Taken);
            }
            file.rename_surface(id, new)?;
            if let Some(running) = inner.running.get(&id) {
                running.name.send_replace(new.clone());
            }
        }
        self.surfaces.send_replace(());
        Ok(Renamed::Done)
    }

    /// Removes the surface `id`, unless a client runs it.
    pub(crate) fn remove_surface(&self, id: SurfaceId) -> Result<Removed, PrivateFileError> {
        let surface = {
            let mut inner = self.lock();
            let is_open = inner.running.contains_key(&id);
            let Some(file) = inner.file()? else {
                return Ok(Removed::Unknown);
            };
            let Some(surface) = file.surface(id)? else {
                return Ok(Removed::Unknown);
            };
            if is_open {
                return Ok(Removed::Running(surface.name));
            }
            file.remove_surface(id)?;
            surface
        };
        self.surfaces.send_replace(());
        Ok(Removed::Gone(surface))
    }
}
