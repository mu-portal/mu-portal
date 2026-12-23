//! The calls about the devices.

use std::collections::HashMap;
use std::sync::Arc;

use connectrpc::{
    ConnectError, RequestContext, Response, ServiceRequest, ServiceResult, ServiceStream,
};
use futures::{StreamExt as _, stream};
use mu_config::DeviceName;
use mu_identity::private_file::PrivateFileError;
use mu_proto as proto;
use proto::__buffa::oneof::open_pairing_response::Message;
use proto::PairingOutcome as Outcome;
use secrecy::ExposeSecret as _;
use tracing::Instrument as _;

use super::pairing::{Ending, Event, Opened};
use super::store::Device;
use super::{Devices, NewPairing, NoEndpoint, PairingError, ServerName, Status};
use crate::access::Scope;
use crate::presence::api::forget;
use crate::presence::{Key, Presence, Seen};
use crate::serve::stopped;
use crate::service::{PortalApi, traced};

#[expect(
    refining_impl_trait_reachable,
    reason = "connectrpc generates `impl Encodable` returns; the concrete messages implement it"
)]
impl proto::DeviceService for PortalApi {
    async fn open_pairing(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::OpenPairingRequest>,
    ) -> ServiceResult<ServiceStream<proto::OpenPairingResponse>> {
        // The span ends when this method returns, not with the stream.
        traced(&ctx, async {
            let scope = scope_of(request.scope.as_known())?;
            let name = request
                .server_name
                .map(|name| {
                    DeviceName::new(name)
                        .map_err(|error| ConnectError::invalid_argument(error.to_string()))
                })
                .transpose()?;
            let name = match name {
                Some(name) if request.keep_name => ServerName::Keep(name),
                Some(name) => ServerName::Once(name),
                None => ServerName::Kept,
            };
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

    async fn list_devices(
        &self,
        ctx: RequestContext,
        _request: ServiceRequest<'_, proto::ListDevicesRequest>,
    ) -> ServiceResult<proto::ListDevicesResponse> {
        traced(&ctx, async {
            let paired = self.devices().list().map_err(|error| file_status(&error))?;
            Response::ok(proto::ListDevicesResponse {
                devices: device_messages(paired, self.presence().records()),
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
            let name = request.name;
            if !revoke(self.devices(), self.presence(), name).await? {
                return Err(ConnectError::not_found(format!(
                    "no paired device has the name {name:?}"
                )));
            }
            Response::ok(proto::RevokeDeviceResponse::default())
        })
        .await
    }

    async fn forget_devices(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::ForgetDevicesRequest>,
    ) -> ServiceResult<proto::ForgetDevicesResponse> {
        traced(&ctx, async {
            Response::ok(forget(self.presence(), &request.names))
        })
        .await
    }
}

/// Removes the device `name`, and its record after its connections ended, so no report comes later.
/// It gives false if no device has the name. The caller can go away before the end, so both run in
/// a task of their own.
async fn revoke(
    devices: &Arc<Devices>,
    presence: &Arc<Presence>,
    name: &str,
) -> Result<bool, ConnectError> {
    let (devices, presence) = (Arc::clone(devices), Arc::clone(presence));
    let name = name.to_owned();
    let revoke = async move {
        let hash = devices.revoke(&name).await?;
        if let Some(hash) = &hash {
            presence.remove_device(hash);
        }
        Ok(hash.is_some())
    };
    tokio::spawn(revoke.in_current_span())
        .await
        .map_err(|error| ConnectError::internal(format!("the revoke failed: {error}")))?
        .map_err(|error| file_status(&error))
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

/// Each device of `paired` and each record of a client on the host in `records`, in the order of
/// the names. For equal names, the paired device comes first.
fn device_messages(paired: Vec<Device>, records: Vec<(Key, Seen)>) -> Vec<proto::Device> {
    let mut hosts = Vec::new();
    let mut seen = HashMap::new();
    for (key, record) in records {
        match key {
            Key::Host(name) => hosts.push(proto::Device {
                name: name.to_string(),
                scope: proto::DeviceScope::Owner.into(),
                on_host: true,
                ..with_presence(proto::Device::default(), record)
            }),
            Key::Paired(hash) => {
                seen.insert(hash, record);
            }
        }
    }
    let mut devices: Vec<_> = paired
        .into_iter()
        .map(|device| {
            let record = seen.remove(&device.key.hash());
            let message = device_message(&device);
            match record {
                Some(record) => with_presence(message, record),
                None => message,
            }
        })
        .chain(hosts)
        .collect();
    // The sort is stable, so a paired device stays before a client on the host.
    devices.sort_by(|a, b| a.name.cmp(&b.name));
    devices
}

fn with_presence(device: proto::Device, record: Seen) -> proto::Device {
    proto::Device {
        attached: record.is_attached,
        last_used_ms: Some(record.last_used_ms),
        current_world: record.current_world.map(|world| world.to_string()),
        ..device
    }
}

fn device_message(device: &Device) -> proto::Device {
    proto::Device {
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

fn file_status(error: &PrivateFileError) -> ConnectError {
    ConnectError::failed_precondition(error.to_string())
}

fn pairing_status(error: &PairingError) -> ConnectError {
    let text = error.to_string();
    match error {
        PairingError::Open => ConnectError::already_exists(text),
        PairingError::NoName => ConnectError::invalid_argument(text),
        PairingError::Off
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
    use std::time::Duration;

    use futures::poll;
    use mu_core::MemoryJournal;
    use mu_identity::endpoint::Sockets;
    use mu_identity::key::PrivateKey;

    use super::*;
    use crate::presence::{Known, Report};

    #[tokio::test]
    async fn a_revoke_whose_caller_leaves() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("j.devices");
        let devices = Arc::new(Devices::new(Some(path), None, Sockets::Loopback));
        let device = Device {
            name: DeviceName::new("laptop").unwrap(),
            key: PrivateKey::generate().unwrap().public().clone(),
            scope: Scope::Play,
            paired_ms: 1,
        };
        let hash = device.key.hash();
        devices.registry.write(|file| file.put(&device)).unwrap();
        let connection = devices.registry.register(&hash, Box::new(|_| ()));
        let connection = connection.ok().unwrap();
        let journal = MemoryJournal::new(4).unwrap();
        let presence = Arc::new(Presence::in_memory(&journal));
        let known = Known {
            now_ms: 0,
            journal: &journal,
            has_world: &|_| true,
        };
        let _client = presence.attach(Key::Paired(hash), Report::default(), &known, || true);

        let mut call = Box::pin(revoke(&devices, &presence, "laptop"));
        assert!(poll!(&mut call).is_pending());
        drop(call);
        let ends = async {
            while devices.is_paired(&hash) {
                tokio::task::yield_now().await;
            }
            // The connection did not end yet, so its record is still there.
            assert_eq!(presence.records().len(), 1);
            drop(connection);
            while !presence.records().is_empty() {
                tokio::task::yield_now().await;
            }
        };
        tokio::time::timeout(Duration::from_secs(10), ends)
            .await
            .expect("the record goes");
    }
}
