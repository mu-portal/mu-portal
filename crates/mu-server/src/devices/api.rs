//! The calls about the devices.

use std::collections::HashMap;
use std::sync::Arc;

use connectrpc::{
    ConnectError, RequestContext, Response, ServiceRequest, ServiceResult, ServiceStream,
};
use futures::{StreamExt as _, stream};
use mu_config::{BadField, DeviceName, Field};
use mu_identity::private_file::PrivateFileError;
use mu_proto as proto;
use proto::__buffa::oneof::open_pairing_response::Message;
use proto::PairingOutcome as Outcome;
use secrecy::ExposeSecret as _;
use tracing::Instrument as _;

use super::id::DeviceId;
use super::pairing::{Ending, Event, Opened};
use super::registry::{Renamed, Revoked};
use super::store::{Device, Host};
use super::{Devices, NewPairing, NoEndpoint, PairingError, Status};
use crate::access::{Caller, Scope};
use crate::convert;
use crate::presence::{Presence, Seen};
use crate::serve::stopped;
use crate::service::{PortalApi, checked, traced, write_status};
use crate::store::{FileVersion, SettingsId, Store};

#[expect(
    refining_impl_trait_reachable,
    reason = "connectrpc generates `impl Encodable` returns; the concrete messages implement it"
)]
impl proto::PairingService for PortalApi {
    async fn open_pairing(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::OpenPairingRequest>,
    ) -> ServiceResult<ServiceStream<proto::OpenPairingResponse>> {
        // The span ends when this method returns, not with the stream.
        traced(&ctx, async {
            let scope = scope_of(request.scope.as_known())?;
            let name = request.server_name.map(device_name).transpose()?;
            let NewPairing {
                link,
                silent,
                opened,
            } = tokio::select! {
                biased;
                // The server waits for this call before it ends, and a relay can be silent.
                () = stopped(self.stopping()) => Err(NoEndpoint::Stopping.into()),
                pairing = self.devices().open_pairing(scope, name) => pairing,
            }
            .map_err(|error: PairingError| pairing_status(&error))?;
            let link = Message::from(proto::PairingLink {
                link: link.expose_secret().to_owned(),
                silent_relays: silent.iter().map(ToString::to_string).collect(),
                ..Default::default()
            });
            let messages = stream::once(async { link })
                .chain(events(opened))
                .map(|message| {
                    Ok(proto::OpenPairingResponse {
                        message: Some(message),
                        ..Default::default()
                    })
                })
                .take_until(stopped(self.stopping()));
            Response::stream_ok(Box::pin(messages))
        })
        .await
    }

    async fn answer_pairing(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::AnswerPairingRequest>,
    ) -> ServiceResult<proto::AnswerPairingResponse> {
        traced(&ctx, async {
            self.devices().answer(request.id, request.accept);
            Response::ok(proto::AnswerPairingResponse::default())
        })
        .await
    }
}

#[expect(
    refining_impl_trait_reachable,
    reason = "connectrpc generates `impl Encodable` returns; the concrete messages implement it"
)]
impl proto::DeviceService for PortalApi {
    async fn list_devices(
        &self,
        ctx: RequestContext,
        _request: ServiceRequest<'_, proto::ListDevicesRequest>,
    ) -> ServiceResult<proto::ListDevicesResponse> {
        traced(&ctx, async {
            let (host, paired) = self.devices().list().map_err(|error| file_status(&error))?;
            let records = self.presence().records(self.portal().journal().as_ref());
            let surfaces = self.devices().surfaces();
            let surfaces = surfaces.map_err(|error| file_status(&error))?;
            let mut devices = device_messages(host, &paired, records.devices);
            for (id, device) in &mut devices {
                let keys = surfaces.iter().map(|(surface, _)| surface.key());
                let mut all = std::iter::once(SettingsId::Device(*id))
                    .chain(keys.filter(|(of, _)| of == id).map(SettingsId::Surface));
                device.has_settings = all.any(|id| self.store().has_settings(id));
            }
            Response::ok(proto::ListDevicesResponse {
                devices: devices.into_iter().map(|(_, device)| device).collect(),
                ..Default::default()
            })
        })
        .await
    }

