//! The task of one world: its transport, framer, hooks and handlers.

use mu_config::Ways;
use mu_config::ansi::{has_visible_text, plain};
use mu_config::line_style::StyleRules;
use mu_config::stream::Streams;
use std::borrow::Cow;
use std::collections::VecDeque;
use std::io;
use std::num::NonZeroU32;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, SystemTime};

use futures::future::BoxFuture;
use governor::clock::Clock;
use governor::{Quota, RateLimiter};
use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _, ReadHalf, WriteHalf};
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::Instant;
use tracing::{Instrument as _, Span};
use ulid::Ulid;

use crate::command::{Command, Envelope, Origin};
use crate::connection::{Cause, LoginMoment};
use crate::error::{LineBreakError, PortalError};
use crate::event::{Event, EventKind, NewEvent, Seq, Source};
use crate::framer::{Framer, Inbound, NewFramer};
use crate::hold::Hold;
use crate::journal::{Fingerprint, Journal, JournalError, RETRY, RETRY_TOTAL, StreamsChange};
use crate::judge::{Judge, StreamObserver, judge_older};
use crate::metadata::Metadata;
use crate::player_names::{NameSettings, guarded_captures};
use crate::registry::Router;
use crate::rules::{
    ErrorKind, IcSettings, MatchGuard, RuleError, RuleInput, Rules, UNTIL_CONNECT, Watch,
    cut as cut_text,
};
use crate::script::{
    DEPTH_LIMIT, Handler, Hook, IDLE_LINE_BREAK_ERROR, IdleSend, LINE_BREAK_ERROR, LOG_KIND,
    LogLevel, Note, PlayerLine, PlayerSend, RATE_PER_SECOND, run_idle_hooks, run_player_hooks,
};
use crate::secret::{MASK, Secret, SecretSource};
use crate::telnet;
use crate::transport::Refused;
use crate::transport::{ByteStream, Transport};
use crate::who::{ListReader, PendingList};
use crate::world::{
    AntiIdle, Backoff, ImagesMode, Keepalive, LineBreak, Login, MatchKib, QuitPattern, Reconnect,
    ResolvedWorld, idle_deadline,
};
use crate::world_ids::IdCell;
use crate::world_name::WorldName;

/// The state of a world.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum WorldState {
    /// The transport is opening, or the stream is open and the login has not gone out.
    Connecting,
    /// The world is connected.
    Connected,
    /// The world has no connection.
    Disconnected,
    /// The world waits for its next attempt to connect, or an attempt reads the secret.
    Reconnecting,
}

impl WorldState {
    /// Every state.
    pub const ALL: [Self; 4] = [
        Self::Connecting,
        Self::Connected,
        Self::Disconnected,
        Self::Reconnecting,
    ];

    /// The lower-case name of the state, for the telemetry.
    #[must_use]
    pub fn name(self) -> &'static str {
        match self {
            Self::Connecting => "connecting",
            Self::Connected => "connected",
            Self::Disconnected => "disconnected",
            Self::Reconnecting => "reconnecting",
        }
    }
}

/// The state of a world, with the time of its next attempt while it waits to reconnect.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldStatus {
    /// The state.
    pub state: WorldState,
    /// The wall-clock time of the next attempt, in the state [`WorldState::Reconnecting`] only.
    pub next_attempt: Option<SystemTime>,
}

impl WorldStatus {
    /// The status of a world in `state` with no next attempt.
    #[must_use]
    pub fn of(state: WorldState) -> Self {
        Self {
            state,
            next_attempt: None,
        }
    }
}

/// Records `value` in the gauge `mu.world.state` of `world` with `id` for `state`.
fn state_gauge(world: &WorldName, id: Ulid, state: WorldState, value: u64) {
    tracing::event!(
        target: crate::METRICS_TARGET,
        tracing::Level::INFO,
        mu.world.name = %world,
        mu.world.id = %id,
        "gauge.mu.world.state" = value,
        mu.world.state.name = state.name(),
    );
}

/// Records 0 for the state `old` of `world` with `id`, then 1 for the state `new`. The 1 comes
/// last, so a state that does not change keeps its 1.
fn move_gauge(world: &WorldName, id: Ulid, old: WorldState, new: WorldState) {
    state_gauge(world, id, old, 0);
    state_gauge(world, id, new, 1);
}

/// The reply to a command: the sequence number of its event, or none.
pub(crate) type Reply = Result<Option<Seq>, PortalError>;

/// What a world queue holds.
pub(crate) enum Request {
    /// A command, with the reply for its caller if it has one, and the span of its caller.
    Command {
        envelope: Envelope,
        reply: Option<oneshot::Sender<Reply>>,
        span: Span,
    },
    /// A control frame. The session answers it after each request before it and, if the
    /// world is up, after the game answers a mark. It is not a command and no event records it.
    Frame(oneshot::Sender<Reply>),
    /// New settings. An open connection or a connect takes at once each one that it can, and the
    /// session holds the rest for the next connect. With no connection and no connect, it takes
    /// them all.
    Replace(Box<Settings>),
    /// Asks whether settings of a replace wait for the next connect.
    Waits(oneshot::Sender<bool>),
    /// New hooks, which the session uses from its next line on, with an open connection too.
    Hooks(NewHooks),
    /// The world left the configuration. The answer tells whether the world is still listed:
    /// it is connected, or a replace ended the retire.
    Retire(oneshot::Sender<bool>),
    /// The hold of a restore ended. The session gives the older lines the streams of its rules, and
    /// then records the notes that it kept. The answer tells whether the world has `autoconnect`.
    Release(oneshot::Sender<bool>),
    /// The cell of the world holds another id. The session records the gauge of its state under
    /// the new id, and then it answers.
    NewId(oneshot::Sender<()>),
    /// Makes sure that the lines of the world in the journal have the streams of its rules. If the
    /// world left the configuration, each line that is not a reply gets the stream `main`. If the
    /// last pass failed, the answer gives its cause, and the next request tries again.
    Streams {
        /// Whether the world left the configuration.
        left: bool,
        /// Gets the cause, if the journal failed.
        reply: oneshot::Sender<Result<(), String>>,
    },
}

impl Request {
    /// A command with the current span as the span of its caller.
    pub(crate) fn command(envelope: Envelope, reply: Option<oneshot::Sender<Reply>>) -> Self {
        Self::Command {
            envelope,
            reply,
            span: Span::current(),
        }
    }
}

/// Answers `frame` with no result. The caller can give up on the answer.
fn answer(frame: oneshot::Sender<Reply>) {
    let _ = frame.send(Ok(None));
}

/// The frames that wait for a mark, in the order of their requests.
#[derive(Default)]
struct WaitingFrames(VecDeque<oneshot::Sender<Reply>>);

impl WaitingFrames {
    fn push(&mut self, frame: oneshot::Sender<Reply>) {
        self.0.push_back(frame);
    }

    fn len(&self) -> usize {
        self.0.len()
    }

    /// Answers the oldest frame. With no frame, it does nothing.
    fn answer_first(&mut self) {
        if let Some(frame) = self.0.pop_front() {
            answer(frame);
        }
    }

    fn answer_all(&mut self) {
        while !self.0.is_empty() {
            self.answer_first();
        }
    }
}

/// Routes handler commands of the event at `depth` to their worlds.
pub(crate) fn route(router: &Router, commands: Vec<Command>, depth: u8) {
    for command in commands {
        let Some(sender) = router.sender(command.world()) else {
            tracing::warn!(mu.world.name = %command.world(), "a handler named an unknown world");
            continue;
        };
        let envelope = Envelope {
            command,
            origin: Origin::Script,
            depth: depth.saturating_add(1),
        };
        // A closed channel means the server stops.
        let _ = sender.send(Request::command(envelope, None));
    }
}

/// Hands `event` to each handler and routes their commands. A script error goes to no
/// handler, so a handler that fails cannot start a loop of errors.
pub(crate) fn run_handlers(handlers: &[Arc<dyn Handler>], router: &Router, event: &Event) {
    if event.kind == EventKind::ScriptError {
        return;
    }
    for handler in handlers {
        route(router, handler.on_event(event), event.depth);
    }
}

/// The clock of the rate limit. It reads tokio time, so a paused clock drives it.
#[derive(Clone, Copy, Debug, Default)]
pub struct TokioClock;

impl Clock for TokioClock {
    type Instant = std::time::Instant;

    fn now(&self) -> Self::Instant {
        tokio::time::Instant::now().into_std()
    }
}

type Limiter = RateLimiter<
    governor::state::NotKeyed,
    governor::state::InMemoryState,
    TokioClock,
    governor::middleware::NoOpMiddleware<std::time::Instant>,
>;

const RATE: NonZeroU32 = NonZeroU32::new(RATE_PER_SECOND).expect("the rate is not 0");

/// How long after a quit command a close of the game or a lost connection counts as the wish of
/// the player.
const QUIT_TIME: Duration = Duration::from_secs(10);

/// What the errors of the quit pattern call it.
const QUIT_PATTERN: &str = "quit_pattern";

/// What failed in an attempt to connect. The failures of each kind in a row have their own waits.
#[derive(Clone, Copy, PartialEq, Eq)]
enum FailureKind {
    /// A drop or a connect of the transport.
    Connect,
    /// A read of the secret.
    Secret,
}

/// What a world does after a drop or a failed attempt.
enum AfterDrop {
    /// It stays down.
    Rest,
    /// It waits this long for its next attempt.
    Wait(Duration),
    /// It stops after this count of failed attempts in a row.
    GiveUp(u32),
}

/// The reason of a drop for the failed read or write `error`.
fn lost_reason(error: &io::Error) -> String {
    format!("the connection failed: {error}")
}

/// The text of `wait`: whole seconds below 120, and whole minutes from there on.
fn wait_text(wait: Duration) -> String {
    let seconds = (wait + Duration::from_millis(500)).as_secs();
    if seconds < 120 {
        format!("{seconds} s")
    } else {
        format!("{} min", (wait + Duration::from_secs(30)).as_secs() / 60)
    }
}

/// Records the end of a connection for `cause` on its span.
fn end_span(span: &Span, cause: Cause) {
    span.record("mu.connection.end", cause.end());
    if cause.is_error() {
        span.record("otel.status_code", "ERROR");
    }
}

