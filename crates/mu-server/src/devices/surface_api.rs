//! The calls about the surfaces. Their spans, metrics and log lines hold no name and no id of a
//! surface. A notice of the store about bad settings, which each write reports again, holds both.

use std::sync::Arc;

use connectrpc::{
    ConnectError, RequestContext, Response, ServiceRequest, ServiceResult, ServiceStream,
};
use futures::{StreamExt as _, stream};
use mu_config::{NameError, SurfaceName};
use mu_core::Ulid;
use mu_proto as proto;
use proto::__buffa::oneof::open_surface_response::Message;
use tracing::Instrument as _;

use super::Devices;
use super::api::{deleted, field_of, file_status, id_of};
use super::id::DeviceId;
use super::registry::Renamed;
use super::surface::{OpenSurface, Opening, Removed, SurfaceId, SurfaceKey, Wish};
use crate::access::Caller;
use crate::convert;
use crate::presence::Presence;
use crate::presence::api::{now_ms, surface_messages};
use crate::serve::stopped;
use crate::service::{PortalApi, checked, traced, write_status};
use crate::store::{FileVersion, SettingsId, Store};

#[expect(
    refining_impl_trait_reachable,
    reason = "connectrpc generates `impl Encodable` returns; the concrete messages implement it"
)]
impl proto::SurfaceService for PortalApi {
    async fn open_surface(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::OpenSurfaceRequest>,
    ) -> ServiceResult<ServiceStream<proto::OpenSurfaceResponse>> {
        // The span ends when this method returns, not with the stream.
        traced(&ctx, async {
            checked(request.view())?;
            let wish = wish_of(request.name, request.id, request.client_id)?;
            let device = if let Some(id) = Caller::of(ctx.extensions()).and_then(Caller::id) {
                id
            } else {
                let host = self.devices().host().map_err(|error| file_status(&error))?;
                if host.is_none() {
                    // A host that is no device yet has no surface, so the name counts. A refused
                    // request must not make it a device.
                    surface_name(request.name)?;
                }
                let host = self.devices().host_or_new();
                host.map_err(|error| file_status(&error))?.id
            };
            let opening = self.devices().open_surface(device, &wish).await;
            let messages = match opening.map_err(|error| file_status(&error))? {
                Opening::Open(open) => {
                    let key = open.surface.key();
                    let is_there = || self.devices().has_surface(key).unwrap_or(false);
                    let journal = self.portal().journal();
                    let last =
                        self.presence()
                            .start_surface(key, now_ms(), journal.as_ref(), is_there);
                    opened(open, last).boxed()
                }
                Opening::InUse(name) => {
                    let in_use = proto::SurfaceInUse {
                        name: name.to_string(),
                        ..Default::default()
                    };
                    stream::iter([Message::from(in_use)]).boxed()
                }
                Opening::NoDevice => {
                    return Err(ConnectError::permission_denied("the device is not paired"));
                }
                Opening::BadName(error) => return Err(bad_name(&error)),
            };
            let messages = messages.map(|message| {
                Ok(proto::OpenSurfaceResponse {
                    message: Some(message),
                    ..Default::default()
                })
            });
            Response::stream_ok(Box::pin(messages.take_until(stopped(self.stopping()))))
        })
        .await
    }

    async fn list_surfaces(
        &self,
        ctx: RequestContext,
        _request: ServiceRequest<'_, proto::ListSurfacesRequest>,
    ) -> ServiceResult<proto::ListSurfacesResponse> {
        traced(&ctx, async {
            let records = self.presence().records(self.portal().journal().as_ref());
            let mut surfaces = surface_messages(self.devices(), records.surfaces)
                .map_err(|error| file_status(&error))?;
            for (key, surface) in &mut surfaces {
                surface.has_settings = self.store().has_settings(SettingsId::Surface(*key));
            }
            let caller = Caller::of(ctx.extensions());
            Response::ok(proto::ListSurfacesResponse {
                surfaces: surfaces.into_iter().map(|(_, surface)| surface).collect(),
                device: self.devices().name_of(caller).to_string(),
                ..Default::default()
            })
        })
        .await
    }

    async fn rename_surface(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::RenameSurfaceRequest>,
    ) -> ServiceResult<proto::RenameSurfaceResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let (_, id) = known(self.devices(), request.device_id, request.id)?;
            let new = surface_name(request.new_name)?;
            let renamed = self
                .devices()
                .rename_surface(id, &new)
                .map_err(|error| file_status(&error))?;
            match renamed {
                Renamed::Done => Response::ok(proto::RenameSurfaceResponse::default()),
                Renamed::Unknown => Err(unknown_surface(id)),
                Renamed::Taken => Err(ConnectError::already_exists(format!(
                    "the name {new} is in use"
                ))),
            }
        })
        .await
    }

    async fn get_surface_settings(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::GetSurfaceSettingsRequest>,
    ) -> ServiceResult<proto::GetSurfaceSettingsResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let key = known(self.devices(), request.device_id, request.id)?;
            let settings = self.store().read_settings(SettingsId::Surface(key)).await;
            let (text, version) = settings.map_err(|error| write_status(&error))?.unzip();
            Response::ok(proto::GetSurfaceSettingsResponse {
                text,
                version: version.map_or_else(String::new, |version| version.as_str().to_owned()),
                ..Default::default()
            })
        })
        .await
    }

    async fn save_surface_settings(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::SaveSurfaceSettingsRequest>,
    ) -> ServiceResult<proto::SaveSurfaceSettingsResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let key = known(self.devices(), request.device_id, request.id)?;
            let version = self
                .store()
                .save_settings(
                    self.devices(),
                    SettingsId::Surface(key),
                    request.text.to_owned(),
                    FileVersion::named(request.base_version),
                )
                .await
                .map_err(|error| write_status(&error))?;
            Response::ok(proto::SaveSurfaceSettingsResponse {
                version: version.as_str().to_owned(),
                ..Default::default()
            })
        })
        .await
    }

    async fn set_surface_field(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::SetSurfaceFieldRequest>,
    ) -> ServiceResult<proto::SetSurfaceFieldResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let key = known(self.devices(), request.device_id, request.id)?;
            let field = field_of(request.path)?;
            let id = SettingsId::Surface(key);
            let saved = self
                .store()
                .set_field(self.devices(), id, field, request.value)
                .await
                .map_err(|error| write_status(&error))?;
            Response::ok(proto::SetSurfaceFieldResponse {
                changed: saved.changed,
                ..Default::default()
            })
        })
        .await
    }

    async fn remove_surface(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::RemoveSurfaceRequest>,
    ) -> ServiceResult<proto::RemoveSurfaceResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let key = known(self.devices(), request.device_id, request.id)?;
            let (devices, presence, store) = (
                Arc::clone(self.devices()),
                Arc::clone(self.presence()),
                Arc::clone(self.store()),
            );
            // A caller that goes away stops no part of the remove.
            let run = async move { remove(&devices, &presence, &store, key).await };
            tokio::spawn(run.in_current_span())
                .await
                .map_err(|error| ConnectError::internal(error.to_string()))??;
            Response::ok(proto::RemoveSurfaceResponse::default())
        })
        .await
    }
}

