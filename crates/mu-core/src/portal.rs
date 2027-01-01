//! The `Portal`: the handle of the engine that the API holds.

use std::collections::BTreeSet;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use mu_config::line_style::StyleRules;
use tokio::sync::{mpsc, oneshot, watch};

use crate::Metadata;
use crate::command::{Command, Envelope};
use crate::connection::{Immediate, LoginMoment};
use crate::error::PortalError;
use crate::event::Seq;
use crate::framer::{LineFramer, NewFramer};
use crate::hold::{Hold, NoTurn, Owed, RestoreTurn};
use crate::journal::{Journal, RETRY, StreamError, Subscription};
use crate::judge::{StreamObserver, judge_older};
use crate::player_names::NameSettings;
use crate::registry::{Entry, Registry, Router};
use crate::rules::IcSettings;
use crate::script::{Handler, Hook, Note};
use crate::secret::{Secret, SecretSource};
use crate::session::{self, Reply, Request, SessionParts, Settings, WorldState, WorldStatus};
use crate::transport::Transport;
use crate::world::{ImagesMode, LineBreak, Quote, ResolvedWorld};
use crate::world_ids::{IdCell, Refreshed, WorldIds};
use crate::world_name::WorldName;

/// One world with the source of its password, its transport and its scripts.
pub struct WorldSetup {
    world: ResolvedWorld,
    secret: Option<SecretSource>,
    transport: Option<Arc<dyn Transport>>,
    framer: NewFramer,
    login_moment: Arc<dyn LoginMoment>,
    hooks: Vec<Arc<dyn Hook>>,
    notes: Vec<Note>,
    handlers: Vec<Arc<dyn Handler>>,
    /// The cell of the id of the world, if the maker of the setup asked for it.
    id: Option<Arc<IdCell>>,
}

impl WorldSetup {
    /// A world with the [`LineFramer`], the login at the connect, no hook and no handler. Every
    /// connect uses the same `password`.
    #[must_use]
    pub fn new(
        world: ResolvedWorld,
        password: Option<Secret>,
        transport: Arc<dyn Transport>,
    ) -> Self {
        Self::with(world, password.map(SecretSource::Fixed), Some(transport))
    }

    fn with(
        world: ResolvedWorld,
        secret: Option<SecretSource>,
        transport: Option<Arc<dyn Transport>>,
    ) -> Self {
        Self {
            world,
            secret,
            transport,
            framer: Arc::new(|| Box::new(LineFramer::new())),
            login_moment: Arc::new(Immediate),
            hooks: Vec::new(),
            notes: Vec::new(),
            handlers: Vec::new(),
            id: None,
        }
    }

    /// Reads the password from `source` at each connect, instead of the password of
    /// [`WorldSetup::new`].
    #[must_use]
    pub fn with_secret_source(mut self, source: SecretSource) -> Self {
        self.secret = Some(source);
        self
    }

    /// Sends the login at the moment that `moment` gives, instead of at the connect.
    #[must_use]
    pub fn with_login_moment(mut self, moment: Arc<dyn LoginMoment>) -> Self {
        self.login_moment = moment;
        self
    }

    /// A world with no transport and no password, for an engine with no connection to a game.
    /// It stays disconnected, and a connect of it fails with [`PortalError::NoTransport`].
    #[must_use]
    pub fn without_transport(world: ResolvedWorld) -> Self {
        Self::with(world, None, None)
    }

    /// Uses `framer` for each new connection instead of the [`LineFramer`].
    #[must_use]
    pub fn with_framer(mut self, framer: NewFramer) -> Self {
        self.framer = framer;
        self
    }

    /// Adds a hook after the hooks already there.
    #[must_use]
    pub fn with_hook(mut self, hook: Arc<dyn Hook>) -> Self {
        self.hooks.push(hook);
        self
    }

    /// Adds the notes of the load of the hooks. The session records them when it gets the
    /// world.
    #[must_use]
    pub fn with_notes(mut self, notes: Vec<Note>) -> Self {
        self.notes.extend(notes);
        self
    }

    /// Adds a handler of the events of this world.
    #[must_use]
    pub fn with_handler(mut self, handler: Arc<dyn Handler>) -> Self {
        self.handlers.push(handler);
        self
    }

