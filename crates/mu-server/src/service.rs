//! The services of the schema over the `Portal` of the engine.

use std::collections::HashMap;
use std::fmt;
use std::future::{Future, Ready, ready};
use std::sync::Arc;

use buffa::MessageName as _;
use connectrpc::{
    ConnectError, ConnectRpcService, ErrorDetail, RequestContext, Response, Router, ServiceRequest,
    ServiceResult, ServiceStream, Spec,
};
use futures::StreamExt as _;
use mu_config::matching::Query;
use mu_core::{
    Found, ImagesMode, Journal, LineKinds, NameFinder, NameSettings, Portal, PortalError,
    SearchRequest, SearchStart, Seq, StreamError, Subscription, WorldIds, WorldName,
};
use mu_identity::endpoint::Sockets;
use mu_proto as proto;
use proto::__buffa::oneof::subscribe_response::Message;
use tokio::sync::watch;
use tracing::{Instrument as _, Span};

use crate::access::{Access, Caller};
use crate::backup;
use crate::control::{Answer, Busy, Control, up_worlds};
use crate::convert;
use crate::devices::api::iroh_state;
use crate::devices::id::DeviceId;
use crate::devices::surface::{Existing, SurfaceId};
use crate::devices::surface_api::{own_surface, surface_id};
use crate::devices::{self, Devices};
use crate::host::WorldRecipe;
use crate::images::Images;
use crate::migrate::Outcome;
use crate::presence::{self, Presence};
use mu_config::{Kind, NameError, Os};
use mu_convert::{group_of, layout_file, plan_message};

use crate::secrets::{
    self, ItemInfo, NewPassword, PasswordStore as _, SecretRouter, check_secret_name, store_name_of,
};
use crate::store::{
    AddWorld, ClientPart, ConflictKind, FileVersion, LayoutStep, NamedLayout, Notice, Reloaded,
    SaveFrom, SettingsId, SettingsOf, Store, WorldAdded, WorldChange, WriteError, named_notice,
};
use mu_config::WorldPatterns;
use mu_config::layout::{
    BlockName, Change, Group, Layout, Leftover, LineRef, Step, TableChange, describe,
};
use mu_config::stream::Patterns;
use mu_core::journal::migrate::empty_prompts;
use mu_core::journal::{JournalError, SearchPage, search_dropping};
use mu_core::rules::drop_test;
use mu_core::secret::SecretRef;
use mu_core::tls::Fingerprint;
use mu_core::world::{Changes, CharacterSettings, Login, NewLogin, character_path};
use mu_core::{
    BadSecretRef, Charset, ResolvedWorld, Secret, Ulid, check_new_password, load_password,
};
use proto::__buffa::oneof::edit_layout_request::Change as EditChange;
use proto::__buffa::oneof::get_image_response::Result as GetImageResult;
use proto::__buffa::oneof::new_login::Password as LoginPassword;
use proto::__buffa::oneof::search_lines_request::Scope as SearchScope;
use proto::__buffa::oneof::search_lines_request::Start as SearchFrom;
use proto::__buffa::view::oneof::get_secret_store_request::Scope as StoreScope;

/// The API of one server instance.
pub struct PortalApi {
    portal: Portal,
    instance_id: String,
    stopping: watch::Receiver<bool>,
    store: Arc<Store>,
    recipe: Arc<WorldRecipe>,
    shown: Shown,
    control: Arc<Control>,
    secrets: Arc<SecretRouter>,
    images: Arc<Images>,
    devices: Arc<Devices>,
    presence: Arc<Presence>,
}

/// The texts that the API reports about the server.
#[derive(Clone, Debug)]
pub struct Shown {
    /// The configuration directory that `ListWorlds` reports.
    pub config_dir: Option<String>,
    /// The journal that `GetServerStatus` reports: the absolute path of the file, or `memory`.
    pub journal: String,
}

impl PortalApi {
    /// The API over `portal` and the configuration `store`. Each stream ends when `stopping`
    /// turns true. A reload or an add makes the setup of a world with `recipe`. `ListWorlds`
    /// and `GetServerStatus` report the texts of `shown`. The calls of the server process go
    /// to `control`. The calls of the secrets go to a router that reads the environment and
    /// stores nothing, until [`PortalApi::with_secrets`] gives another.
    #[must_use]
    pub fn new(
        portal: Portal,
        instance_id: String,
        stopping: watch::Receiver<bool>,
        store: Arc<Store>,
        recipe: Arc<WorldRecipe>,
        shown: Shown,
        control: Arc<Control>,
    ) -> Self {
        Self {
            presence: Arc::new(Presence::in_memory(portal.journal().as_ref())),
            instance_id,
            stopping,
            store,
            recipe,
            shown,
            control,
            secrets: Arc::new(SecretRouter::env_only()),
            images: Arc::new(Images::new(None).with_ids(Arc::clone(portal.ids()))),
            portal,
            devices: Arc::new(Devices::new(None, None, Sockets::default(), "")),
        }
    }

    /// The same API, with `devices` for the calls about the devices. Without this, no device can
    /// pair.
    #[must_use]
    pub fn with_devices(mut self, devices: Arc<Devices>) -> Self {
        self.devices = devices;
        self
    }

    /// The configuration store.
    pub(crate) const fn store(&self) -> &Arc<Store> {
        &self.store
    }

    /// The host and the devices on other machines.
    pub(crate) const fn devices(&self) -> &Arc<Devices> {
        &self.devices
    }

    /// The same API, with `presence`. Without this, the server keeps the presence in memory alone.
    #[must_use]
    pub(crate) fn with_presence(mut self, presence: Arc<Presence>) -> Self {
        self.presence = presence;
        self
    }

    /// What the server knows about the use of each device.
    pub(crate) const fn presence(&self) -> &Arc<Presence> {
        &self.presence
    }

    /// The engine.
    pub(crate) const fn portal(&self) -> &Portal {
        &self.portal
    }

    /// Holds true after the server began to stop.
    pub(crate) fn stopping(&self) -> watch::Receiver<bool> {
        self.stopping.clone()
    }

    /// The same API, with `secrets` for the calls of the secrets and the passwords of a write.
    #[must_use]
    pub fn with_secrets(mut self, secrets: Arc<SecretRouter>) -> Self {
        self.secrets = secrets;
        self
    }

    /// The same API, with the pictures of `images`. Without this, the server keeps them in
    /// memory alone.
    #[must_use]
    pub fn with_images(mut self, images: Images) -> Self {
        self.images = Arc::new(images.with_ids(Arc::clone(self.portal.ids())));
        self
    }

    /// Records the world `text` in the current span. A text that is no world name, such as the
    /// name of a game, records nothing.
    fn mark_world(&self, text: &str) {
        if let Ok(world) = text.parse::<WorldName>() {
            record_world(self.portal.ids(), &world);
        }
    }

    /// The world that a call of the password names by the id `text`, and its login. The span
    /// gets the id after the read of the store and the compare of [`PortalApi::login_of`], for a
    /// world that they gave and for one that they refused. A caller that goes away during the
    /// wait for the store ends the read, and the span gets the id then.
    async fn password_world(&self, text: &str) -> Result<(ResolvedWorld, Login), ConnectError> {
        let (id, name) = asked_world(&self.portal, text)?;
        let _recorded = IdAtEnd {
            span: Span::current(),
            id,
        };
        self.login_of(&name, id).await
    }

    /// The write side of the stores.
    fn passwords(&self) -> Arc<dyn secrets::PasswordStore> {
        Arc::clone(&self.secrets) as Arc<dyn secrets::PasswordStore>
    }

    /// The world `name` as the engine has it from the directory, and its login, for a call of
    /// the password that names the world by `id`. The caller found `name` for `id` before this
    /// read, and the read waits for each write of the store. So this compares the id of `name`
    /// again after the read, and gives `not_found` for a name that has another id or none then.
    async fn login_of(
        &self,
        name: &WorldName,
        id: Ulid,
    ) -> Result<(ResolvedWorld, Login), ConnectError> {
        let world = self.store.applied_world(name).await;
        let world = world
            .filter(|_| self.portal.ids().held(name) == Some(id))
            .ok_or_else(|| unknown_world(name))?;
        let login = world.login.clone().ok_or_else(|| {
            ConnectError::failed_precondition(format!("{name}: the world has no login"))
        })?;
        Ok((world, login))
    }

    /// The worlds that are not disconnected.
    fn up(&self) -> std::collections::BTreeSet<WorldName> {
        let worlds: Vec<_> = self
            .portal
            .worlds()
            .into_iter()
            .map(|(world, status)| (world, status.state))
            .collect();
        up_worlds(&worlds)
    }

    /// The axum router of the API. It checks the scope of the caller before each call, so a
    /// request from a listener that gives no caller is refused.
    pub fn router(self) -> axum::Router {
        let stopping = self.stopping();
        let service =
            ConnectRpcService::new(Arc::new(self).calls()).with_interceptor(Access::new());
        axum::Router::new()
            .fallback_service(service)
            .layer(axum::middleware::map_request(move |request| {
                ready(presence::api::ends_at_stop(request, stopping.clone()))
            }))
    }

    /// The settings of the device that makes the call with `ctx`, or of its surface `surface_id`, if
    /// that is not empty.
    fn settings_of(
        &self,
        ctx: &RequestContext,
        surface_id: &str,
    ) -> Result<SettingsOf, ConnectError> {
        let caller = Caller::of(ctx.extensions());
        if !surface_id.is_empty() {
            let surface = own_surface(&self.devices, caller, surface_id)?;
            return Ok(SettingsOf::surface(&self.devices, surface));
        }
        Ok(match caller.and_then(Caller::id) {
            Some(id) => SettingsOf::device(&self.devices, id),
            None => SettingsOf::host(&self.devices),
        })
    }

    /// The calls of the services.
    pub(crate) fn calls(self: Arc<Self>) -> Router {
        let router = proto::ViewServiceExt::register(Arc::clone(&self), Router::new());
        let router = proto::PlayServiceExt::register(Arc::clone(&self), router);
        let router = proto::LayoutServiceExt::register(Arc::clone(&self), router);
        let router = proto::WorldServiceExt::register(Arc::clone(&self), router);
        let router = proto::SecretServiceExt::register(Arc::clone(&self), router);
        let router = proto::ServerServiceExt::register(Arc::clone(&self), router);
        let router = proto::DeviceServiceExt::register(Arc::clone(&self), router);
        let router = proto::SurfaceServiceExt::register(Arc::clone(&self), router);
        proto::PairingServiceExt::register(self, router)
    }
}

fn hello(
    instance_id: &str,
    journal_id: Ulid,
    (first, last): (Seq, Seq),
    streams_version: Ulid,
) -> proto::SubscribeResponse {
    proto::SubscribeResponse {
        message: Some(Message::Hello(Box::new(proto::Hello {
            instance_id: instance_id.to_owned(),
            last_seq: last.0,
            first_seq: first.0,
            journal_id: journal_id.to_string(),
            streams_version: streams_version.to_string(),
            ..Default::default()
        }))),
        ..Default::default()
    }
}

fn streams_changed(version: Ulid) -> proto::SubscribeResponse {
    proto::SubscribeResponse {
        message: Some(Message::StreamsChanged(Box::new(proto::StreamsChanged {
            streams_version: version.to_string(),
            ..Default::default()
        }))),
        ..Default::default()
    }
}

fn event_message(
    event: &mu_core::Event,
    found: &Found,
    image_urls: Vec<String>,
) -> proto::SubscribeResponse {
    proto::SubscribeResponse {
        message: Some(Message::Event(Box::new(convert::event(
            event, found, image_urls,
        )))),
        ..Default::default()
    }
}

/// The stream of one subscriber: the `Hello` of `journal`, then each event of `subscription`, with
/// the id of its world that the event holds. After another version of the streams, a message that
/// names it ends the stream. A lag or a gap ends it with
/// `resource_exhausted`, a journal failure ends it with `unavailable`, and `stopping` ends it with
/// no error. For each event, it records the
/// gap to the last event of the journal in `mu.subscriber.lag`, and it counts each lag in
/// `mu.subscriber.lagged`. Without a metrics layer, it reads no gap, because the read locks the
/// journal. `names` gives what each world says about names, and an event of a world with none has
/// no names of players. `image_urls` gives the URLs of the pictures of an event.
pub fn event_stream(
    subscription: Subscription,
    journal: Arc<dyn Journal>,
    instance_id: &str,
    stopping: watch::Receiver<bool>,
    names: impl Fn(&WorldName) -> Option<Arc<NameSettings>> + Send + 'static,
    image_urls: impl Fn(&mu_core::Event) -> Vec<String> + Send + 'static,
) -> ServiceStream<proto::SubscribeResponse> {
    let mut finder = NameFinder::default();
    let head = futures::stream::once(ready(Ok(hello(
        instance_id,
        journal.journal_id(),
        (subscription.first(), subscription.last()),
        subscription.streams_version(),
    ))));
    let other_version = Box::pin(subscription.other_version());
    let events = subscription.into_stream().map(move |item| match item {
        Ok(event) => {
            if tracing::enabled!(target: mu_core::METRICS_TARGET, tracing::Level::INFO) {
                let lag = journal.last().0.saturating_sub(event.seq.0);
                tracing::event!(
                    target: mu_core::METRICS_TARGET,
                    tracing::Level::INFO,
                    "histogram.mu.subscriber.lag" = lag,
                );
            }
            let found =
                names(&event.world).map_or_else(Found::default, |names| finder.event(&event, &names));
            for error in &found.errors {
                tracing::warn!("{}: {error}", event.world);
            }
            Ok(event_message(&event, &found, image_urls(&event)))
        }
        Err(StreamError::Lagged(n)) => {
            tracing::event!(
                target: mu_core::METRICS_TARGET,
                tracing::Level::INFO,
                "monotonic_counter.mu.subscriber.lagged" = 1_u64,
            );
            Err(ConnectError::resource_exhausted(format!(
                "the subscriber fell {n} events behind; subscribe again from the next number"
            )))
        }
        Err(StreamError::Gap { expected, found }) => {
            Err(ConnectError::resource_exhausted(format!(
                "the journal dropped event {expected}, and the oldest event that it holds is {found}, so subscribe again"
            )))
        }
        Err(StreamError::Journal(error)) => {
            tracing::warn!(
                "a stream ended because the journal failed to read: {}",
                error.cause()
            );
            Err(ConnectError::unavailable(format!(
                "the journal failed: {}",
                error.cause()
            )))
        }
    });
    // The stop ends the stream only when no event is ready, so the events that the server
    // recorded before the stop, for example the disconnect of each world, still go out.
    let events = futures::stream::unfold(
        Some((Box::pin(events), other_version, stopping)),
        |state| async move {
            let (mut events, mut other_version, mut stopping) = state?;
            let item = tokio::select! {
                biased;
                version = &mut other_version => return Some((Ok(streams_changed(version)), None)),
                item = events.next() => item?,
                // A dropped sender also means stop.
                _ = stopping.wait_for(|stop| *stop) => return None,
            };
            Some((item, Some((events, other_version, stopping))))
        },
    );
    Box::pin(head.chain(events))
}