    async fn revoke_device(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::RevokeDeviceRequest>,
    ) -> ServiceResult<proto::RevokeDeviceResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let parts = RevokeParts {
                devices: Arc::clone(self.devices()),
                presence: Arc::clone(self.presence()),
                store: Arc::clone(self.store()),
            };
            let caller = Caller::of(ctx.extensions()).and_then(Caller::id);
            parts.revoke(id_of(request.id)?, caller).await?;
            Response::ok(proto::RevokeDeviceResponse::default())
        })
        .await
    }

    async fn rename_device(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::RenameDeviceRequest>,
    ) -> ServiceResult<proto::RenameDeviceResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let (id, new) = (id_of(request.id)?, device_name(request.new_name)?);
            let renamed = self
                .devices()
                .rename(id, &new)
                .map_err(|error| file_status(&error))?;
            match renamed {
                Renamed::Done => Response::ok(proto::RenameDeviceResponse::default()),
                Renamed::Unknown => Err(unknown(id)),
                Renamed::Taken => Err(ConnectError::already_exists(format!(
                    "the name {new} is in use"
                ))),
            }
        })
        .await
    }

    async fn get_device_settings(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::GetDeviceSettingsRequest>,
    ) -> ServiceResult<proto::GetDeviceSettingsResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let id = known(self.devices(), request.id)?;
            let settings = self
                .store()
                .read_settings(SettingsId::Device(id))
                .await
                .map_err(|error| write_status(&error))?;
            let (text, version) = settings.unzip();
            Response::ok(proto::GetDeviceSettingsResponse {
                text,
                version: version.map_or_else(String::new, |version| version.as_str().to_owned()),
                ..Default::default()
            })
        })
        .await
    }

    async fn save_device_settings(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::SaveDeviceSettingsRequest>,
    ) -> ServiceResult<proto::SaveDeviceSettingsResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let id = known(self.devices(), request.id)?;
            let version = self
                .store()
                .save_settings(
                    self.devices(),
                    SettingsId::Device(id),
                    request.text.to_owned(),
                    FileVersion::named(request.base_version),
                )
                .await
                .map_err(|error| write_status(&error))?;
            Response::ok(proto::SaveDeviceSettingsResponse {
                version: version.as_str().to_owned(),
                ..Default::default()
            })
        })
        .await
    }

    async fn set_device_field(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::SetDeviceFieldRequest>,
    ) -> ServiceResult<proto::SetDeviceFieldResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let id = known(self.devices(), request.id)?;
            let field = field_of(request.path)?;
            let saved = self
                .store()
                .set_field(self.devices(), SettingsId::Device(id), field, request.value)
                .await
                .map_err(|error| write_status(&error))?;
            Response::ok(proto::SetDeviceFieldResponse {
                changed: saved.changed,
                kept_by: saved.kept_by.iter().map(ToString::to_string).collect(),
                ..Default::default()
            })
        })
        .await
    }
}

/// The field with the path `path` of a request.
pub(super) fn field_of(path: &str) -> Result<Field, ConnectError> {
    path.parse()
        .map_err(|error: BadField| ConnectError::invalid_argument(error.to_string()))
}

/// The name `name` of a request.
pub(crate) fn device_name(name: &str) -> Result<DeviceName, ConnectError> {
    DeviceName::new(name).map_err(|error| ConnectError::invalid_argument(error.to_string()))
}

/// The id `id` of a request.
pub(super) fn id_of(id: &str) -> Result<DeviceId, ConnectError> {
    DeviceId::parse(id)
        .ok_or_else(|| ConnectError::invalid_argument(format!("{id:?} is no id of a device")))
}

/// The id `id` of a request, if it is the id of a device.
fn known(devices: &Devices, id: &str) -> Result<DeviceId, ConnectError> {
    let id = id_of(id)?;
    if devices.has(id).map_err(|error| file_status(&error))? {
        Ok(id)
    } else {
        Err(unknown(id))
    }
}