    /// Gives the world the cell `id`, which [`WorldIds::cell`] gave for its name. The scripts
    /// of the setup read the same cell. With no cell, or with the cell of another name, the
    /// engine asks for one.
    #[must_use]
    pub fn with_id(mut self, id: Arc<IdCell>) -> Self {
        if *id.world() == self.world.name {
            self.id = Some(id);
        } else {
            tracing::error!(mu.world.name = %self.world.name, "a setup got the id cell of {}", id.world());
        }
        self
    }

    /// The name of the world, the cell of its id if the setup has one, and the settings that
    /// its session takes at a start and at a replace.
    fn into_settings(self) -> (WorldName, Option<Arc<IdCell>>, Settings) {
        let world = Arc::new(self.world.clone());
        let login = self.world.login_name();
        let names = NameSettings {
            names: self.world.names,
            match_kib: self.world.match_kib,
            login,
        };
        let settings = Settings {
            world,
            login: self.world.login,
            secret: self.secret,
            transport: self.transport,
            framer: self.framer,
            login_moment: self.login_moment,
            keepalive: self.world.keepalive,
            anti_idle: self.world.anti_idle,
            line_break: self.world.line_break,
            quit_pattern: self.world.quit_pattern,
            reconnect: self.world.reconnect,
            hooks: self.hooks,
            notes: self.notes,
            rules: self.world.rules,
            match_kib: self.world.match_kib,
            names: Arc::new(names),
            images: self.world.images,
            handlers: self.handlers,
        };
        (self.world.name, self.id, settings)
    }
}

/// What a retire did with a world.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Retired {
    /// The world left the list.
    Left,
    /// The world is connected. It leaves the list when its connection ends.
    Stays,
}

/// The engine: one session task for each world, one journal and the server handlers.
#[derive(Clone)]
pub struct Portal {
    router: Router,
    journal: Arc<dyn Journal>,
    /// Gets each change of the streams of the older lines.
    observer: Arc<dyn StreamObserver>,
    stopped: Arc<AtomicBool>,
    /// Holds the worlds while the server waits for a restore of its journal.
    held: Arc<Hold>,
    /// The last event that the server handlers handled. None with no server handlers.
    handled: Option<watch::Receiver<Seq>>,
    /// The worlds that connect at the start, in the order of the names.
    at_start: Arc<Vec<WorldName>>,
    /// The worlds that the server still connects by itself.
    owed: Arc<Owed>,
}

impl Portal {
    /// Starts a task for each world and one for the server handlers. No world connects yet. A
    /// world whose id the journal cannot store is not listed, and the log holds one error that
    /// names it.
    ///
    /// Must run inside a tokio runtime.
    #[must_use]
    pub fn start(
        journal: Arc<dyn Journal>,
        worlds: Vec<WorldSetup>,
        server_handlers: Vec<Arc<dyn Handler>>,
    ) -> Self {
        let ids = Arc::new(WorldIds::new(journal));
        Self::start_with_ids(ids, worlds, server_handlers, Arc::new(()), false)
    }

    /// Starts as [`Portal::start`] does, with a hold: until [`Portal::release`], each connect
    /// fails with [`PortalError::WaitsForRestore`], and no session records an event. A session
    /// keeps the notes of its loads, and records them at the release.
    ///
    /// Must run inside a tokio runtime.
    #[must_use]
    pub fn start_held(
        journal: Arc<dyn Journal>,
        worlds: Vec<WorldSetup>,
        server_handlers: Vec<Arc<dyn Handler>>,
    ) -> Self {
        let ids = Arc::new(WorldIds::new(journal));
        Self::start_with_ids(ids, worlds, server_handlers, Arc::new(()), true)
    }