/// The settings of a session that a replace can change.
pub(crate) struct Settings {
    /// The world of the last settings. Its fields that wait for a connect do not describe the
    /// open connection.
    pub(crate) world: Arc<ResolvedWorld>,
    pub(crate) login: Option<Login>,
    /// The source of the password, or none when the setup gave none. A world with a login and
    /// no source fails its connect with `NoSecret`.
    pub(crate) secret: Option<SecretSource>,
    pub(crate) transport: Option<Arc<dyn Transport>>,
    pub(crate) framer: NewFramer,
    /// When the login line goes out.
    pub(crate) login_moment: Arc<dyn LoginMoment>,
    /// The keepalive, or none for a world with no keepalive.
    pub(crate) keepalive: Option<Keepalive>,
    /// The anti-idle line, which goes out only in the mode `idle`.
    pub(crate) anti_idle: AntiIdle,
    /// The text that takes the place of each LF of a sent text, or none for a world that
    /// refuses such a text.
    pub(crate) line_break: Option<LineBreak>,
    /// The pattern of a quit command, or none for a world with no quit command.
    pub(crate) quit_pattern: Option<QuitPattern>,
    /// Whether and when the world connects again after a drop.
    pub(crate) reconnect: Reconnect,
    pub(crate) hooks: Vec<Arc<dyn Hook>>,
    /// The notes of the load of the hooks. The session records them when it gets the settings.
    pub(crate) notes: Vec<Note>,
    /// The line rules, which decide the streams of each line from the game.
    pub(crate) rules: Rules,
    /// The count of KiB of a line that the rules see.
    pub(crate) match_kib: MatchKib,
    /// What a `NameFinder` needs for the events of the world. The session publishes it, and reads
    /// the list of the game from it.
    pub(crate) names: Arc<NameSettings>,
    /// Whether the server gives the pictures that the lines name.
    pub(crate) images: ImagesMode,
    pub(crate) handlers: Vec<Arc<dyn Handler>>,
}

/// The settings of a session that the portal gives out.
#[derive(Clone, PartialEq)]
pub(crate) struct Published {
    pub(crate) line_break: Option<LineBreak>,
    pub(crate) names: Arc<NameSettings>,
    pub(crate) images: ImagesMode,
    pub(crate) ic: IcSettings,
    pub(crate) line_styles: StyleRules,
}

impl Settings {
    /// The settings that the portal gives out.
    pub(crate) fn published(&self) -> Published {
        Published {
            line_break: self.line_break.clone(),
            names: Arc::clone(&self.names),
            images: self.images,
            ic: IcSettings {
                quote: self.world.quote.clone(),
                rules: self.rules.ic(),
                ic: self.world.ic.clone(),
                match_kib: self.match_kib,
            },
            line_styles: self.rules.styles(self.match_kib),
        }
    }

    /// Takes each setting of `new` that an open connection can take. The login, the secret, the
    /// transport and the login moment stay those of the connect. The hooks come with their own
    /// request.
    fn apply_live(&mut self, new: &Self) {
        // Each field is named, so a new one must be sorted here.
        let Self {
            world,
            login: _,
            secret: _,
            transport: _,
            framer,
            login_moment: _,
            keepalive,
            anti_idle,
            line_break,
            quit_pattern,
            reconnect,
            hooks: _,
            notes: _,
            rules,
            match_kib,
            names,
            images,
            handlers,
        } = new;
        // The open connection is still logged in with its old login, so keep that login name.
        let names = NameSettings {
            login: self.names.login.clone(),
            ..NameSettings::clone(names)
        };
        self.names = Arc::new(names);
        self.world = Arc::clone(world);
        self.framer = Arc::clone(framer);
        self.keepalive.clone_from(keepalive);
        self.anti_idle.clone_from(anti_idle);
        self.line_break.clone_from(line_break);
        self.quit_pattern.clone_from(quit_pattern);
        self.reconnect = *reconnect;
        self.rules = rules.clone();
        self.match_kib = *match_kib;
        self.images = *images;
        self.handlers.clone_from(handlers);
    }

    /// The password of a fixed source, which the session keeps.
    fn fixed_password(&self) -> Option<Secret> {
        match &self.secret {
            Some(SecretSource::Fixed(password)) => Some(password.clone()),
            _ => None,
        }
    }
}

/// Everything else that a session needs, given by the `Portal`.
pub(crate) struct SessionParts {
    pub(crate) world: WorldName,
    /// The id of the world, which a restore of the journal can change.
    pub(crate) id: Arc<IdCell>,
    pub(crate) journal: Arc<dyn Journal>,
    /// Gets each change of the streams of the older lines.
    pub(crate) observer: Arc<dyn StreamObserver>,
    pub(crate) router: Router,
    pub(crate) state: watch::Sender<WorldStatus>,
    /// Where the session publishes the settings that it uses.
    pub(crate) published: watch::Sender<Published>,
    pub(crate) requests: mpsc::UnboundedReceiver<Request>,
    /// Set by [`crate::Portal::stop`]. After it, the session refuses each connect.
    pub(crate) stopped: Arc<AtomicBool>,
    /// Holds the world while the server waits for a restore. The session then refuses each connect,
    /// records nothing and keeps the notes of its loads.
    pub(crate) held: Arc<Hold>,
}

/// A request for new hooks.
pub(crate) struct NewHooks {
    /// The hooks. With none, the session keeps the ones that it has.
    pub(crate) hooks: Option<Vec<Arc<dyn Hook>>>,
    /// The notes of the load, which the session records.
    pub(crate) notes: Vec<Note>,
    /// If true and `hooks` is some, the session also records the system line
    /// [`SCRIPTS_APPLIED`].
    pub(crate) applied: bool,
}

/// The text of the system line that a session records when it takes the hooks of a swap.
/// `mu config reload` writes the same text for each world whose scripts it swapped.
pub const SCRIPTS_APPLIED: &str = "scripts changed, applied";

/// The text of the system line that a session records when a reload changes a setting that it
/// takes at once.
pub const SETTINGS_APPLIED: &str = "settings changed, applied";

/// The time that a connect of the transport can take.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(10);

/// The longest time that one write to the game and its flush can take. A game that keeps the
/// socket open but reads nothing would otherwise block the session, and with it the stop.
const WRITE_TIMEOUT: Duration = Duration::from_secs(10);

/// Why a connect of the transport failed.
enum Failure {
    /// The transport gave an error.
    Connect(io::Error),
    /// The connect took longer than [`CONNECT_TIMEOUT`].
    Timeout,
}

/// Why a read of the secret gave none.
struct SecretFailure {
    error: PortalError,
    /// Whether only a person can repair the cause.
    needs_person: bool,
}

/// The result of a read of the secret, which is none for a world with no login.
type SecretRead = Result<Option<Secret>, SecretFailure>;

enum Conn {
    Down,
    Connecting {
        connect: BoxFuture<'static, Result<Box<dyn ByteStream>, Failure>>,
        depth: u8,
        frames: WaitingFrames,
        /// The `world.connection` span. It closes when its last clone drops: `down` drops this
        /// one, a step that runs in the span holds a clone until the step ends, and the end of
        /// the session drops the rest.
        span: Span,
    },
    Up {
        read: ReadHalf<Box<dyn ByteStream>>,
        write: WriteHalf<Box<dyn ByteStream>>,
        framer: Box<dyn Framer>,
        /// The open of the stream.
        opened: Instant,
        phase: Phase,
        frames: WaitingFrames,
        /// The `world.connection` span. It closes when its last clone drops: `down` drops this
        /// one, a step that runs in the span holds a clone until the step ends, and the end of
        /// the session drops the rest.
        span: Span,
    },
    /// The world waits for its next attempt, which starts at `until`.
    Waiting {
        until: Instant,
    },
    /// An attempt reads the secret. The world stays in `reconnecting`. A drop of the future ends
    /// the read.
    Reading {
        read: BoxFuture<'static, SecretRead>,
    },
}

/// The phase of a stream that is open.
enum Phase {
    /// The login waits for its moment. The world stays in `connecting` until it goes.
    Login(PendingLogin),
    /// The world is `connected`. The times give the deadlines of the keepalive and the anti-idle
    /// line.
    Live(Box<Live>),
}

/// The times of a world in `connected`.
struct Live {
    /// The move of the world to `connected`.
    connected: Instant,
    /// The last line written to the game.
    last_write: Option<Instant>,
    /// The last NOP of the keepalive.
    last_keepalive: Option<Instant>,
    /// The last deadline of the anti-idle line, whether a line went out or not.
    last_anti_idle: Option<Instant>,
    /// The command of the list of players whose reply the session waits for.
    list: Option<Box<PendingList>>,
    /// The patterns of the list that are off on this connection.
    list_guard: MatchGuard,
    /// Whether this connection recorded that a reply of the list had no last line.
    list_cut_told: bool,
    /// The last quit command of this connection.
    quit: Option<Quit>,
    /// Whether the quit pattern is off on this connection.
    quit_guard: MatchGuard,
}

/// How far a quit command got.
#[derive(Clone, Copy)]
enum Quit {
    /// Its write runs, or failed.
    Writing,
    /// Its write ended at this time.
    Written(Instant),
}

impl Quit {
    /// Whether the end of the connection now is the wish of the player.
    fn explains_an_end(self) -> bool {
        match self {
            Self::Writing => true,
            Self::Written(at) => at.elapsed() <= QUIT_TIME,
        }
    }
}

/// A timer of the session.
#[derive(Clone, Copy)]
enum Timer {
    /// The moment of the pending login.
    Login,
    /// The next NOP of the keepalive.
    Keepalive,
    /// The next anti-idle line.
    AntiIdle,
    /// The next attempt to connect.
    Attempt,
}

/// A login that waits for the moment of its [`LoginMoment`].
struct PendingLogin {
    /// The last byte from the game, or none before the first.
    last_byte: Option<Instant>,
    /// The depth of the command that started the connect.
    depth: u8,
}

impl Conn {
    /// Whether the world is up and logged in, so a line can go to the game.
    fn is_connected(&self) -> bool {
        matches!(
            self,
            Self::Up {
                phase: Phase::Live(_),
                ..
            }
        )
    }

    /// The next timer of the connection with its deadline, or none.
    fn timer(
        &self,
        moment: &dyn LoginMoment,
        keepalive: Option<&Keepalive>,
        anti_idle: &AntiIdle,
    ) -> Option<(Instant, Timer)> {
        let (opened, phase) = match self {
            Self::Up { opened, phase, .. } => (*opened, phase),
            Self::Waiting { until } => return Some((*until, Timer::Attempt)),
            Self::Down | Self::Connecting { .. } | Self::Reading { .. } => return None,
        };
        match phase {
            Phase::Login(pending) => {
                Some((moment.deadline(opened, pending.last_byte), Timer::Login))
            }
            Phase::Live(live) => {
                let keepalive = keepalive.map(|keepalive| {
                    let deadline =
                        keepalive.deadline(live.connected, live.last_write, live.last_keepalive);
                    (deadline, Timer::Keepalive)
                });
                let anti_idle = anti_idle.active().map(|(_, seconds)| {
                    let lasts = [live.last_write, live.last_anti_idle];
                    (
                        idle_deadline(live.connected, lasts, seconds),
                        Timer::AntiIdle,
                    )
                });
                // On a tie the keepalive goes first, and the anti-idle line comes in the next step.
                [keepalive, anti_idle]
                    .into_iter()
                    .flatten()
                    .min_by_key(|(deadline, _)| *deadline)
            }
        }
    }

    /// The `world.connection` span, or a disabled span with no connection.
    fn span(&self) -> Span {
        match self {
            Self::Down | Self::Waiting { .. } | Self::Reading { .. } => Span::none(),
            Self::Connecting { span, .. } | Self::Up { span, .. } => span.clone(),
        }
    }
}

