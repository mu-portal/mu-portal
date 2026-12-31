//! The settings of a device: the file `clients/devices/<id>.toml`. A write of it asks in the queue
//! of the writes whether the device still exists. A revoke removes the device before its delete
//! enters the queue, so no write leaves the settings of a device that is gone.

use std::collections::HashMap;
use std::io;
use std::path::Path;
use std::sync::Arc;

use mu_config::DeviceName;
use mu_core::world::SnapEntry;
use mu_identity::private_file::PrivateFileError;

use super::{
    ClientPart, DEVICES_DIR, FileVersion, Notice, State, Store, WriteError, ensure_dirs,
    layer_state, name_in, path_in,
};
use crate::devices::Devices;
use crate::devices::id::DeviceId;
use crate::write;

/// Gives the name of each device by its id, or none if the server cannot read its device file.
pub type DeviceNames = Box<dyn Fn() -> Option<HashMap<DeviceId, DeviceName>> + Send + Sync>;

/// The path of the settings of the device `id`, under the configuration directory.
#[must_use]
pub fn settings_path(id: DeviceId) -> String {
    path_in(DEVICES_DIR, &id.to_string())
}

/// The device whose settings a call writes.
#[derive(Clone)]
pub struct SettingsOf {
    devices: Arc<Devices>,
    /// The id, or none for the host, which can be no device yet.
    id: Option<DeviceId>,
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
            id: Some(id),
        }
    }

    /// The id of the device, or none for the host before its first use. This makes no device.
    ///
    /// # Errors
    ///
    /// [`WriteError::UnknownDevice`] for a device that is gone, and [`WriteError::State`] if the
    /// server cannot read its device file.
    pub(super) fn known(&self) -> Result<Option<DeviceId>, WriteError> {
        let Some(id) = self.id else {
            let host = self.devices.host().map_err(|error| of_file(&error))?;
            return Ok(host.map(|host| host.id));
        };
        if self.devices.has(id).map_err(|error| of_file(&error))? {
            Ok(Some(id))
        } else {
            Err(WriteError::UnknownDevice)
        }
    }

    /// The id for a write of the settings. The host becomes a device here, so each check of the
    /// write comes before this.
    ///
    /// # Errors
    ///
    /// [`WriteError::State`] if the server cannot write its device file.
    pub(super) fn made(&self) -> Result<DeviceId, WriteError> {
        match self.id {
            Some(id) => Ok(id),
            None => Ok(self
                .devices
                .host_or_new()
                .map_err(|error| of_file(&error))?
                .id),
        }
    }

    /// The name of the device.
    ///
    /// # Errors
    ///
    /// The errors of [`Self::known`].
    pub(super) fn name(&self) -> Result<DeviceName, WriteError> {
        let Some(id) = self.id else {
            return Ok(self.devices.name_of(None));
        };
        let mut names = self.devices.names().map_err(|error| of_file(&error))?;
        names.remove(&id).ok_or(WriteError::UnknownDevice)
    }
}

fn of_file(error: &PrivateFileError) -> WriteError {
    WriteError::State(error.to_string())
}

/// `notice`, which is about the settings of the device `name`, with that name.
pub(crate) fn of_device(notice: Notice, name: &DeviceName) -> Notice {
    let text = format!("{}; these are the settings of {name}", notice.text);
    Notice { text, ..notice }
}

/// The device whose settings are at `path`, a path under the configuration directory.
fn device_at(path: &str) -> Option<DeviceId> {
    DeviceId::parse(name_in(path, DEVICES_DIR)?)
}

/// Whether the name of the file at `path` is an id that no device of `names` has. The server uses
/// nothing of such a settings file.
pub(super) fn is_of_no_device(path: &str, names: &HashMap<DeviceId, DeviceName>) -> bool {
    device_at(path).is_some_and(|id| !names.contains_key(&id))
}

impl ClientPart {
    /// The notices of [`Self::notices`]. A notice about the settings of a device names the device.
    /// The part holds no name in a notice about a file with the id of a device, because a rename
    /// changes the name and reads no file again.
    pub(super) fn named_notices(
        &self,
        names: Option<&HashMap<DeviceId, DeviceName>>,
    ) -> Vec<Notice> {
        let name_of = |notice: &Notice| names?.get(&device_at(&notice.path)?);
        let notices = self.notices().into_iter();
        notices
            .map(|notice| match name_of(&notice) {
                Some(name) => of_device(notice, name),
                None => notice,
            })
            .collect()
    }

