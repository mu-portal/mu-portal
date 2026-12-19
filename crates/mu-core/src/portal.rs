//! The `Portal`: the handle of the engine that the API holds.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use mu_config::PlayerName;
use tokio::sync::{mpsc, oneshot, watch};

use crate::command::{Command, Envelope};
use crate::connection::{Immediate, LoginMoment};
use crate::error::PortalError;
use crate::event::Seq;
use crate::framer::{LineFramer, NewFramer};
use crate::id::WorldId;
use crate::journal::{Journal, RETRY, StreamError, Subscription};
use crate::player_names::NameSettings;
use crate::registry::{Entry, Router};
use crate::rules::Exclude;
use crate::script::{Handler, Hook, Note};
use crate::secret::{Secret, SecretSource};
use crate::session::{self, Reply, Request, SessionParts, Settings, WorldState, WorldStatus};
use crate::transport::Transport;
use crate::world::{ImagesMode, LineBreak, Quote, ResolvedWorld};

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

    /// The id of the world, and the settings that its session takes at a start and at a
    /// replace.
    fn into_settings(self) -> (WorldId, Settings) {
        let world = Arc::new(self.world.clone());
        let names = NameSettings {
            names: self.world.names,
            match_kib: self.world.match_kib,
            login: self
                .world
                .login
                .as_ref()
                // A login line can need double quotes around a name with a space.
                .and_then(|login| PlayerName::new(login.name().trim().trim_matches('"'))),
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
            reconnect: self.world.reconnect,
            hooks: self.hooks,
            notes: self.notes,
            rules: self.world.rules,
            match_kib: self.world.match_kib,
            names: Arc::new(names),
            images: self.world.images,
            handlers: self.handlers,
        };
        (self.world.id, settings)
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
    stopped: Arc<AtomicBool>,
    /// Set while the server waits for a restore of its journal.
    held: Arc<AtomicBool>,
    /// The last event that the server handlers handled. None with no server handlers.
    handled: Option<watch::Receiver<Seq>>,
    /// The worlds that connect at the start, in the order of the ids.
    at_start: Arc<Vec<WorldId>>,
}

impl Portal {
    /// Starts a task for each world and one for the server handlers. No world connects yet.
    ///
    /// Must run inside a tokio runtime.
    #[must_use]
    pub fn start(
        journal: Arc<dyn Journal>,
        worlds: Vec<WorldSetup>,
        server_handlers: Vec<Arc<dyn Handler>>,
    ) -> Self {
        Self::start_with(journal, worlds, server_handlers, false)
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
        Self::start_with(journal, worlds, server_handlers, true)
    }