enum Step {
    Request(Option<Request>),
    /// The read of the secret for an attempt ended.
    Secret(SecretRead),
    Connected(Result<Box<dyn ByteStream>, Failure>, u8),
    Read(io::Result<usize>),
    /// The deadline of a timer came.
    Timer(Timer, Instant),
}

/// Why the session halts: the journal failed on each try of a record.
struct Halt {
    /// The text of the last error.
    cause: String,
    /// The count of tries.
    tries: u32,
    /// The time that the session waited between the tries.
    waited: Duration,
}

struct Session {
    parts: SessionParts,
    settings: Settings,
    /// The settings of a replace that the next connect takes.
    pending: Option<Box<Settings>>,
    conn: Conn,
    limiter: Limiter,
    last_script_error: Option<tokio::time::Instant>,
    /// The password of the open connection, which masks each event. A fixed source gives it at
    /// the start, and the session keeps it. A store gives it at each connect, and the session
    /// drops it when the connection ends.
    password: Option<Secret>,
    /// The failed attempts in a row since the last `Connect` call or stable connection.
    failed: u32,
    /// The kind of the last failure, and the count of failures of this kind in a row. None at
    /// the start and after a `Connect` call that started a connect. The drop of a stable
    /// connection starts the count again at 1.
    in_row: Option<(FailureKind, u32)>,
    /// Whether the last connect was an attempt of the reconnect, not a `Connect` call.
    attempt: bool,
    /// The rules that judge the next line, with their open captures. They are the rules of the
    /// settings, unless the last pass over the older lines failed. After a failure, they stay the
    /// rules from before it.
    judge: Judge,
    /// The cause of the failure of the last pass over the older lines, until a
    /// [`Request::Streams`] takes it.
    failed_pass: Option<String>,
    /// The journal names other rules than the ones of `judge` for the streams of the world, so it
    /// must forget them before it holds a line that `judge` judged.
    other_rules: bool,
    /// Why the journal failed for too long. The step that sets it ends, and then the world
    /// disconnects.
    halted: Option<Halt>,
    /// The notes of the loads during a hold, which the session records at the release.
    held_notes: Vec<Note>,
    /// The requests that `read_for_connect` does not take. `run` takes them, in their order,
    /// before it reads the channel or polls the connection.
    deferred: VecDeque<Request>,
    /// The id under which the session recorded the gauge of its state last.
    gauge_id: Ulid,
}

/// Runs the session of one world until it leaves the registry or the `Portal` drops its
/// channel.
pub(crate) async fn run(parts: SessionParts, settings: Settings) {
    let judge = Judge::new(settings.rules.clone(), settings.match_kib);
    let mut session = Session {
        password: settings.fixed_password(),
        settings,
        pending: None,
        conn: Conn::Down,
        limiter: RateLimiter::direct_with_clock(Quota::per_second(RATE), TokioClock),
        last_script_error: None,
        failed: 0,
        in_row: None,
        attempt: false,
        judge,
        failed_pass: None,
        other_rules: false,
        halted: None,
        held_notes: Vec::new(),
        deferred: VecDeque::new(),
        gauge_id: parts.id.get(),
        parts,
    };
    let start = session.parts.state.borrow().state;
    state_gauge(&session.parts.world, session.gauge_id, start, 1);
    session.judge_older().await;
    let notes = std::mem::take(&mut session.settings.notes);
    session.load_notes(notes).await;
    let mut buffer = vec![0_u8; 4096];
    loop {
        match session.next_step(&mut buffer).await {
            Step::Request(None) => return,
            Step::Request(Some(Request::Command {
                envelope,
                reply,
                span,
            })) => session.on_command(envelope, reply, &span).await,
            Step::Request(Some(Request::Frame(frame))) => session.on_frame(frame).await,
            Step::Request(Some(Request::Replace(settings))) => {
                session.on_replace(settings, false).await;
            }
            Step::Request(Some(Request::Waits(reply))) => {
                let _ = reply.send(session.pending.is_some());
            }
            Step::Request(Some(Request::Hooks(new))) => session.on_hooks(new).await,
            Step::Request(Some(Request::Release(reply))) => {
                session.judge_older().await;
                // The log holds a failure. No reload waits for it, so the next one tries again.
                session.failed_pass = None;
                let notes = std::mem::take(&mut session.held_notes);
                session.load_notes(notes).await;
                let _ = reply.send(session.settings.world.autoconnect);
            }
            Step::Request(Some(Request::NewId(reply))) => {
                session.on_new_id();
                let _ = reply.send(());
            }
            Step::Request(Some(Request::Streams { left, reply })) => {
                let _ = reply.send(session.on_streams(left).await);
            }
            Step::Request(Some(Request::Retire(reply))) => {
                session.on_retire();
                // The world leaves the list before the answer.
                let left = session.settle();
                let _ = reply.send(!left);
                if left {
                    return;
                }
                continue;
            }
            Step::Secret(read) => session.on_secret(read),
            Step::Connected(result, depth) => {
                let span = session.conn.span();
                // A journal that failed for too long set the halt, which the loop reads below.
                let _ = session.on_connect(result, depth).instrument(span).await;
            }
            Step::Read(Ok(0)) => {
                session.down(Cause::Closed, "the game closed the connection", 0);
            }
            Step::Read(Err(error)) => {
                session.down(Cause::Lost, &lost_reason(&error), 0);
            }
            Step::Read(Ok(n)) => {
                let span = session.conn.span();
                let _ = session.on_bytes(&buffer[..n]).instrument(span).await;
            }
            Step::Timer(timer, at) => session.on_timer(timer, at).await,
        }
        if let Some(halt) = session.halted.take() {
            session.halt(&halt);
        }
        if session.settle() {
            return;
        }
    }
}

/// The next step of the connection: a finished read of the secret, a finished connect, a read, or
/// the deadline of a timer. Pending in `Down`.
async fn progress(
    conn: &mut Conn,
    moment: &dyn LoginMoment,
    keepalive: Option<&Keepalive>,
    anti_idle: &AntiIdle,
    buffer: &mut [u8],
) -> Step {
    let timer = conn.timer(moment, keepalive, anti_idle);
    let io = async {
        match conn {
            Conn::Connecting { connect, depth, .. } => Step::Connected(connect.await, *depth),
            Conn::Reading { read } => Step::Secret(read.await),
            Conn::Up { read, .. } => Step::Read(read.read(buffer).await),
            Conn::Down | Conn::Waiting { .. } => std::future::pending().await,
        }
    };
    let Some((deadline, timer)) = timer else {
        return io.await;
    };
    tokio::select! {
        step = io => step,
        () = tokio::time::sleep_until(deadline) => Step::Timer(timer, deadline),
    }
}

impl Session {
    fn world(&self) -> &WorldName {
        &self.parts.world
    }

    /// Whether the server waits for a restore.
    fn is_held(&self) -> bool {
        self.parts.held.is_held()
    }

    /// A request that waited for a connect, then the next request of the channel or the next
    /// progress of the connection.
    async fn next_step(&mut self, buffer: &mut [u8]) -> Step {
        if let Some(request) = self.deferred.pop_front() {
            return Step::Request(Some(request));
        }
        tokio::select! {
            request = self.parts.requests.recv() => Step::Request(request),
            step = progress(
                &mut self.conn,
                &*self.settings.login_moment,
                self.settings.keepalive.as_ref(),
                &self.settings.anti_idle,
                buffer,
            ) => step,
        }
    }

    /// With no connection and no wait, a retired session leaves the registry, which gives true,
    /// and any other session takes the settings that wait.
    fn settle(&mut self) -> bool {
        if !matches!(self.conn, Conn::Down) {
            return false;
        }
        if self.parts.router.leave(self.world()) {
            state_gauge(self.world(), self.gauge_id, WorldState::Disconnected, 0);
            return true;
        }
        self.take_pending();
        false
    }

    /// Takes the settings of a replace, if they wait.
    fn take_pending(&mut self) {
        let Some(settings) = self.pending.take() else {
            return;
        };
        self.settings = *settings;
        self.password = self.settings.fixed_password();
        self.publish();
    }

    /// Publishes the settings that the portal gives out, if they changed.
    fn publish(&self) {
        let settings = self.settings.published();
        let new = self.parts.published.send_if_modified(|published| {
            let changed = *published != settings;
            if changed {
                *published = settings;
            }
            changed
        });
        if new {
            self.parts.router.changed();
        }
    }

    /// Ends a connect, a wait and an attempt of a retired world. A world that is logged in stays
    /// connected.
    fn on_retire(&mut self) {
        if !self.conn.is_connected() && !matches!(self.conn, Conn::Down) {
            let cause = Cause::Requested(Origin::System);
            self.down(cause, "the world left the configuration", 0);
        }
    }