    /// Starts as [`Portal::start`] does, or with `held` as [`Portal::start_held`] does, with
    /// the journal and the cells of `ids`. `observer` gets each change of the streams of the older
    /// lines.
    ///
    /// Must run inside a tokio runtime.
    #[must_use]
    pub fn start_with_ids(
        ids: Arc<WorldIds>,
        worlds: Vec<WorldSetup>,
        server_handlers: Vec<Arc<dyn Handler>>,
        observer: Arc<dyn StreamObserver>,
        held: bool,
    ) -> Self {
        let journal = Arc::clone(ids.journal());
        let mut at_start: Vec<WorldName> = worlds
            .iter()
            .filter(|setup| setup.world.autoconnect)
            .map(|setup| setup.world.name.clone())
            .collect();
        at_start.sort();
        let mut portal = Self {
            router: Arc::new(Registry::new(ids)),
            journal,
            observer,
            stopped: Arc::new(AtomicBool::new(false)),
            held: Arc::new(Hold::new(held)),
            handled: None,
            at_start: Arc::default(),
            owed: Arc::default(),
        };
        {
            // No session reads the registry before it holds each world.
            let mut entries = portal.router.write();
            for setup in worlds {
                let (world, id, settings) = setup.into_settings();
                let id = match id.map_or_else(|| portal.router.ids.cell(&world), Ok) {
                    Ok(id) => id,
                    Err(error) => {
                        tracing::error!(mu.world.name = %world, "the world is not listed, because it has no id: {error}");
                        continue;
                    }
                };
                portal.router.ids.put(&world, Arc::clone(&id));
                let entry = portal.spawn(world.clone(), id, settings);
                entries.insert(world, entry);
            }
            // A world that is not listed does not connect.
            at_start.retain(|world| entries.contains_key(world));
        }
        portal.owed.add(at_start.iter().cloned());
        portal.at_start = Arc::new(at_start);
        if !server_handlers.is_empty() {
            // The subscription starts here, so the handlers see each event after the start.
            let last = portal.journal.last();
            let next = last.next();
            // A journal that fails to open now makes the task open again at once, and wait only if
            // that open fails too.
            let first = match Subscription::open(&portal.journal, next) {
                Ok(subscription) => Some(Some(subscription)),
                Err(PortalError::Journal(_)) => Some(None),
                Err(error) => {
                    tracing::error!("the server handlers cannot subscribe at the start: {error}");
                    None
                }
            };
            portal.handled = first.map(|first| {
                let (progress, handled) = watch::channel(last);
                tokio::spawn(run_server_handlers(
                    Arc::clone(&portal.journal),
                    first,
                    next,
                    Arc::clone(&portal.router),
                    server_handlers,
                    progress,
                ));
                handled
            });
        }
        portal
    }

    /// Starts the session of `world`, and gives its entry of the registry.
    fn spawn(&self, world: WorldName, id: Arc<IdCell>, settings: Settings) -> Entry {
        let (requests, queue) = mpsc::unbounded_channel();
        let (state, status) = watch::channel(WorldStatus::of(WorldState::Disconnected));
        let (publish, published) = watch::channel(settings.published());
        tokio::spawn(session::run(
            SessionParts {
                world,
                id,
                journal: Arc::clone(&self.journal),
                observer: Arc::clone(&self.observer),
                router: Arc::clone(&self.router),
                state,
                published: publish,
                requests: queue,
                stopped: Arc::clone(&self.stopped),
                held: Arc::clone(&self.held),
            },
            settings,
        ));
        Entry {
            requests,
            status,
            published,
            retired: false,
        }
    }

    /// Adds the world of `setup`. A new world with `autoconnect` connects, as the server. A
    /// world that is already listed takes the setup as [`Portal::replace`] does.
    ///
    /// Must run inside a tokio runtime.
    ///
    /// # Errors
    ///
    /// [`PortalError::Journal`] for a new world whose id the journal cannot store. The world is
    /// then not listed. Else the error of a connect that the new world refuses, as
    /// [`Portal::connect_as_server`] gives it. That world is listed all the same.
    pub async fn add(&self, setup: WorldSetup) -> Result<(), PortalError> {
        let autoconnect = setup.world.autoconnect;
        let (world, id, settings) = setup.into_settings();
        // A listed world has its cell, so only a new world asks the journal.
        let id = match id {
            Some(id) => id,
            None => self
                .router
                .ids
                .cell(&world)
                .map_err(|error| PortalError::Journal(error.cause()))?,
        };
        {
            let mut entries = self.router.write();
            if let Some(entry) = entries.get_mut(&world) {
                entry.take(settings);
                return Ok(());
            }
            // A world that left the list since the maker of the setup asked for the cell lost
            // it, so the scripts of the setup and the engine share this one again.
            self.router.ids.put(&world, Arc::clone(&id));
            let entry = self.spawn(world.clone(), id, settings);
            entries.insert(world.clone(), entry);
        }
        self.router.changed();
        if autoconnect {
            self.connect_as_server(&world).await?;
        }
        Ok(())
    }