    fn start_with(
        journal: Arc<dyn Journal>,
        worlds: Vec<WorldSetup>,
        server_handlers: Vec<Arc<dyn Handler>>,
        held: bool,
    ) -> Self {
        let mut at_start: Vec<WorldId> = worlds
            .iter()
            .filter(|setup| setup.world.autoconnect)
            .map(|setup| setup.world.id.clone())
            .collect();
        at_start.sort();
        let mut portal = Self {
            router: Router::default(),
            journal,
            stopped: Arc::new(AtomicBool::new(false)),
            held: Arc::new(AtomicBool::new(held)),
            handled: None,
            at_start: Arc::new(at_start),
        };
        {
            // No session reads the registry before it holds each world.
            let mut entries = portal.router.write();
            for setup in worlds {
                let (world, settings) = setup.into_settings();
                let entry = portal.spawn(world.clone(), settings);
                entries.insert(world, entry);
            }
        }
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
    fn spawn(&self, world: WorldId, settings: Settings) -> Entry {
        let (requests, queue) = mpsc::unbounded_channel();
        let (state, status) = watch::channel(WorldStatus::of(WorldState::Disconnected));
        let (publish, published) = watch::channel(settings.published());
        tokio::spawn(session::run(
            SessionParts {
                world,
                journal: Arc::clone(&self.journal),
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
    /// The error of a connect that the new world refuses, as [`Portal::connect_as_server`]
    /// gives it. The world is listed all the same.
    pub async fn add(&self, setup: WorldSetup) -> Result<(), PortalError> {
        let autoconnect = setup.world.autoconnect;
        let (world, settings) = setup.into_settings();
        {
            let mut entries = self.router.write();
            if let Some(entry) = entries.get_mut(&world) {
                entry.take(settings);
                return Ok(());
            }
            let entry = self.spawn(world.clone(), settings);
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
        let (world, settings) = setup.into_settings();
        let mut entries = self.router.write();
        let entry = entries
            .get_mut(&world)
            .ok_or_else(|| PortalError::UnknownWorld(world.clone()))?;
        entry.take(settings);
        Ok(())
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
        world: &WorldId,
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
    /// connect or its wait. A logged-in one stays until its connection ends, does not reconnect,
    /// and then leaves.
    ///
    /// # Errors
    ///
    /// [`PortalError::UnknownWorld`] for a world that is not listed, or
    /// [`PortalError::Stopped`].
    pub async fn retire(&self, world: &WorldId) -> Result<Retired, PortalError> {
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
    pub fn line_break(&self, world: &WorldId) -> Option<LineBreak> {
        self.router
            .read()
            .get(world)
            .and_then(|entry| entry.published.borrow().line_break.clone())
    }

    /// What the session of `world` says about names, or none for a world that is not listed.
    #[must_use]
    pub fn names(&self, world: &WorldId) -> Option<Arc<NameSettings>> {
        self.router
            .read()
            .get(world)
            .map(|entry| Arc::clone(&entry.published.borrow().names))
    }

    /// Whether the session of `world` gives the pictures of its lines, or none for a world that
    /// is not listed.
    #[must_use]
    pub fn images(&self, world: &WorldId) -> Option<ImagesMode> {
        self.router
            .read()
            .get(world)
            .map(|entry| entry.published.borrow().images)
    }

    /// The quote values that the session of `world` holds, or none for a world that is not
    /// listed.
    #[must_use]
    pub fn quote(&self, world: &WorldId) -> Option<Quote> {
        self.router
            .read()
            .get(world)
            .map(|entry| entry.published.borrow().quote.clone())
    }

    /// The exclude patterns that the session of `world` holds and the count of KiB of a line
    /// that they see, or none for a world that is not listed.
    #[must_use]
    pub fn exclude(&self, world: &WorldId) -> Option<Exclude> {
        self.router.read().get(world).map(|entry| {
            let published = entry.published.borrow();
            Exclude {
                quote: published.quote.clone(),
                match_kib: published.names.match_kib,
            }
        })
    }

    /// The journal of the server.
    #[must_use]
    pub fn journal(&self) -> &Arc<dyn Journal> {
        &self.journal
    }

    /// Each world with its status, in the order of the ids.
    #[must_use]
    pub fn worlds(&self) -> Vec<(WorldId, WorldStatus)> {
        self.router
            .read()
            .iter()
            .map(|(id, entry)| (id.clone(), *entry.status.borrow()))
            .collect()
    }

    /// A receiver of the status of `world`.
    ///
    /// # Errors
    ///
    /// [`PortalError::UnknownWorld`] for a world that does not exist.
    pub fn state(&self, world: &WorldId) -> Result<watch::Receiver<WorldStatus>, PortalError> {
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
        self.ask(&world, |reply| Request::command(envelope, Some(reply)))
            .await
    }

    /// Sends the request that `make` builds from the answer sender to `world`, and waits for the
    /// answer. A frame answers with no number.
    async fn ask(
        &self,
        world: &WorldId,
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
    pub async fn send(&self, world: &WorldId, text: &str) -> Result<Option<Seq>, PortalError> {
        self.submit(Envelope::player(Command::Send {
            world: world.clone(),
            text: text.to_owned(),
        }))
        .await
    }

    /// Records a text that the player typed in a client for `world`, and sends nothing to the
    /// game. The world can be disconnected.
    ///
    /// # Errors
    ///
    /// See [`Portal::submit`].
    pub async fn record_typed(
        &self,
        world: &WorldId,
        text: &str,
    ) -> Result<Option<Seq>, PortalError> {
        self.submit(Envelope::player(Command::Typed {
            world: world.clone(),
            text: text.to_owned(),
        }))
        .await
    }

    /// Connects `world`, as the player.
    ///
    /// # Errors
    ///
    /// See [`Portal::submit`].
    pub async fn connect(&self, world: &WorldId) -> Result<(), PortalError> {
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
    pub async fn disconnect(&self, world: &WorldId) -> Result<(), PortalError> {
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
    pub async fn refresh_player_names(&self, world: &WorldId) -> Result<(), PortalError> {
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

    /// Connects `world`, as the server. A connect that the world refuses goes to the log at
    /// `WARN`. A connect that fails later records a disconnect event in its session. While the
    /// server waits for a restore, it skips the connect with no error: the release connects the
    /// world.
    ///
    /// # Errors
    ///
    /// The refusal of the connect, as the log has it.
    pub async fn connect_as_server(&self, world: &WorldId) -> Result<(), PortalError> {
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
            tracing::warn!(mu.world = %world, "the connect by the server failed: {error}");
        }
        connected.map(|_| ())
    }

    /// Whether the server waits for a restore of its journal.
    #[must_use]
    pub fn is_held(&self) -> bool {
        self.held.load(Ordering::Acquire)
    }

    /// Ends the hold of [`Portal::start_held`]. Each session records the notes that it kept,
    /// and each world with `autoconnect` then connects, as the server. Without a hold, it does
    /// nothing.
    pub async fn release(&self) {
        if !self.held.swap(false, Ordering::AcqRel) {
            return;
        }
        let worlds: Vec<WorldId> = self.router.read().keys().cloned().collect();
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

    /// Sends one request to each world, in the order of the ids, and returns each result.
    async fn to_every_world(
        &self,
        make: fn(WorldId, oneshot::Sender<Reply>) -> Request,
    ) -> Vec<Reply> {
        let worlds: Vec<WorldId> = self.router.read().keys().cloned().collect();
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