    /// `text` with the password of the world masked.
    fn masked<'a>(&self, text: &'a str) -> Cow<'a, str> {
        self.password
            .as_ref()
            .map_or(Cow::Borrowed(text), |password| {
                Cow::Owned(password.mask(text))
            })
    }

    /// Masks, records and hands an event to the world handlers.
    ///
    /// # Errors
    ///
    /// [`PortalError::Journal`] when the journal failed for too long. The session halts after
    /// the step, so the caller stops its work.
    async fn record(
        &mut self,
        kind: EventKind,
        origin: Origin,
        text: &str,
        depth: u8,
    ) -> Result<Event, PortalError> {
        let event = self.new_event(kind, origin, text, depth);
        let event = self.append(&event).await?;
        self.recorded(kind, &event);
        Ok(event)
    }

    /// Like [`Session::record`], for a text that the player typed, with its metadata.
    async fn record_typed(
        &mut self,
        origin: Origin,
        text: &str,
        metadata: Metadata,
        depth: u8,
    ) -> Result<Event, PortalError> {
        let event = NewEvent {
            metadata,
            ..self.new_event(EventKind::Typed, origin, text, depth)
        };
        let event = self.append(&event).await?;
        self.recorded(EventKind::Typed, &event);
        Ok(event)
    }

    /// Like [`Session::record`], for a line from the game with its metadata, its streams and its
    /// ways.
    async fn record_line(
        &mut self,
        line: &str,
        metadata: Metadata,
        streams: Streams,
        ways: Ways,
    ) -> Result<Event, PortalError> {
        let event = NewEvent {
            metadata,
            streams,
            ways,
            ..self.new_event(EventKind::Line, Origin::System, line, 0)
        };
        let event = self.append(&event).await?;
        self.recorded(EventKind::Line, &event);
        Ok(event)
    }

    /// Like [`Session::record`], with one try and no wait. A world that goes down uses it, so the
    /// end of a connection never waits for the journal. While the server waits for a restore, it
    /// records nothing: the world never connected, so the event has no place in the journal.
    fn record_once(&self, kind: EventKind, origin: Origin, text: &str, depth: u8) {
        if self.is_held() {
            tracing::debug!(
                mu.world.name = %self.parts.world,
                mu.world.id = %self.parts.id.get(),
                "the server waits for a restore, so the engine skipped the {} event",
                kind.name(),
            );
            return;
        }
        let event = self.new_event(kind, origin, text, depth);
        match self.parts.journal.append(&event) {
            Ok(event) => self.recorded(kind, &event),
            Err(error) => {
                self.count_failed_try();
                tracing::warn!(
                    mu.world.name = %self.parts.world,
                    mu.world.id = %self.parts.id.get(),
                    "the journal failed, so the engine dropped the {} event: {}",
                    kind.name(),
                    error.cause(),
                );
            }
        }
    }

    /// The event of `text` with the password of the world masked, with no metadata and in the
    /// stream `main`.
    fn new_event(&self, kind: EventKind, origin: Origin, text: &str, depth: u8) -> NewEvent {
        NewEvent {
            world: self.world().clone(),
            kind,
            source: Source::of(kind, origin),
            text: self.masked(text).into_owned(),
            depth,
            metadata: Metadata::default(),
            streams: Streams::main(),
            ways: Ways::NONE,
        }
    }

    /// Appends `event`. A failed append waits by [`RETRY`] and tries again, until the next wait
    /// would pass [`RETRY_TOTAL`] in all. Then the session halts after the step.
    async fn append(&mut self, event: &NewEvent) -> Result<Event, PortalError> {
        if self.is_held() {
            return Err(PortalError::WaitsForRestore);
        }
        let mut waited = Duration::ZERO;
        let mut failures = 0_u32;
        loop {
            let appended = self
                .forget_other_rules()
                .and_then(|()| self.parts.journal.append(event));
            let error = match appended {
                Ok(event) => {
                    self.extend_quit(waited);
                    return Ok(event);
                }
                Err(error) => error,
            };
            failures = failures.saturating_add(1);
            self.count_failed_try();
            if failures == 1 {
                tracing::warn!(
                    mu.world.name = %self.parts.world,
                    mu.world.id = %self.parts.id.get(),
                    "the journal failed to record an event: {}",
                    error.cause(),
                );
            }
            let wait = RETRY.wait(failures, 0);
            if waited + wait > RETRY_TOTAL {
                let cause = error.cause();
                self.halted = Some(Halt {
                    cause: cause.clone(),
                    tries: failures,
                    waited,
                });
                return Err(PortalError::Journal(cause));
            }
            tokio::time::sleep(wait).await;
            waited += wait;
        }
    }

    /// After a pass that failed, the journal can hold lines with the streams of two sets of rules.
    /// It then names none of them, so the next pass judges each line again, also after a restart
    /// with the rules of before.
    fn forget_other_rules(&mut self) -> Result<(), JournalError> {
        if self.other_rules {
            let change = StreamsChange {
                lines: Vec::new(),
                rules: Some(Fingerprint::unknown()),
            };
            self.parts.journal.set_streams(self.world(), &change)?;
            self.other_rules = false;
        }
        Ok(())
    }

    /// Leaves the time `waited` out of the time since the last quit command. The session reads no
    /// close of the game while it waits for the journal.
    fn extend_quit(&mut self, waited: Duration) {
        if let Conn::Up {
            phase: Phase::Live(live),
            ..
        } = &mut self.conn
            && let Some(Quit::Written(at)) = &mut live.quit
        {
            *at += waited;
        }
    }

    /// Counts a failed try of an append of this world.
    fn count_failed_try(&self) {
        tracing::event!(
            target: crate::METRICS_TARGET,
            tracing::Level::INFO,
            mu.world.name = %self.parts.world,
            mu.world.id = %self.parts.id.get(),
            "monotonic_counter.mu.journal.failures" = 1_u64,
        );
    }

    /// Counts and logs a halt, and disconnects the world with no reconnect.
    fn halt(&mut self, halt: &Halt) {
        tracing::event!(
            target: crate::METRICS_TARGET,
            tracing::Level::INFO,
            mu.world.name = %self.parts.world,
            mu.world.id = %self.parts.id.get(),
            "monotonic_counter.mu.journal.halts" = 1_u64,
        );
        tracing::error!(
            mu.world.name = %self.parts.world,
            mu.world.id = %self.parts.id.get(),
            "the journal failed on {} tries over {:.1} seconds, so the world disconnected: {}",
            halt.tries,
            halt.waited.as_secs_f64(),
            halt.cause,
        );
        self.down(Cause::Journal, "the journal failed", 0);
    }

    /// Counts a recorded event and hands it to the world handlers.
    fn recorded(&self, kind: EventKind, event: &Event) {
        tracing::event!(
            target: crate::METRICS_TARGET,
            tracing::Level::INFO,
            mu.world.name = %self.parts.world,
            mu.world.id = %self.parts.id.get(),
            "monotonic_counter.mu.journal.events" = 1_u64,
            mu.event.kind = kind.name(),
        );
        run_handlers(&self.settings.handlers, &self.parts.router, event);
    }

    /// Records a script error of the kind `kind`, the value of `mu.script.error.kind`.
    async fn script_error(
        &mut self,
        kind: &'static str,
        text: &str,
        depth: u8,
    ) -> Result<(), PortalError> {
        tracing::event!(
            target: crate::METRICS_TARGET,
            tracing::Level::INFO,
            mu.world.name = %self.parts.world,
            mu.world.id = %self.parts.id.get(),
            mu.script.error.kind = kind,
            "monotonic_counter.mu.script.errors" = 1_u64,
        );
        self.record(EventKind::ScriptError, Origin::Script, text, depth)
            .await?;
        Ok(())
    }

    /// Records the drop of a command or a log line over the rate, at most once in each second.
    /// `subject` says who made what, such as `a handler sent` and `commands`, and `dropped`
    /// names one of them, such as `a command`.
    async fn rate_drop(
        &mut self,
        subject: (&str, &str),
        dropped: &str,
        depth: u8,
    ) -> Result<(), PortalError> {
        let now = tokio::time::Instant::now();
        let due = self
            .last_script_error
            .is_none_or(|last| now.duration_since(last) >= Duration::from_secs(1));
        if due {
            self.last_script_error = Some(now);
            let (who, what) = subject;
            let text = format!(
                "{who} more than {RATE_PER_SECOND} {what} in one second, so the engine dropped {dropped}"
            );
            self.script_error("rate", &text, depth).await?;
        }
        Ok(())
    }

    /// Records the notes of a load of the hooks. While the server waits for a restore, it keeps
    /// them until the release. Only a load or a reload adds notes, so the kept list stays small.
    async fn load_notes(&mut self, notes: Vec<Note>) {
        if self.is_held() {
            self.held_notes.extend(notes);
            return;
        }
        // A journal that failed for too long set the halt, which the loop of `run` reads.
        let _ = self.notes(notes, 0).await;
    }

    /// Takes the settings of a replace. An open connection takes at once each setting that it
    /// can, and the rest waits for the next connect. The same is true with `connect_reads`, while
    /// a connect reads its password. With no connection and no connect, the session takes them
    /// all, and an attempt that reads the secret starts again. It then records the notes of
    /// their load.
    async fn on_replace(&mut self, mut settings: Box<Settings>, connect_reads: bool) {
        let notes = std::mem::take(&mut settings.notes);
        let applied = settings.world.changes_from(&self.settings.world).live;
        if connect_reads || matches!(self.conn, Conn::Connecting { .. } | Conn::Up { .. }) {
            self.apply_open(settings).await;
        } else {
            self.pending = Some(settings);
            self.take_at_rest();
        }
        self.judge_older().await;
        self.load_notes(notes).await;
        if applied && self.halted.is_none() && !self.is_held() {
            // A journal that failed for too long set the halt, which the loop of `run` reads.
            let _ = self
                .record(EventKind::Echo, Origin::System, SETTINGS_APPLIED, 0)
                .await;
        }
    }

    /// Takes the settings that wait, with no connection and no connect. It ends a wait that they
    /// turn off, and starts the read of an attempt again with their source.
    fn take_at_rest(&mut self) {
        self.take_pending();
        let reading = matches!(self.conn, Conn::Reading { .. });
        let waiting = reading || matches!(self.conn, Conn::Waiting { .. });
        if waiting && matches!(self.settings.reconnect, Reconnect::Off) {
            let cause = Cause::Requested(Origin::System);
            self.down(cause, "reconnect is off", 0);
        } else if reading {
            self.on_attempt();
        }
    }

    /// Gives an open connection, or a connect, the settings that it can take, and keeps all of
    /// `new` for the next connect.
    async fn apply_open(&mut self, new: Box<Settings>) {
        // A changed timer counts from now, so a long idle time does not make it due at once.
        let keepalive = self.settings.keepalive != new.keepalive;
        let anti_idle = self.settings.anti_idle != new.anti_idle;
        let quit_pattern = self.settings.quit_pattern != new.quit_pattern;
        let list = new.names.names.who();
        let new_list = self.settings.names.names.who() != list;
        let tune = new.world.tune();
        let mut bytes = Vec::new();
        if let Conn::Up { framer, phase, .. } = &mut self.conn {
            bytes = framer.retune(tune);
            if let Phase::Live(live) = phase {
                let now = Instant::now();
                if keepalive {
                    live.last_keepalive = Some(now);
                }
                if anti_idle {
                    live.last_anti_idle = Some(now);
                }
                if quit_pattern {
                    live.quit_guard = pattern_guard();
                }
                if new_list {
                    live.list_guard = pattern_guard();
                    // With no new list, the old patterns still find the end of an open reply.
                    if let (Some(pending), Some(list)) = (live.list.as_mut(), list) {
                        pending.reader.set_list(Arc::clone(list));
                    }
                }
            }
        }
        self.settings.apply_live(&new);
        // A failed write ends the connection, which takes the settings that wait.
        self.pending = Some(new);
        self.publish();
        if !bytes.is_empty() {
            // A failed write already ended the connection through `down`.
            let _ = self.write_bytes(&bytes, 0).await;
        }
    }

    /// Judges the lines by the rules of the settings from now on. If the journal or the judge in use
    /// has other rules, it first gives each older line of the world its streams. If the journal
    /// fails, the session keeps the rules that it has. While the server waits for a restore, no
    /// line comes and the journal is not touched.
    async fn judge_older(&mut self) {
        let (rules, match_kib) = (self.settings.rules.clone(), self.settings.match_kib);
        let next = Judge::new(rules.clone(), match_kib);
        if self.is_held() {
            self.judge = next;
            return;
        }
        let journal = &self.parts.journal;
        let judged = match journal.stream_rules(self.world()) {
            Ok(stored) => {
                let fingerprint = next.fingerprint();
                if stored.as_ref() == Some(&fingerprint) && self.judge.fingerprint() == fingerprint
                {
                    self.judge.follow(next);
                    self.failed_pass = None;
                    self.other_rules = false;
                    return;
                }
                let world = (self.world(), self.parts.id.get());
                judge_older(
                    journal,
                    &self.parts.observer,
                    world,
                    Some((rules, match_kib)),
                )
                .await
            }
            Err(error) => Err(error.cause()),
        };
        self.judged(judged);
    }

    /// Takes the result of a pass over the older lines.
    fn judged(&mut self, judged: Result<Judge, String>) {
        match judged {
            Ok(judge) => {
                self.judge = judge;
                self.failed_pass = None;
                self.other_rules = false;
            }
            Err(cause) => {
                tracing::error!(
                    mu.world.name = %self.parts.world,
                    mu.world.id = %self.parts.id.get(),
                    "the pass over the older lines failed, so they keep the streams that they have: {cause}",
                );
                self.failed_pass = Some(cause);
                let stored = self.parts.journal.stream_rules(self.world());
                self.other_rules =
                    !stored.is_ok_and(|stored| stored.as_ref() == Some(&self.judge.fingerprint()));
            }
        }
    }

    /// Makes sure that each line of the journal has the streams of the rules in use, or `main` for
    /// a world that `left` the configuration. Tells each failure of the journal one time, and then
    /// tries again at the next call.
    async fn on_streams(&mut self, left: bool) -> Result<(), String> {
        if self.is_held() {
            return Ok(());
        }
        if left {
            match self.parts.journal.stream_rules(self.world()) {
                Ok(None) => self.judged(Ok(Judge::default())),
                Ok(Some(_)) => {
                    let world = (self.world(), self.parts.id.get());
                    let SessionParts {
                        journal, observer, ..
                    } = &self.parts;
                    let judged = judge_older(journal, observer, world, None).await;
                    self.judged(judged);
                }
                Err(error) => self.judged(Err(error.cause())),
            }
        } else if self.failed_pass.is_none() {
            // A restore can replace the lines after the last pass.
            self.judge_older().await;
        }
        self.failed_pass.take().map_or(Ok(()), Err)
    }

    /// Takes new hooks for the next line, in the settings that wait too, and records the notes
    /// of their load. With no hooks, the session keeps the ones that it has. With `applied` and
    /// some hooks, it then records the system line [`SCRIPTS_APPLIED`].
    async fn on_hooks(&mut self, new: NewHooks) {
        let NewHooks {
            hooks,
            notes,
            applied,
        } = new;
        let swapped = hooks.is_some();
        if let Some(hooks) = hooks {
            if let Some(pending) = &mut self.pending {
                pending.hooks.clone_from(&hooks);
            }
            self.settings.hooks = hooks;
        }
        self.load_notes(notes).await;
        if applied && swapped && self.halted.is_none() && !self.is_held() {
            // A journal that failed for too long set the halt, which the loop of `run` reads.
            let _ = self
                .record(EventKind::Echo, Origin::System, SCRIPTS_APPLIED, 0)
                .await;
        }
    }

    /// Handles the notes of the hooks: an error note is a script error, a `debug` or `info`
    /// log note goes to the log of the server, and a `warn` or `error` log note is a script
    /// error that counts against the rate of the script commands.
    async fn notes(&mut self, notes: Vec<Note>, depth: u8) -> Result<(), PortalError> {
        for note in notes {
            match note {
                Note::Error { kind, text } => self.script_error(kind.name(), &text, depth).await?,
                Note::Log {
                    script,
                    level: LogLevel::Debug,
                    text,
                } => {
                    let text = self.masked(&text);
                    tracing::debug!(mu.world.name = %self.parts.world,
 mu.world.id = %self.parts.id.get(), mu.script = script, "{text}");
                }
                Note::Log {
                    script,
                    level: LogLevel::Info,
                    text,
                } => {
                    let text = self.masked(&text);
                    tracing::info!(mu.world.name = %self.parts.world,
 mu.world.id = %self.parts.id.get(), mu.script = script, "{text}");
                }
                Note::Log {
                    script,
                    level: LogLevel::Warn | LogLevel::Error,
                    text,
                } => {
                    if self.limiter.check().is_err() {
                        let subject = ("a script wrote", "warnings and errors");
                        self.rate_drop(subject, "a log line", depth).await?;
                    } else {
                        let text = format!("script {script}: {text}");
                        self.script_error(LOG_KIND, &text, depth).await?;
                    }
                }
            }
        }
        Ok(())
    }

    /// Adds 1 to `mu.commands.dropped` of this world, with `reason` as `mu.drop.reason`.
    fn dropped(&self, reason: &'static str) {
        tracing::event!(
            target: crate::METRICS_TARGET,
            tracing::Level::INFO,
            mu.world.name = %self.parts.world,
            mu.world.id = %self.parts.id.get(),
            "monotonic_counter.mu.commands.dropped" = 1_u64,
            mu.drop.reason = reason,
        );
    }

    /// Adds 1 to `mu.prompts.dropped` of this world.
    fn dropped_prompt(&self) {
        tracing::event!(
            target: crate::METRICS_TARGET,
            tracing::Level::INFO,
            mu.world.name = %self.parts.world,
            mu.world.id = %self.parts.id.get(),
            "monotonic_counter.mu.prompts.dropped" = 1_u64,
        );
    }

    fn set_state(&self, state: WorldState) {
        self.set_status(WorldStatus::of(state));
    }

    fn set_status(&self, status: WorldStatus) {
        let old = self.parts.state.send_replace(status);
        move_gauge(self.world(), self.gauge_id, old.state, status.state);
    }

    /// Runs the command of `envelope` in a span under `span`, and gives `reply` its result.
    async fn on_command(
        &mut self,
        envelope: Envelope,
        reply: Option<oneshot::Sender<Reply>>,
        span: &Span,
    ) {
        let command = tracing::info_span!(
            parent: span,
            "command",
            mu.world.name = %self.parts.world,
            mu.world.id = %self.parts.id.get(),
            mu.command = envelope.command.name(),
            mu.origin = envelope.origin.name(),
            mu.depth = envelope.depth,
            otel.status_code = tracing::field::Empty,
        );
        let result = self.handle(envelope).instrument(command.clone()).await;
        if result.is_err() {
            command.record("otel.status_code", "ERROR");
        }
        if let Some(sender) = reply {
            // The caller can give up on the reply.
            let _ = sender.send(result);
        }
    }

    /// Records the gauge of the state under the id of the cell, if the session recorded it
    /// under another id: 0 under the old id, then 1 under the new one.
    fn on_new_id(&mut self) {
        let id = self.parts.id.get();
        if id == self.gauge_id {
            return;
        }
        let state = self.parts.state.borrow().state;
        state_gauge(self.world(), self.gauge_id, state, 0);
        self.gauge_id = id;
        state_gauge(self.world(), id, state, 1);
    }

    /// Ends the connection, the connect, the wait or the attempt for `cause`, records it on the span
    /// of the connection and in the journal with one try, and answers each waiting frame. Then the
    /// world waits for its next attempt, or stays down.
    fn down(&mut self, cause: Cause, reason: &str, depth: u8) {
        if matches!(self.settings.secret, Some(SecretSource::Store(..))) {
            self.password = None;
        }
        let (mut frames, opened, quit) = match std::mem::replace(&mut self.conn, Conn::Down) {
            Conn::Connecting { frames, span, .. } => {
                end_span(&span, cause);
                (frames, None, None)
            }
            Conn::Up {
                frames,
                span,
                opened,
                phase,
                ..
            } => {
                end_span(&span, cause);
                let quit = match phase {
                    Phase::Live(live) => live.quit,
                    Phase::Login(_) => None,
                };
                (frames, Some(opened), quit)
            }
            Conn::Down | Conn::Waiting { .. } | Conn::Reading { .. } => {
                (WaitingFrames::default(), None, None)
            }
        };
        self.take_pending();
        let after = self.after_drop(cause, opened, quit);
        let text = self.enter(&after, reason);
        self.record_disconnect(&text, depth);
        frames.answer_all();
    }

    /// Records a disconnect with one try. It ends each capture, as it does for a pass over the
    /// journal.
    fn record_disconnect(&mut self, text: &str, depth: u8) {
        self.judge.take(RuleInput::Disconnected);
        self.record_once(EventKind::Disconnected, Origin::System, text, depth);
    }

    /// Moves a world with no connection to the state of `after`, and gives the text of its
    /// disconnect event for `reason`.
    fn enter(&mut self, after: &AfterDrop, reason: &str) -> String {
        match *after {
            AfterDrop::Wait(wait) => {
                self.conn = Conn::Waiting {
                    until: Instant::now() + wait,
                };
                // Only the API reads the time, so the wall clock gives it.
                self.set_status(WorldStatus {
                    state: WorldState::Reconnecting,
                    next_attempt: Some(SystemTime::now() + wait),
                });
                reason.to_owned()
            }
            AfterDrop::GiveUp(count) => {
                self.set_state(WorldState::Disconnected);
                format!("{reason}, and the world stops after {count} attempts")
            }
            AfterDrop::Rest => {
                self.set_state(WorldState::Disconnected);
                reason.to_owned()
            }
        }
    }

    /// The backoff of the world, or none for a world that does not connect again: with
    /// `reconnect.mode = "off"`, a retired world, and after the stop of the server.
    fn backoff(&self) -> Option<Backoff> {
        let Reconnect::Backoff(backoff) = self.settings.reconnect else {
            return None;
        };
        let ends = self.parts.router.is_retired(self.world())
            || self.parts.stopped.load(Ordering::Acquire);
        (!ends).then_some(backoff)
    }

    /// What the world does after a drop for `cause` of a stream that opened at `opened`, with the
    /// last `quit` command of its connection. It also counts the drop as a failed attempt when the
    /// last connect was a reconnect attempt, or starts the count again after a stable connection.
    /// A quit command that explains the end keeps the world down, and the counts do not change.
    fn after_drop(
        &mut self,
        cause: Cause,
        opened: Option<Instant>,
        quit: Option<Quit>,
    ) -> AfterDrop {
        let Some(backoff) = self.backoff() else {
            return AfterDrop::Rest;
        };
        let wished =
            matches!(cause, Cause::Closed | Cause::Lost) && quit.is_some_and(Quit::explains_an_end);
        if wished || !cause.reconnects() {
            return AfterDrop::Rest;
        }
        if opened.is_some_and(|opened| backoff.resets(opened.elapsed())) {
            self.failed = 0;
            self.in_row = None;
        } else if self.attempt {
            self.failed = self.failed.saturating_add(1);
        }
        self.next_attempt(backoff, FailureKind::Connect)
    }

    /// The wait after a failure of `kind`, or the end after the last attempt.
    fn next_attempt(&mut self, backoff: Backoff, kind: FailureKind) -> AfterDrop {
        let count = match self.in_row {
            Some((last, count)) if last == kind => count.saturating_add(1),
            _ => 1,
        };
        self.in_row = Some((kind, count));
        if backoff.stops(self.failed) {
            return AfterDrop::GiveUp(self.failed);
        }
        let draw = fastrand::u32(..);
        AfterDrop::Wait(match kind {
            FailureKind::Connect => backoff.wait(count, draw),
            FailureKind::Secret => backoff.secret_wait(count, draw),
        })
    }

    /// Starts the next attempt to connect with the read of the secret, which [`progress`] polls,
    /// so the world answers each request during the read.
    fn on_attempt(&mut self) {
        match self.prepare() {
            Ok(()) => {
                self.conn = Conn::Reading {
                    read: Box::pin(self.read_secret()),
                };
            }
            Err(error) => self.end_attempts(&error),
        }
    }

    /// Goes on with an attempt whose read of the secret ended.
    fn on_secret(&mut self, read: SecretRead) {
        let opened = match read {
            Ok(password) => self.open(password, 0, true),
            Err(failure) if failure.needs_person => Err(failure.error),
            Err(failure) => {
                self.failed = self.failed.saturating_add(1);
                self.on_failed_read(&failure.error);
                return;
            }
        };
        if let Err(error) = opened {
            self.end_attempts(&error);
        }
    }

    /// Sets the wait after a failed read of the secret that can work later, or ends the attempts.
    /// Its event names the time to the next attempt.
    fn on_failed_read(&mut self, error: &PortalError) {
        self.conn = Conn::Down;
        let after = match self.backoff() {
            Some(backoff) => self.next_attempt(backoff, FailureKind::Secret),
            None => AfterDrop::Rest,
        };
        let mut text = self.enter(&after, &error.to_string());
        if let AfterDrop::Wait(wait) = after {
            text.push_str(", and the next attempt is in ");
            text.push_str(&wait_text(wait));
        }
        self.record_disconnect(&text, 0);
    }

    /// Ends the attempts of the world in `Down` for `error`, which a later attempt gives too.
    fn end_attempts(&mut self, error: &PortalError) {
        self.conn = Conn::Down;
        self.set_state(WorldState::Disconnected);
        self.record_disconnect(&error.to_string(), 0);
    }

    async fn write_bytes(&mut self, bytes: &[u8], depth: u8) -> Result<(), PortalError> {
        if let Err(error) = self.send_bytes(bytes).await? {
            self.down(Cause::Lost, &lost_reason(&error), depth);
            return Err(PortalError::NotConnected(self.world().clone()));
        }
        Ok(())
    }

    /// Writes `bytes` to the open stream under [`WRITE_TIMEOUT`]. The inner error is a failed or
    /// late write, which the caller must answer with `down`.
    async fn send_bytes(&mut self, bytes: &[u8]) -> Result<io::Result<()>, PortalError> {
        let Conn::Up { write, .. } = &mut self.conn else {
            return Err(PortalError::NotConnected(self.world().clone()));
        };
        let write_and_flush = async {
            write.write_all(bytes).await?;
            write.flush().await
        };
        let sent = tokio::time::timeout(WRITE_TIMEOUT, write_and_flush)
            .await
            .unwrap_or_else(|_| {
                let seconds = WRITE_TIMEOUT.as_secs();
                let message = format!("the write timed out after {seconds} seconds");
                Err(io::Error::new(io::ErrorKind::TimedOut, message))
            });
        Ok(sent)
    }

    async fn write_line(&mut self, line: &str, depth: u8) -> Result<(), PortalError> {
        let Conn::Up { framer, .. } = &self.conn else {
            return Err(PortalError::NotConnected(self.world().clone()));
        };
        let bytes = framer.encode(line);
        self.write_bytes(&bytes, depth).await?;
        if let Conn::Up {
            phase: Phase::Live(live),
            ..
        } = &mut self.conn
        {
            live.last_write = Some(Instant::now());
        }
        Ok(())
    }

    /// Writes a line of a player or a handler. A line that matches the quit pattern counts as a
    /// quit command from the start of its write. Gives the result of the write, and the error of
    /// the match, if it failed. The caller records that error, so it never holds the line back.
    async fn write_player_line(
        &mut self,
        line: &str,
        depth: u8,
    ) -> (Result<(), PortalError>, Option<RuleError>) {
        let mut errors = Vec::new();
        let mut quits = false;
        if let Some(pattern) = &self.settings.quit_pattern
            && let Conn::Up {
                phase: Phase::Live(live),
                ..
            } = &mut self.conn
        {
            quits = guarded_captures(
                &mut live.quit_guard,
                &mut Watch,
                &mut errors,
                QUIT_PATTERN,
                pattern.regex(),
                cut_text(line, self.settings.match_kib),
            )
            .is_some();
            if quits {
                live.quit = Some(Quit::Writing);
            }
        }
        let written = self.write_line(line, depth).await;
        if quits
            && let Conn::Up {
                phase: Phase::Live(live),
                ..
            } = &mut self.conn
        {
            live.quit = Some(Quit::Written(Instant::now()));
        }
        (written, errors.pop())
    }

    /// Writes the mark for the oldest waiting frame. A framer with no mark bytes answers
    /// that frame at once.
    async fn write_mark(&mut self, depth: u8) -> Result<(), PortalError> {
        let Conn::Up { framer, frames, .. } = &mut self.conn else {
            return Err(PortalError::NotConnected(self.world().clone()));
        };
        let bytes = framer.mark();
        if bytes.is_empty() {
            frames.answer_first();
            return Ok(());
        }
        self.write_bytes(&bytes, depth).await
    }

    async fn on_frame(&mut self, frame: oneshot::Sender<Reply>) {
        match &mut self.conn {
            Conn::Down | Conn::Waiting { .. } | Conn::Reading { .. } => answer(frame),
            Conn::Connecting { frames, .. }
            | Conn::Up {
                frames,
                phase: Phase::Login(_),
                ..
            } => frames.push(frame),
            Conn::Up { frames, .. } => {
                frames.push(frame);
                // A failed write already answered the frame through `down`.
                let _ = self.write_mark(0).await;
            }
        }
    }

    /// Connects the world for a `Connect` of `origin`. A refusal starts nothing, and an attempt
    /// that runs or waits goes on. The same is true for a failed read of the secret, with one
    /// exception: no person repeats a connect of the server, so after a read that can work later
    /// the world waits for its first attempt, and the error says so. Settings that came during a
    /// failed read can end an attempt that runs or waits, or start its read again.
    async fn connect(&mut self, origin: Origin, depth: u8) -> Result<(), PortalError> {
        self.prepare()?;
        let mut failure = match self.read_for_connect().await {
            Ok(password) => return self.open(password, depth, false),
            Err(failure) => failure,
        };
        if origin == Origin::System && !failure.needs_person && self.backoff().is_some() {
            self.failed = 0;
            self.in_row = None;
            self.on_failed_read(&failure.error);
            if let PortalError::NoSecret(_, reason) = &mut failure.error {
                reason.push_str(", and the server tries again");
            }
        }
        // Settings that came during the read waited for this connect, which does not start.
        if self.pending.is_some() {
            self.take_at_rest();
        }
        Err(failure.error)
    }

    /// Reads the password of a connect. The read can take long, for example while a password
    /// manager waits for a person. Meanwhile the session takes new settings and hooks, and
    /// answers whether settings wait and for the streams. Each other request, a retire too,
    /// waits for the connect. A halt of the journal ends the read.
    async fn read_for_connect(&mut self) -> SecretRead {
        let read = self.read_secret();
        tokio::pin!(read);
        loop {
            let request = tokio::select! {
                secret = &mut read => return secret,
                Some(request) = self.parts.requests.recv() => request,
            };
            match request {
                Request::Replace(settings) => self.on_replace(settings, true).await,
                Request::Hooks(new) => self.on_hooks(new).await,
                Request::Waits(reply) => {
                    let _ = reply.send(self.pending.is_some());
                }
                Request::Streams { left, reply } => {
                    let _ = reply.send(self.on_streams(left).await);
                }
                other => self.deferred.push_back(other),
            }
            // A record of a change can halt the session. The read then ends, so `run` can halt.
            if let Some(halt) = &self.halted {
                return Err(SecretFailure {
                    error: PortalError::Journal(halt.cause.clone()),
                    needs_person: true,
                });
            }
        }
    }

    /// The start of each connect, before the read of the secret: refuses a world that must not
    /// connect, takes the settings that wait, and refuses a world with no transport.
    fn prepare(&mut self) -> Result<(), PortalError> {
        self.may_connect()?;
        self.take_pending();
        self.transport().map(drop)
    }

    /// Refuses a connect of a stopped server, during the wait for a restore, and of a retired
    /// world.
    fn may_connect(&self) -> Result<(), PortalError> {
        if self.parts.stopped.load(Ordering::Acquire) {
            return Err(PortalError::Stopped);
        }
        if self.is_held() {
            return Err(PortalError::WaitsForRestore);
        }
        if self.parts.router.is_retired(self.world()) {
            return Err(PortalError::UnknownWorld(self.world().clone()));
        }
        Ok(())
    }

    fn transport(&self) -> Result<Arc<dyn Transport>, PortalError> {
        self.settings
            .transport
            .clone()
            .ok_or_else(|| PortalError::NoTransport(self.world().clone()))
    }

    /// The end of each connect, after the read of the secret gave `password`: opens the
    /// `world.connection` span, and starts the connect of the transport under
    /// [`CONNECT_TIMEOUT`]. The world can stop or retire during the read, so this refuses it
    /// again. A connect that is not an `attempt` starts the counts of the failures again.
    fn open(
        &mut self,
        password: Option<Secret>,
        depth: u8,
        attempt: bool,
    ) -> Result<(), PortalError> {
        self.may_connect()?;
        let transport = self.transport()?;
        if let Some(password) = password {
            self.password = Some(password);
        }
        self.judge.turn_on();
        for hook in &self.settings.hooks {
            hook.on_connect();
        }
        self.attempt = attempt;
        if !attempt {
            self.failed = 0;
            self.in_row = None;
        }
        let span = tracing::info_span!(
            parent: None,
            "world.connection",
            mu.world.name = %self.parts.world,
            mu.world.id = %self.parts.id.get(),
            mu.connection.end = tracing::field::Empty,
            otel.status_code = tracing::field::Empty,
        );
        span.follows_from(Span::current());
        let connect = transport.connect(self.world());
        let connect = Box::pin(async move {
            match tokio::time::timeout(CONNECT_TIMEOUT, connect).await {
                Ok(result) => result.map_err(Failure::Connect),
                Err(_) => Err(Failure::Timeout),
            }
        });
        self.conn = Conn::Connecting {
            connect,
            depth,
            frames: WaitingFrames::default(),
            span,
        };
        self.set_state(WorldState::Connecting);
        Ok(())
    }

    /// The password of a connect, read from its source. None for a world with no login.
    /// The read borrows nothing of the session, so the actor stays `Send` across it.
    fn read_secret(&self) -> impl Future<Output = SecretRead> + use<> {
        let world = self.world().clone();
        let source = self
            .settings
            .login
            .as_ref()
            .map(|_| self.settings.secret.clone());
        async move {
            let failure = |reason: String, needs_person| SecretFailure {
                error: PortalError::NoSecret(world, reason),
                needs_person,
            };
            match source {
                None => Ok(None),
                Some(None) => Err(failure("the world has no secret".to_owned(), true)),
                Some(Some(source)) => source
                    .read()
                    .await
                    .map(Some)
                    .map_err(|error| failure(error.to_string(), error.needs_person())),
            }
        }
    }

    async fn login(&mut self, depth: u8) -> Reply {
        let Some(masked) = self.write_login(depth).await? else {
            return Ok(None);
        };
        let event = self
            .record(EventKind::Login, Origin::System, &masked, depth)
            .await
            .map_err(sent_not_recorded)?;
        Ok(Some(event.seq))
    }

    /// Writes the login line of the world, if it has one, and gives the text of its event.
    async fn write_login(&mut self, depth: u8) -> Result<Option<String>, PortalError> {
        let Some(login) = self.settings.login.clone() else {
            return Ok(None);
        };
        // A connect reads the password, so a world with no password never connected.
        let Some(password) = &self.password else {
            return Err(PortalError::NotConnected(self.world().clone()));
        };
        let password = password.expose().to_owned();
        self.write_line(&login.line(&password), depth).await?;
        // The event gets the line of the template for the mask, so it never holds the password.
        Ok(Some(login.line(MASK)))
    }

    async fn on_connect(
        &mut self,
        result: Result<Box<dyn ByteStream>, Failure>,
        depth: u8,
    ) -> Result<(), PortalError> {
        match result {
            Ok(stream) => {
                let (read, write) = tokio::io::split(stream);
                let (frames, span) = match &mut self.conn {
                    Conn::Connecting { frames, span, .. } => (std::mem::take(frames), span.clone()),
                    Conn::Down | Conn::Up { .. } | Conn::Waiting { .. } | Conn::Reading { .. } => {
                        (WaitingFrames::default(), Span::current())
                    }
                };
                let connect = Instant::now();
                let waits = self.settings.login.is_some()
                    && self.settings.login_moment.deadline(connect, None) > connect;
                self.conn = Conn::Up {
                    read,
                    write,
                    framer: (self.settings.framer)(),
                    opened: connect,
                    phase: Phase::Login(PendingLogin {
                        last_byte: None,
                        depth,
                    }),
                    frames,
                    span,
                };
                if !waits {
                    self.logged_in(depth).await?;
                }
            }
            Err(Failure::Connect(error)) => {
                let refused = matches!(error.get_ref(), Some(inner) if inner.is::<Refused>());
                let cause = if refused {
                    Cause::Refused
                } else {
                    Cause::ConnectFailed
                };
                self.down(cause, &format!("the connect failed: {error}"), depth);
            }
            Err(Failure::Timeout) => {
                let seconds = CONNECT_TIMEOUT.as_secs();
                let reason = format!("the connect failed: it timed out after {seconds} seconds");
                self.down(Cause::Timeout, &reason, depth);
            }
        }
        Ok(())
    }

    /// Does the work of `timer` at its deadline `at`.
    async fn on_timer(&mut self, timer: Timer, at: Instant) {
        let span = self.conn.span();
        // A journal that failed for too long set the halt, which the loop of `run` reads.
        match timer {
            Timer::Login => {
                let _ = self.on_login_moment().instrument(span).await;
            }
            Timer::Keepalive => self.on_keepalive(at).instrument(span).await,
            Timer::AntiIdle => {
                let _ = self.on_anti_idle(at).instrument(span).await;
            }
            Timer::Attempt => self.on_attempt(),
        }
    }

    /// Sends the pending login at its moment.
    async fn on_login_moment(&mut self) -> Result<(), PortalError> {
        if let Conn::Up {
            phase: Phase::Login(pending),
            ..
        } = &self.conn
        {
            self.logged_in(pending.depth).await?;
        }
        Ok(())
    }

    /// Sends `IAC NOP` at the deadline `at` of the keepalive, with no event. The NOP is no line,
    /// so it does not set `last_write`. The next deadline counts from `at`, or from now when the
    /// timer ran late.
    async fn on_keepalive(&mut self, at: Instant) {
        if self.settings.keepalive.is_none() {
            return;
        }
        // A failed write already recorded the disconnect.
        if self
            .write_bytes(&[telnet::IAC, telnet::NOP], 0)
            .await
            .is_err()
        {
            return;
        }
        tracing::event!(
            target: crate::METRICS_TARGET,
            tracing::Level::INFO,
            mu.world.name = %self.parts.world,
            mu.world.id = %self.parts.id.get(),
            "monotonic_counter.mu.keepalive.sent" = 1_u64,
        );
        if let Conn::Up {
            phase: Phase::Live(live),
            ..
        } = &mut self.conn
        {
            live.last_keepalive = Some(at.max(Instant::now()));
        }
    }

    /// Runs the idle functions on the anti-idle command at its deadline `at`, sends the line
    /// that they give, and records it as an input of the system. The deadline counts even when
    /// no line goes out: a skip, a Lua error or a line break. The next deadline counts from `at`,
    /// or from now when the timer ran late.
    async fn on_anti_idle(&mut self, at: Instant) -> Result<(), PortalError> {
        let Conn::Up {
            phase: Phase::Live(live),
            ..
        } = &mut self.conn
        else {
            return Ok(());
        };
        live.last_anti_idle = Some(at.max(Instant::now()));
        let Some((command, _)) = self.settings.anti_idle.active() else {
            return Ok(());
        };
        let mut notes = Vec::new();
        let send = run_idle_hooks(&self.settings.hooks, command, &mut notes);
        self.notes(notes, 0).await?;
        let text = match send {
            IdleSend::Line(text) => text,
            IdleSend::Skip => {
                tracing::debug!(mu.world.name = %self.parts.world,
 mu.world.id = %self.parts.id.get(), "the idle functions skipped the anti-idle line");
                return Ok(());
            }
            IdleSend::LineBreak => {
                return self
                    .script_error("line-break", IDLE_LINE_BREAK_ERROR, 0)
                    .await;
            }
        };
        // A failed write already recorded the disconnect.
        if self.write_line(&text, 0).await.is_err() {
            return Ok(());
        }
        tracing::event!(
            target: crate::METRICS_TARGET,
            tracing::Level::INFO,
            mu.world.name = %self.parts.world,
            mu.world.id = %self.parts.id.get(),
            "monotonic_counter.mu.anti_idle.sent" = 1_u64,
        );
        self.record(EventKind::Input, Origin::System, &text, 0)
            .await
            .map(drop)
    }

    /// Moves the world to `connected`, in this order: sends the login line, sets the state and
    /// starts the times of the keepalive and the anti-idle line, records the connect and then the login, and writes the
    /// mark of each frame that waits. A failed login write ends the connection before the state
    /// changes.
    async fn logged_in(&mut self, depth: u8) -> Result<(), PortalError> {
        let Conn::Up { frames, .. } = &self.conn else {
            return Ok(());
        };
        let waiting = frames.len();
        // The world stays connecting until the login line goes out.
        let masked = self.write_login(depth).await.ok().flatten();
        // A failed write already recorded the disconnect and answered each frame.
        let Conn::Up { phase, .. } = &mut self.conn else {
            return Ok(());
        };
        *phase = Phase::Live(Box::new(Live {
            connected: Instant::now(),
            last_write: None,
            last_keepalive: None,
            last_anti_idle: None,
            list: None,
            list_guard: pattern_guard(),
            list_cut_told: false,
            quit: None,
            quit_guard: pattern_guard(),
        }));
        self.set_state(WorldState::Connected);
        self.record(EventKind::Connected, Origin::System, "connected", depth)
            .await?;
        self.judge.take(RuleInput::Connected);
        if let Some(masked) = masked {
            self.record(EventKind::Login, Origin::System, &masked, depth)
                .await?;
        }
        for _ in 0..waiting {
            if self.write_mark(depth).await.is_err() {
                return Ok(());
            }
        }
        let auto = self
            .settings
            .names
            .names
            .who()
            .is_some_and(|list| list.auto());
        if auto && self.settings.login.is_some() {
            // A failed write already recorded the disconnect.
            match self.send_list(depth).await {
                // A failed write already recorded the disconnect.
                Ok(_) | Err(PortalError::NotConnected(_)) => {}
                Err(PortalError::SentNotRecorded(cause)) => {
                    return Err(PortalError::Journal(cause));
                }
                Err(error) => return Err(error),
            }
        }
        Ok(())
    }

    /// Sends the command of the list of players, records it as an input of the system, and waits
    /// for its reply. While a reply is pending, or for a world with no list, it sends nothing.
    async fn send_list(&mut self, depth: u8) -> Reply {
        let Some(list) = self.settings.names.names.who().map(Arc::clone) else {
            return Err(PortalError::NoPlayerList(self.world().clone()));
        };
        let now = Instant::now();
        let Conn::Up {
            phase: Phase::Live(live),
            ..
        } = &self.conn
        else {
            return Err(PortalError::NotConnected(self.world().clone()));
        };
        if live
            .list
            .as_ref()
            .is_some_and(|pending| !pending.expired(now))
        {
            return Ok(None);
        }
        // A reply that started and ran out of time had no last line.
        let cut = live
            .list
            .as_ref()
            .is_some_and(|pending| pending.reader.first_at().is_some());
        if cut && let Some(error) = self.list_cut() {
            self.script_error(error.kind.name(), &error.text, depth)
                .await?;
        }
        let command = list.command().to_owned();
        self.write_line(&command, depth).await?;
        if let Conn::Up {
            phase: Phase::Live(live),
            ..
        } = &mut self.conn
        {
            live.list = Some(Box::new(PendingList {
                reader: ListReader::new(list),
                sent: now,
            }));
        }
        let event = self
            .record(EventKind::Input, Origin::System, &command, depth)
            .await
            .map_err(sent_not_recorded)?;
        Ok(Some(event.seq))
    }

    /// The error of a hidden reply that ended with no last line, or none when this connection
    /// gave it before.
    fn list_cut(&mut self) -> Option<RuleError> {
        let Conn::Up {
            phase: Phase::Live(live),
            ..
        } = &mut self.conn
        else {
            return None;
        };
        if std::mem::replace(&mut live.list_cut_told, true) {
            return None;
        }
        Some(RuleError {
            rule: "names.who.last".to_owned(),
            kind: ErrorKind::ListCut,
            text: "the list of players had no last line, so its lines went to the stream \
                   __player_names: check names.who.last"
                .to_owned(),
        })
    }

    /// Whether the line `text` from the game is a part of the reply that the session waits for,
    /// and the errors of the list on it.
    fn list_line(&mut self, text: &str) -> (bool, Vec<RuleError>) {
        let mut errors = Vec::new();
        let waits = matches!(
            &self.conn,
            Conn::Up { phase: Phase::Live(live), .. } if live.list.is_some()
        );
        if !waits {
            return (false, errors);
        }
        let text = plain(&self.masked(text)).into_owned();
        let match_kib = self.settings.match_kib;
        let Conn::Up {
            phase: Phase::Live(live),
            ..
        } = &mut self.conn
        else {
            return (false, errors);
        };
        let now = Instant::now();
        let mut inside = false;
        let cut;
        match live.list.as_mut() {
            Some(pending) if !pending.expired(now) => {
                let read = pending.reader.read(
                    &mut live.list_guard,
                    &mut Watch,
                    &mut errors,
                    cut_text(&text, match_kib),
                    now,
                );
                inside = read.inside;
                cut = read.cut;
                if read.ended {
                    live.list = None;
                }
            }
            expired => {
                cut = expired.is_some_and(|pending| pending.reader.first_at().is_some());
                live.list = None;
            }
        }
        if cut {
            errors.extend(self.list_cut());
        }
        (inside, errors)
    }

    /// Records each line of a read. If the journal fails for too long, the rest of the read is
    /// dropped with the connection.
    async fn on_bytes(&mut self, bytes: &[u8]) -> Result<(), PortalError> {
        let Conn::Up { framer, phase, .. } = &mut self.conn else {
            return Ok(());
        };
        if let Phase::Login(pending) = phase {
            // Every byte counts, telnet negotiation included.
            pending.last_byte = Some(Instant::now());
        }
        // A failed reply ends the connection after the rest of the read is recorded, so that no
        // line that came before the failure is lost.
        let mut failed = None;
        for inbound in framer.feed(bytes) {
            match inbound {
                Inbound::Line(line) => {
                    let (listed, errors) = self.list_line(&line);
                    for error in &errors {
                        self.script_error(error.kind.name(), &error.text, 0).await?;
                    }
                    // No rule runs on a line of a hidden reply.
                    if listed {
                        let (metadata, main) = (Metadata::player_names(), Streams::main());
                        self.record_line(&line, metadata, main, Ways::NONE).await?;
                        continue;
                    }
                    // The rules see the masked line, so no stream name and no error holds the
                    // password.
                    let masked = self.masked(&line);
                    let route = self.judge.take(RuleInput::Line(&masked));
                    let (mut streams, mut ways) = (Streams::main(), Ways::NONE);
                    if let Some(route) = route {
                        for error in &route.errors {
                            self.script_error(error.kind.name(), &error.text, 0).await?;
                        }
                        (streams, ways) = (route.streams, route.ways);
                    }
                    self.record_line(&line, Metadata::default(), streams, ways)
                        .await?;
                }
                Inbound::Prompt(prompt) if !has_visible_text(&prompt) => self.dropped_prompt(),
                Inbound::Prompt(prompt) => {
                    self.record(EventKind::Prompt, Origin::System, &prompt, 0)
                        .await?;
                }
                Inbound::Reply(bytes) => {
                    if failed.is_none()
                        && let Ok(Err(error)) = self.send_bytes(&bytes).await
                    {
                        failed = Some(error);
                    }
                }
                Inbound::Mark => {
                    if let Conn::Up { frames, .. } = &mut self.conn {
                        frames.answer_first();
                    }
                }
                Inbound::Message { name, body } => {
                    let text = format!("{name} {}", String::from_utf8_lossy(&body));
                    self.record(EventKind::Message, Origin::System, &text, 0)
                        .await?;
                }
            }
        }
        if let Some(error) = failed {
            self.down(Cause::Lost, &lost_reason(&error), 0);
        }
        Ok(())
    }

    async fn handle(&mut self, envelope: Envelope) -> Reply {
        let Envelope {
            command,
            origin,
            depth,
        } = envelope;
        if depth > DEPTH_LIMIT {
            let text = format!(
                "a chain of handlers passed the depth limit of {DEPTH_LIMIT}, so the engine dropped a command"
            );
            self.dropped("depth");
            self.script_error("depth", &text, depth).await?;
            return Ok(None);
        }
        if origin == Origin::Script && self.limiter.check().is_err() {
            self.dropped("rate");
            let subject = ("a handler sent", "commands");
            self.rate_drop(subject, "a command", depth).await?;
            return Ok(None);
        }
        match command {
            Command::Send { text, .. } => {
                let text = joined(text, self.settings.line_break.as_ref())
                    .map_err(PortalError::LineBreak)?;
                if !self.conn.is_connected() {
                    return Err(PortalError::NotConnected(self.world().clone()));
                }
                let mut notes = Vec::new();
                let line = PlayerLine {
                    text: &text,
                    origin,
                };
                let send = run_player_hooks(&self.settings.hooks, line, &mut notes);
                self.notes(notes, depth).await?;
                let text = match send {
                    PlayerSend::Line(text) => text,
                    PlayerSend::Gagged => return Ok(None),
                    PlayerSend::Refused { reason, line } => {
                        let text = format!("{reason}: {line}");
                        self.record(EventKind::Echo, Origin::Script, &text, depth)
                            .await?;
                        return Ok(None);
                    }
                    PlayerSend::LineBreak => {
                        self.script_error("line-break", LINE_BREAK_ERROR, depth)
                            .await?;
                        return Ok(None);
                    }
                };
                let (written, error) = self.write_player_line(&text, depth).await;
                let told = match error {
                    Some(error) => {
                        self.script_error(error.kind.name(), &error.text, depth)
                            .await
                    }
                    None => Ok(()),
                };
                written?;
                told.map_err(sent_not_recorded)?;
                let event = self
                    .record(EventKind::Input, origin, &text, depth)
                    .await
                    .map_err(sent_not_recorded)?;
                Ok(Some(event.seq))
            }
            Command::Connect { .. } => {
                if matches!(
                    self.conn,
                    Conn::Down | Conn::Waiting { .. } | Conn::Reading { .. }
                ) {
                    self.connect(origin, depth).await?;
                }
                Ok(None)
            }
            Command::Disconnect { .. } => {
                if matches!(self.conn, Conn::Down) {
                    return Ok(None);
                }
                self.down(Cause::Requested(origin), "disconnected", depth);
                Ok(None)
            }
            Command::Login { .. } if !self.conn.is_connected() => {
                Err(PortalError::NotConnected(self.world().clone()))
            }
            Command::Login { .. } => self.login(depth).await,
            Command::RefreshPlayerNames { .. } => self.send_list(depth).await,
            Command::Echo { text, .. } => {
                let event = self.record(EventKind::Echo, origin, &text, depth).await?;
                Ok(Some(event.seq))
            }
            Command::Typed { text, metadata, .. } => {
                let event = self.record_typed(origin, &text, metadata, depth).await?;
                Ok(Some(event.seq))
            }
            Command::Emit { text, .. } => {
                let event = self.record(EventKind::Custom, origin, &text, depth).await?;
                Ok(Some(event.seq))
            }
        }
    }
}