/// The configuration of the client of `kind` and `os` in `part`, with the settings of `surface`.
/// With no surface, or with one that `names` does not hold, it has the settings of `device`. A
/// notice about settings holds the name that `names` has for them. A bad kind or OS is
/// `invalid_argument`, and its message names it. `device_name` is the name of the device of the
/// caller.
///
/// # Errors
///
/// A [`ConnectError`] that names the bad kind or OS.
pub fn client_config(
    part: &ClientPart,
    kind: &str,
    os: &str,
    surface: Option<SurfaceId>,
    device: Option<DeviceId>,
    names: Option<&Existing>,
    device_name: String,
) -> Result<proto::GetClientConfigResponse, ConnectError> {
    let refused = |error: NameError| ConnectError::invalid_argument(error.to_string());
    let kind = Kind::parse(kind).map_err(refused)?;
    let os = Os::parse(os).map_err(refused)?;
    let surface = surface.and_then(|id| {
        let mut surfaces = names?.surfaces.iter();
        surfaces.find(|((_, each), _)| *each == id)
    });
    let of = match surface {
        Some((key, _)) => Some(SettingsId::Surface(*key)),
        None => device.map(SettingsId::Device),
    };
    let config = part.resolve(kind, os, of);
    let notices = config.notices.into_iter();
    let notices = notices.map(|each| notice(&named_notice(each, names)));
    Ok(proto::GetClientConfigResponse {
        device_name,
        surface_name: surface.map_or_else(String::new, |(_, name)| name.to_string()),
        notices: notices.collect(),
        store_hash: config.store_hash,
        revision: config.revision,
        echo: config.echo.name().to_owned(),
        game_blink: config.game_blink,
        bindings: config.bindings.into_iter().map(binding).collect(),
        modal_bindings: config.modal_bindings.into_iter().map(binding).collect(),
        completion_bindings: config
            .completion_bindings
            .into_iter()
            .map(binding)
            .collect(),
        arrange_bindings: config.arrange_bindings.into_iter().map(binding).collect(),
        confirm_bindings: config.confirm_bindings.into_iter().map(binding).collect(),
        shadowed_keys: config.shadowed_keys,
        sources: config.sources.into_iter().collect(),
        layout_name: config.layout_name,
        layout: plan_message(config.layout).into(),
        layout_version: version_text(config.layout_version.as_ref()),
        layout_steps: config.layout_steps.into_iter().map(layout_step).collect(),
        tab_label: config.tab_label,
        statusline_left: config.statusline_left,
        statusline_right: config.statusline_right,
        seen: proto::SeenRules {
            idle_minutes: config.seen.idle_minutes.get().into(),
            terminal_focus: config.seen.terminal_focus,
            ..Default::default()
        }
        .into(),
        notify: proto::Notify {
            notice: config.notify.notice,
            bell: config.notify.bell,
            desktop: config.notify.desktop,
            ..Default::default()
        }
        .into(),
        time_dividers: proto::TimeDividers {
            date: config.time_dividers.date,
            reconnect: config.time_dividers.reconnect,
            ..Default::default()
        }
        .into(),
        editor_counts: proto::EditorCounts {
            show: config
                .editor_counts
                .show
                .iter()
                .map(|each| each.name().to_owned())
                .collect(),
            labels: config.editor_counts.labels.name().to_owned(),
            ..Default::default()
        }
        .into(),
        editor_target: proto::EditorTarget {
            label: config.editor_target.label.text().to_owned(),
            new_page: config.editor_target.new_page,
            no_target: config.editor_target.no_target,
            draft_mark: config.editor_target.draft_mark,
            ..Default::default()
        }
        .into(),
        world_layouts: config.world_layouts.into_iter().map(named_layout).collect(),
        theme: config.theme.into_iter().collect(),
        ..Default::default()
    })
}

fn binding((key, entry): (String, String)) -> proto::Binding {
    proto::Binding {
        key,
        entry,
        ..Default::default()
    }
}