    /// Gives the world of `setup` its new settings. An open connection takes at once each
    /// setting that it can, and the next connect takes the rest. A retire of the world ends.
    ///
    /// # Errors
    ///
    /// [`PortalError::UnknownWorld`] for a world that is not listed.
    pub fn replace(&self, setup: WorldSetup) -> Result<(), PortalError> {
        let (world, _, settings) = setup.into_settings();
        let mut entries = self.router.write();
        let entry = entries
            .get_mut(&world)
            .ok_or_else(|| PortalError::UnknownWorld(world.clone()))?;
        entry.take(settings);
        Ok(())
    }

    /// Whether the session of `world` holds the settings of the last [`Self::replace`] for its next
    /// connect, because it has a connection or a connect. The answer does not say if one of them
    /// differs. The session answers after it took the settings, so a connect that starts in the
    /// meantime counts. A world that is not listed holds none.
    pub async fn settings_wait(&self, world: &WorldName) -> bool {
        let Some(sender) = self.router.sender(world) else {
            return false;
        };
        let (reply, answer) = oneshot::channel();
        // A session that left drops the request.
        sender.send(Request::Waits(reply)).is_ok() && answer.await == Ok(true)
    }

    /// Waits until the lines of each world in the journal have the streams of its line rules in use.
    /// Then it gives each line of a world that is not in the configuration the stream `main`, apart
    /// from the replies. Call it after each change of the list or of the settings of the worlds, and
    /// before a client reads. Gives each world for which the pass failed, with the cause.
    pub async fn settle_streams(&self) -> Vec<(WorldName, String)> {
        let asked: Vec<_> = self
            .router
            .read()
            .iter()
            .map(|(world, entry)| {
                let (reply, answer) = oneshot::channel();
                let left = entry.retired;
                // A session that left drops the request.
                let _ = entry.requests.send(Request::Streams { left, reply });
                (world.clone(), answer)
            })
            .collect();
        let mut failed = Vec::new();
        for (world, answer) in asked {
            if let Ok(Err(cause)) = answer.await {
                failed.push((world, cause));
            }
        }
        failed.extend(self.clear_streams().await);
        failed
    }

    /// Gives each line of a world that is not listed the stream `main`, apart from the replies.
    async fn clear_streams(&self) -> Vec<(WorldName, String)> {
        let worlds = match self.journal.worlds() {
            Ok(worlds) => worlds,
            Err(error) => {
                tracing::error!("the journal cannot read its worlds: {}", error.cause());
                return Vec::new();
            }
        };
        let mut failed = Vec::new();
        for (id, world) in worlds {
            if self.router.read().contains_key(&world) {
                continue;
            }
            let cleared = match self.journal.stream_rules(&world) {
                Ok(None) => continue,
                Ok(Some(_)) => judge_older(&self.journal, &self.observer, (&world, id), None)
                    .await
                    .map(drop),
                Err(error) => Err(error.cause()),
            };
            if let Err(cause) = cleared {
                tracing::error!(
                    mu.world.name = %world,
                    "the pass over the older lines failed, so they keep the streams that they have: {cause}",
                );
                failed.push((world, cause));
            }
        }
        failed
    }

    /// Gives `world` new hooks. Its session uses them from its next line on, with an open
    /// connection too. With no hooks, the session keeps the ones that it has. The session
    /// records `notes`. If `applied` is set and the hooks are some, the session then records the
    /// system line [`SCRIPTS_APPLIED`](crate::SCRIPTS_APPLIED).
    ///
    /// # Errors
    ///
    /// [`PortalError::UnknownWorld`] for a world that is not listed.
    pub fn set_hooks(
        &self,
        world: &WorldName,
        hooks: Option<Vec<Arc<dyn Hook>>>,
        notes: Vec<Note>,
        applied: bool,
    ) -> Result<(), PortalError> {
        let entries = self.router.read();
        let entry = entries
            .get(world)
            .ok_or_else(|| PortalError::UnknownWorld(world.clone()))?;
        entry.hooks(hooks, notes, applied);
        Ok(())
    }