/// The guard of the quit pattern or of the patterns of the list, for a new connection or for new
/// patterns.
fn pattern_guard() -> MatchGuard {
    MatchGuard::new("pattern", UNTIL_CONNECT)
}

/// The error of a record that failed after its line went to the game.
fn sent_not_recorded(error: PortalError) -> PortalError {
    match error {
        PortalError::Journal(cause) => PortalError::SentNotRecorded(cause),
        other => other,
    }
}

/// The text of a `Send` as one line: each LF becomes `line_break`.
fn joined(text: String, line_break: Option<&LineBreak>) -> Result<String, LineBreakError> {
    if text.contains('\r') {
        return Err(LineBreakError::CarriageReturn);
    }
    if !text.contains('\n') {
        return Ok(text);
    }
    line_break
        .map(|line_break| text.replace('\n', line_break.as_str()))
        .ok_or(LineBreakError::NotJoined)
}

#[cfg(test)]
mod tests {
    use tokio::sync::oneshot::error::TryRecvError;

    use proptest::prelude::*;
    use tracing::field::{Field, Visit};
    use tracing_subscriber::layer::{Context, Layer, SubscriberExt as _};

    use super::*;

    /// The state and the value of each record of the gauge `mu.world.state`, in order.
    #[derive(Clone, Default)]
    struct Gauge(Arc<std::sync::Mutex<Vec<(String, u64)>>>);