fn layout_step(step: LayoutStep) -> proto::LayoutStep {
    proto::LayoutStep {
        started_from: step.started_from,
        version_before: version_text(step.before.as_ref()),
        version: step.after.as_str().to_owned(),
        renames: step
            .renames
            .into_iter()
            .map(|(from, to)| proto::Rename {
                from: from.to_string(),
                to: to.to_string(),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

/// The two names of a rename of a request.
fn rename_of(rename: &proto::Rename) -> Result<(BlockName, BlockName), ConnectError> {
    let block_name = |text: &str| {
        BlockName::new(text)
            .map_err(|error| ConnectError::invalid_argument(format!("{}: {error}", shown(text))))
    };
    Ok((block_name(&rename.from)?, block_name(&rename.to)?))
}

/// The text of `version` in a message: an empty text for no file.
fn version_text(version: Option<&FileVersion>) -> String {
    version.map_or_else(String::new, |version| version.as_str().to_owned())
}

fn named_layout(layout: NamedLayout) -> proto::NamedLayout {
    let built_in = layout.built_in();
    proto::NamedLayout {
        key: layout.key.unwrap_or_default(),
        version: version_text(layout.version.as_ref()),
        name: layout.name,
        plan: plan_message(layout.plan).into(),
        built_in,
        steps: layout.steps.into_iter().map(layout_step).collect(),
        ..Default::default()
    }
}

/// The list of the field `field` of a change.
fn patterns(field: &str, list: &proto::PatternList) -> Result<Patterns, ConnectError> {
    Patterns::new(&list.patterns).map_err(|(word, reason)| {
        ConnectError::invalid_argument(format!("{field}: {}: {reason}", shown(&word)))
    })
}

/// The new `group` of a change: unspecified removes the field.
fn group_change(change: &proto::GroupChange) -> Result<Option<Group>, ConnectError> {
    match change.group.as_known() {
        Some(group) => Ok(group_of(Some(group))),
        None => Err(ConnectError::invalid_argument(format!(
            "group: the number {} names no group",
            change.group.to_i32()
        ))),
    }
}

/// The list `worlds` of a change: an empty list removes the field.
fn world_patterns(list: &proto::PatternList) -> Result<Option<WorldPatterns>, ConnectError> {
    if list.patterns.is_empty() {
        return Ok(None);
    }
    WorldPatterns::new(&list.patterns)
        .map(Some)
        .map_err(|(word, reason)| {
            if word.is_empty() {
                ConnectError::invalid_argument(format!("worlds: {reason}"))
            } else {
                ConnectError::invalid_argument(format!("worlds: {}: {reason}", shown(&word)))
            }
        })
}

fn notice(notice: &Notice) -> proto::Notice {
    proto::Notice {
        path: notice.path.clone(),
        text: notice.text.clone(),
        ..Default::default()
    }
}

/// The reply of a migration call.
fn migrated(outcome: &Outcome) -> proto::MigrateConfigResponse {
    let file = |path: &str, steps: &[String], copies: &[String]| proto::MigratedFile {
        path: path.to_owned(),
        steps: steps.to_vec(),
        copies: copies.to_vec(),
        ..Default::default()
    };
    match outcome {
        Outcome::Migrated(files) => proto::MigrateConfigResponse {
            files: files
                .iter()
                .map(|done| file(&done.path, &done.steps, &done.copies))
                .collect(),
            ..Default::default()
        },
        Outcome::Restored(restored) => proto::MigrateConfigResponse {
            files: restored
                .files
                .iter()
                .map(|path| file(path, &[], &[]))
                .collect(),
            refused: restored
                .refused
                .iter()
                .map(|(path, reason)| proto::Notice {
                    path: path.clone(),
                    text: format!("{path}: {reason}"),
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        },
    }
}

/// The reply of a reload, with the id that the reload read for each changed world.
#[must_use]
pub fn reloaded(reloaded: &Reloaded) -> proto::ReloadConfigResponse {
    proto::ReloadConfigResponse {
        notices: reloaded.notices.iter().map(notice).collect(),
        restart: reloaded.restart.clone(),
        worlds: reloaded
            .worlds
            .iter()
            .map(|(world, change)| world_change(world, reloaded.ids.get(world).copied(), *change))
            .collect(),
        failures: reloaded.failures.iter().map(notice).collect(),
        ..Default::default()
    }
}

/// The schema message of `change` of `world`, which has the id `id`. The store read the id
/// while it held its lock.
fn world_change(world: &WorldName, id: Option<Ulid>, change: WorldChange) -> proto::WorldChange {
    let kind = match change {
        WorldChange::Added => proto::WorldChangeKind::WORLD_CHANGE_KIND_ADDED,
        WorldChange::Changed(_) => proto::WorldChangeKind::WORLD_CHANGE_KIND_CHANGED,
        WorldChange::Removed => proto::WorldChangeKind::WORLD_CHANGE_KIND_REMOVED,
        WorldChange::RemovedAfterDisconnect => {
            proto::WorldChangeKind::WORLD_CHANGE_KIND_REMOVED_AFTER_DISCONNECT
        }
        WorldChange::ScriptsApplied => proto::WorldChangeKind::WORLD_CHANGE_KIND_SCRIPTS_APPLIED,
        WorldChange::Renamed => proto::WorldChangeKind::WORLD_CHANGE_KIND_RENAMED,
    };
    let changes = match change {
        WorldChange::Changed(changes) => changes,
        _ => Changes::default(),
    };
    proto::WorldChange {
        world: world.to_string(),
        world_id: convert::world_id(id),
        kind: kind.into(),
        waits: changes
            .waits
            .into_iter()
            .flatten()
            .map(str::to_owned)
            .collect(),
        applied: changes.live,
        ..Default::default()
    }
}

/// The stream of one watcher: the current store hash, the count of the changes of the list of the
/// worlds and the name of its device, each with `instance_id`, then a message after a change of
/// each. `name` gives the name, and `devices` tells of its changes. `stopping` ends it with no
/// error, and so does the end of the store.
pub fn watch_stream(
    instance_id: String,
    mut parts: watch::Receiver<Arc<ClientPart>>,
    lists: watch::Receiver<u64>,
    devices: watch::Receiver<()>,
    name: impl Fn() -> String + Send + 'static,
    stopping: watch::Receiver<bool>,
) -> ServiceStream<proto::WatchConfigResponse> {
    parts.mark_changed();
    Box::pin(futures::stream::unfold(
        (instance_id, parts, lists, devices, name, stopping),
        |(instance_id, mut parts, mut lists, mut devices, name, mut stopping)| async move {
            tokio::select! {
                biased;
                // A dropped sender also means stop.
                _ = stopping.wait_for(|stop| *stop) => return None,
                changed = parts.changed() => changed.ok()?,
                changed = lists.changed() => changed.ok()?,
                changed = devices.changed() => changed.ok()?,
            }
            devices.mark_unchanged();
            let message = proto::WatchConfigResponse {
                store_hash: parts.borrow_and_update().store_hash().to_owned(),
                list_changes: *lists.borrow_and_update(),
                instance_id: instance_id.clone(),
                device_name: name(),
                ..Default::default()
            };
            let state = (instance_id, parts, lists, devices, name, stopping);
            Some((Ok(message), state))
        },
    ))
}

/// The status of a stop or restart while another one holds the slot.
fn busy(Busy: Busy) -> ConnectError {
    ConnectError::failed_precondition("the server is already stopping or restarting")
}

/// The worlds and the check failure of a reply: both empty for an accepted request.
fn refused(answer: Answer) -> (Vec<String>, Option<String>) {
    match answer {
        Answer::Accepted => (Vec::new(), None),
        Answer::Live(worlds) => (worlds.iter().map(ToString::to_string).collect(), None),
        Answer::CheckFailed(reason) => (Vec::new(), Some(reason)),
    }
}

/// The span of one call of the method of `spec` by `caller`. The handler of a request that names
/// a world by its id records `mu.world.id`, and `mu.world.name` for a listed world. The handler
/// of a request that names a world by its name records `mu.world.name`, and `mu.world.id` for a
/// listed world. A report of the presence records neither field. A search records its two counts
/// and whether it read the index. [`failed`] records the status and
/// the name of the Connect error code of a failed or refused call, never its message. A span drops
/// a field that this function does not declare.
pub(crate) fn call_span(spec: Spec, caller: Option<&Caller>) -> Span {
    let (service, method) = (spec.service(), spec.method());
    tracing::info_span!(
        "rpc",
        otel.name = format!("{service}/{method}"),
        rpc.system = "connect_rpc",
        rpc.service = service,
        rpc.method = method,
        mu.listener = caller.map(Caller::listener),
        mu.scope = caller.map(Caller::scope),
        mu.device = caller.and_then(Caller::device).map(|name| name.to_string()),
        mu.world.name = tracing::field::Empty,
        mu.world.id = tracing::field::Empty,
        mu.search.examined = tracing::field::Empty,
        mu.search.matches = tracing::field::Empty,
        mu.search.indexed = tracing::field::Empty,
        otel.status_code = tracing::field::Empty,
        rpc.connect_rpc.error_code = tracing::field::Empty,
    )
}

/// The span of the call of `ctx`. The router of the API gives each call its `Spec`.
fn span_of(ctx: &RequestContext) -> Span {
    let caller = Caller::of(ctx.extensions());
    ctx.spec()
        .map_or_else(Span::none, |spec| call_span(spec, caller))
}

/// Marks `span` as failed with `error`.
pub(crate) fn failed(span: &Span, error: &ConnectError) {
    span.record("otel.status_code", "ERROR");
    span.record("rpc.connect_rpc.error_code", error.code.as_str());
}

/// Marks `span` as failed if `result` is an error.
fn ended<T>(span: &Span, result: ServiceResult<T>) -> ServiceResult<T> {
    if let Err(error) = &result {
        failed(span, error);
    }
    result
}

/// Runs `call` in the span of the call of `ctx`.
pub(crate) async fn traced<T>(
    ctx: &RequestContext,
    call: impl Future<Output = ServiceResult<T>>,
) -> ServiceResult<T> {
    let span = span_of(ctx);
    let result = call.instrument(span.clone()).await;
    ended(&span, result)
}

/// The status of a write that did not happen. A conflict of a layout has its name and the version
/// of the file that exists as a detail.
pub(crate) fn write_status(error: &WriteError) -> ConnectError {
    match error {
        WriteError::Refused(reason) => ConnectError::invalid_argument(reason.clone()),
        WriteError::Exists(reason) => ConnectError::already_exists(reason.clone()),
        WriteError::OnlyOnHost(reason) => ConnectError::permission_denied(reason.clone()),
        WriteError::OtherWorld(_) | WriteError::UnknownDevice | WriteError::UnknownSurface => {
            ConnectError::not_found(error.to_string())
        }
        WriteError::State(reason) => ConnectError::failed_precondition(reason.clone()),
        WriteError::Conflict(conflict) => {
            let text = conflict.to_string();
            let status = match conflict.kind {
                ConflictKind::Exists(_) => ConnectError::already_exists(text),
                ConflictKind::Changed(_) | ConflictKind::Gone => {
                    ConnectError::failed_precondition(text)
                }
            };
            let detail = proto::LayoutConflict {
                name: conflict.name.as_str().to_owned(),
                version: version_text(conflict.existing()),
                ..Default::default()
            };
            status.with_detail(ErrorDetail::from_message(
                proto::LayoutConflict::FULL_NAME,
                &detail,
            ))
        }
        WriteError::Failed(reason) => ConnectError::internal(reason.clone()),
    }
}

/// The status of a failed access to a store. No error text holds a password.
fn secret_status(error: &secrets::WriteError) -> ConnectError {
    secret_status_text(error, error.to_string())
}

/// The status of `error`, with the text `text`.
fn secret_status_text(error: &secrets::WriteError, text: String) -> ConnectError {
    match error {
        secrets::WriteError::Bad(_) => ConnectError::invalid_argument(text),
        secrets::WriteError::TimedOut { .. } => ConnectError::deadline_exceeded(text),
        secrets::WriteError::NoStore
        | secrets::WriteError::NotMade(_)
        | secrets::WriteError::Store { .. } => ConnectError::failed_precondition(text),
    }
}

/// Refuses a name of a secret of the server that [`check_secret_name`] refuses.
fn secret_name(name: &str) -> Result<(), ConnectError> {
    check_secret_name(name)
        .map_err(|error| ConnectError::invalid_argument(format!("{}: {error}", shown(name))))
}

/// The reference of `world` before the add stores its password. The store gives the reference
/// that the character file gets.
fn pending(world: &WorldName) -> SecretRef {
    SecretRef::Keychain {
        service: secrets::WORLD_SERVICE.to_owned(),
        account: world.to_string(),
    }
}

/// Checks an `AddWorld` request and turns it into an [`AddWorld`]. A secret that is not a secret
/// reference is refused with a text that does not hold it, and so is a bad password.
///
/// # Errors
///
/// An `invalid_argument` error for a bad name, a port out of range, an empty `extends`, a login
/// with an empty name or no secret, a login name with a line break, a secret that is no secret
/// reference, or a password that the server does not store.
pub fn add_request(request: proto::AddWorldRequest) -> Result<AddWorld, ConnectError> {
    let refused = |text: String| ConnectError::invalid_argument(text);
    let world: WorldName = request
        .world
        .parse()
        .map_err(|error| refused(format!("{}: {error}", shown(&request.world))))?;
    let port = request
        .port
        .map(|port| {
            u16::try_from(port).map_err(|_| refused(format!("port {port} is out of range")))
        })
        .transpose()?;
    let (login, password) = match request.login.into_option() {
        None => (None, None),
        Some(login) => {
            let (secret, password) = match login.password {
                Some(LoginPassword::Secret(text)) if !text.is_empty() && !login.name.is_empty() => {
                    let secret: SecretRef = text
                        .parse()
                        .map_err(|error: BadSecretRef| refused(format!("secret: {error}")))?;
                    (secret, None)
                }
                Some(LoginPassword::Given(password)) if !login.name.is_empty() => {
                    check_new_password(&password).map_err(|error| refused(error.to_string()))?;
                    (pending(&world), Some(Secret::new(password)))
                }
                _ => {
                    return Err(refused(
                        "a login needs a name, and a secret or a password".to_owned(),
                    ));
                }
            };
            let template = login.template;
            let login = NewLogin::new(login.name, secret)
                .and_then(|new| match template {
                    Some(template) => new.with_template(template),
                    None => Ok(new),
                })
                .map_err(|error| refused(format!("{}: {error}", character_path(&world))))?;
            (Some(login), password)
        }
    };
    let pin = request
        .tls_pin
        .map(|pin| {
            pin.parse::<Fingerprint>()
                .map_err(|error| refused(format!("tls.pin: {error}")))
        })
        .transpose()?;
    let charset = request
        .charset
        .map(|name| {
            Charset::from_name(&name)
                .ok_or_else(|| refused("charset: must be UTF-8 or ISO-8859-1".to_owned()))
        })
        .transpose()?;
    let anti_idle = request
        .anti_idle
        .into_option()
        .map(|line| (line.command, line.seconds));
    let settings = CharacterSettings::new(request.autoconnect, anti_idle)
        .map_err(|error| refused(format!("{}: {error}", character_path(&world))))?;
    let add = AddWorld::new(
        world,
        request.host,
        port,
        request.tls,
        request.extends,
        login,
    )
    .map_err(|error| refused(error.to_string()))?
    .with_game(pin, charset)
    .with_settings(settings);
    Ok(match password {
        Some(password) => add.with_password(password),
        None => add,
    })
}

/// The refusal of a secret reference from another machine. The host in the same request gets the
/// secret at the login, so the caller could read each secret of the server.
const REFERENCE_ON_HOST: &str = "a secret reference works only on the host of the server: give \
                                 the password itself, or add the world on the host";

/// Whether the caller is on another machine, or unknown.
fn is_from_device(ctx: &RequestContext) -> bool {
    !Caller::of(ctx.extensions()).is_some_and(Caller::is_on_host)
}

/// Whether the login of `request` names a secret of the server.
fn has_reference(request: &proto::AddWorldRequest) -> bool {
    let login = request.login.as_option();
    login.is_some_and(|login| matches!(login.password, Some(LoginPassword::Secret(_))))
}

/// The text `text` of a request for an error message: its first 64 characters in quotes, with
/// each control character escaped.
fn shown(text: &str) -> String {
    let start: String = text.chars().take(64).collect();
    format!("{start:?}")
}

/// The API value of what a rename did with a leftover table.
fn leftover(leftover: Option<Leftover>) -> proto::LeftoverTable {
    match leftover {
        None => proto::LeftoverTable::LEFTOVER_TABLE_UNSPECIFIED,
        Some(Leftover::Taken) => proto::LeftoverTable::LEFTOVER_TABLE_TAKEN,
        Some(Leftover::Replaced) => proto::LeftoverTable::LEFTOVER_TABLE_REPLACED,
    }
}

/// The change of an `EditLayout` request.
fn change_of(change: Option<EditChange>) -> Result<Change, ConnectError> {
    let refused = |error: &dyn std::fmt::Display| ConnectError::invalid_argument(error.to_string());
    let named =
        |text: &str, error: &dyn std::fmt::Display| refused(&format!("{}: {error}", shown(text)));
    let line_of = |line: &str| Step::parse(line).map_err(|error| named(line, &error));
    let block_name = |text: &str| BlockName::new(text).map_err(|error| named(text, &error));
    let line_ref = |text: &str| LineRef::parse(text).map_err(|error| named(text, &error));
    match change {
        None => Err(ConnectError::invalid_argument("the request has no change")),
        Some(EditChange::Place(line)) => Change::place(&line).map_err(|error| named(&line, &error)),
        Some(EditChange::Hide(block)) => Ok(Change::Hide(block_name(&block)?)),
        Some(EditChange::Size(size)) => {
            Change::sized(block_name(&size.name)?, &size.size).map_err(|error| refused(&error))
        }
        Some(EditChange::Insert(insert)) => Ok(Change::Insert(
            usize::try_from(insert.number).unwrap_or(usize::MAX),
            line_of(&insert.line)?,
        )),
        Some(EditChange::Replace(replace)) => Ok(Change::Replace(
            line_ref(&replace.line)?,
            line_of(&replace.sentence)?,
        )),
        Some(EditChange::Delete(line)) => Ok(Change::Delete(line_ref(&line)?)),
        Some(EditChange::Output(output)) => {
            let output = *output;
            let list = |field: &str, list: Option<proto::PatternList>| {
                list.map(|list| patterns(field, &list)).transpose()
            };
            let change = TableChange {
                show: list("show", output.show.into_option())?,
                omit: list("omit", output.omit.into_option())?,
                worlds: output
                    .worlds
                    .into_option()
                    .map(|list| world_patterns(&list))
                    .transpose()?,
                group: output
                    .group
                    .into_option()
                    .map(|change| group_change(&change))
                    .transpose()?,
            };
            Ok(Change::Output(block_name(&output.name)?, change))
        }
        Some(EditChange::QuietStreams(list)) => Ok(Change::Quiet(patterns("quiet", &list)?)),
        Some(EditChange::Rename(rename)) => {
            rename_of(&rename).map(|(from, to)| Change::Rename(from, to))
        }
    }
}

/// Records the name of `world` in the current span, and its id if `ids` holds one for it. A world
/// that is not listed gets no id here.
fn record_world(ids: &WorldIds, world: &WorldName) {
    Span::current().record("mu.world.name", tracing::field::display(world));
    record_id(ids, world);
}

/// Records the id of `world` in the current span, if `ids` holds one. A span takes each record
/// as one more attribute, so a caller records the id of a world one time.
fn record_id(ids: &WorldIds, world: &WorldName) {
    if let Some(id) = ids.get(world) {
        Span::current().record("mu.world.id", tracing::field::display(id));
    }
}

/// Records `id` as the id of the world of the current span. The text is in upper case. A span
/// takes each record as one more attribute, so a handler calls this one time.
fn record_this_id(id: Ulid) {
    Span::current().record("mu.world.id", tracing::field::display(id));
}

/// Records `id` as the id of the world of `span` when it drops. A handler holds it over a wait
/// for the store, so the span gets the id one time: after the wait, or when the caller of the
/// call goes away during the wait.
struct IdAtEnd {
    span: Span,
    id: Ulid,
}

impl Drop for IdAtEnd {
    fn drop(&mut self) {
        self.span
            .record("mu.world.id", tracing::field::display(self.id));
    }
}

/// The refusal of a request that breaks `rule` of the schema. `rule` holds the path of a field
/// and the id of a rule, and no value of the request.
fn unfit(rule: impl fmt::Display) -> ConnectError {
    ConnectError::invalid_argument(format!(
        "the request does not fit this server ({rule}). The client and the server can be different builds of mu."
    ))
}

/// Refuses a request that breaks a rule of the schema, with the first broken rule. A handler
/// calls this before it reads a field of its request, so a refused request records no world and
/// changes nothing.
pub(crate) fn checked(message: &impl proto::Rules) -> Result<(), ConnectError> {
    let Err(broken) = proto::check(message) else {
        return Ok(());
    };
    let first = broken.first().map(ToString::to_string);
    Err(unfit(first.unwrap_or_default()))
}

/// The name of each listed world that has an id, by the id, from one read of the list. A handler
/// and a report of the presence find the listed world of an id here, so one rule says which
/// listed world an id names. The name of an id that no listed world has comes from the journal.
pub(crate) fn listed_names(portal: &Portal) -> HashMap<Ulid, WorldName> {
    let listed = portal.listed().into_iter();
    listed
        .filter_map(|(name, id, _)| Some((id?, name)))
        .collect()
}

/// The status for a world that the server does not list, or that is not the world of a request.
/// `shown` is the name of the world, or its id if no journal knows a name for it.
fn unknown_world(shown: impl fmt::Display) -> ConnectError {
    ConnectError::not_found(format!("unknown world {:?}", shown.to_string()))
}

/// The world that a request names by the id `text`: the id, and the name that the list has for
/// it. A text in lower case names the same id.
///
/// This records the name in the current span. For an id that no listed world has, it records
/// the id, and the status is `not_found` with the name that the journal knows for the id, or
/// else with the id. It does not record the id of a listed world. The caller does that one
/// time: at once with [`world_of`], or after the store said which world the call worked on.
fn asked_world(portal: &Portal, text: &str) -> Result<(Ulid, WorldName), ConnectError> {
    let id: Ulid = text.parse().map_err(|_| unfit("world_id: string.ulid"))?;
    if let Some(name) = listed_names(portal).remove(&id) {
        Span::current().record("mu.world.name", tracing::field::display(&name));
        return Ok((id, name));
    }
    record_this_id(id);
    let stored = match portal.journal().worlds() {
        Ok(mut worlds) => worlds.remove(&id),
        Err(error) => {
            tracing::warn!(mu.world.id = %id, "the name of the world is not known: {error}");
            None
        }
    };
    Err(stored.map_or_else(|| unknown_world(id), unknown_world))
}

/// The listed world that a request names by the id `text`, recorded in the current span with its
/// name and its id.
fn world_of(portal: &Portal, text: &str) -> Result<WorldName, ConnectError> {
    let (id, world) = asked_world(portal, text)?;
    record_this_id(id);
    Ok(world)
}

/// Runs `write`, a write of the store for the world with the id `asked`, and records the id of
/// the world in the current span after the store answered: the id that `id_of` reads from the
/// result, or else `asked`. The write and the record run in a task of their own, so a caller
/// that goes away stops neither of them.
async fn written<T: Send + 'static>(
    asked: Ulid,
    write: impl Future<Output = Result<T, WriteError>> + Send + 'static,
    id_of: fn(&T) -> Option<Ulid>,
) -> Result<T, ConnectError> {
    let write = async move {
        let done = write.await;
        record_this_id(done.as_ref().ok().and_then(id_of).unwrap_or(asked));
        done
    };
    tokio::spawn(write.in_current_span())
        .await
        .map_err(|error| {
            record_this_id(asked);
            ConnectError::internal(error.to_string())
        })?
        .map_err(|error| write_status(&error))
}

/// The most bytes of a typed text.
const TYPED_MAX: usize = 65_536;

/// Refuses a typed text that is empty, longer than [`TYPED_MAX`] bytes, or holds a control
/// character other than LF and tab. The editor of a client holds no other one.
fn check_typed(text: &str) -> Result<(), ConnectError> {
    if text.is_empty() {
        return Err(ConnectError::invalid_argument("the typed text is empty"));
    }
    if text.len() > TYPED_MAX {
        return Err(ConnectError::invalid_argument(format!(
            "the typed text has more than {TYPED_MAX} bytes"
        )));
    }
    if text
        .chars()
        .any(|c| c.is_control() && c != '\n' && c != '\t')
    {
        return Err(ConnectError::invalid_argument(
            "the typed text holds a control character other than LF and tab",
        ));
    }
    Ok(())
}

/// The metadata of a typed text for the persons of `to`.
fn typed_metadata(to: Option<&proto::TypedToView<'_>>) -> Result<mu_core::Metadata, ConnectError> {
    let Some(to) = to else {
        return Ok(mu_core::Metadata::default());
    };
    let names: Vec<String> = to.names.iter().map(|name| (*name).to_owned()).collect();
    mu_core::Metadata::typed_to(&names)
        .map_err(|error| ConnectError::invalid_argument(error.to_string()))
}

/// The most bytes of the query of a search.
const QUERY_BYTES: usize = 1024;
/// The lines of one reply of a search for a request that names no limit.
const SEARCH_LIMIT: usize = 100;
/// The most lines of one reply of a search.
const SEARCH_LIMIT_MOST: usize = 200;
/// The most rows that one call of a search examines. The journal is locked for that time.
const SEARCH_STEP: usize = 20_000;

/// The search of the journal that `request` asks for, or why the call refuses it. A message of
/// a refusal never holds the query.
fn search_of(
    request: &proto::SearchLinesRequest,
    portal: &Portal,
) -> Result<SearchRequest, ConnectError> {
    let world = match &request.scope {
        Some(SearchScope::WorldId(text)) => {
            let world = world_of(portal, text)?;
            portal
                .state(&world)
                .map_err(|error| convert::status(&error))?;
            Some(world)
        }
        Some(SearchScope::EachWorld(_)) => None,
        None => return Err(unfit("scope: required")),
    };
    let bytes = request.query.len();
    if bytes > QUERY_BYTES {
        return Err(ConnectError::invalid_argument(format!(
            "the query has {bytes} bytes, and the most is {QUERY_BYTES}"
        )));
    }
    let limit = match usize::try_from(request.limit) {
        Ok(0) => SEARCH_LIMIT,
        Ok(limit) if limit <= SEARCH_LIMIT_MOST => limit,
        _ => {
            return Err(ConnectError::invalid_argument(format!(
                "the limit is {}, and the most is {SEARCH_LIMIT_MOST}",
                request.limit
            )));
        }
    };
    let mut kinds = LineKinds::NONE;
    for kind in &request.kinds {
        match kind.as_known() {
            Some(proto::LineKind::LINE_KIND_GAME) => kinds.game = true,
            Some(proto::LineKind::LINE_KIND_SENT) => kinds.sent = true,
            Some(proto::LineKind::LINE_KIND_TYPED) => kinds.typed = true,
            Some(proto::LineKind::LINE_KIND_UNSPECIFIED) | None => {
                return Err(ConnectError::invalid_argument(format!(
                    "{} is no kind of line",
                    kind.to_i32()
                )));
            }
        }
    }
    if request.kinds.is_empty() {
        kinds = LineKinds::BOTH;
    }
    if request.ic {
        if (kinds.sent || kinds.typed) && !request.kinds.is_empty() {
            return Err(ConnectError::invalid_argument(
                "a search for the IC lines names no kind, or only the lines of the game",
            ));
        }
        kinds = LineKinds::GAME;
    }
    Ok(SearchRequest {
        world,
        query: Query::new(&request.query),
        kinds,
        start: match request.start {
            None => SearchStart::Newest,
            Some(SearchFrom::Before(seq)) => SearchStart::Before(Seq(seq)),
            Some(SearchFrom::After(seq)) => SearchStart::After(Seq(seq)),
        },
        limit,
        step: SEARCH_STEP,
        only_main: request.ic,
    })
}

/// The page of `search` on `journal`. A search for the IC lines drops each line that is none, with
/// the settings of its world that `portal` holds at this call. It writes
/// each error of a pattern to the log, with the name of the world and with no text of a line.
fn search_page(
    portal: &Portal,
    journal: &dyn Journal,
    search: &SearchRequest,
) -> Result<SearchPage, JournalError> {
    if !search.only_main {
        return journal.search(search);
    }
    let mut test = drop_test(journal, |world| portal.ic_settings(world));
    let page = search_dropping(journal, search, &mut |event| test.judge(event));
    for (world, error) in test.take_errors() {
        tracing::warn!(
            mu.world.name = %world,
            mu.world.id = portal.ids().get(&world).map(tracing::field::display),
            "{}",
            error.text
        );
    }
    page
}

#[expect(
    refining_impl_trait_reachable,
    reason = "connectrpc generates `impl Encodable` returns; the concrete messages implement it"
)]
impl proto::ViewService for PortalApi {
    fn get_server_status(
        &self,
        ctx: RequestContext,
        _request: ServiceRequest<'_, proto::GetServerStatusRequest>,
    ) -> Ready<ServiceResult<proto::GetServerStatusResponse>> {
        let span = span_of(&ctx);
        let _entered = span.enter();
        let identity = self.control.identity();
        let (iroh, paired_devices, connected_devices) = iroh_state(self.devices.status());
        ready(Response::ok(proto::GetServerStatusResponse {
            process_id: std::process::id(),
            instance_id: self.instance_id.clone(),
            version: identity.version.clone(),
            binary_size: identity.binary_size,
            binary_modified_ns: identity.binary_modified_ns,
            journal: self.shown.journal.clone(),
            iroh: iroh.into(),
            paired_devices,
            connected_devices,
            ..Default::default()
        }))
    }

    fn subscribe(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::SubscribeRequest>,
    ) -> Ready<ServiceResult<ServiceStream<proto::SubscribeResponse>>> {
        // The span ends when this method returns, not with the stream.
        let span = span_of(&ctx);
        let _entered = span.enter();
        ready(ended(
            &span,
            match self.portal.subscribe(Seq(request.from_seq)) {
                Ok(subscription) => {
                    let portal = self.portal.clone();
                    let images = Arc::clone(&self.images);
                    Response::stream_ok(event_stream(
                        subscription,
                        Arc::clone(self.portal.journal()),
                        &self.instance_id,
                        self.stopping.clone(),
                        {
                            let portal = portal.clone();
                            move |world| portal.names(world)
                        },
                        move |event| match portal.images(&event.world) {
                            Some(ImagesMode::Fetch) => images.of_event(event),
                            Some(ImagesMode::Off) | None => Vec::new(),
                        },
                    ))
                }
                Err(
                    error @ PortalError::PastEnd {
                        first,
                        last,
                        streams_version,
                        ..
                    },
                ) => {
                    let status = convert::status(&error);
                    failed(&span, &status);
                    let journal_id = self.portal.journal().journal_id();
                    let items = [
                        Ok(hello(
                            &self.instance_id,
                            journal_id,
                            (first, last),
                            streams_version,
                        )),
                        Err(status),
                    ];
                    Response::stream_ok(Box::pin(futures::stream::iter(items)))
                }
                Err(error) => Err(convert::status(&error)),
            },
        ))
    }

    fn list_worlds(
        &self,
        ctx: RequestContext,
        _request: ServiceRequest<'_, proto::ListWorldsRequest>,
    ) -> Ready<ServiceResult<proto::ListWorldsResponse>> {
        let span = span_of(&ctx);
        let _entered = span.enter();
        let worlds = self
            .portal
            .listed()
            .into_iter()
            .map(|(world, id, status)| {
                let names = self.portal.names(&world);
                let line_styles = self.portal.line_styles(&world).unwrap_or_default();
                let listed = convert::world(
                    &world,
                    id,
                    status,
                    self.portal.line_break(&world).as_ref(),
                    names.as_deref().map_or(&[], |names| names.names.commands()),
                    names
                        .as_deref()
                        .map_or("", |names| names.names.reply().as_str()),
                    &self.portal.quote(&world).unwrap_or_default(),
                );
                proto::World {
                    line_styles: Some(convert::line_styles(&line_styles)).into(),
                    ..listed
                }
            })
            .collect();
        ready(Response::ok(proto::ListWorldsResponse {
            worlds,
            config_dir: self.shown.config_dir.clone(),
            ..Default::default()
        }))
    }

    async fn get_image(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::GetImageRequest>,
    ) -> ServiceResult<proto::GetImageResponse> {
        traced(&ctx, async {
            let seq = Seq(request.seq);
            let page = self.portal.journal().read(seq, 1).map_err(|error| {
                ConnectError::unavailable(format!("the journal failed: {}", error.cause()))
            })?;
            let unknown =
                || ConnectError::not_found(format!("the event {} names no such picture", seq.0));
            // A read below the oldest event gives that one.
            let event = page.events.first().filter(|event| event.seq == seq);
            let event = event.ok_or_else(unknown)?;
            if !self
                .images
                .of_event(event)
                .iter()
                .any(|url| url == request.url)
            {
                return Err(unknown());
            }
            let world = &event.world;
            match self.portal.images(world) {
                Some(ImagesMode::Fetch) => {}
                Some(ImagesMode::Off) => {
                    return Err(ConnectError::failed_precondition(format!(
                        "{world}: images.mode is \"off\""
                    )));
                }
                None => return Err(ConnectError::not_found(format!("unknown world {world}"))),
            }
            let mut stopping = self.stopping.clone();
            let got = tokio::select! {
                got = self.images.get(world, request.url) => got,
                // The host of the picture chooses how long the fetch takes, and the stop of the
                // server waits for each open call.
                _ = stopping.wait_for(|stop| *stop) => {
                    return Err(ConnectError::unavailable("the server stops"));
                }
            };
            let result = match got {
                Ok(picture) => GetImageResult::Image(Box::new(proto::Image {
                    content_id: picture.content_id.clone(),
                    width: picture.width,
                    height: picture.height,
                    png: picture.png.clone(),
                    ..Default::default()
                })),
                Err(failure) => GetImageResult::Failure(Box::new(proto::ImageFailure {
                    reason: failure.to_string(),
                    can_retry: failure.can_retry(),
                    ..Default::default()
                })),
            };
            Response::ok(proto::GetImageResponse {
                result: Some(result),
                ..Default::default()
            })
        })
        .await
    }

    async fn search_lines(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::SearchLinesRequest>,
    ) -> ServiceResult<proto::SearchLinesResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let search = search_of(&request.to_owned_message(), &self.portal)?;
            let journal = Arc::clone(self.portal.journal());
            let journal_id = journal.journal_id();
            let portal = self.portal.clone();
            // A search reads the file of the journal, so it runs off the threads of the calls.
            let page =
                tokio::task::spawn_blocking(move || search_page(&portal, &*journal, &search))
                    .await
                    .map_err(|_| ConnectError::internal("the search of the journal stopped"))?
                    .map_err(|error| {
                        ConnectError::unavailable(format!("the journal failed: {}", error.cause()))
                    })?;
            // The span gets the counts of the search and whether it read the index, and never its
            // query.
            // The export gives an `i64` as a number, and each other integer as text.
            let count = |count: usize| i64::try_from(count).unwrap_or(i64::MAX);
            let span = Span::current();
            span.record("mu.search.examined", count(page.examined));
            span.record("mu.search.matches", count(page.events.len()));
            span.record("mu.search.indexed", page.indexed);
            // The names and the pictures of a line come from its world, as for a stream.
            let mut finder = NameFinder::default();
            let events = page
                .events
                .iter()
                .map(|event| {
                    let found = self
                        .portal
                        .names(&event.world)
                        .map_or_else(Found::default, |names| finder.event(event, &names));
                    let image_urls = match self.portal.images(&event.world) {
                        Some(ImagesMode::Fetch) => self.images.of_event(event),
                        Some(ImagesMode::Off) | None => Vec::new(),
                    };
                    convert::event(event, &found, image_urls)
                })
                .collect();
            Response::ok(proto::SearchLinesResponse {
                journal_id: journal_id.to_string(),
                events,
                next: page.next.map_or(0, |seq| seq.0),
                reached_time_ms: page.reached.map_or(0, convert::time_ms),
                ..Default::default()
            })
        })
        .await
    }

    async fn get_client_config(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::GetClientConfigRequest>,
    ) -> ServiceResult<proto::GetClientConfigResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            if !request.device.is_empty() && !request.surface_id.is_empty() {
                return Err(ConnectError::invalid_argument(
                    "a request names a device or a surface, and not both",
                ));
            }
            let caller = Caller::of(ctx.extensions());
            // The named device, or the named surface with the device of the caller, whose settings
            // apply if no surface has the id. The connection of a paired caller holds its id. With a
            // device file that fails, the host gets no settings, no surface has the id, and a named
            // device is an error.
            let (surface, device, is_unknown) = if request.device.is_empty() {
                let host = || Some(self.devices.host().ok()??.id);
                let own = caller.and_then(Caller::id).or_else(host);
                let surface = if request.surface_id.is_empty() {
                    None
                } else {
                    Some(surface_id(request.surface_id)?)
                };
                (surface, own, false)
            } else {
                let name = devices::api::device_name(request.device)?;
                let id = self
                    .devices
                    .id_of(name.as_str())
                    .map_err(|error| ConnectError::failed_precondition(error.to_string()))?;
                (None, id, id.is_none())
            };
            // Read the settings before the names. A remove takes a surface from the device file
            // first and deletes its settings later, so `part` still has the settings of each named
            // surface.
            let part = self.store.client();
            let mut reply = client_config(
                &part,
                request.kind,
                request.os,
                surface,
                device,
                self.devices.existing().ok().as_ref(),
                self.devices.name_of(caller).to_string(),
            )?;
            if is_unknown {
                reply
                    .notices
                    .push(notice(&Notice::no_device(request.device)));
            }
            Response::ok(reply)
        })
        .await
    }

    fn watch_config(
        &self,
        ctx: RequestContext,
        _request: ServiceRequest<'_, proto::WatchConfigRequest>,
    ) -> Ready<ServiceResult<ServiceStream<proto::WatchConfigResponse>>> {
        // The span ends when this method returns, not with the stream.
        let span = span_of(&ctx);
        let _entered = span.enter();
        ready(Response::stream_ok(watch_stream(
            self.instance_id.clone(),
            self.store.watch(),
            self.portal.list_changes(),
            self.devices.changes(),
            {
                let devices = Arc::clone(&self.devices);
                let caller = Caller::of(ctx.extensions()).cloned();
                move || devices.name_of(caller.as_ref()).to_string()
            },
            self.stopping.clone(),
        )))
    }

    fn watch_presence(
        &self,
        ctx: RequestContext,
        _request: ServiceRequest<'_, proto::WatchPresenceRequest>,
    ) -> Ready<ServiceResult<ServiceStream<proto::WatchPresenceResponse>>> {
        // The span ends when this method returns, not with the stream.
        let span = span_of(&ctx);
        let _entered = span.enter();
        ready(Response::stream_ok(presence::api::watch_stream(
            Arc::clone(&self.presence),
            Arc::clone(&self.devices),
            Arc::clone(self.portal.journal()),
            self.stopping.clone(),
        )))
    }

    async fn list_layouts(
        &self,
        ctx: RequestContext,
        _request: ServiceRequest<'_, proto::ListLayoutsRequest>,
    ) -> ServiceResult<proto::ListLayoutsResponse> {
        traced(&ctx, async {
            let (layouts, notices) = self.store.client().layouts();
            Response::ok(proto::ListLayoutsResponse {
                layouts: layouts.into_iter().map(named_layout).collect(),
                notices: notices.iter().map(notice).collect(),
                ..Default::default()
            })
        })
        .await
    }

    async fn describe_layout(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::DescribeLayoutRequest>,
    ) -> ServiceResult<proto::DescribeLayoutResponse> {
        traced(&ctx, async {
            let part = self.store.client();
            let (layouts, _) = part.layouts();
            let named = layouts
                .iter()
                .find(|layout| layout.name == request.name)
                .ok_or_else(|| match part.layout_notice(request.name) {
                    // The file is there and bad, so the reply says what is wrong with it.
                    Some(notice) => ConnectError::invalid_argument(notice.text),
                    None => ConnectError::not_found(format!(
                        "no good layout is named {}",
                        shown(request.name)
                    )),
                })?;
            let layout = Layout::from_file(&named.plan)
                .map_err(|error| ConnectError::internal(error.to_string()))?;
            let cells = |count: u32, what: &str| {
                u16::try_from(count).map_err(|_| {
                    ConnectError::invalid_argument(format!(
                        "the {what} {count} is over {}",
                        u16::MAX
                    ))
                })
            };
            let (width, height) = (
                cells(request.width, "width")?,
                cells(request.height, "height")?,
            );
            let blocks = describe(&layout, width, height)
                .into_iter()
                .map(|block| proto::DescribedBlock {
                    name: block.name.to_string(),
                    kind: block.kind.to_owned(),
                    line: u32::try_from(block.line).unwrap_or(u32::MAX),
                    x: u32::from(block.area.x),
                    y: u32::from(block.area.y),
                    width: u32::from(block.area.width),
                    height: u32::from(block.area.height),
                    front: block.front,
                    data_source: block.source,
                    ..Default::default()
                })
                .collect();
            Response::ok(proto::DescribeLayoutResponse {
                blocks,
                ..Default::default()
            })
        })
        .await
    }
}