fn unknown(id: DeviceId) -> ConnectError {
    ConnectError::not_found(format!("no device has the id {id} now"))
}

/// The parts of the server that a revoke changes.
struct RevokeParts {
    devices: Arc<Devices>,
    presence: Arc<Presence>,
    store: Arc<Store>,
}

impl RevokeParts {
    /// Removes the device `id` with its surfaces, their records and their settings. The copies of the presence file go
    /// before the device, so a revoke that stops early can run again. The settings go after the
    /// device, so a device that stays keeps them. It runs in a task of its own, so a caller that
    /// goes away stops no part of it.
    async fn revoke(self, id: DeviceId, caller: Option<DeviceId>) -> Result<(), ConnectError> {
        let run = async move { self.run(id, caller).await };
        let task = tokio::spawn(run.in_current_span());
        task.await
            .map_err(|error| ConnectError::internal(error.to_string()))?
    }

    async fn run(&self, id: DeviceId, caller: Option<DeviceId>) -> Result<(), ConnectError> {
        let before = || self.presence.delete_copies();
        let removed = || self.presence.remove_device(id);
        let revoked = self.devices.revoke(id, caller, before, removed).await;
        let (name, surfaces, copies) = match revoked.map_err(|error| file_status(&error))? {
            Revoked::Gone {
                name,
                surfaces,
                copies,
            } => (name, surfaces, copies),
            Revoked::Unknown => return Err(unknown(id)),
            Revoked::Host(name) => {
                return Err(ConnectError::failed_precondition(format!(
                    "{name} is the host of the server, and it stays"
                )));
            }
            Revoked::Caller(name) => {
                return Err(ConnectError::failed_precondition(format!(
                    "{name} is the device that makes this call: run mu leave on it"
                )));
            }
        };
        let surfaces = surfaces.into_iter();
        let surfaces = surfaces.map(|surface| SettingsId::Surface((id, surface)));
        let settings = std::iter::once(SettingsId::Device(id)).chain(surfaces);
        let settings = deleted(&self.store, settings.collect()).await;
        if let Some(settings) = &settings {
            tracing::warn!("the device {name} is revoked, but {settings}");
        }
        let stays: Vec<String> = [copies.err().map(|copies| copies.to_string()), settings]
            .into_iter()
            .flatten()
            .collect();
        if stays.is_empty() {
            return Ok(());
        }
        Err(ConnectError::failed_precondition(format!(
            "the device {name} is revoked, but {}",
            stays.join("; ")
        )))
    }
}

/// Deletes the settings of each of `ids`, which are gone from the device file. It gives the text of
/// an error.
pub(super) async fn deleted(store: &Arc<Store>, ids: Vec<SettingsId>) -> Option<String> {
    let error = store.delete_settings(ids.clone()).await.err()?;
    // A delete that worked is also an error if the reload after it failed.
    Some(if ids.into_iter().any(|id| store.has_settings(id)) {
        format!("its settings stay: {error}")
    } else {
        error.to_string()
    })
}

/// The events of `opened` up to the end of the pairing. A drop of the stream closes the pairing.
fn events(opened: Opened) -> impl futures::Stream<Item = Message> + Send {
    stream::unfold(Some(opened), |opened| async {
        let mut opened = opened?;
        let event = opened.events.recv().await?;
        let rest = matches!(event, Event::Question { .. }).then_some(opened);
        Some((event_message(event), rest))
    })
}

fn event_message(event: Event) -> Message {
    let ending = match event {
        Event::Question { id, name, code } => {
            return Message::from(proto::PairingQuestion {
                id,
                device: name.to_string(),
                code,
                ..Default::default()
            });
        }
        Event::Ended(ending) => ending,
    };
    let (outcome, device, reason) = match ending {
        Ending::Paired(name) => (Outcome::Paired, name.to_string(), String::new()),
        Ending::Refused(name) => (Outcome::Refused, name.to_string(), String::new()),
        Ending::NoAnswer(name) => (Outcome::NoAnswer, name.to_string(), String::new()),
        Ending::Gone(name) => (Outcome::Gone, name.to_string(), String::new()),
        Ending::Expired => (Outcome::Expired, String::new(), String::new()),
        Ending::Failed(reason) => (Outcome::Failed, String::new(), reason),
    };
    Message::from(proto::PairingEnd {
        outcome: outcome.into(),
        device,
        reason,
        ..Default::default()
    })
}