    /// The fields of one event that the gauge reads.
    #[derive(Default)]
    struct Point {
        state: String,
        value: Option<u64>,
    }

    impl Visit for Point {
        fn record_str(&mut self, field: &Field, value: &str) {
            if field.name() == "mu.world.state.name" {
                value.clone_into(&mut self.state);
            }
        }

        fn record_u64(&mut self, field: &Field, value: u64) {
            if field.name() == "gauge.mu.world.state" {
                self.value = Some(value);
            }
        }

        fn record_debug(&mut self, _: &Field, _: &dyn std::fmt::Debug) {}
    }

    impl<S: tracing::Subscriber> Layer<S> for Gauge {
        fn on_event(&self, event: &tracing::Event<'_>, _: Context<'_, S>) {
            let mut point = Point::default();
            event.record(&mut point);
            if let Some(value) = point.value {
                self.0.lock().unwrap().push((point.state, value));
            }
        }
    }

    #[test]
    fn a_state_that_does_not_change_keeps_its_1() {
        let gauge = Gauge::default();
        let world: WorldName = "alpha/aria".parse().unwrap();
        let state = WorldState::Connected;
        tracing::subscriber::with_default(
            tracing_subscriber::registry().with(gauge.clone()),
            || move_gauge(&world, Ulid::nil(), state, state),
        );
        let last = gauge.0.lock().unwrap().last().cloned();
        assert_eq!(last, Some((state.name().to_owned(), 1)));
    }