    /// Retires `world`: a world that is not logged in leaves the list at once and stops its
    /// connect, its wait or its attempt. A logged-in one stays until its connection ends, does not reconnect,
    /// and then leaves.
    ///
    /// # Errors
    ///
    /// [`PortalError::UnknownWorld`] for a world that is not listed, or
    /// [`PortalError::Stopped`].
    pub async fn retire(&self, world: &WorldName) -> Result<Retired, PortalError> {
        let (reply, answer) = oneshot::channel();
        {
            let mut entries = self.router.write();
            let entry = entries
                .get_mut(world)
                .ok_or_else(|| PortalError::UnknownWorld(world.clone()))?;
            entry
                .requests
                .send(Request::Retire(reply))
                .map_err(|_| PortalError::Stopped)?;
            entry.retired = true;
        }
        // A session that left before it read the request drops the reply.
        Ok(match answer.await {
            Ok(true) => Retired::Stays,
            Ok(false) | Err(_) => Retired::Left,
        })
    }

    /// The number of changes of the list of the worlds since the start: an added world, a
    /// removed one, and a new line break or a new [`NameSettings`] of a session.
    #[must_use]
    pub fn list_changes(&self) -> watch::Receiver<u64> {
        self.router.changes()
    }

    /// The line break that the session of `world` uses, or none for a world that has none or
    /// is not listed.
    #[must_use]
    pub fn line_break(&self, world: &WorldName) -> Option<LineBreak> {
        self.router
            .read()
            .get(world)
            .and_then(|entry| entry.published.borrow().line_break.clone())
    }

    /// What the session of `world` says about names, or none for a world that is not listed.
    #[must_use]
    pub fn names(&self, world: &WorldName) -> Option<Arc<NameSettings>> {
        self.router
            .read()
            .get(world)
            .map(|entry| Arc::clone(&entry.published.borrow().names))
    }

    /// Whether the session of `world` gives the pictures of its lines, or none for a world that
    /// is not listed.
    #[must_use]
    pub fn images(&self, world: &WorldName) -> Option<ImagesMode> {
        self.router
            .read()
            .get(world)
            .map(|entry| entry.published.borrow().images)
    }

    /// The quote values that the session of `world` holds, or none for a world that is not
    /// listed.
    #[must_use]
    pub fn quote(&self, world: &WorldName) -> Option<Quote> {
        self.router
            .read()
            .get(world)
            .map(|entry| entry.published.borrow().ic.quote.clone())
    }

    /// The line rules of the session of `world` that decide the styles of its lines, or none for a
    /// world that is not listed.
    #[must_use]
    pub fn line_styles(&self, world: &WorldName) -> Option<StyleRules> {
        self.router
            .read()
            .get(world)
            .map(|entry| entry.published.borrow().line_styles.clone())
    }

    /// What says in the session of `world` which lines are IC lines, or none for a world that is
    /// not listed.
    #[must_use]
    pub fn ic_settings(&self, world: &WorldName) -> Option<IcSettings> {
        self.router
            .read()
            .get(world)
            .map(|entry| entry.published.borrow().ic.clone())
    }

    /// The journal of the server.
    #[must_use]
    pub fn journal(&self) -> &Arc<dyn Journal> {
        &self.journal
    }

    /// The id of each listed world.
    #[must_use]
    pub fn ids(&self) -> &Arc<WorldIds> {
        &self.router.ids
    }

    /// Reads the id of each listed world from the journal again, after a restore. The session of
    /// each world whose id changed has recorded the gauge of its state under the new id when the
    /// call ends. Each call counts one change of the list, so a client reads the list again.
    pub async fn refresh_ids(&self) -> Refreshed {
        let refreshed = self.router.ids.refresh();
        for world in &refreshed.changed {
            let Some(sender) = self.router.sender(world) else {
                continue;
            };
            let (reply, answer) = oneshot::channel();
            // A session that left drops the request.
            if sender.send(Request::NewId(reply)).is_ok() {
                let _ = answer.await;
            }
        }
        self.router.changed();
        refreshed
    }

    /// Each world with its status, in the order of the names.
    #[must_use]
    pub fn worlds(&self) -> Vec<(WorldName, WorldStatus)> {
        self.router
            .read()
            .iter()
            .map(|(world, entry)| (world.clone(), *entry.status.borrow()))
            .collect()
    }

    /// Each world with its id and its status, in the order of the names. The three belong
    /// together: an add and a removal change the list and the id under the lock of this read.
    #[must_use]
    pub fn listed(&self) -> Vec<(WorldName, Option<ulid::Ulid>, WorldStatus)> {
        self.router
            .read()
            .iter()
            .map(|(world, entry)| {
                (
                    world.clone(),
                    self.router.ids.get(world),
                    *entry.status.borrow(),
                )
            })
            .collect()
    }

