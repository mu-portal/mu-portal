//! The settings of a device, in the file `clients/devices/<id>.toml`, and of a surface, in the file
//! `clients/surfaces/<id of the device>/<id>.toml`. A write of one asks in the queue of the writes
//! whether the device or the surface still exists. A revoke and a remove change the device file
//! before their delete enters the queue, so no write leaves the settings of a thing that is gone.

use std::fmt::Display;
use std::io;
use std::path::Path;
use std::sync::Arc;

use mu_config::{Field, SurfaceName, WORLD_LAYOUTS_TABLE, base_name};
use mu_core::world::SnapEntry;
use mu_identity::private_file::PrivateFileError;

use super::{
    ClientPart, DEVICES_DIR, FileVersion, Notice, SURFACES_DIR, State, Store, WriteError,
    ensure_dirs, layer_state, name_in, no_layout, path_in, with_field,
};
use crate::devices::Devices;
use crate::devices::id::DeviceId;
use crate::devices::surface::{Existing, SurfaceId, SurfaceKey};
use crate::write;

/// Gives the names of the devices and of the surfaces, or none if the server cannot read its device
/// file.
pub type NamesOf = Box<dyn Fn() -> Option<Existing> + Send + Sync>;

/// What the change of one field did.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FieldSaved {
    /// Whether the settings changed. They do not if they held the value before, or if they held
    /// nothing to remove.
    pub changed: bool,
    /// For the settings of a device, the surfaces whose own settings hold the field.
    pub kept_by: Vec<SurfaceName>,
}

/// What has settings of its own.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SettingsId {
    /// A device.
    Device(DeviceId),
    /// A surface of a device.
    Surface(SurfaceKey),
}

impl SettingsId {
    /// The device, or the device of the surface.
    pub(super) const fn device(self) -> DeviceId {
        match self {
            Self::Device(device) | Self::Surface((device, _)) => device,
        }
    }

    /// Whose settings the file at `path` holds. `path` is under the configuration directory. None
    /// for each path that no settings can have.
    fn at(path: &str) -> Option<Self> {
        if let Some(name) = name_in(path, DEVICES_DIR) {
            return DeviceId::parse(name).map(Self::Device);
        }
        let (dir, _) = path.rsplit_once('/')?;
        let device = DeviceId::parse(dir.strip_prefix(SURFACES_DIR)?.strip_prefix('/')?)?;
        let surface = SurfaceId::parse(name_in(path, dir)?)?;
        Some(Self::Surface((device, surface)))
    }
}

/// The directory of the settings of the surfaces of `device`.
pub(super) fn surfaces_dir_of(device: DeviceId) -> String {
    format!("{SURFACES_DIR}/{device}")
}

/// Whether `path` has the form of a file with settings of a surface, with the ids of a device and
/// of a surface or with other names.
pub(super) fn is_surface_place(path: &str) -> bool {
    let rest = path.strip_prefix(SURFACES_DIR);
    let rest = rest.and_then(|rest| rest.strip_prefix('/')?.split_once('/'));
    rest.is_some_and(|(_, file)| !file.contains('/'))
        && path
            .rsplit_once('/')
            .is_some_and(|(dir, _)| name_in(path, dir).is_some())
}

/// Whether both names of `path`, which has the form of [`is_surface_place`], are ids.
pub(super) fn has_ids(path: &str) -> bool {
    SettingsId::at(path).is_some()
}

impl Existing {
    fn has(&self, id: SettingsId) -> bool {
        match id {
            SettingsId::Device(device) => self.devices.contains_key(&device),
            SettingsId::Surface(surface) => self.surfaces.contains_key(&surface),
        }
    }

    /// The name of `id` for a notice: `<device>` or `<device>#<surface>`.
    fn shown(&self, id: SettingsId) -> Option<String> {
        let device = self.devices.get(&id.device())?;
        Some(match id {
            SettingsId::Device(_) => device.to_string(),
            SettingsId::Surface(key) => format!("{device}#{}", self.surfaces.get(&key)?),
        })
    }
}

/// The path of the settings of `id`, under the configuration directory.
#[must_use]
pub fn settings_path(id: SettingsId) -> String {
    match id {
        SettingsId::Device(id) => path_in(DEVICES_DIR, &id.to_string()),
        SettingsId::Surface((device, id)) => path_in(&surfaces_dir_of(device), &id.to_string()),
    }
}

/// The device or the surface whose settings a call writes.
#[derive(Clone)]
pub struct SettingsOf {
    devices: Arc<Devices>,
    /// The id, or none for the host, which can be no device yet.
    id: Option<SettingsId>,
}

impl SettingsOf {
    /// The settings of the host of the server.
    #[must_use]
    pub fn host(devices: &Arc<Devices>) -> Self {
        Self {
            devices: Arc::clone(devices),
            id: None,
        }
    }

