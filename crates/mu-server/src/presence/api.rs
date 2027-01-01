//! The calls about the presence. No span, metric or log line of them holds a position, a current
//! world, a time of the last use or the name of the host: they would show when and where a person
//! plays.

use std::collections::HashMap;
use std::sync::Arc;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use axum::body::Body;
use axum::extract::Request;
use connectrpc::{
    ConnectError, InboundStream, RequestContext, Response, ServiceResult, ServiceStream,
};
use futures::StreamExt as _;
use mu_config::stream::StreamName;
use mu_core::{Journal, Ulid, WorldName};
use mu_identity::private_file::PrivateFileError;
use mu_proto as proto;
use proto::__buffa::oneof::report_presence_request::Current;
use tokio::sync::watch;
use tokio::time::Instant;

use super::{Attached, Change, Known, Presence, Records, Report, SeenSurface};
use crate::access::Caller;
use crate::convert;
use crate::devices::Devices;
use crate::devices::id::DeviceId;
use crate::devices::surface::SurfaceKey;
use crate::devices::surface_api::{own_surface, unknown_surface};
use crate::serve::stopped;
use crate::service::{PortalApi, checked, listed_names, traced};

/// The shortest time between two messages to one reader. The first message and a whole one do not
/// wait.
const MESSAGE_WAIT: Duration = Duration::from_secs(1);

/// The time now, in milliseconds since the Unix epoch.
pub(crate) fn now_ms() -> i64 {
    let since = SystemTime::now().duration_since(UNIX_EPOCH);
    since.map_or(0, |time| {
        i64::try_from(time.as_millis()).unwrap_or(i64::MAX)
    })
}

/// Takes the reports of one client until the client ends the call, its connection breaks or the
/// server stops. The span of the call ends after the first report, because a span of many hours
/// reaches a collector only at its end. A report that breaks a rule of the schema ends the call,
/// and the values of the reports before it stay.
pub(crate) async fn report(
    api: &PortalApi,
    ctx: &RequestContext,
    mut requests: InboundStream<proto::ReportPresenceRequest>,
) -> ServiceResult<proto::ReportPresenceResponse> {
    let first = traced(ctx, async {
        let Some(first) = next(api, &mut requests).await? else {
            return Response::ok(None);
        };
        let _reporting = api.presence().reporting().await;
        attach(api, Caller::of(ctx.extensions()), first).map(|attached| Some(attached).into())
    })
    .await?;
    if let Some(attached) = first.body {
        while let Some(report) = next(api, &mut requests).await? {
            let _reporting = api.presence().reporting().await;
            let report = report_of(report, &listed_names(api.portal()));
            with_known(api, |known| attached.report(report, known));
        }
    }
    Response::ok(proto::ReportPresenceResponse::default())
}

/// Ends the body of a call of `ReportPresence` when `stopping` turns true. After the end of a call,
/// the library reads what its client still sends, for up to 5 seconds. A client with an open report
/// would hold up the stop of the server for that time.
pub(crate) fn ends_at_stop(request: Request, stopping: watch::Receiver<bool>) -> Request {
    if request.uri().path() != proto::PLAY_SERVICE_REPORT_PRESENCE_SPEC.procedure {
        return request;
    }
    request.map(|body| Body::from_stream(body.into_data_stream().take_until(stopped(stopping))))
}

/// The next report, or none after the end of the call. A report that breaks a rule of the schema
/// is an error, and the server takes no value of it.
async fn next(
    api: &PortalApi,
    requests: &mut InboundStream<proto::ReportPresenceRequest>,
) -> Result<Option<proto::ReportPresenceRequest>, ConnectError> {
    tokio::select! {
        biased;
        () = stopped(api.stopping()) => Ok(None),
        request = requests.next() => {
            let Some(request) = request.transpose()? else {
                return Ok(None);
            };
            checked(request.view())?;
            Ok(Some(request.to_owned_message()))
        }
    }
}

/// Attaches the device of `caller` with its first report, which names the surface.
fn attach(
    api: &PortalApi,
    caller: Option<&Caller>,
    first: proto::ReportPresenceRequest,
) -> Result<Attached, ConnectError> {
    let surface = own_surface(api.devices(), caller, &first.surface_id)?;
    // A revoke and a remove take the surface from the file first and its record later. So no report
    // between the two makes a record that stays.
    let is_allowed = || api.devices().has_surface(surface).unwrap_or(false);
    let first = report_of(first, &listed_names(api.portal()));
    with_known(api, |known| {
        api.presence().attach(surface, first, known, is_allowed)
    })
    .ok_or_else(|| unknown_surface(surface.1))
}