#[expect(
    refining_impl_trait_reachable,
    reason = "connectrpc generates `impl Encodable` returns; the concrete messages implement it"
)]
impl proto::PlayService for PortalApi {
    async fn send(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::SendRequest>,
    ) -> ServiceResult<proto::SendResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let world = world_of(&self.portal, request.world_id)?;
            let seq = self
                .portal
                .send(&world, request.text)
                .await
                .map_err(|error| convert::status(&error))?;
            Response::ok(proto::SendResponse {
                seq: seq.map(|seq| seq.0),
                ..Default::default()
            })
        })
        .await
    }

    async fn record_typed(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::RecordTypedRequest>,
    ) -> ServiceResult<proto::RecordTypedResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let world = world_of(&self.portal, request.world_id)?;
            check_typed(request.text)?;
            let metadata = typed_metadata(request.to.as_option())?;
            let seq = self
                .portal
                .record_typed(&world, request.text, metadata)
                .await
                .map_err(|error| convert::status(&error))?
                .ok_or_else(|| ConnectError::internal("the typed text got no number"))?;
            Response::ok(proto::RecordTypedResponse {
                seq: seq.0,
                ..Default::default()
            })
        })
        .await
    }

    async fn connect(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::ConnectRequest>,
    ) -> ServiceResult<proto::ConnectResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let world = world_of(&self.portal, request.world_id)?;
            self.portal
                .connect(&world)
                .await
                .map_err(|error| convert::status(&error))?;
            Response::ok(proto::ConnectResponse::default())
        })
        .await
    }

    async fn disconnect(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::DisconnectRequest>,
    ) -> ServiceResult<proto::DisconnectResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let world = world_of(&self.portal, request.world_id)?;
            self.portal
                .disconnect(&world)
                .await
                .map_err(|error| convert::status(&error))?;
            Response::ok(proto::DisconnectResponse::default())
        })
        .await
    }

    async fn refresh_player_names(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::RefreshPlayerNamesRequest>,
    ) -> ServiceResult<proto::RefreshPlayerNamesResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let world = world_of(&self.portal, request.world_id)?;
            self.portal
                .refresh_player_names(&world)
                .await
                .map_err(|error| convert::status(&error))?;
            Response::ok(proto::RefreshPlayerNamesResponse::default())
        })
        .await
    }

    async fn reload_config(
        &self,
        ctx: RequestContext,
        _request: ServiceRequest<'_, proto::ReloadConfigRequest>,
    ) -> ServiceResult<proto::ReloadConfigResponse> {
        traced(&ctx, async {
            let recipe = Arc::clone(&self.recipe);
            let done = self.store.apply(self.portal.clone(), recipe).await;
            Response::ok(reloaded(&done))
        })
        .await
    }

    async fn report_presence(
        &self,
        ctx: RequestContext,
        requests: connectrpc::InboundStream<proto::ReportPresenceRequest>,
    ) -> ServiceResult<proto::ReportPresenceResponse> {
        presence::api::report(self, &ctx, requests).await
    }
}