    /// The settings of the device `id`.
    #[must_use]
    pub fn device(devices: &Arc<Devices>, id: DeviceId) -> Self {
        Self {
            devices: Arc::clone(devices),
            id: Some(SettingsId::Device(id)),
        }
    }

    /// The settings of the surface `key`.
    #[must_use]
    pub fn surface(devices: &Arc<Devices>, key: SurfaceKey) -> Self {
        Self {
            devices: Arc::clone(devices),
            id: Some(SettingsId::Surface(key)),
        }
    }

    /// The directory of the surfaces of the device, for the settings of a surface.
    pub(super) fn surfaces_dir(&self) -> Option<String> {
        match self.id? {
            SettingsId::Device(_) => None,
            SettingsId::Surface((device, _)) => Some(surfaces_dir_of(device)),
        }
    }

    /// The id, or none for the host before its first use. This makes no device.
    ///
    /// # Errors
    ///
    /// [`WriteError::UnknownDevice`] for a device that is gone, [`WriteError::UnknownSurface`] for a
    /// surface that is gone, and [`WriteError::State`] if the server cannot read its device file.
    pub(super) fn known(&self) -> Result<Option<SettingsId>, WriteError> {
        let Some(id) = self.id else {
            let host = self.devices.host().map_err(|error| of_file(&error))?;
            return Ok(host.map(|host| SettingsId::Device(host.id)));
        };
        if self.existing()?.has(id) {
            return Ok(Some(id));
        }
        Err(gone(id))
    }

    fn existing(&self) -> Result<Existing, WriteError> {
        self.devices.existing().map_err(|error| of_file(&error))
    }

    /// The id for a write of the settings. The host becomes a device here, so each check of the
    /// write comes before this.
    ///
    /// # Errors
    ///
    /// [`WriteError::State`] if the server cannot write its device file.
    pub(super) fn made(&self) -> Result<SettingsId, WriteError> {
        let host = || {
            let host = self.devices.host_or_new();
            host.map(|host| SettingsId::Device(host.id))
                .map_err(|error| of_file(&error))
        };
        self.id.map_or_else(host, Ok)
    }

    /// The name of the device or of the surface, as a notice shows it.
    ///
    /// # Errors
    ///
    /// The errors of [`Self::known`].
    pub(super) fn name(&self) -> Result<String, WriteError> {
        let Some(id) = self.id else {
            return Ok(self.devices.name_of(None).to_string());
        };
        self.existing()?.shown(id).ok_or_else(|| gone(id))
    }

    /// The first part of the name of a new layout, as [`base_name`] says.
    ///
    /// # Errors
    ///
    /// The errors of [`Self::known`].
    pub(super) fn base_name(&self) -> Result<String, WriteError> {
        let Some(SettingsId::Surface(key)) = self.id else {
            return self.name();
        };
        let existing = self.existing()?;
        let device = existing.devices.get(&key.0);
        let device = device.ok_or(WriteError::UnknownDevice)?;
        let surface = existing.surfaces.get(&key);
        let surface = surface.ok_or(WriteError::UnknownSurface)?;
        Ok(base_name(device.as_str(), surface.as_str()))
    }

    /// The other surfaces that `keeps` accepts by the text of their settings, in the order of the
    /// names. For the settings of a surface, there are none. A file that the server cannot read
    /// keeps nothing.
    ///
    /// # Errors
    ///
    /// The errors of [`Self::known`].
    pub(super) fn surfaces_that(
        &self,
        root: &Path,
        keeps: impl Fn(&str) -> bool,
    ) -> Result<Vec<SurfaceName>, WriteError> {
        let Some(SettingsId::Device(device)) = self.known()? else {
            return Ok(Vec::new());
        };
        let surfaces = self.existing()?.surfaces.into_iter();
        let mut names: Vec<SurfaceName> = surfaces
            .filter(|(key, _)| key.0 == device)
            .filter(|(key, _)| {
                let path = settings_path(SettingsId::Surface(*key));
                let bytes = write::read_whole(&root.join(&path), &path);
                let text = bytes
                    .ok()
                    .flatten()
                    .and_then(|it| String::from_utf8(it).ok());
                text.is_some_and(|text| keeps(&text))
            })
            .map(|(_, name)| name)
            .collect();
        names.sort_by(|a, b| a.as_str().cmp(b.as_str()));
        Ok(names)
    }
}

/// The error for `id`, a device or a surface that is gone.
const fn gone(id: SettingsId) -> WriteError {
    match id {
        SettingsId::Device(_) => WriteError::UnknownDevice,
        SettingsId::Surface(_) => WriteError::UnknownSurface,
    }
}

fn of_file(error: &PrivateFileError) -> WriteError {
    WriteError::State(error.to_string())
}