/// Removes the surface `key` from the device file, then its record, and then its settings. So a
/// write of its settings that comes later finds no surface.
pub(super) async fn remove(
    devices: &Devices,
    presence: &Presence,
    store: &Arc<Store>,
    key: SurfaceKey,
) -> Result<(), ConnectError> {
    let removed = devices.remove_surface(key.1);
    let surface = match removed.map_err(|error| file_status(&error))? {
        Removed::Gone(surface) => surface,
        Removed::Unknown => return Err(unknown_surface(key.1)),
        Removed::Running(name) => {
            return Err(ConnectError::failed_precondition(format!(
                "the surface {name} is in use, so it stays"
            )));
        }
    };
    presence.remove_surface(key);
    match deleted(store, vec![SettingsId::Surface(key)]).await {
        Some(reason) => Err(ConnectError::failed_precondition(format!(
            "the surface {} is removed, but {reason}",
            surface.name
        ))),
        None => Ok(()),
    }
}

/// The messages of an open surface: that it is open, and then each new name. A drop of the stream
/// frees the surface.
fn opened(open: OpenSurface, last: Option<Ulid>) -> impl futures::Stream<Item = Message> + Send {
    let first = Message::from(proto::SurfaceOpened {
        id: open.surface.id.to_string(),
        name: open.surface.name.to_string(),
        created: open.is_new,
        last_world_id: convert::world_id(last),
        ..Default::default()
    });
    let names = stream::unfold(open, |mut open| async {
        tokio::select! {
            biased;
            () = open.stop.cancelled() => return None,
            changed = open.name.changed() => changed.ok()?,
        }
        let name = open.name.borrow_and_update().to_string();
        let renamed = proto::SurfaceRenamed {
            name,
            ..Default::default()
        };
        Some((Message::from(renamed), open))
    });
    stream::iter([first]).chain(names)
}

fn wish_of(name: &str, id: &str, client: &str) -> Result<Wish, ConnectError> {
    let id = (!id.is_empty()).then(|| surface_id(id)).transpose()?;
    let client = proto::written_ulid(client)
        .ok_or_else(|| ConnectError::invalid_argument(format!("{client:?} is no id")))?;
    Ok(Wish {
        name: name.to_owned(),
        id,
        client,
    })
}

fn surface_name(name: &str) -> Result<SurfaceName, ConnectError> {
    SurfaceName::new(name).map_err(|error| bad_name(&error))
}

fn bad_name(error: &NameError) -> ConnectError {
    ConnectError::invalid_argument(error.to_string())
}

/// The id `id` of a request.
pub(crate) fn surface_id(id: &str) -> Result<SurfaceId, ConnectError> {
    SurfaceId::parse(id)
        .ok_or_else(|| ConnectError::invalid_argument(format!("{id:?} is no id of a surface")))
}

pub(crate) fn unknown_surface(id: SurfaceId) -> ConnectError {
    ConnectError::not_found(format!("the device has no surface with the id {id} now"))
}

/// The surface `id` of the device `device_id`, both of a request, if the device has it.
fn known(devices: &Devices, device_id: &str, id: &str) -> Result<SurfaceKey, ConnectError> {
    of_device(devices, Some(id_of(device_id)?), surface_id(id)?)
}

/// The surface `id` of a request, if the device of `caller` has it.
pub(crate) fn own_surface(
    devices: &Devices,
    caller: Option<&Caller>,
    id: &str,
) -> Result<SurfaceKey, ConnectError> {
    let id = surface_id(id)?;
    let device = caller.and_then(Caller::id).map_or_else(
        || devices.host().map(|host| host.map(|host| host.id)),
        |device| Ok(Some(device)),
    );
    of_device(devices, device.map_err(|error| file_status(&error))?, id)
}

fn of_device(
    devices: &Devices,
    device: Option<DeviceId>,
    id: SurfaceId,
) -> Result<SurfaceKey, ConnectError> {
    let key = (device.ok_or_else(|| unknown_surface(id))?, id);
    if devices
        .has_surface(key)
        .map_err(|error| file_status(&error))?
    {
        Ok(key)
    } else {
        Err(unknown_surface(id))
    }
}