    /// The same part with what `names` tells of each file of the device layers. A file whose name
    /// is the name of a device gives the path of the settings of that device. A file with an id
    /// that no device has is bad.
    pub(super) fn with_device_names(
        mut self,
        names: Option<&HashMap<DeviceId, DeviceName>>,
    ) -> Self {
        let Some(names) = names else {
            return self;
        };
        for (path, state) in &mut self.states {
            let Some(file) = name_in(path, DEVICES_DIR) else {
                continue;
            };
            if DeviceId::parse(file).is_none() {
                if let State::Bad(notice) = state
                    && let Some((id, _)) = names.iter().find(|(_, name)| name.as_str() == file)
                {
                    let new = settings_path(*id);
                    let text = format!("{}; the settings of {file} are in {new}", notice.text);
                    *notice = Notice::whole(path, &text);
                }
            } else if is_of_no_device(path, names) {
                let reason = "no device has this id, so the server does not use the file";
                *state = State::Bad(Notice::new(path, reason));
            }
        }
        self
    }
}

impl Store {
    /// Whether something is at the path of the settings of the device `id`. An error that leaves this
    /// open counts as settings.
    pub(crate) fn has_settings(&self, id: DeviceId) -> bool {
        self.root().is_some_and(|root| {
            let found = root.join(settings_path(id)).symlink_metadata();
            !found.is_err_and(|error| is_absent(&error))
        })
    }

    /// The text of the settings of the device `id` with its version, also of a bad layer. None for
    /// a device with no settings.
    ///
    /// # Errors
    ///
    /// [`WriteError::State`] for a file that is no regular file, that holds no UTF-8, or that the
    /// server cannot read. It names the file.
    pub async fn read_settings(
        &self,
        id: DeviceId,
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

    /// Writes `text` as the settings of the device `id` of `devices` over the file with the version
    /// `base`, or as a new file for no version. It gives the version of the file that it wrote.
    ///
    /// # Errors
    ///
    /// [`WriteError::Refused`] for a text that is no good layer, [`WriteError::State`] for settings
    /// that are not the ones of `base`, [`WriteError::UnknownDevice`] for a device that is gone, and
    /// a failed write.
    pub async fn save_settings(
        self: &Arc<Self>,
        devices: &Arc<Devices>,
        id: DeviceId,
        text: String,
        base: Option<FileVersion>,
    ) -> Result<FileVersion, WriteError> {
        let of = SettingsOf::device(devices, id);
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
            ensure_dirs(root)?;
            write_settings(root, id, &text)?;
            Ok(FileVersion::of(text.as_bytes()))
        })
        .await
    }

    /// Deletes the settings of the revoked device `id`. It removes a link and not the file that the
    /// link names. The device is gone from the device file before, so each later write of its
    /// settings is refused.
    pub(crate) async fn delete_settings(self: &Arc<Self>, id: DeviceId) -> Result<(), WriteError> {
        let Some(root) = self.root() else {
            return Ok(());
        };
        let path = settings_path(id);
        // A write that began before the revoke ends first, because it can make the file.
        drop(self.reload.lock().await);
        match root.join(&path).symlink_metadata() {
            Ok(_) => {}
            Err(error) if is_absent(&error) => return Ok(()),
            Err(error) => return Err(WriteError::Failed(format!("{path}: {error}"))),
        }
        self.write(
            move |root, _| match std::fs::remove_file(root.join(&path)) {
                Err(error) if !is_absent(&error) => {
                    Err(WriteError::Failed(format!("{path}: {error}")))
                }
                Ok(()) | Err(_) => Ok(()),
            },
        )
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

/// Writes `text` as the settings of the device `id` under `root`.
pub(super) fn write_settings(root: &Path, id: DeviceId, text: &str) -> Result<(), WriteError> {
    let path = settings_path(id);
    write::write_whole(&root.join(&path), &path, text).map_err(WriteError::Failed)
}