/// The host and each device of `paired` with its id and its record in `records`, in the order of the
/// names.
fn device_messages(
    host: Option<Host>,
    paired: &[Device],
    mut records: HashMap<DeviceId, Seen>,
) -> Vec<(DeviceId, proto::Device)> {
    let host = host.map(|host| {
        let message = proto::Device {
            id: host.id.to_string(),
            name: host.name.to_string(),
            scope: proto::DeviceScope::Owner.into(),
            on_host: true,
            ..Default::default()
        };
        (host.id, message)
    });
    let paired = paired
        .iter()
        .map(|device| (device.id, device_message(device)));
    let mut devices: Vec<_> = host
        .into_iter()
        .chain(paired)
        .map(|(id, message)| match records.remove(&id) {
            Some(record) => (id, with_presence(message, record)),
            None => (id, message),
        })
        .collect();
    devices.sort_by(|(_, a), (_, b)| a.name.cmp(&b.name));
    devices
}

fn with_presence(device: proto::Device, record: Seen) -> proto::Device {
    proto::Device {
        attached: record.is_attached,
        last_used_ms: Some(record.last_used_ms),
        current_world_id: convert::world_id(record.current_world.as_ref().map(|world| world.id)),
        current_world: record.current_world.map(|world| world.name.to_string()),
        ..device
    }
}

fn device_message(device: &Device) -> proto::Device {
    proto::Device {
        id: device.id.to_string(),
        name: device.name.to_string(),
        scope: match device.scope {
            Scope::Read => proto::DeviceScope::Read,
            Scope::Play => proto::DeviceScope::Play,
            Scope::Owner => proto::DeviceScope::Owner,
        }
        .into(),
        paired_ms: device.paired_ms,
        key_hash: device.key.hash().to_string(),
        ..Default::default()
    }
}

fn scope_of(scope: Option<proto::DeviceScope>) -> Result<Scope, ConnectError> {
    match scope {
        Some(proto::DeviceScope::Read) => Ok(Scope::Read),
        Some(proto::DeviceScope::Play) => Ok(Scope::Play),
        Some(proto::DeviceScope::Owner) => Ok(Scope::Owner),
        Some(proto::DeviceScope::Unspecified) | None => Err(ConnectError::invalid_argument(
            "the scope of a device is read, play or owner",
        )),
    }
}

/// The fields of iroh in the status of the server: the state, the paired and the connected
/// devices.
pub(crate) fn iroh_state(status: Status) -> (proto::IrohState, u32, u32) {
    let count = |number| u32::try_from(number).unwrap_or(u32::MAX);
    match status {
        Status::Off => (proto::IrohState::Off, 0, 0),
        Status::Idle => (proto::IrohState::Idle, 0, 0),
        Status::Failed => (proto::IrohState::Failed, 0, 0),
        Status::On { paired, connected } => (proto::IrohState::On, count(paired), count(connected)),
    }
}

pub(super) fn file_status(error: &PrivateFileError) -> ConnectError {
    ConnectError::failed_precondition(error.to_string())
}

fn pairing_status(error: &PairingError) -> ConnectError {
    let text = error.to_string();
    match error {
        PairingError::Open => ConnectError::already_exists(text),
        PairingError::NoName => ConnectError::invalid_argument(text),
        PairingError::Off
        | PairingError::Taken(_)
        | PairingError::Memory
        | PairingError::File(_)
        | PairingError::Start(NoEndpoint::File(_) | NoEndpoint::NoFile) => {
            ConnectError::failed_precondition(text)
        }
        PairingError::Start(_) => ConnectError::unavailable(text),
        PairingError::Link => ConnectError::internal(text),
    }
}

#[cfg(test)]
mod tests {
    use std::os::unix::fs::PermissionsExt as _;
    use std::path::PathBuf;