/// `notice`, which is about the settings of `name`, with that name.
pub(super) fn of_settings(notice: Notice, name: impl Display) -> Notice {
    let text = format!("{}; these are the settings of {name}", notice.text);
    Notice { text, ..notice }
}

/// `notice` with the name in `names` of the device or of the surface that it is about.
pub(crate) fn named_notice(notice: Notice, names: Option<&Existing>) -> Notice {
    let name = names.and_then(|names| names.shown(SettingsId::at(&notice.path)?));
    match name {
        Some(name) => of_settings(notice, name),
        None => notice,
    }
}

/// Whether `path` is the path of the settings of a device or of a surface that `names` does not
/// hold. The server uses nothing of such a file. A surface under the directory of another device
/// is not the surface of that device.
pub(super) fn is_of_nobody(path: &str, names: &Existing) -> bool {
    SettingsId::at(path).is_some_and(|id| !names.has(id))
}

impl ClientPart {
    /// The notices of [`Self::notices`]. A notice about the settings of a device or of a surface
    /// names it. The part holds no name in a notice about a file with an id, because a rename
    /// changes the name and reads no file again.
    pub(super) fn named_notices(&self, names: Option<&Existing>) -> Vec<Notice> {
        let notices = self.notices().into_iter();
        notices.map(|notice| named_notice(notice, names)).collect()
    }

    /// The same part with what `names` tells of each file with settings. A file whose name is the
    /// name of a device gives the path of the settings of that device. A file with an id that no
    /// device or no surface has is bad.
    pub(super) fn with_names(mut self, names: Option<&Existing>) -> Self {
        let Some(names) = names else {
            return self;
        };
        for (path, state) in &mut self.states {
            if is_of_nobody(path, names) {
                let reason = if name_in(path, DEVICES_DIR).is_some() {
                    "no device has this id, so the server does not use the file"
                } else {
                    "no surface has these ids, so the server does not use the file"
                };
                *state = State::Bad(Notice::new(path, reason));
            } else if let State::Bad(notice) = state
                && let Some(file) = name_in(path, DEVICES_DIR)
                && let mut devices = names.devices.iter()
                && let Some((id, _)) = devices.find(|(_, name)| name.as_str() == file)
            {
                let new = settings_path(SettingsId::Device(*id));
                let text = format!("{}; the settings of {file} are in {new}", notice.text);
                *notice = Notice::whole(path, &text);
            }
        }
        self
    }
}

impl Store {
    /// Whether something is at the path of the settings of `id`. An error that leaves this open counts
    /// as settings.
    pub(crate) fn has_settings(&self, id: SettingsId) -> bool {
        self.root().is_some_and(|root| {
            let found = root.join(settings_path(id)).symlink_metadata();
            !found.is_err_and(|error| is_absent(&error))
        })
    }

    /// The text of the settings of `id` with its version, also of a bad layer. None for a device or a
    /// surface with no settings.
    ///
    /// # Errors
    ///
    /// [`WriteError::State`] for a file that is no regular file, that holds no UTF-8, or that the
    /// server cannot read. It names the file.
    pub async fn read_settings(
        &self,
        id: SettingsId,
    ) -> Result<Option<(String, FileVersion)>, WriteError> {
        let Some(root) = self.root().map(Path::to_path_buf) else {
            return Ok(None);
        };
        let _one = self.reload.lock().await;
        let path = settings_path(id);
        let read = tokio::task::spawn_blocking(move || {
            let Some(bytes) = write::read_whole(&root.join(&path), &path)? else {
                return Ok(None);
            };
            let version = FileVersion::of(&bytes);
            let text = String::from_utf8(bytes).map_err(|_| format!("{path}: no UTF-8 text"))?;
            Ok(Some((text, version)))
        });
        read.await
            .map_err(|error| WriteError::Failed(error.to_string()))?
            .map_err(WriteError::State)
    }

    /// Writes `text` as the settings of `id` of `devices` over the file with the version `base`, or as
    /// a new file for no version. It gives the version of the file that it wrote.
    ///
    /// # Errors
    ///
    /// [`WriteError::Refused`] for a text that is no good layer, [`WriteError::State`] for settings
    /// that are not the ones of `base`, [`WriteError::UnknownDevice`] or
    /// [`WriteError::UnknownSurface`] for one that is gone, and a failed write.
    pub async fn save_settings(
        self: &Arc<Self>,
        devices: &Arc<Devices>,
        id: SettingsId,
        text: String,
        base: Option<FileVersion>,
    ) -> Result<FileVersion, WriteError> {
        let of = SettingsOf {
            devices: Arc::clone(devices),
            id: Some(id),
        };
        self.write(move |root, _| {
            // Each check runs before the first write.
            of.known()?;
            let path = settings_path(id);
            let found = write::read_whole(&root.join(&path), &path)
                .map_err(WriteError::State)?
                .map(|bytes| FileVersion::of(&bytes));
            if found != base {
                return Err(WriteError::State(format!(
                    "{path}: the settings changed first, so nothing is saved"
                )));
            }
            let entry = SnapEntry::File(text.clone().into_bytes());
            if let State::Bad(notice) = layer_state(&path, &entry) {
                return Err(WriteError::Refused(notice.text));
            }
            ensure_dirs(root, Some(&of))?;
            write_settings(root, id, &text)?;
            Ok(FileVersion::of(text.as_bytes()))
        })
        .await
    }