    /// A receiver of the status of `world`.
    ///
    /// # Errors
    ///
    /// [`PortalError::UnknownWorld`] for a world that does not exist.
    pub fn state(&self, world: &WorldName) -> Result<watch::Receiver<WorldStatus>, PortalError> {
        self.router
            .read()
            .get(world)
            .map(|entry| entry.status.clone())
            .ok_or_else(|| PortalError::UnknownWorld(world.clone()))
    }

    /// The events from `from`, then each new event. See [`Subscription::open`].
    ///
    /// # Errors
    ///
    /// [`PortalError::PastEnd`] for a `from` past the next number, and
    /// [`PortalError::Journal`] when the journal fails.
    pub fn subscribe(&self, from: Seq) -> Result<Subscription, PortalError> {
        Subscription::open(&self.journal, from)
    }

    /// Runs one command and returns the sequence number of its event, if it made one.
    ///
    /// # Errors
    ///
    /// [`PortalError::UnknownWorld`], [`PortalError::NotConnected`],
    /// [`PortalError::NoTransport`], [`PortalError::NoSecret`], [`PortalError::LineBreak`], or
    /// [`PortalError::Stopped`].
    pub async fn submit(&self, envelope: Envelope) -> Result<Option<Seq>, PortalError> {
        let world = envelope.command.world().clone();
        if matches!(envelope.command, Command::Disconnect { .. }) {
            // The session can take it only after the password read of a connect.
            self.owed.remove(&world);
        }
        self.ask(&world, |reply| Request::command(envelope, Some(reply)))
            .await
    }

    /// Sends the request that `make` builds from the answer sender to `world`, and waits for the
    /// answer. A frame answers with no number.
    async fn ask(
        &self,
        world: &WorldName,
        make: impl FnOnce(oneshot::Sender<Reply>) -> Request,
    ) -> Reply {
        let unknown = || PortalError::UnknownWorld(world.clone());
        let sender = self.router.sender(world).ok_or_else(unknown)?;
        // A session that left drops each request that waits.
        let ended = || {
            if self.router.sender(world).is_some() {
                PortalError::Stopped
            } else {
                unknown()
            }
        };
        let (reply, answer) = oneshot::channel();
        sender.send(make(reply)).map_err(|_| ended())?;
        answer.await.map_err(|_| ended())?
    }

    /// Sends one line of the player to `world`. No number means a hook gagged the line.
    ///
    /// # Errors
    ///
    /// See [`Portal::submit`].
    pub async fn send(&self, world: &WorldName, text: &str) -> Result<Option<Seq>, PortalError> {
        self.submit(Envelope::player(Command::Send {
            world: world.clone(),
            text: text.to_owned(),
        }))
        .await
    }

    /// Records a text that the player typed in a client for `world`, and sends nothing to the
    /// game. The world can be disconnected. `metadata` names the persons of a text of a bound
    /// editor, as [`Metadata::typed_to`] gives it.
    ///
    /// # Errors
    ///
    /// See [`Portal::submit`].
    pub async fn record_typed(
        &self,
        world: &WorldName,
        text: &str,
        metadata: Metadata,
    ) -> Result<Option<Seq>, PortalError> {
        self.submit(Envelope::player(Command::Typed {
            world: world.clone(),
            text: text.to_owned(),
            metadata,
        }))
        .await
    }

    /// Connects `world`, as the player.
    ///
    /// # Errors
    ///
    /// See [`Portal::submit`].
    pub async fn connect(&self, world: &WorldName) -> Result<(), PortalError> {
        self.submit(Envelope::player(Command::Connect {
            world: world.clone(),
        }))
        .await
        .map(|_| ())
    }

    /// Disconnects `world`, as the player.
    ///
    /// # Errors
    ///
    /// See [`Portal::submit`].
    pub async fn disconnect(&self, world: &WorldName) -> Result<(), PortalError> {
        self.submit(Envelope::player(Command::Disconnect {
            world: world.clone(),
        }))
        .await
        .map(|_| ())
    }

    /// Asks the game of `world` for the list of its players. The reply is hidden. While a reply
    /// is pending, it sends nothing.
    ///
    /// # Errors
    ///
    /// [`PortalError::UnknownWorld`], [`PortalError::NotConnected`] for a world that is not
    /// connected, [`PortalError::NoPlayerList`] for a world with no `names.who`, and the errors
    /// of the journal.
    pub async fn refresh_player_names(&self, world: &WorldName) -> Result<(), PortalError> {
        self.submit(Envelope::player(Command::RefreshPlayerNames {
            world: world.clone(),
        }))
        .await
        .map(drop)
    }