    use futures::poll;
    use mu_config::SurfaceName;
    use mu_core::MemoryJournal;
    use mu_core::world::DirSnapshot;
    use mu_identity::endpoint::Sockets;
    use mu_identity::key::PrivateKey;

    use super::*;
    use crate::devices::registry::Registered;
    use crate::devices::store::NewDevice;
    use crate::devices::surface::{Surface, SurfaceId, SurfaceKey};
    use crate::devices::surface_api;
    use crate::presence::{Attached, Known, Report};
    use crate::store::settings_path;
    use crate::test_api::Logs;

    fn laptop_settings(rig: &Rig) -> SettingsId {
        SettingsId::Device(rig.laptop.id)
    }

    /// The paired device `laptop` with settings and an attached client.
    struct Rig {
        dir: tempfile::TempDir,
        devices: Arc<Devices>,
        laptop: Device,
        presence: Arc<Presence>,
        store: Arc<Store>,
        journal: MemoryJournal,
    }

    impl Rig {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let path = dir.path().join("j.devices");
            let journal = MemoryJournal::new(4).unwrap();
            let device = NewDevice {
                name: DeviceName::new("laptop").unwrap(),
                key: PrivateKey::generate().unwrap().public().clone(),
                scope: Scope::Play,
                paired_ms: 1,
            };
            let devices = Devices::new(Some(path), None, Sockets::Loopback, "desk");
            let laptop = devices.registry.write(|file| file.put(&device)).unwrap();
            let settings = dir
                .path()
                .join(settings_path(SettingsId::Device(laptop.id)));
            std::fs::create_dir_all(settings.parent().unwrap()).unwrap();
            std::fs::write(settings, "echo = \"hide\"\n").unwrap();
            let store = Store::open(
                Some(dir.path()),
                DirSnapshot::take(dir.path()).unwrap(),
                Box::new(|_| Ok(())),
                Box::new(|_| {}),
            );
            Self {
                devices: Arc::new(devices),
                laptop,
                presence: Arc::new(Presence::in_memory(&journal)),
                store: Arc::new(store.unwrap().store),
                journal,
                dir,
            }
        }

        fn connect(&self) -> Registered {
            let hash = self.laptop.key.hash();
            let connection = self.devices.registry.register(&hash, Box::new(|_| ()));
            connection.ok().unwrap()
        }

        fn attach(&self) -> Attached {
            let known = Known {
                now_ms: 0,
                journal: &self.journal,
                id_of: &|world| mu_core::Journal::world_id(&self.journal, world).ok(),
            };
            let id = self.laptop.id;
            let is_paired = || self.devices.has(id).unwrap();
            let surface = (id, SurfaceId::generate());
            let attached = self
                .presence
                .attach(surface, Report::default(), &known, is_paired);
            attached.expect("a paired device")
        }