#[expect(
    refining_impl_trait_reachable,
    reason = "connectrpc generates `impl Encodable` returns; the concrete messages implement it"
)]
impl proto::LayoutService for PortalApi {
    async fn save_layout(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::SaveLayoutRequest>,
    ) -> ServiceResult<proto::SaveLayoutResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let request = request.to_owned_message();
            self.mark_world(&request.key);
            if !request.for_device && !request.surface_id.is_empty() {
                return Err(ConnectError::invalid_argument(
                    "a surface_id needs for_device: the settings of the surface then name the layout",
                ));
            }
            let of = request
                .for_device
                .then(|| self.settings_of(&ctx, &request.surface_id))
                .transpose()?;
            let key = (!request.key.is_empty()).then_some(request.key.as_str());
            let from = SaveFrom {
                started_from: request.started_from,
                renames: request
                    .renames
                    .iter()
                    .map(rename_of)
                    .collect::<Result<_, _>>()?,
            };
            let version = self
                .store
                .save_layout(
                    &request.name,
                    layout_file(&request.plan.into_option().unwrap_or_default()),
                    FileVersion::named(&request.base_version),
                    of,
                    key,
                    from,
                )
                .await
                .map_err(|error| write_status(&error))?;
            Response::ok(proto::SaveLayoutResponse {
                version: version.as_str().to_owned(),
                ..Default::default()
            })
        })
        .await
    }

    async fn edit_layout(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::EditLayoutRequest>,
    ) -> ServiceResult<proto::EditLayoutResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let request = request.to_owned_message();
            self.mark_world(&request.world);
            let change = change_of(request.change)?;
            let world = (!request.world.is_empty()).then_some(request.world.as_str());
            let edited = self
                .store
                .edit_layout(
                    &request.name,
                    change,
                    self.settings_of(&ctx, &request.surface_id)?,
                    world,
                    request.replace_existing,
                )
                .await
                .map_err(|error| write_status(&error))?;
            Response::ok(proto::EditLayoutResponse {
                name: edited.name,
                plan: plan_message(edited.plan).into(),
                rewritten: edited.rewritten,
                leftover: leftover(edited.leftover).into(),
                lost: edited
                    .lost
                    .into_iter()
                    .map(|(block, size)| proto::LostSize {
                        block: block.to_string(),
                        size: size.to_string(),
                        ..Default::default()
                    })
                    .collect(),
                version: version_text(edited.version.as_ref()),
                kept_by: edited.kept_by.iter().map(ToString::to_string).collect(),
                ..Default::default()
            })
        })
        .await
    }

    async fn use_layout(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::UseLayoutRequest>,
    ) -> ServiceResult<proto::UseLayoutResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            self.mark_world(request.key);
            let key = (!request.key.is_empty()).then_some(request.key);
            let of = self.settings_of(&ctx, request.surface_id)?;
            let kept_by = self
                .store
                .use_layout(of, request.name, key)
                .await
                .map_err(|error| write_status(&error))?;
            Response::ok(proto::UseLayoutResponse {
                kept_by: kept_by.iter().map(ToString::to_string).collect(),
                ..Default::default()
            })
        })
        .await
    }
}

#[expect(
    refining_impl_trait_reachable,
    reason = "connectrpc generates `impl Encodable` returns; the concrete messages implement it"
)]
impl proto::WorldService for PortalApi {
    async fn add_world(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::AddWorldRequest>,
    ) -> ServiceResult<proto::AddWorldResponse> {
        traced(&ctx, async {
            // The span gets the name at the start. It gets the id one time, at the end: the id
            // of the added world, or else the id that the name has then.
            let named = request.world.parse::<WorldName>().ok();
            if let Some(world) = &named {
                Span::current().record("mu.world.name", tracing::field::display(world));
            }
            let ids = self.portal.ids();
            // The error of a call that ends with no result of the store. The span gets the id.
            let marked = |error: ConnectError| {
                if let Some(world) = &named {
                    record_id(ids, world);
                }
                error
            };
            let request = request.to_owned_message();
            let is_from_device = is_from_device(&ctx);
            if is_from_device && has_reference(&request) {
                return Err(marked(ConnectError::permission_denied(REFERENCE_ON_HOST)));
            }
            let mut request = add_request(request).map_err(marked)?;
            if is_from_device {
                request = request.from_device();
            }
            let world = request.name().clone();
            let (store, portal) = (Arc::clone(&self.store), self.portal.clone());
            let (recipe, passwords) = (Arc::clone(&self.recipe), self.passwords());
            // The add and the record of the id run in a task of their own. A caller that goes
            // away then stops neither of them.
            let (ids, added) = (Arc::clone(ids), world.clone());
            let add = async move {
                let done = store.add_world(portal, recipe, passwords, request).await;
                match &done {
                    // The store read the id of the added world under its lock.
                    Ok(WorldAdded { id: Some(id), .. }) => {
                        Span::current().record("mu.world.id", tracing::field::display(id));
                    }
                    _ => record_id(&ids, &added),
                }
                done
            };
            let done = tokio::spawn(add.in_current_span())
                .await
                .map_err(|error| marked(ConnectError::internal(error.to_string())))?
                .map_err(|error| write_status(&error))?;
            Response::ok(proto::AddWorldResponse {
                written: done.written,
                world: done
                    .change
                    .map(|change| world_change(&world, done.id, change.into()))
                    .into(),
                failures: done.failures.iter().map(notice).collect(),
                ..Default::default()
            })
        })
        .await
    }

    async fn remove_world(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::RemoveWorldRequest>,
    ) -> ServiceResult<proto::RemoveWorldResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let (id, world) = asked_world(&self.portal, request.world_id)?;
            let (store, portal) = (Arc::clone(&self.store), self.portal.clone());
            let (recipe, passwords) = (Arc::clone(&self.recipe), self.passwords());
            let removed = world.clone();
            let remove = async move {
                store
                    .remove_world(portal, recipe, passwords, removed, Some(id))
                    .await
            };
            let done = written(id, remove, |done| done.id).await?;
            Response::ok(proto::RemoveWorldResponse {
                world: done
                    .change
                    .map(|change| world_change(&world, done.id, change.into()))
                    .into(),
                failures: done.failures.iter().map(notice).collect(),
                ..Default::default()
            })
        })
        .await
    }

    async fn rename_world(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::RenameWorldRequest>,
    ) -> ServiceResult<proto::RenameWorldResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let (id, old) = asked_world(&self.portal, request.world_id)?;
            // The error of a call that ends before the store. The span gets the id of the request.
            let marked = |error: ConnectError| {
                record_this_id(id);
                error
            };
            let new: WorldName = request.new_world.parse().map_err(|error| {
                let text = format!("{}: {error}", shown(request.new_world));
                marked(ConnectError::invalid_argument(text))
            })?;
            if self.portal.is_held() {
                return Err(marked(convert::status(&PortalError::WaitsForRestore)));
            }
            let (store, recipe) = (Arc::clone(&self.store), Arc::clone(&self.recipe));
            let secrets = Arc::clone(&self.secrets);
            let (portal, presence) = (self.portal.clone(), Arc::clone(&self.presence));
            let (is_from_device, world) = (is_from_device(&ctx), (id, old, new.clone()));
            let rename = async move {
                let renamed = move || presence.rename();
                store
                    .rename_world(portal, recipe, secrets, world, is_from_device, renamed)
                    .await
            };
            let done = written(id, rename, |done| done.id).await?;
            Response::ok(proto::RenameWorldResponse {
                written: done.written,
                world: Some(world_change(&new, done.id, WorldChange::Renamed)).into(),
                failures: done.failures.iter().map(notice).collect(),
                unmatched: done.unmatched.iter().map(notice).collect(),
                ..Default::default()
            })
        })
        .await
    }
}

#[expect(
    refining_impl_trait_reachable,
    reason = "connectrpc generates `impl Encodable` returns; the concrete messages implement it"
)]
impl proto::SecretService for PortalApi {
    async fn get_secret_store(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::GetSecretStoreRequest>,
    ) -> ServiceResult<proto::GetSecretStoreResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let (store, reason) = match &request.scope {
                None => return Err(unfit("scope: required")),
                Some(StoreScope::General(_)) => match self.secrets.store_kind() {
                    Some(kind) => (Some(kind.name().to_owned()), None),
                    None => (None, Some(secrets::WriteError::NoStore.to_string())),
                },
                Some(StoreScope::WorldId(text)) => {
                    let (world, login) = self.password_world(text).await?;
                    let reference = login.secret();
                    match self.secrets.owns(reference, &world.name).await {
                        Ok(true) => (Some(store_name_of(reference).to_owned()), None),
                        Ok(false) => (
                            None,
                            Some(secrets::WriteError::NotMade(reference.clone()).to_string()),
                        ),
                        Err(error) => {
                            return Err(secret_status_text(
                                &error,
                                format!("{reference}: {error}"),
                            ));
                        }
                    }
                }
            };
            Response::ok(proto::GetSecretStoreResponse {
                store,
                reason,
                ..Default::default()
            })
        })
        .await
    }

    async fn set_world_password(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::SetWorldPasswordRequest>,
    ) -> ServiceResult<proto::SetWorldPasswordResponse> {
        traced(&ctx, async {
            checked(request.view())?;
            let request = request.to_owned_message();
            let (world, login) = self.password_world(&request.world_id).await?;
            let item = ItemInfo {
                world: world.name.clone(),
                kind: world.types.first().cloned().unwrap_or_default(),
                login: login.name().to_owned(),
                host: world.host.clone(),
                port: world.port,
                tls: world.tls.enabled(),
            };
            let reference = login.secret();
            self.secrets
                .replace(
                    reference,
                    &item,
                    NewPassword::Given(Secret::new(request.password)),
                )
                .await
                .map_err(|error| secret_status(&error))?;
            Response::ok(proto::SetWorldPasswordResponse {
                reference: reference.to_string(),
                ..Default::default()
            })
        })
        .await
    }

    async fn set_server_secret(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::SetServerSecretRequest>,
    ) -> ServiceResult<proto::SetServerSecretResponse> {
        traced(&ctx, async {
            let request = request.to_owned_message();
            secret_name(&request.name)?;
            let reference = self
                .secrets
                .set_server_secret(&request.name, Secret::new(request.value))
                .await
                .map_err(|error| secret_status(&error))?;
            Response::ok(proto::SetServerSecretResponse {
                reference: reference.to_string(),
                ..Default::default()
            })
        })
        .await
    }

    async fn list_server_secrets(
        &self,
        ctx: RequestContext,
        _request: ServiceRequest<'_, proto::ListServerSecretsRequest>,
    ) -> ServiceResult<proto::ListServerSecretsResponse> {
        traced(&ctx, async {
            let names = self
                .secrets
                .server_secret_names()
                .await
                .map_err(|error| secret_status(&error))?;
            Response::ok(proto::ListServerSecretsResponse {
                names,
                ..Default::default()
            })
        })
        .await
    }

    async fn remove_server_secret(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::RemoveServerSecretRequest>,
    ) -> ServiceResult<proto::RemoveServerSecretResponse> {
        traced(&ctx, async {
            let name = request.name;
            secret_name(name)?;
            let removed = self
                .secrets
                .remove_server_secret(name)
                .await
                .map_err(|error| secret_status(&error))?;
            if !removed {
                return Err(ConnectError::not_found(format!(
                    "{name}: no secret of the server has this name"
                )));
            }
            Response::ok(proto::RemoveServerSecretResponse::default())
        })
        .await
    }

    async fn check_secret(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::CheckSecretRequest>,
    ) -> ServiceResult<proto::CheckSecretResponse> {
        traced(&ctx, async {
            let reference: SecretRef = request
                .reference
                .parse()
                .map_err(|error: BadSecretRef| ConnectError::invalid_argument(error.to_string()))?;
            load_password(self.secrets.as_ref(), &reference)
                .await
                .map_err(|error| ConnectError::failed_precondition(error.to_string()))?;
            Response::ok(proto::CheckSecretResponse::default())
        })
        .await
    }
}

#[expect(
    refining_impl_trait_reachable,
    reason = "connectrpc generates `impl Encodable` returns; the concrete messages implement it"
)]
impl proto::ServerService for PortalApi {
    async fn stop_server(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::StopServerRequest>,
    ) -> ServiceResult<proto::StopServerResponse> {
        traced(&ctx, async {
            let answer = self
                .control
                .stop(request.force, || self.up())
                .map_err(busy)?;
            let (live_worlds, _) = refused(answer);
            Response::ok(proto::StopServerResponse {
                live_worlds,
                ..Default::default()
            })
        })
        .await
    }