    /// Stops the engine, as the server: disconnects every world, and from now on each
    /// connect fails with [`PortalError::Stopped`], from the API and from a handler alike.
    /// When it returns, no world is up.
    pub async fn stop(&self) {
        // The flag goes up first, so a connect that a session reads after it fails.
        self.stopped.store(true, Ordering::Release);
        self.to_every_world(|world, reply| {
            Request::command(Envelope::system(Command::Disconnect { world }), Some(reply))
        })
        .await;
    }

    /// Connects each world with `autoconnect`, as the server, all at once. Each world reads its
    /// secret before it connects, so one slow read holds back no other world.
    pub async fn connect_at_start(&self) {
        // The log holds a refusal.
        futures::future::join_all(
            self.at_start
                .iter()
                .map(|world| self.connect_as_server(world)),
        )
        .await;
    }

    /// The worlds that the server connects by itself, for example after its start or after a
    /// restore, and whose connect has no answer yet. A disconnect takes its world out. Such a
    /// world can still be [`WorldState::Disconnected`], so read this before the states. None while
    /// the server waits for a restore, and until each world told after the restore whether it has
    /// `autoconnect`.
    #[must_use]
    pub fn to_connect(&self) -> Option<BTreeSet<WorldName>> {
        if self.held.is_held() {
            return None;
        }
        self.owed.get()
    }

    /// Connects `world`, as the server. A connect that the world refuses goes to the log at
    /// `WARN`. If the read of the secret fails for a cause that can end by itself, the world then
    /// tries again with the waits of a reconnect. A connect that fails later records a disconnect
    /// event in its session. While the
    /// server waits for a restore, it skips the connect with no error: the release connects the
    /// world.
    ///
    /// # Errors
    ///
    /// The refusal of the connect, as the log has it.
    pub async fn connect_as_server(&self, world: &WorldName) -> Result<(), PortalError> {
        let _owed = self.owed.during(world);
        let connected = self
            .ask(world, |reply| {
                let command = Command::Connect {
                    world: world.clone(),
                };
                Request::command(Envelope::system(command), Some(reply))
            })
            .await;
        if let Err(PortalError::WaitsForRestore) = connected {
            return Ok(());
        }
        if let Err(error) = &connected {
            let id = self.router.ids.get(world).map(tracing::field::display);
            tracing::warn!(mu.world.name = %world, mu.world.id = id, "the connect by the server failed: {error}");
        }
        connected.map(|_| ())
    }

    /// Whether the server waits for a restore of its journal.
    #[must_use]
    pub fn is_held(&self) -> bool {
        self.held.is_held()
    }

    /// Takes the turn of the one restore that can run. The caller gives it to
    /// [`Portal::release`]. If it drops the turn, the server waits again.
    ///
    /// # Errors
    ///
    /// [`NoTurn`] when the server does not wait for a restore, or another restore has the turn.
    pub fn take_restore(&self) -> Result<RestoreTurn, NoTurn> {
        self.held.take()
    }

    /// Ends the hold of [`Portal::start_held`] at the call, after the restore that has `turn`. In
    /// the future that it gives, each session gives the older lines the streams of its rules and
    /// records the notes that it kept. Each world with `autoconnect` then connects, as the server.
    pub fn release(&self, turn: RestoreTurn) -> impl Future<Output = ()> + Send + use<> {
        // Before the end of the hold, so `to_connect` sees no time between the two.
        self.owed.find();
        turn.release();
        let portal = self.clone();
        async move { portal.connect_released().await }
    }

    /// The part of [`Portal::release`] after the end of the hold.
    async fn connect_released(&self) {
        let worlds: Vec<WorldName> = self.router.read().keys().cloned().collect();
        let mut autoconnect = Vec::new();
        for world in worlds {
            let Some(sender) = self.router.sender(&world) else {
                continue;
            };
            let (reply, answer) = oneshot::channel();
            // A session that left drops the request.
            if sender.send(Request::Release(reply)).is_ok() && answer.await == Ok(true) {
                autoconnect.push(world);
            }
        }
        self.owed.found(autoconnect.iter().cloned());
        // The log holds a refusal.
        futures::future::join_all(
            autoconnect
                .iter()
                .map(|world| self.connect_as_server(world)),
        )
        .await;
    }