/// Runs `take` with what the server knows now.
fn with_known<T>(api: &PortalApi, take: impl FnOnce(&Known<'_>) -> T) -> T {
    take(&Known {
        now_ms: now_ms(),
        journal: api.portal().journal().as_ref(),
        id_of: &|world| api.portal().ids().get(world),
    })
}

/// The report in `request`, without each value that has a bad form, and without each world
/// whose id `names` does not hold. `names` holds the listed names by their id, from one read of
/// the list for this report.
pub(super) fn report_of(
    request: proto::ReportPresenceRequest,
    names: &HashMap<Ulid, WorldName>,
) -> Report {
    let world_of = |id: &str| names.get(&id.parse().ok()?).cloned();
    Report {
        journal: request.journal_id.parse().ok(),
        used_ago_ms: request.used_ago_ms,
        current_world: match request.current {
            Some(Current::CurrentWorldId(id)) => world_of(&id),
            Some(Current::NoCurrentWorld(_)) | None => None,
        },
        positions: request
            .positions
            .into_iter()
            .filter_map(|position| {
                let world = world_of(&position.world_id)?;
                let stream = StreamName::new(&position.stream).ok()?;
                Some((world, stream, position.seq))
            })
            .collect(),
    }
}

/// The stream of one reader. It waits on the revision of the state and not on each change, so a
/// slow reader gets the last state. A change of the devices or of the surfaces also starts a message.
/// Each message names a world as `journal` does at that time.
pub(crate) fn watch_stream(
    presence: Arc<Presence>,
    devices: Arc<Devices>,
    journal: Arc<dyn Journal>,
    stopping: watch::Receiver<bool>,
) -> ServiceStream<proto::WatchPresenceResponse> {
    let changed = (
        presence.changed.subscribe(),
        devices.changes(),
        devices.surface_changes(),
    );
    let messages = futures::stream::unfold(
        (changed, None::<(u64, Instant)>),
        move |((mut changed, mut renamed, mut surfaces), last)| {
            let (presence, devices) = (Arc::clone(&presence), Arc::clone(&devices));
            let journal = Arc::clone(&journal);
            async move {
                if let Some((seen, sent)) = last {
                    let is_new = |change: &Change| change.revision > seen;
                    tokio::select! {
                        change = changed.wait_for(is_new) => {
                            change.ok()?;
                        }
                        change = renamed.changed() => change.ok()?,
                        change = surfaces.changed() => change.ok()?,
                    }
                    tokio::select! {
                        () = tokio::time::sleep_until(sent + MESSAGE_WAIT) => {}
                        whole = changed.wait_for(|change| change.whole > seen) => {
                            whole.ok()?;
                        }
                    }
                }
                renamed.mark_unchanged();
                surfaces.mark_unchanged();
                let seen = last.map(|(seen, _)| seen);
                let snapshot = presence.snapshot(seen, journal.as_ref());
                let next = (snapshot.revision, Instant::now());
                let records = record_messages(&devices, snapshot.records);
                let error = records.as_ref().err().map(ToString::to_string);
                let message = proto::WatchPresenceResponse {
                    journal_id: snapshot.journal.to_string(),
                    whole: snapshot.is_whole,
                    records: records.unwrap_or_default(),
                    records_error: error.unwrap_or_default(),
                    positions: snapshot
                        .positions
                        .into_iter()
                        .map(|(world, stream, seq)| proto::ReadPosition {
                            world: world.name.to_string(),
                            world_id: convert::world_id(Some(world.id)),
                            stream: stream.as_str().to_owned(),
                            seq,
                            ..Default::default()
                        })
                        .collect(),
                    ..Default::default()
                };
                Some((Ok(message), ((changed, renamed, surfaces), Some(next))))
            }
        },
    );
    Box::pin(messages.take_until(stopped(stopping)))
}

/// The message of each device that has a record or a surface, in the order of the names. A record of
/// a device that is not in the device file has no name, so it is left out.
fn record_messages(
    devices: &Devices,
    mut records: Records,
) -> Result<Vec<proto::PresenceRecord>, PrivateFileError> {
    let (names, host) = devices.names_and_host()?;
    let mut surfaces: HashMap<DeviceId, Vec<proto::Surface>> = HashMap::new();
    for ((device, _), surface) in surface_messages(devices, records.surfaces)? {
        surfaces.entry(device).or_default().push(surface);
    }
    let mut messages: Vec<_> = names
        .into_iter()
        .filter_map(|(id, name)| {
            let seen = records.devices.remove(&id);
            let surfaces = surfaces.remove(&id).unwrap_or_default();
            if seen.is_none() && surfaces.is_empty() {
                return None;
            }
            let world = seen.as_ref().and_then(|seen| seen.current_world.as_ref());
            Some(proto::PresenceRecord {
                id: id.to_string(),
                name: name.to_string(),
                paired: host != Some(id),
                attached: seen.as_ref().is_some_and(|seen| seen.is_attached),
                last_used_ms: seen.as_ref().map(|seen| seen.last_used_ms),
                current_world: world.map(|world| world.name.to_string()),
                current_world_id: convert::world_id(world.map(|world| world.id)),
                surfaces,
                ..Default::default()
            })
        })
        .collect();
    messages.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(messages)
}

/// The message of each surface of the device file with its ids, in the order of the names of the
/// devices and then of the surfaces. `seen` holds the record of each surface that has one. The
/// caller sets `has_settings`.
pub(crate) fn surface_messages(
    devices: &Devices,
    mut seen: HashMap<SurfaceKey, SeenSurface>,
) -> Result<Vec<(SurfaceKey, proto::Surface)>, PrivateFileError> {
    let names = devices.names()?;
    let surfaces = devices.surfaces()?.into_iter();
    Ok(surfaces
        .filter_map(|(surface, is_open)| {
            let device = names.get(&surface.device)?.to_string();
            let seen = seen.remove(&surface.key());
            let world = seen.as_ref().and_then(|seen| seen.current_world.as_ref());
            let message = proto::Surface {
                device,
                device_id: surface.device.to_string(),
                name: surface.name.to_string(),
                id: surface.id.to_string(),
                attached: is_open,
                last_used_ms: seen.as_ref().map(|seen| seen.last_used_ms),
                current_world: world.map(|world| world.name.to_string()),
                current_world_id: convert::world_id(world.map(|world| world.id)),
                ..Default::default()
            };
            Some((surface.key(), message))
        })
        .collect())
}