    async fn restart_server(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::RestartServerRequest>,
    ) -> ServiceResult<proto::RestartServerResponse> {
        let force = request.force;
        traced(&ctx, async {
            let answer = self
                .control
                .restart(force, || self.up())
                .await
                .map_err(busy)?;
            let (live_worlds, check_failure) = refused(answer);
            Response::ok(proto::RestartServerResponse {
                live_worlds,
                check_failure,
                ..Default::default()
            })
        })
        .await
    }

    async fn migrate_config(
        &self,
        ctx: RequestContext,
        request: ServiceRequest<'_, proto::MigrateConfigRequest>,
    ) -> ServiceResult<proto::MigrateConfigResponse> {
        traced(&ctx, async {
            let restore = request.to_owned_message().restore;
            let outcome = self
                .store
                .migrate(restore)
                .await
                .map_err(|error| ConnectError::failed_precondition(error.to_string()))?;
            let recipe = Arc::clone(&self.recipe);
            self.store.apply(self.portal.clone(), recipe).await;
            Response::ok(migrated(&outcome))
        })
        .await
    }

    fn backup_journal(
        &self,
        ctx: RequestContext,
        _request: ServiceRequest<'_, proto::BackupJournalRequest>,
    ) -> Ready<ServiceResult<ServiceStream<proto::BackupJournalResponse>>> {
        let span = span_of(&ctx);
        let _entered = span.enter();
        let journal = Arc::clone(self.portal.journal());
        ready(ended(
            &span,
            match journal.head() {
                Ok(head) => Response::stream_ok(backup::backup_stream(
                    journal,
                    &head,
                    &self.control.identity().version,
                    backup::PAGE,
                )),
                Err(error) => Err(backup::status(&error, None)),
            },
        ))
    }