    /// Waits until the engine has no work left: the server handlers handled each event, each
    /// world answered a frame, and the journal got no event meanwhile.
    ///
    /// Only tests call it. A game that ignores `IAC DO TIMING-MARK` makes it hang.
    ///
    /// # Errors
    ///
    /// [`PortalError::Stopped`] when a frame gets no answer or the server handlers end.
    pub async fn wait_idle(&self) -> Result<(), PortalError> {
        loop {
            let mark = self.journal.last();
            if let Some(handled) = &self.handled {
                handled
                    .clone()
                    .wait_for(|seq| *seq >= mark)
                    .await
                    .map_err(|_| PortalError::Stopped)?;
            }
            for result in self.to_every_world(|_, reply| Request::Frame(reply)).await {
                match result {
                    // The world left while the frame waited.
                    Ok(_) | Err(PortalError::UnknownWorld(_)) => {}
                    Err(error) => return Err(error),
                }
            }
            if self.journal.last() == mark {
                return Ok(());
            }
        }
    }

    /// Sends one request to each world, in the order of the names, and returns each result.
    async fn to_every_world(
        &self,
        make: fn(WorldName, oneshot::Sender<Reply>) -> Request,
    ) -> Vec<Reply> {
        let worlds: Vec<WorldName> = self.router.read().keys().cloned().collect();
        let mut results = Vec::with_capacity(worlds.len());
        for world in &worlds {
            results.push(self.ask(world, |reply| make(world.clone(), reply)).await);
        }
        results
    }
}

/// Runs the server handlers on each event of every world, from the next event on.
///
/// With no `first` subscription, it opens one. After a lag or a gap, it subscribes again from its
/// next number at once, and it starts at the oldest event that the journal holds. After a failed
/// open or read, it waits by [`RETRY`] and tries again, so a journal that keeps failing does not
/// make it spin.
async fn run_server_handlers(
    journal: Arc<dyn Journal>,
    first: Option<Subscription>,
    mut next: Seq,
    router: Router,
    handlers: Vec<Arc<dyn Handler>>,
    progress: watch::Sender<Seq>,
) {
    let mut subscription = first;
    let mut failures = 0_u32;
    let mut wait = None;
    loop {
        if let Some(wait) = wait.take() {
            tokio::time::sleep(wait).await;
        }
        if subscription.is_none() {
            match Subscription::open(&journal, next) {
                Ok(opened) => subscription = Some(opened),
                Err(PortalError::Journal(cause)) => {
                    failures = failures.saturating_add(1);
                    if failures == 1 {
                        tracing::warn!("the server handlers cannot open the journal: {cause}");
                    }
                    wait = Some(RETRY.wait(failures, 0));
                    continue;
                }
                // A subscribe past the end means that the journal restarted under the handlers.
                Err(error) => {
                    tracing::error!("the server handlers stop: {error}");
                    return;
                }
            }
        }
        let Some(current) = subscription.as_mut() else {
            continue;
        };
        match current.next().await {
            None => {
                // Only a restore ends the live stream of an open journal. The handlers go on
                // after the last event of the restore.
                let Some(last) = journal.restored_last() else {
                    tracing::error!("the journal closed, so the server handlers stop");
                    return;
                };
                tracing::info!("the server handlers go on after event {last} of a restore");
                next = last.next();
                progress.send_replace(last);
                subscription = None;
            }
            Some(Ok(event)) => {
                failures = 0;
                next = event.seq.next();
                session::run_handlers(&handlers, &router, &event);
                progress.send_replace(event.seq);
            }
            Some(Err(StreamError::Lagged(_))) => subscription = None,
            Some(Err(StreamError::Gap { expected, found })) => {
                // The new subscription starts at the oldest event that the journal holds.
                tracing::warn!(
                    "the journal dropped {} events before the server handlers read them",
                    found.0.saturating_sub(expected.0),
                );
                subscription = None;
            }
            Some(Err(StreamError::Journal(error))) => {
                subscription = None;
                failures = failures.saturating_add(1);
                if failures == 1 {
                    tracing::warn!(
                        "the server handlers cannot read the journal: {}",
                        error.cause()
                    );
                }
                wait = Some(RETRY.wait(failures, 0));
            }
        }
    }
}