        async fn revoke(&self) -> Result<(), ConnectError> {
            let parts = RevokeParts {
                devices: Arc::clone(&self.devices),
                presence: Arc::clone(&self.presence),
                store: Arc::clone(&self.store),
            };
            parts.revoke(self.laptop.id, None).await
        }
    }

    #[tokio::test]
    async fn a_revoke_whose_caller_leaves() {
        let rig = Rig::new();
        let connection = rig.connect();
        let _client = rig.attach();
        let mut changes = rig.devices.changes();
        let mut settings = rig.store.watch();
        settings.mark_unchanged();
        let mut call = Box::pin(rig.revoke());
        assert!(poll!(&mut call).is_pending());
        // The device is gone, and the revoke waits for the end of the connection.
        changes.changed().await.unwrap();
        drop(call);
        drop(connection);
        // The delete of the settings gives a new configuration.
        settings.changed().await.unwrap();
        assert!(!rig.store.has_settings(laptop_settings(&rig)));
        assert!(!rig.devices.has(rig.laptop.id).unwrap());
        assert_eq!(rig.presence.records(&rig.journal).devices.len(), 0);
    }

    #[tokio::test]
    async fn a_copy_and_settings_that_stay_are_in_the_answer_and_in_the_log() {
        let rig = Rig::new();
        let logs = Logs::default();
        let _here = tracing::dispatcher::set_default(&logs.dispatch());
        let copy = rig.dir.path().join("j.devices.format-1");
        std::fs::write(&copy, "x").unwrap();
        let locked = |path: &std::path::Path, mode| {
            std::fs::set_permissions(path, std::fs::Permissions::from_mode(mode)).unwrap();
        };
        locked(&copy, 0o000);
        let settings = settings_path(laptop_settings(&rig));
        let layers = rig.dir.path().join("clients/devices");
        locked(&layers, 0o500);
        let call = tracing::info_span!("call");
        let answer = rig.revoke().instrument(call).await.unwrap_err();
        locked(&layers, 0o700);
        let text = answer.message.unwrap_or_default();
        for part in ["is revoked", "j.devices.format-1", &settings] {
            assert!(text.contains(part), "{part}: {text}");
        }
        assert_eq!(logs.with("j.devices.format-1").len(), 1);
        let of_settings = logs.with(&settings);
        assert!(
            of_settings.len() == 1 && of_settings[0].contains("call"),
            "{of_settings:?}"
        );
        assert!(!rig.devices.has(rig.laptop.id).unwrap());
    }

    /// Gives the laptop of `rig` the surface `name` with settings, and gives their path.
    fn with_surface(rig: &Rig, name: &str) -> PathBuf {
        surface_of(rig, name).1
    }

    /// The surface of [`with_surface`], and the path of its settings.
    fn surface_of(rig: &Rig, name: &str) -> (SurfaceKey, PathBuf) {
        let surface = Surface {
            id: SurfaceId::generate(),
            device: rig.laptop.id,
            name: SurfaceName::new(name).unwrap(),
        };
        let added = rig
            .devices
            .registry
            .write(|file| file.add_surface(&surface));
        added.unwrap();
        let path = settings_path(SettingsId::Surface(surface.key()));
        let path = rig.dir.path().join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(&path, "echo = \"hide\"\n").unwrap();
        (surface.key(), path)
    }

    #[tokio::test]
    async fn a_revoke_deletes_the_settings_of_the_surfaces() {
        let rig = Rig::new();
        let [default, chat] = ["default", "chat"].map(|name| with_surface(&rig, name));
        rig.revoke().await.unwrap();
        assert!(!default.exists() && !chat.exists());
        assert!(!chat.parent().unwrap().exists());
        assert!(rig.dir.path().join("clients/surfaces").exists());
    }

    #[tokio::test]
    async fn a_file_of_the_person_beside_the_settings_stays() {
        let rig = Rig::new();
        let chat = with_surface(&rig, "chat");
        let notes = chat.with_file_name("notes.txt");
        std::fs::write(&notes, "mine").unwrap();
        rig.revoke().await.unwrap();
        assert!(!chat.exists() && notes.exists());
    }

    #[tokio::test]
    async fn a_revoke_names_the_settings_that_stay() {
        let rig = Rig::new();
        let chat = with_surface(&rig, "chat");
        let dir = chat.parent().unwrap();
        let set_mode = |mode| {
            let mode = std::fs::Permissions::from_mode(mode);
            std::fs::set_permissions(dir, mode).unwrap();
        };
        set_mode(0o500);
        let answer = rig.revoke().await.unwrap_err();
        set_mode(0o700);
        let text = answer.message.unwrap_or_default();
        let file = chat.strip_prefix(rig.dir.path()).unwrap();
        for part in ["is revoked", file.to_str().unwrap()] {
            assert!(text.contains(part), "{part}: {text}");
        }
        // One delete that fails stops no other one.
        assert!(!rig.store.has_settings(laptop_settings(&rig)));
        assert!(!rig.devices.has(rig.laptop.id).unwrap());
    }

    #[tokio::test]
    async fn a_remove_names_the_settings_that_stay() {
        let rig = Rig::new();
        let (key, chat) = surface_of(&rig, "chat");
        let set_mode = |mode| {
            let mode = std::fs::Permissions::from_mode(mode);
            std::fs::set_permissions(chat.parent().unwrap(), mode).unwrap();
        };
        set_mode(0o500);
        let removed = surface_api::remove(&rig.devices, &rig.presence, &rig.store, key).await;
        set_mode(0o700);
        let text = removed.unwrap_err().message.unwrap_or_default();
        let file = chat.strip_prefix(rig.dir.path()).unwrap();
        for part in ["the surface chat is removed", file.to_str().unwrap()] {
            assert!(text.contains(part), "{part}: {text}");
        }
        assert!(!rig.devices.has_surface(key).unwrap());
        assert!(rig.devices.has(rig.laptop.id).unwrap());
    }

    #[tokio::test]
    async fn a_failed_reload_after_the_revoke_says_that_no_settings_stay() {
        let rig = Rig::new();
        let set_mode = |mode| {
            let mode = std::fs::Permissions::from_mode(mode);
            std::fs::set_permissions(rig.dir.path(), mode).unwrap();
        };
        // The server can delete a file under the directory, and it cannot list the directory.
        set_mode(0o300);
        let answer = rig.revoke().await.unwrap_err();
        set_mode(0o700);
        assert!(!rig.store.has_settings(laptop_settings(&rig)));
        let text = answer.message.unwrap_or_default();
        assert!(
            text.contains("could not read the configuration directory")
                && !text.contains("settings stay"),
            "{text}"
        );
    }

    #[tokio::test]
    async fn settings_that_the_server_cannot_look_for_count() {
        let rig = Rig::new();
        let layers = rig.dir.path().join("clients/devices");
        let set_mode = |mode| {
            let mode = std::fs::Permissions::from_mode(mode);
            std::fs::set_permissions(&layers, mode).unwrap();
        };
        set_mode(0o000);
        let has_settings = rig.store.has_settings(laptop_settings(&rig));
        set_mode(0o700);
        assert!(has_settings);
    }

    #[tokio::test]
    async fn a_save_before_the_revoke_leaves_no_settings() {
        let rig = Rig::new();
        let file = rig.dir.path().join(settings_path(laptop_settings(&rig)));
        std::fs::remove_file(&file).unwrap();
        let save = rig.store.held().await;
        let mut delete = Box::pin(rig.store.delete_settings(vec![laptop_settings(&rig)]));
        assert!(poll!(&mut delete).is_pending());
        std::fs::write(&file, "echo = \"hide\"\n").unwrap();
        drop(save);
        delete.await.unwrap();
        assert!(!file.exists());
    }

    #[tokio::test]
    async fn a_host_that_the_file_cannot_take_is_in_the_log_once() {
        let rig = Rig::new();
        let logs = Logs::default();
        let _here = tracing::dispatcher::set_default(&logs.dispatch());
        let path = rig.dir.path().join("j.devices");
        let other = rusqlite::Connection::open(&path).unwrap();
        other
            .execute_batch(
                "CREATE TRIGGER no_host BEFORE INSERT ON devices WHEN NEW.host = 1
                 BEGIN SELECT RAISE(ABORT, 'no space'); END",
            )
            .unwrap();
        for _ in 0..2 {
            assert!(rig.devices.host_or_new().is_err());
        }
        let lines = logs.with("j.devices");
        assert!(
            lines.len() == 1 && lines[0].contains("no space"),
            "{lines:?}"
        );
    }

    #[tokio::test]
    async fn a_device_file_that_fails_after_the_revoke_keeps_no_record() {
        let rig = Rig::new();
        let _old = rig.attach();
        let path = rig.dir.path().join("j.devices");
        let removed = || {
            let other = rusqlite::Connection::open(&path).unwrap();
            other.execute_batch("DROP TABLE devices").unwrap();
            rig.presence.remove_device(rig.laptop.id);
        };
        let revoked = rig
            .devices
            .revoke(rig.laptop.id, None, || (), removed)
            .await;
        assert!(matches!(revoked.unwrap(), Revoked::Gone { .. }));
        assert!(rig.devices.names().is_err());
        assert_eq!(rig.presence.records(&rig.journal).devices.len(), 0);
    }
}