    /// Sets `field` in the settings of `id` of `devices` to the value of the text `value`, or
    /// removes it for no value. The change reads the settings in the queue of the writes, so two
    /// changes at the same time both stay. A change of nothing writes no file and makes no
    /// directory.
    ///
    /// # Errors
    ///
    /// [`WriteError::Refused`] for a bad value, a layout that does not exist, and settings that are
    /// no good layer before or after the change, [`WriteError::State`] for settings that the server
    /// cannot read, [`WriteError::UnknownDevice`] or [`WriteError::UnknownSurface`] for one that is
    /// gone, and a failed write.
    pub async fn set_field(
        self: &Arc<Self>,
        devices: &Arc<Devices>,
        id: SettingsId,
        field: Field,
        value: Option<&str>,
    ) -> Result<FieldSaved, WriteError> {
        let value = value.map(|text| field.value(text)).transpose();
        let value =
            value.map_err(|error| WriteError::Refused(format!("{field}: {}", error.reason)))?;
        let of = SettingsOf {
            devices: Arc::clone(devices),
            id: Some(id),
        };
        self.write(move |root, part| {
            // Each check runs before the first write.
            of.known()?;
            let path = settings_path(id);
            let bytes = write::read_whole(&root.join(&path), &path).map_err(WriteError::State)?;
            if bytes.is_some_and(|bytes| std::str::from_utf8(&bytes).is_err()) {
                return Err(WriteError::State(format!("{path}: no UTF-8 text")));
            }
            let names_layout =
                field.place().0 == [WORLD_LAYOUTS_TABLE] || field == Field::Plain("layout");
            if names_layout
                && let Some(name) = value.as_ref().and_then(toml::Value::as_str)
                && part.layout_named(name).is_none()
            {
                return Err(no_layout(part, name));
            }
            let edited = with_field(root, part, &of, &field, value.as_ref())?;
            let kept_by =
                of.surfaces_that(root, |text| write::has_field(text, &field).unwrap_or(false))?;
            if let Some(text) = &edited.new {
                ensure_dirs(root, Some(&of))?;
                write_settings(root, id, text)?;
            }
            Ok(FieldSaved {
                changed: edited.new.is_some(),
                kept_by,
            })
        })
        .await
    }

    /// Deletes the settings of each of `ids`, and then each directory of a device in
    /// `clients/surfaces` that is empty. It removes a link and not the file that the link names. The
    /// device file holds none of `ids` before, so each later write of their settings is refused. One
    /// delete that fails stops no other one.
    pub(crate) async fn delete_settings(
        self: &Arc<Self>,
        mut ids: Vec<SettingsId>,
    ) -> Result<(), WriteError> {
        if self.root().is_none() {
            return Ok(());
        }
        // A write that began before the revoke or the remove ends first, because it can make the file.
        drop(self.reload.lock().await);
        ids.retain(|id| self.has_settings(*id));
        if ids.is_empty() {
            return Ok(());
        }
        self.write(move |root, _| {
            let mut failed = Vec::new();
            for id in &ids {
                let path = settings_path(*id);
                if let Err(error) = std::fs::remove_file(root.join(&path))
                    && !is_absent(&error)
                {
                    failed.push(format!("{path}: {error}"));
                }
            }
            for id in &ids {
                if let SettingsId::Surface((device, _)) = id {
                    // A directory with another file stays.
                    let _ = std::fs::remove_dir(root.join(surfaces_dir_of(*device)));
                }
            }
            if failed.is_empty() {
                Ok(())
            } else {
                Err(WriteError::Failed(failed.join("; ")))
            }
        })
        .await
    }
}

/// Whether `error` says that nothing is at the path.
fn is_absent(error: &io::Error) -> bool {
    matches!(
        error.kind(),
        io::ErrorKind::NotFound | io::ErrorKind::NotADirectory
    )
}

/// Writes `text` as the settings of `id` under `root`.
pub(super) fn write_settings(root: &Path, id: SettingsId, text: &str) -> Result<(), WriteError> {
    let path = settings_path(id);
    write::write_whole(&root.join(&path), &path, text).map_err(WriteError::Failed)
}