    async fn restore_journal(
        &self,
        ctx: RequestContext,
        requests: connectrpc::InboundStream<proto::RestoreJournalRequest>,
    ) -> ServiceResult<proto::RestoreJournalResponse> {
        traced(&ctx, async {
            let swapped = backup::restore(&self.portal, &self.presence, requests)
                .await
                .inspect_err(|error| tracing::warn!("a restore of the journal failed: {error}"))?;
            let backup::Swapped {
                restored,
                events,
                turn,
                reports,
                versions,
            } = swapped;
            if restored.dropped_prompts > 0 {
                tracing::warn!(
                    "a restore left out {}, so the journal has the new id {}",
                    empty_prompts(restored.dropped_prompts),
                    restored.head.journal_id
                );
            }
            // The journal is replaced, so the steps after it run in a task of their own. A
            // caller that goes away then stops none of them and does not keep the worlds held. The
            // task owns the turn and the hold of the reports.
            let portal = self.portal.clone();
            let presence = Arc::clone(&self.presence);
            let after = async move {
                // A restore can give a world another id. The presence reads the ids of the
                // journal, so the list of the worlds gets them first.
                let refreshed = portal.refresh_ids().await;
                presence.follow(portal.journal().as_ref());
                drop(reports);
                // With no release, no world connects under an id that the journal does not hold. The
                // caller can be gone, so the log gets the error too.
                if let Some(error) = backup::failed_ids(&refreshed.failed) {
                    tracing::error!("no world connects after the restore: {error}");
                    return Err(error);
                }
                // The hold ends before the answer, and the worlds connect while it goes out.
                tokio::spawn(portal.release(turn));
                // A client that reads after the answer gets the streams of the rules in use. The log
                // holds a failure of the journal.
                portal.settle_streams().await;
                drop(versions);
                Ok(())
            };
            tokio::spawn(after.in_current_span())
                .await
                .map_err(|error| ConnectError::internal(error.to_string()))??;
            Response::ok(proto::RestoreJournalResponse {
                events,
                journal_id: restored.head.journal_id.to_string(),
                dropped_prompts: restored.dropped_prompts,
                ..Default::default()
            })
        })
        .await
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;
    use std::time::Duration;

    use buffa::Message as _;
    use buffa::bytes::Bytes;
    use connectrpc::{ErrorCode, HasMessageView as _, InboundStream, StreamMessage};
    use futures::FutureExt as _;
    use mu_core::world::DirSnapshot;
    use mu_core::{EventKind, FileJournal, MemoryJournal, NewEvent, Source, WorldSetup};

    use super::*;
    use mu_config::SurfaceName;

    use crate::access::Scope;
    use crate::devices::surface::{Opening, Wish};
    use crate::test_api::{Logs, Parts, TestApi, aria, line};
    use proto::__buffa::oneof::get_secret_store_request::Scope as OwnedStoreScope;

    fn append(journal: &MemoryJournal, text: &str) {
        journal
            .append(&NewEvent {
                world: "alpha/aria".parse().unwrap(),
                kind: EventKind::Line,
                source: Source::Game,
                text: text.to_owned(),
                depth: 0,
                metadata: mu_core::Metadata::default(),
                streams: mu_config::stream::Streams::main(),
                ways: mu_config::Ways::NONE,
            })
            .unwrap();
    }

    fn open(journal: &Arc<MemoryJournal>) -> Subscription {
        open_from(journal, 1, 256)
    }

    fn open_from(journal: &Arc<MemoryJournal>, from: u64, page: usize) -> Subscription {
        let journal: Arc<dyn Journal> = journal.clone();
        let page = std::num::NonZeroUsize::new(page).unwrap();
        Subscription::open_paged(&journal, Seq(from), page).unwrap()
    }

    /// The stream of `subscription` on `journal`, which does not stop.
    fn stream_of(
        subscription: Subscription,
        journal: &Arc<MemoryJournal>,
    ) -> (watch::Sender<bool>, ServiceStream<proto::SubscribeResponse>) {
        let (stop, stopping) = watch::channel(false);
        (
            stop,
            event_stream(
                subscription,
                journal.clone(),
                "id",
                stopping,
                |_| None,
                |_| Vec::new(),
            ),
        )
    }

    /// The first and the last number of the `Hello` of `item`.
    fn bounds(item: &Result<proto::SubscribeResponse, ConnectError>) -> (u64, u64) {
        match &item.as_ref().unwrap().message {
            Some(Message::Hello(hello)) => (hello.first_seq, hello.last_seq),
            other => panic!("not a Hello: {other:?}"),
        }
    }

    /// The text of each event of `stream` that is ready, in order.
    async fn texts(
        stream: &mut ServiceStream<proto::SubscribeResponse>,
        count: usize,
    ) -> Vec<String> {
        let mut texts = Vec::new();
        for _ in 0..count {
            texts.push(text(&stream.next().await.unwrap()).to_owned());
        }
        texts
    }

    fn text(item: &Result<proto::SubscribeResponse, ConnectError>) -> &str {
        match &item.as_ref().unwrap().message {
            Some(Message::Event(event)) => &event.text,
            other => panic!("not an event: {other:?}"),
        }
    }

    /// The name and the id of the world of the event of `item`.
    fn world_of(item: &Result<proto::SubscribeResponse, ConnectError>) -> (&str, &str) {
        match &item.as_ref().unwrap().message {
            Some(Message::Event(event)) => (&event.world, &event.world_id),
            other => panic!("not an event: {other:?}"),
        }
    }

    #[tokio::test]
    async fn an_event_from_before_a_rename_goes_out_with_the_id_of_its_world() {
        let journal = Arc::new(MemoryJournal::new(4).unwrap());
        append(&journal, "line 1");
        let id = journal.world_id(&aria()).unwrap().to_string();
        // The subscription holds the first event when its world gets another name.
        let (_stop, mut stream) = stream_of(open(&journal), &journal);
        journal
            .rename_world(&aria(), &"gamma/gil".parse().unwrap())
            .unwrap();
        // A new world takes the old name.
        append(&journal, "line 2");
        let new = journal.world_id(&aria()).unwrap().to_string();
        assert_ne!(new, id);
        stream.next().await.unwrap().unwrap();
        let first = stream.next().await.unwrap();
        assert_eq!(world_of(&first), ("alpha/aria", id.as_str()));
        let second = stream.next().await.unwrap();
        assert_eq!(world_of(&second), ("alpha/aria", new.as_str()));
    }

    #[tokio::test]
    async fn lagged_stream_ends_with_resource_exhausted() {
        let journal = Arc::new(MemoryJournal::new(4).unwrap());
        let (_stop, stopping) = watch::channel(false);
        let mut slow = event_stream(
            open(&journal),
            journal.clone(),
            "id",
            stopping.clone(),
            |_| None,
            |_| Vec::new(),
        );
        let mut fast = event_stream(
            open(&journal),
            journal.clone(),
            "id",
            stopping,
            |_| None,
            |_| Vec::new(),
        );
        assert!(matches!(
            slow.next().await.unwrap().unwrap().message,
            Some(Message::Hello(_))
        ));
        assert!(matches!(
            fast.next().await.unwrap().unwrap().message,
            Some(Message::Hello(_))
        ));
        for n in 1..=5 {
            append(&journal, &format!("line {n}"));
            assert_eq!(text(&fast.next().await.unwrap()), format!("line {n}"));
        }
        let error = slow.next().await.unwrap().unwrap_err();
        assert_eq!(error.code, ErrorCode::ResourceExhausted);
        assert!(slow.next().await.is_none());
    }

    #[tokio::test]
    async fn stop_sends_the_ready_events_first() {
        let journal = Arc::new(MemoryJournal::new(4).unwrap());
        let (stop, stopping) = watch::channel(false);
        let mut stream = event_stream(
            open(&journal),
            journal.clone(),
            "id",
            stopping,
            |_| None,
            |_| Vec::new(),
        );
        assert!(stream.next().await.is_some());
        append(&journal, "the last line");
        stop.send_replace(true);
        assert_eq!(text(&stream.next().await.unwrap()), "the last line");
        assert!(stream.next().await.is_none());
    }

    #[tokio::test]
    async fn stopping_ends_the_stream() {
        let journal = Arc::new(MemoryJournal::new(4).unwrap());
        let (stop, stopping) = watch::channel(false);
        let mut stream = event_stream(
            open(&journal),
            journal.clone(),
            "id",
            stopping,
            |_| None,
            |_| Vec::new(),
        );
        assert!(stream.next().await.is_some());
        stop.send_replace(true);
        assert!(stream.next().await.is_none());
    }

    #[tokio::test]
    async fn stream_from_an_empty_journal() {
        let journal = Arc::new(MemoryJournal::new(4).unwrap());
        let (_stop, mut stream) = stream_of(open(&journal), &journal);
        assert_eq!(bounds(&stream.next().await.unwrap()), (0, 0));
    }

    #[tokio::test]
    async fn a_stream_below_the_oldest_kept_event_carries_first_seq() {
        let journal = Arc::new(MemoryJournal::with_limit(4, 4).unwrap());
        for n in 1..=6 {
            append(&journal, &format!("line {n}"));
        }
        let (_stop, mut stream) = stream_of(open(&journal), &journal);
        assert_eq!(bounds(&stream.next().await.unwrap()), (3, 6));
        let expected = ["line 3", "line 4", "line 5", "line 6"];
        assert_eq!(texts(&mut stream, 4).await, expected);
    }

    #[tokio::test]
    async fn a_gap_ends_the_stream_with_resource_exhausted() {
        let journal = Arc::new(MemoryJournal::with_limit(4, 4).unwrap());
        for n in 1..=4 {
            append(&journal, &format!("line {n}"));
        }
        let (_stop, mut stream) = stream_of(open_from(&journal, 1, 2), &journal);
        stream.next().await.unwrap().unwrap();
        assert_eq!(texts(&mut stream, 1).await, ["line 1"]);
        for n in 5..=7 {
            append(&journal, &format!("line {n}"));
        }
        assert_eq!(texts(&mut stream, 1).await, ["line 2"]);
        let error = stream.next().await.unwrap().unwrap_err();
        assert_eq!(error.code, ErrorCode::ResourceExhausted);
        assert!(stream.next().await.is_none());
    }

    #[tokio::test]
    async fn a_resume_after_the_journal_dropped_the_next_number() {
        let journal = Arc::new(MemoryJournal::with_limit(4, 4).unwrap());
        for n in 1..=2 {
            append(&journal, &format!("line {n}"));
        }
        // The client read the events 1 and 2, and then lost its stream.
        for n in 3..=7 {
            append(&journal, &format!("line {n}"));
        }
        let (_stop, mut stream) = stream_of(open_from(&journal, 3, 256), &journal);
        assert_eq!(bounds(&stream.next().await.unwrap()), (4, 7));
        let expected = ["line 4", "line 5", "line 6", "line 7"];
        assert_eq!(texts(&mut stream, 4).await, expected);
    }

    #[tokio::test]
    async fn the_limit_of_the_server_journal() {
        let journal = Arc::new(crate::serve::server_journal());
        for n in 1..=100_001 {
            append(&journal, &format!("line {n}"));
        }
        let (_stop, mut stream) = stream_of(open_from(&journal, 100_000, 256), &journal);
        assert_eq!(bounds(&stream.next().await.unwrap()), (2, 100_001));
    }

    /// A journal whose reads fail, over a memory journal.
    struct FailingReads(MemoryJournal);

    fn disk_full() -> mu_core::JournalError {
        mu_core::JournalError::Failed(Box::new(std::io::Error::other("the disk is full")))
    }

    impl Journal for FailingReads {
        fn append(&self, event: &NewEvent) -> Result<mu_core::Event, mu_core::JournalError> {
            self.0.append(event)
        }

        fn read(&self, _: Seq, _: usize) -> Result<mu_core::Page, mu_core::JournalError> {
            Err(disk_full())
        }

        fn read_world(
            &self,
            _: &WorldName,
            _: Seq,
            _: usize,
        ) -> Result<Vec<mu_core::Event>, mu_core::JournalError> {
            Err(disk_full())
        }

        fn search(
            &self,
            _: &mu_core::SearchRequest,
        ) -> Result<mu_core::SearchPage, mu_core::JournalError> {
            Err(disk_full())
        }

        fn rename_world(
            &self,
            old: &WorldName,
            new: &WorldName,
        ) -> Result<(), mu_core::JournalError> {
            self.0.rename_world(old, new)
        }

        fn world_id(&self, world: &WorldName) -> Result<mu_core::Ulid, mu_core::JournalError> {
            self.0.world_id(world)
        }

        fn worlds(
            &self,
        ) -> Result<std::collections::BTreeMap<mu_core::Ulid, WorldName>, mu_core::JournalError>
        {
            self.0.worlds()
        }

        fn open(&self, from: Seq, limit: usize) -> Result<mu_core::Opened, mu_core::JournalError> {
            self.0.open(from, limit)
        }

        fn set_streams(
            &self,
            world: &WorldName,
            change: &mu_core::StreamsChange,
        ) -> Result<(), JournalError> {
            self.0.set_streams(world, change)
        }

        fn stream_rules(
            &self,
            world: &WorldName,
        ) -> Result<Option<mu_core::Fingerprint>, JournalError> {
            self.0.stream_rules(world)
        }

        fn stream_versions(&self) -> &mu_core::StreamVersions {
            self.0.stream_versions()
        }

        fn last(&self) -> Seq {
            self.0.last()
        }

        fn journal_id(&self) -> mu_core::Ulid {
            self.0.journal_id()
        }
    }

    #[tokio::test]
    async fn a_journal_failure_ends_the_stream_with_unavailable() {
        let memory = MemoryJournal::new(4).unwrap();
        for n in 1..=4 {
            append(&memory, &format!("line {n}"));
        }
        let journal: Arc<dyn Journal> = Arc::new(FailingReads(memory));
        let page = std::num::NonZeroUsize::new(2).unwrap();
        let subscription = Subscription::open_paged(&journal, Seq(1), page).unwrap();
        let (_stop, stopping) = watch::channel(false);
        let mut stream = event_stream(
            subscription,
            journal,
            "id",
            stopping,
            |_| None,
            |_| Vec::new(),
        );
        stream.next().await.unwrap().unwrap();
        assert_eq!(texts(&mut stream, 2).await, ["line 1", "line 2"]);
        let error = stream.next().await.unwrap().unwrap_err();
        assert_eq!(error.code, ErrorCode::Unavailable);
        assert!(
            error
                .message
                .as_deref()
                .unwrap_or("")
                .contains("the disk is full")
        );
    }

    /// A journal that gives the world `old` the name `new` after it read the page of a search, as
    /// a rename does between the read of a search and its reply.
    struct RenamedAfterSearch {
        journal: Arc<MemoryJournal>,
        old: WorldName,
        new: WorldName,
    }

    impl Journal for RenamedAfterSearch {
        fn append(&self, event: &NewEvent) -> Result<mu_core::Event, mu_core::JournalError> {
            self.journal.append(event)
        }

        fn read(&self, from: Seq, limit: usize) -> Result<mu_core::Page, mu_core::JournalError> {
            self.journal.read(from, limit)
        }

        fn read_world(
            &self,
            world: &WorldName,
            from: Seq,
            limit: usize,
        ) -> Result<Vec<mu_core::Event>, mu_core::JournalError> {
            self.journal.read_world(world, from, limit)
        }

        fn search(
            &self,
            request: &mu_core::SearchRequest,
        ) -> Result<mu_core::SearchPage, mu_core::JournalError> {
            let page = self.journal.search(request)?;
            self.journal.rename_world(&self.old, &self.new)?;
            Ok(page)
        }

        fn rename_world(
            &self,
            old: &WorldName,
            new: &WorldName,
        ) -> Result<(), mu_core::JournalError> {
            self.journal.rename_world(old, new)
        }

        fn world_id(&self, world: &WorldName) -> Result<mu_core::Ulid, mu_core::JournalError> {
            self.journal.world_id(world)
        }

        fn worlds(
            &self,
        ) -> Result<std::collections::BTreeMap<mu_core::Ulid, WorldName>, mu_core::JournalError>
        {
            self.journal.worlds()
        }

        fn open(&self, from: Seq, limit: usize) -> Result<mu_core::Opened, mu_core::JournalError> {
            self.journal.open(from, limit)
        }

        fn set_streams(
            &self,
            world: &WorldName,
            change: &mu_core::StreamsChange,
        ) -> Result<(), JournalError> {
            self.journal.set_streams(world, change)
        }

        fn stream_rules(
            &self,
            world: &WorldName,
        ) -> Result<Option<mu_core::Fingerprint>, JournalError> {
            self.journal.stream_rules(world)
        }

        fn stream_versions(&self) -> &mu_core::StreamVersions {
            self.journal.stream_versions()
        }

        fn last(&self) -> Seq {
            self.journal.last()
        }

        fn journal_id(&self) -> mu_core::Ulid {
            self.journal.journal_id()
        }
    }

    #[tokio::test]
    async fn a_found_line_goes_out_with_the_id_of_its_event() {
        // The server lists only `alpha/aria`, so it holds no id for the name of this world.
        let bryn: WorldName = "beta/bryn".parse().unwrap();
        let gil: WorldName = "gamma/gil".parse().unwrap();
        let (old, new) = (bryn.clone(), gil.clone());
        let parts = Parts::over(ImagesMode::Off, 16, |journal| {
            Arc::new(RenamedAfterSearch { journal, old, new })
        })
        .await;
        let api = TestApi::serve(parts, Images::new(None), Some(Scope::Owner));
        api.record(&NewEvent {
            world: bryn.clone(),
            ..line("a dragon")
        });
        let id = api.journal.world_id(&bryn).unwrap();
        let request = proto::SearchLinesRequest {
            query: "dragon".to_owned(),
            scope: Some(proto::EachWorld::default().into()),
            ..Default::default()
        };
        let reply = api
            .client(proto::ViewServiceClient::new)
            .search_lines(request)
            .await
            .unwrap()
            .into_owned();
        // The journal read the line under the old name, and the name moved before the reply.
        assert_eq!(api.journal.worlds().unwrap().get(&id), Some(&gil));
        let found: Vec<_> = reply
            .events
            .iter()
            .map(|event| (event.world.as_str(), event.world_id.as_str()))
            .collect();
        assert_eq!(found, [("beta/bryn", id.to_string().as_str())]);
    }

    /// The lines of `logs` for the span of `call`.
    fn lines_of_call(logs: &Logs, call: &str) -> Vec<String> {
        logs.with(&format!("otel.name=\"mu.v1.{call}\""))
    }

    /// The one line of `logs` for the end of the span of `call`.
    fn span_of_call(logs: &Logs, call: &str) -> String {
        let spans = lines_of_call(logs, call);
        let [span] = spans.as_slice() else {
            panic!("{call}: {spans:?}");
        };
        span.clone()
    }

    #[tokio::test]
    async fn each_refused_write_marks_its_span_with_the_world() {
        let logs = Logs::default();
        let _here = tracing::dispatcher::set_default(&logs.dispatch());
        let parts = Parts::new(ImagesMode::Off, 16).await;
        let api = TestApi::serve(parts, Images::new(None), Some(Scope::Owner));
        let world = || "alpha/aria".to_owned();
        let layouts = api.client(proto::LayoutServiceClient::new);
        // The first rename has no names.
        let save = proto::SaveLayoutRequest {
            key: world(),
            renames: vec![proto::Rename::default()],
            ..Default::default()
        };
        layouts.save_layout(save).await.unwrap_err();
        // The edit has no change.
        let edit = proto::EditLayoutRequest {
            world: world(),
            ..Default::default()
        };
        layouts.edit_layout(edit).await.unwrap_err();
        // The request has no device.
        let choice = proto::UseLayoutRequest {
            key: world(),
            ..Default::default()
        };
        layouts.use_layout(choice).await.unwrap_err();
        let add = proto::AddWorldRequest {
            world: world(),
            port: Some(70_000),
            ..Default::default()
        };
        api.client(proto::WorldServiceClient::new)
            .add_world(add)
            .await
            .unwrap_err();
        let id = api.journal.world_id(&aria()).unwrap();
        for call in [
            "LayoutService/SaveLayout",
            "LayoutService/EditLayout",
            "LayoutService/UseLayout",
            "WorldService/AddWorld",
        ] {
            let span = span_of_call(&logs, call);
            assert!(span.contains("mu.world.name=alpha/aria"), "{call}: {span}");
            // The world is listed, so the span holds its id, one time.
            assert_eq!(span.matches("mu.world.id=").count(), 1, "{call}: {span}");
            assert!(
                span.contains(&format!("mu.world.id={id}")),
                "{call}: {span}"
            );
        }
    }

    #[tokio::test]
    async fn a_layout_of_a_game_has_no_world_in_its_span() {
        let logs = Logs::default();
        let _here = tracing::dispatcher::set_default(&logs.dispatch());
        let parts = Parts::new(ImagesMode::Off, 16).await;
        let choice = proto::UseLayoutRequest {
            key: "alpha".to_owned(),
            ..Default::default()
        };
        TestApi::serve(parts, Images::new(None), Some(Scope::Owner))
            .client(proto::LayoutServiceClient::new)
            .use_layout(choice)
            .await
            .unwrap_err();
        let span = span_of_call(&logs, "LayoutService/UseLayout");
        assert!(!span.contains("mu.world"), "{span}");
    }

    /// How long a test waits for a step of the server.
    const BOUND: Duration = Duration::from_secs(15);

    /// An API over `portal` and the configuration directory `dir`, or with no directory. A world
    /// that the API adds gets no transport.
    fn api_over(portal: Portal, dir: Option<&Path>) -> PortalApi {
        let (_stop, stopping) = watch::channel(false);
        api_until(portal, dir, stopping)
    }

    /// The API of [`api_over`], whose streams end when `stopping` says so or loses its sender.
    fn api_until(portal: Portal, dir: Option<&Path>, stopping: watch::Receiver<bool>) -> PortalApi {
        let snapshot = dir.map_or_else(DirSnapshot::default, |dir| DirSnapshot::take(dir).unwrap());
        let opened = Store::open(dir, snapshot, Box::new(|_| Ok(())), Box::new(|_| {}));
        let identity = crate::Identity {
            version: "test".to_owned(),
            binary_size: 0,
            binary_modified_ns: 0,
        };
        let control = Control::new(identity, Box::new(|| Box::pin(async { Ok(()) })));
        PortalApi::new(
            portal,
            "id".to_owned(),
            stopping,
            Arc::new(opened.unwrap().store),
            Arc::new(WorldRecipe::offline()),
            Shown {
                config_dir: None,
                journal: "file".to_owned(),
            },
            Arc::new(control),
        )
    }

    /// The messages of a restore of the backup of `journal`.
    async fn restore_of(journal: &Arc<dyn Journal>) -> InboundStream<proto::RestoreJournalRequest> {
        use proto::__buffa::oneof::backup_journal_response::Part as BackupPart;
        use proto::__buffa::oneof::restore_journal_request::Part as RestorePart;
        let head = journal.head().unwrap();
        let mut backup = backup::backup_stream(Arc::clone(journal), &head, "test", backup::PAGE);
        let mut parts = Vec::new();
        while let Some(message) = backup.next().await {
            match message.unwrap().part {
                Some(BackupPart::Header(header)) => parts.push(RestorePart::Header(header)),
                Some(BackupPart::Events(page)) => {
                    parts.extend(page.events.into_iter().map(RestorePart::from));
                }
                None => panic!("a message of the backup holds no part"),
            }
        }
        let messages = (1..).zip(parts).map(|(line, part)| {
            Ok(StreamMessage::from_message(&proto::RestoreJournalRequest {
                part: Some(part),
                line,
                ..Default::default()
            }))
        });
        Box::pin(futures::stream::iter(messages.collect::<Vec<_>>()))
    }

    #[tokio::test]
    async fn a_restore_whose_caller_leaves_releases_the_worlds() {
        let dir = tempfile::tempdir().unwrap();
        let file = |name: &str| -> Arc<dyn Journal> {
            Arc::new(FileJournal::open(&dir.path().join(name)).unwrap())
        };
        // The backup holds the world of the server under another id.
        let source = file("source.db");
        source.append(&line("one")).unwrap();
        let (backup, id) = (source.journal_id(), source.world_id(&aria()).unwrap());
        let requests = restore_of(&source).await;
        let journal = file("j.db");
        let world = ResolvedWorld::with_default_login(aria(), "env:UNUSED".parse().unwrap());
        let worlds = vec![WorldSetup::without_transport(world)];
        let portal = Portal::start_held(Arc::clone(&journal), worlds, Vec::new());
        assert_ne!(portal.ids().get(&aria()), Some(id));
        let api = api_over(portal.clone(), None);
        // One poll replaces the journal. No other task runs during it, so the session of the
        // world cannot answer, and the call waits.
        let call = proto::ServerService::restore_journal(&api, RequestContext::default(), requests);
        let mut call = Box::pin(call);
        assert!(futures::poll!(&mut call).is_pending());
        assert_eq!(journal.journal_id(), backup);
        assert!(portal.is_held());
        drop(call);
        let released = async {
            while portal.is_held() {
                tokio::task::yield_now().await;
            }
        };
        tokio::time::timeout(BOUND, released)
            .await
            .expect("the worlds are released");
        assert_eq!(portal.ids().get(&aria()), Some(id));
        let presence = api.presence().snapshot(None, journal.as_ref());
        assert_eq!(presence.journal, backup);
    }

    #[tokio::test]
    async fn a_remove_whose_caller_leaves() {
        let dir = tempfile::tempdir().unwrap();
        let journal = Arc::new(MemoryJournal::new(16).unwrap());
        let portal = Portal::start(journal, Vec::new(), Vec::new());
        let api = api_over(portal, Some(dir.path()));
        let host = api.devices().host_or_new().unwrap();
        let wish = Wish {
            name: SurfaceName::DEFAULT.to_owned(),
            id: None,
            client: Ulid::generate(),
        };
        let opening = api.devices().open_surface(host.id, &wish).await;
        let Opening::Open(open) = opening.unwrap() else {
            panic!("the surface of the test is not open");
        };
        let key = open.surface.key();
        drop(open);
        let id = SettingsId::Surface(key);
        let text = "echo = \"hide\"\n".to_owned();
        let saved = api.store().save_settings(api.devices(), id, text, None);
        saved.await.unwrap();
        let request = proto::RemoveSurfaceRequest {
            device_id: key.0.to_string(),
            id: key.1.to_string(),
            ..Default::default()
        };
        let body = Bytes::from(request.encode_to_vec());
        let view = proto::RemoveSurfaceRequest::decode_view(&body).unwrap();
        let request = ServiceRequest::from_parts(&view, &body);
        let mut settings = api.store().watch();
        settings.mark_unchanged();
        let writes = api.store().held().await;
        let mut call = Box::pin(proto::SurfaceService::remove_surface(
            &api,
            RequestContext::default(),
            request,
        ));
        // The first poll starts the remove, which then waits for the queue of the writes.
        assert!(futures::poll!(&mut call).is_pending());
        drop(call);
        drop(writes);
        tokio::time::timeout(BOUND, settings.changed())
            .await
            .expect("the settings are deleted")
            .unwrap();
        assert!(!api.store().has_settings(id));
        assert!(!api.devices().has_surface(key).unwrap());
    }

    /// A server with the world `alpha/aria` that waits for a restore of its journal file, and the
    /// directory of its files.
    struct Waiting {
        dir: tempfile::TempDir,
        portal: Portal,
        api: PortalApi,
        _stop: watch::Sender<bool>,
    }

    impl Waiting {
        fn new() -> Self {
            let dir = tempfile::tempdir().unwrap();
            let journal = file_journal(dir.path(), "j.db", 0);
            let world = ResolvedWorld::with_default_login(aria(), "env:UNUSED".parse().unwrap());
            let worlds = vec![WorldSetup::without_transport(world)];
            let portal = Portal::start_held(journal, worlds, Vec::new());
            let (stop, stopping) = watch::channel(false);
            Self {
                api: api_until(portal.clone(), None, stopping),
                dir,
                portal,
                _stop: stop,
            }
        }

        /// Another journal with `events` events of `alpha/aria`, whose backup a test restores.
        fn source(&self, events: u64) -> Arc<dyn Journal> {
            file_journal(self.dir.path(), &format!("source-{events}.db"), events)
        }

        /// The result of a restore of `requests`: the count of the events, or the code and the text
        /// of the error.
        async fn restore(
            &self,
            requests: InboundStream<proto::RestoreJournalRequest>,
        ) -> Result<u64, (ErrorCode, String)> {
            let ctx = RequestContext::default();
            match proto::ServerService::restore_journal(&self.api, ctx, requests).await {
                Ok(response) => Ok(response.body.events),
                Err(error) => Err((error.code, error.message.unwrap_or_default())),
            }
        }

        /// The one report of `desk`, with the current world `alpha/aria` and the position 10 of its
        /// stream `main`, as a client sends it that knows the ids of `journal`.
        async fn report(&self, journal: &dyn Journal) {
            let id = journal.world_id(&aria()).unwrap().to_string();
            let wish = Wish {
                name: SurfaceName::DEFAULT.to_owned(),
                id: None,
                client: Ulid::generate(),
            };
            let host = self.api.devices().host_or_new().unwrap();
            let opening = self.api.devices().open_surface(host.id, &wish).await;
            let Opening::Open(open) = opening.unwrap() else {
                panic!("the surface of the test is not open");
            };
            let report = proto::ReportPresenceRequest {
                surface_id: open.surface.id.to_string(),
                journal_id: journal.journal_id().to_string(),
                positions: vec![proto::ReadPosition {
                    world_id: id.clone(),
                    stream: "main".to_owned(),
                    seq: 10,
                    ..Default::default()
                }],
                current: Some(
                    proto::__buffa::oneof::report_presence_request::Current::CurrentWorldId(id),
                ),
                ..Default::default()
            };
            let reports = futures::stream::iter([Ok(StreamMessage::from_message(&report))]);
            let ctx = RequestContext::default();
            proto::PlayService::report_presence(&self.api, ctx, Box::pin(reports))
                .await
                .unwrap();
        }

        /// The state holds the values of [`Waiting::report`] under the id `id`.
        fn holds_the_report(&self, id: Ulid) {
            let journal = self.portal.journal().as_ref();
            let state = self.api.presence().snapshot(None, journal);
            let positions: Vec<_> = state
                .positions
                .iter()
                .map(|(world, stream, seq)| (world.id, stream.as_str(), *seq))
                .collect();
            assert_eq!(positions, [(id, "main", 10)]);
            let current: Vec<_> = state
                .records
                .devices
                .values()
                .map(|seen| seen.current_world.as_ref().map(|world| world.id))
                .collect();
            assert_eq!(current, [Some(id)]);
        }
    }

    /// The journal file `name` in `dir`, with `events` events of `alpha/aria`.
    fn file_journal(dir: &Path, name: &str, events: u64) -> Arc<dyn Journal> {
        let journal = FileJournal::open(&dir.join(name)).unwrap();
        for _ in 0..events {
            journal.append(&line("one")).unwrap();
        }
        Arc::new(journal)
    }

    #[tokio::test]
    async fn a_restore_during_an_upload_is_refused() {
        let server = Waiting::new();
        let source = server.source(3);
        let mut requests = restore_of(&source).await;
        let header = requests.next().await.unwrap();
        let (go_on, gate) = tokio::sync::oneshot::channel::<()>();
        let rest = gate.map(|_| requests).flatten_stream();
        let upload = Box::pin(futures::stream::iter([header]).chain(rest));
        let mut first = Box::pin(server.restore(upload));
        assert!(futures::poll!(&mut first).is_pending());
        let (code, text) = server.restore(restore_of(&source).await).await.unwrap_err();
        assert_eq!(code, ErrorCode::Aborted);
        assert_eq!(text, "another restore of the journal runs");
        go_on.send(()).unwrap();
        assert_eq!(first.await, Ok(3));
    }

    /// Starts a restore of a backup with `events` events. After the swap and before the release, a
    /// second restore gets `code` and `text`, and the first one goes on.
    async fn a_second_restore_before_the_release(events: u64, code: ErrorCode, text: &str) {
        let server = Waiting::new();
        let source = server.source(events);
        let again = restore_of(&source).await;
        let mut first = Box::pin(server.restore(restore_of(&source).await));
        // One poll replaces the journal, and the call then waits for the session of the world.
        assert!(futures::poll!(&mut first).is_pending());
        assert_eq!(server.portal.journal().journal_id(), source.journal_id());
        let second = server.restore(again).now_or_never();
        assert_eq!(second, Some(Err((code, text.to_owned()))));
        assert_eq!(first.await, Ok(events));
    }

    #[tokio::test]
    async fn a_restore_before_the_release_is_refused() {
        let busy = "another restore of the journal runs";
        a_second_restore_before_the_release(0, ErrorCode::Aborted, busy).await;
        let holds = "the journal holds events";
        a_second_restore_before_the_release(3, ErrorCode::FailedPrecondition, holds).await;
    }

    #[tokio::test]
    async fn a_restore_after_the_release_is_refused() {
        let server = Waiting::new();
        let source = server.source(0);
        assert_eq!(server.restore(restore_of(&source).await).await, Ok(0));
        let (code, text) = server.restore(restore_of(&source).await).await.unwrap_err();
        assert_eq!(code, ErrorCode::FailedPrecondition);
        assert!(text.contains("--wait-for-restore"), "{text}");
    }

    #[tokio::test]
    async fn a_restore_after_a_client_that_left() {
        let server = Waiting::new();
        let source = server.source(3);
        let header = restore_of(&source).await.next().await.unwrap();
        let upload = futures::stream::iter([header]).chain(futures::stream::pending());
        let mut first = Box::pin(server.restore(Box::pin(upload)));
        assert!(futures::poll!(&mut first).is_pending());
        drop(first);
        assert_eq!(server.restore(restore_of(&source).await).await, Ok(3));
    }

    #[tokio::test]
    async fn a_report_waits_for_the_new_ids() {
        let server = Waiting::new();
        let source = server.source(60);
        let id = source.world_id(&aria()).unwrap();
        let mut restore = Box::pin(server.restore(restore_of(&source).await));
        // One poll replaces the journal. The list of the worlds still has the old id.
        assert!(futures::poll!(&mut restore).is_pending());
        assert_ne!(server.portal.ids().get(&aria()), Some(id));
        let (restored, ()) = tokio::join!(restore, server.report(source.as_ref()));
        assert_eq!(restored, Ok(60));
        server.holds_the_report(id);
    }

    #[tokio::test]
    async fn a_report_waits_after_the_caller_left() {
        let server = Waiting::new();
        let source = server.source(60);
        let id = source.world_id(&aria()).unwrap();
        let mut restore = Box::pin(server.restore(restore_of(&source).await));
        assert!(futures::poll!(&mut restore).is_pending());
        drop(restore);
        assert_ne!(server.portal.ids().get(&aria()), Some(id));
        tokio::time::timeout(BOUND, server.report(source.as_ref()))
            .await
            .expect("the server takes the report");
        server.holds_the_report(id);
    }

    #[tokio::test]
    async fn an_add_whose_caller_leaves_marks_its_span_with_the_id() {
        let logs = Logs::default();
        let _here = tracing::dispatcher::set_default(&logs.dispatch());
        // The directory holds the game of the new world.
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("games")).unwrap();
        let game = "extends = \"tinymux\"\nhost = \"localhost\"\nport = 4201\n";
        std::fs::write(dir.path().join("games/alpha.toml"), game).unwrap();
        let journal: Arc<dyn Journal> = Arc::new(MemoryJournal::new(16).unwrap());
        let portal = Portal::start(Arc::clone(&journal), Vec::new(), Vec::new());
        let api = api_over(portal.clone(), Some(dir.path()));
        let bryn: WorldName = "alpha/bryn".parse().unwrap();
        let add = proto::AddWorldRequest {
            world: bryn.to_string(),
            ..Default::default()
        };
        let body = Bytes::from(add.encode_to_vec());
        let view = proto::AddWorldRequest::decode_view(&body).unwrap();
        let request = ServiceRequest::from_parts(&view, &body);
        // The call has the span that the router gives a call of `AddWorld`.
        let ctx = RequestContext::default().with_spec(Some(proto::WORLD_SERVICE_ADD_WORLD_SPEC));
        // One poll starts the add. No other task runs during it, so the store adds no world,
        // and the call waits.
        let call = proto::WorldService::add_world(&api, ctx, request);
        let mut call = Box::pin(call);
        assert!(futures::poll!(&mut call).is_pending());
        assert!(portal.state(&bryn).is_err());
        drop(call);
        let call = "WorldService/AddWorld";
        let ended = async {
            while portal.state(&bryn).is_err() || lines_of_call(&logs, call).is_empty() {
                tokio::task::yield_now().await;
            }
        };
        tokio::time::timeout(BOUND, ended)
            .await
            .expect("the world is listed, and the span of the call ended");
        let id = journal.world_id(&bryn).unwrap();
        assert_eq!(portal.ids().get(&bryn), Some(id));
        let (id, span) = (id.to_string(), span_of_call(&logs, call));
        assert_eq!(id.len(), 26);
        assert!(span.contains(&format!("mu.world.id={id}")), "{span}");
    }