    #[test]
    fn each_state_has_a_name() {
        let names: Vec<_> = WorldState::ALL.into_iter().map(WorldState::name).collect();
        assert_eq!(
            names,
            ["connecting", "connected", "disconnected", "reconnecting"]
        );
    }

    #[test]
    fn the_text_of_a_wait() {
        let texts = [119_400, 119_600, 149_000, 151_000, 600_000]
            .map(|wait| wait_text(Duration::from_millis(wait)));
        assert_eq!(texts, ["119 s", "2 min", "2 min", "3 min", "10 min"]);
    }

    #[test]
    fn waiting_frames_answer_in_order() {
        let mut frames = WaitingFrames::default();
        let mut answers: Vec<_> = (0..3)
            .map(|_| {
                let (frame, answer) = oneshot::channel();
                frames.push(frame);
                answer
            })
            .collect();
        frames.answer_first();
        assert!(matches!(answers[0].try_recv(), Ok(Ok(None))));
        assert!(matches!(answers[1].try_recv(), Err(TryRecvError::Empty)));
        assert!(matches!(answers[2].try_recv(), Err(TryRecvError::Empty)));
        frames.answer_all();
        assert!(matches!(answers[1].try_recv(), Ok(Ok(None))));
        assert!(matches!(answers[2].try_recv(), Ok(Ok(None))));
        // With no frame left, an answer changes nothing.
        frames.answer_first();
    }

    proptest! {
        #[test]
        fn joined_text_is_one_line(text in "[^\r]*", line_break in "[^\\p{Cc}]{1,16}") {
            let line_break = LineBreak::new(line_break).unwrap();
            let line = joined(text, Some(&line_break)).unwrap();
            prop_assert!(!line.contains(['\r', '\n']), "{line:?}");
        }
    }
}