    #[tokio::test]
    async fn a_password_call_whose_caller_leaves_marks_its_span_with_the_id() {
        let logs = Logs::default();
        let _here = tracing::dispatcher::set_default(&logs.dispatch());
        // The directory holds the game at the start of the store. The character file comes
        // after it, so the apply lists the world.
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("characters/alpha")).unwrap();
        std::fs::create_dir(dir.path().join("games")).unwrap();
        let game = "extends = \"tinymux\"\nhost = \"localhost\"\nport = 4201\n";
        std::fs::write(dir.path().join("games/alpha.toml"), game).unwrap();
        let journal: Arc<dyn Journal> = Arc::new(MemoryJournal::new(16).unwrap());
        let portal = Portal::start(Arc::clone(&journal), Vec::new(), Vec::new());
        let api = api_over(portal.clone(), Some(dir.path()));
        let login = "[login]\nname = \"Aria\"\nsecret = \"env:UNUSED\"\n";
        std::fs::write(dir.path().join("characters/alpha/aria.toml"), login).unwrap();
        api.store
            .apply(portal.clone(), Arc::clone(&api.recipe))
            .await;
        let id = portal.ids().get(&aria()).expect("the world is listed");
        // The test holds the lock of the store, so the read of the call waits.
        let held = api.store.held().await;
        let read = proto::GetSecretStoreRequest {
            scope: Some(OwnedStoreScope::WorldId(id.to_string())),
            ..Default::default()
        };
        let body = Bytes::from(read.encode_to_vec());
        let view = proto::GetSecretStoreRequest::decode_view(&body).unwrap();
        let request = ServiceRequest::from_parts(&view, &body);
        // The call has the span that the router gives a call of `GetSecretStore`.
        let spec = proto::SECRET_SERVICE_GET_SECRET_STORE_SPEC;
        let ctx = RequestContext::default().with_spec(Some(spec));
        // One poll takes the call to its wait for the lock of the store.
        let call = proto::SecretService::get_secret_store(&api, ctx, request);
        let mut call = Box::pin(call);
        assert!(futures::poll!(&mut call).is_pending());
        drop(call);
        let span = span_of_call(&logs, "SecretService/GetSecretStore");
        assert!(span.contains(&format!("mu.world.id={id}")), "{span}");
        drop(held);
    }

    #[tokio::test]
    async fn an_add_after_a_rename_of_its_name_marks_its_span_with_the_new_id() {
        let logs = Logs::default();
        let _here = tracing::dispatcher::set_default(&logs.dispatch());
        // The directory holds the game at the start of the store. The character file comes
        // after it, so the apply lists the world.
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("characters/alpha")).unwrap();
        std::fs::create_dir(dir.path().join("games")).unwrap();
        let game = "extends = \"tinymux\"\nhost = \"localhost\"\nport = 4201\n";
        std::fs::write(dir.path().join("games/alpha.toml"), game).unwrap();
        let journal: Arc<dyn Journal> = Arc::new(MemoryJournal::new(16).unwrap());
        let portal = Portal::start(Arc::clone(&journal), Vec::new(), Vec::new());
        let api = api_over(portal.clone(), Some(dir.path()));
        std::fs::write(dir.path().join("characters/alpha/aria.toml"), "").unwrap();
        let recipe = || Arc::clone(&api.recipe);
        api.store.apply(portal.clone(), recipe()).await;
        let bryn: WorldName = "alpha/bryn".parse().unwrap();
        let old = portal.ids().get(&aria()).expect("the world is listed");
        let add = proto::AddWorldRequest {
            world: aria().to_string(),
            ..Default::default()
        };
        let body = Bytes::from(add.encode_to_vec());
        let view = proto::AddWorldRequest::decode_view(&body).unwrap();
        let request = ServiceRequest::from_parts(&view, &body);
        let ctx = RequestContext::default().with_spec(Some(proto::WORLD_SERVICE_ADD_WORLD_SPEC));
        // One poll starts the task of the add. No other task runs during it, so the add has
        // not asked for the lock of the store, and its name is the name of a listed world.
        let call = proto::WorldService::add_world(&api, ctx, request);
        let mut call = Box::pin(call);
        assert!(futures::poll!(&mut call).is_pending());
        // The rename asks for the lock first, and the add waits for it.
        let secrets = Arc::clone(&api.secrets);
        let world = (old, aria(), bryn.clone());
        let renamed = api
            .store
            .rename_world(portal.clone(), recipe(), secrets, world, false, || {})
            .await
            .unwrap();
        assert_eq!(renamed.id, Some(old));
        // The add ran after the rename: an add before it finds the world and fails.
        call.await.unwrap();
        assert_eq!(portal.ids().get(&bryn), Some(old));
        let new = portal.ids().get(&aria()).expect("the add listed the world");
        assert_ne!(new, old);
        let span = span_of_call(&logs, "WorldService/AddWorld");
        assert!(
            span.contains(&format!("mu.world.id={new}")),
            "no {new}: {span}"
        );
        assert!(!span.contains(&old.to_string()), "{old}: {span}");
    }

    #[tokio::test]
    async fn a_password_call_for_an_id_that_the_name_no_longer_has() {
        // The directory holds the game at the start of the store. The character file comes
        // after it, so the apply lists the world.
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir_all(dir.path().join("characters/alpha")).unwrap();
        std::fs::create_dir(dir.path().join("games")).unwrap();
        let game = "extends = \"tinymux\"\nhost = \"localhost\"\nport = 4201\n";
        std::fs::write(dir.path().join("games/alpha.toml"), game).unwrap();
        let journal: Arc<dyn Journal> = Arc::new(MemoryJournal::new(16).unwrap());
        let portal = Portal::start(Arc::clone(&journal), Vec::new(), Vec::new());
        let api = api_over(portal.clone(), Some(dir.path()));
        let login = "[login]\nname = \"Aria\"\nsecret = \"env:UNUSED\"\n";
        std::fs::write(dir.path().join("characters/alpha/aria.toml"), login).unwrap();
        api.store
            .apply(portal.clone(), Arc::clone(&api.recipe))
            .await;
        let id = portal.ids().get(&aria()).expect("the world is listed");
        let other: Ulid = "01JG3ZK0A1B2C3D4E5F6G7H8J9".parse().unwrap();
        assert_ne!(id, other);
        let error = api.login_of(&aria(), other).await.unwrap_err();
        assert_eq!(
            (error.code, error.message.as_deref()),
            (ErrorCode::NotFound, Some("unknown world \"alpha/aria\""))
        );
        // The same read gives the world for the id that the name has.
        let (world, login) = api.login_of(&aria(), id).await.unwrap();
        assert_eq!((world.name, login.name()), (aria(), "Aria"));
    }
}
