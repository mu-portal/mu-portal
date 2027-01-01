//! Helpers that the engine tests share. Each test runs on the paused clock.

#![allow(dead_code, reason = "each test binary uses a part of this module")]

use std::future::Future;
use std::io;
use std::pin::Pin;
use std::sync::atomic::{AtomicU32, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, PoisonError};
use std::task::{Context, Poll, Waker};
use std::time::Duration;

use futures::future::BoxFuture;
use mu_core::{
    ByteStream, Command, Event, EventKind, Handler, Journal, JournalError, LineBreak, MatchKib,
    MemoryJournal, NewEvent, Opened, Page, Portal, PortalError, Reconnect, ResolvedWorld,
    SearchPage, SearchRequest, Secret, Seq, Transport, WorldName, WorldSetup, WorldState,
};
use mu_fake_server::{FakeGame, FakeTransport};
use tokio::io::{AsyncRead, AsyncWrite, ReadBuf};
use tokio::sync::Notify;

pub mod transcript;

/// The bound of each wait. On the paused clock it passes only when nothing else can run.
pub const BOUND: Duration = Duration::from_secs(30);

pub fn world_name(text: &str) -> WorldName {
    text.parse().unwrap()
}

/// A world on its own fake game, with `password` and the default login.
pub fn world(text: &str, password: &str) -> (WorldSetup, FakeGame) {
    world_on(
        text,
        password,
        FakeTransport::new(world_name(text).character(), password),
    )
}

pub fn world_on(text: &str, password: &str, transport: FakeTransport) -> (WorldSetup, FakeGame) {
    resolved_on(text, password, transport, None, None, MatchKib::DEFAULT)
}

/// A world as [`world`] gives it, with the line break `line_break`.
pub fn world_joining(text: &str, password: &str, line_break: &str) -> (WorldSetup, FakeGame) {
    let transport = FakeTransport::new(world_name(text).character(), password);
    let line_break = LineBreak::new(line_break).unwrap();
    resolved_on(
        text,
        password,
        transport,
        Some(line_break),
        None,
        MatchKib::DEFAULT,
    )
}

fn resolved_on(
    text: &str,
    password: &str,
    transport: FakeTransport,
    line_break: Option<LineBreak>,
    rules: Option<mu_core::rules::Rules>,
    match_kib: MatchKib,
) -> (WorldSetup, FakeGame) {
    let game = transport.game();
    let mut resolved = ResolvedWorld {
        autoconnect: true,
        reconnect: Reconnect::Off,
        line_break,
        match_kib,
        ..ResolvedWorld::with_default_login(world_name(text), "env:PW".parse().unwrap())
    };
    if let Some(rules) = rules {
        resolved.rules = rules;
    }
    let setup = WorldSetup::new(
        resolved,
        Some(Secret::new(password.to_owned())),
        Arc::new(transport),
    );
    (setup, game)
}

/// A world as [`world`] gives it, with the line rules of `rules`, a TOML text with a table
/// `[rules.<name>]` for each rule, and an optional `match_kib`.
pub fn world_with_rules(text: &str, password: &str, rules: &str) -> (WorldSetup, FakeGame) {
    let transport = FakeTransport::new(world_name(text).character(), password);
    let table: toml::Table = rules.parse().unwrap();
    let entries = table
        .get("rules")
        .and_then(toml::Value::as_table)
        .map_or_default(|rules| {
            rules
                .iter()
                .map(|(name, rule)| mu_core::world::Entry {
                    name: name.clone(),
                    table: rule.as_table().unwrap().clone(),
                    origin: mu_core::world::LayerOrigin::Default,
                })
                .collect()
        });
    let rules = mu_core::rules::Rules::new(entries).unwrap();
    let match_kib = table.get("match_kib").map_or(MatchKib::DEFAULT, |kib| {
        MatchKib::new(u16::try_from(kib.as_integer().unwrap()).unwrap()).unwrap()
    });
    resolved_on(text, password, transport, None, Some(rules), match_kib)
}

pub fn portal(worlds: Vec<WorldSetup>, server_handlers: Vec<Arc<dyn Handler>>) -> Portal {
    Portal::start(
        Arc::new(MemoryJournal::new(mu_core::journal::DEFAULT_CAPACITY).unwrap()),
        worlds,
        server_handlers,
    )
}

/// Starts the portal, connects each world and waits for each greeting.
pub async fn started(worlds: Vec<WorldSetup>) -> Portal {
    let portal = portal(worlds, Vec::new());
    portal.connect_at_start().await;
    for (world, _) in portal.worlds() {
        let greeting = format!("Welcome, {}.", world.character());
        wait_event(&portal, |event| {
            event.world == world && event.text == greeting
        })
        .await;
    }
    portal
}

/// Every event in the journal now.
pub fn events(portal: &Portal) -> Vec<Event> {
    let mut subscription = portal.subscribe(Seq(1)).unwrap();
    std::iter::from_fn(|| subscription.try_next())
        .map(|item| item.unwrap())
        .collect()
}

/// Waits for the first event, from the start, that `check` accepts.
pub async fn wait_event(portal: &Portal, check: impl Fn(&Event) -> bool) -> Event {
    let mut subscription = portal.subscribe(Seq(1)).unwrap();
    let found = tokio::time::timeout(BOUND, async {
        while let Some(item) = subscription.next().await {
            let event = item.unwrap();
            if check(&event) {
                return Some(event);
            }
        }
        None
    })
    .await;
    match found {
        Ok(Some(event)) => event,
        _ => panic!("no such event; the journal holds {:#?}", events(portal)),
    }
}

/// Waits until `world` is in `state`.
pub async fn wait_state(portal: &Portal, world: &WorldName, state: WorldState) {
    let mut receiver = portal.state(world).unwrap();
    tokio::time::timeout(BOUND, receiver.wait_for(|now| now.state == state))
        .await
        .unwrap_or_else(|_| panic!("{world} never got to {state:?}"))
        .unwrap();
}

/// Waits until the engine has no work left. Panics when the wait fails or passes `BOUND`.
pub async fn idle(portal: &Portal) {
    try_idle(portal).await.expect("the engine wait failed");
}

/// Like [`idle`], but gives the result of the wait.
pub async fn try_idle(portal: &Portal) -> Result<(), PortalError> {
    tokio::time::timeout(BOUND, portal.wait_idle())
        .await
        .unwrap_or_else(|_| {
            panic!(
                "the engine never went idle; the journal holds {:#?}",
                events(portal)
            )
        })
}

/// Runs `scenario` as a task, in line with the tasks of the engine.
pub async fn as_task<T: Send + 'static>(scenario: impl Future<Output = T> + Send + 'static) -> T {
    tokio::spawn(scenario).await.unwrap()
}

/// The events of `kind`.
pub fn of_kind(portal: &Portal, kind: EventKind) -> Vec<Event> {
    events(portal)
        .into_iter()
        .filter(|event| event.kind == kind)
        .collect()
}

/// A handler from a closure.
struct On<F>(F);

impl<F: Fn(&Event) -> Vec<Command> + Send + Sync + 'static> Handler for On<F> {
    fn on_event(&self, event: &Event) -> Vec<Command> {
        (self.0)(event)
    }
}

pub fn on(f: impl Fn(&Event) -> Vec<Command> + Send + Sync + 'static) -> Arc<dyn Handler> {
    Arc::new(On(f))
}

/// A transport whose stream lets `writes_allowed` writes through and then fails every write.
/// Once those writes are through, the stream gives `incoming` as one read and then no more.
pub struct BrokenTransport {
    writes_allowed: usize,
    incoming: &'static [u8],
    stalls: bool,
    stalled: Arc<Notify>,
}

impl BrokenTransport {
    /// A stream that gives no byte and fails every write.
    pub fn refusing_writes() -> Self {
        Self::after_writes(0, b"")
    }

    pub fn after_writes(writes_allowed: usize, incoming: &'static [u8]) -> Self {
        Self {
            writes_allowed,
            incoming,
            stalls: false,
            stalled: Arc::default(),
        }
    }

    /// A stream that gives no byte, and whose writes never end: a game that reads nothing.
    pub fn stalling_writes() -> Self {
        Self {
            stalls: true,
            ..Self::refusing_writes()
        }
    }

    /// A signal that a write of a stalling stream started.
    pub fn stalled(&self) -> Arc<Notify> {
        Arc::clone(&self.stalled)
    }
}

impl Transport for BrokenTransport {
    fn connect(&self, _: &WorldName) -> BoxFuture<'static, io::Result<Box<dyn ByteStream>>> {
        let stream = BrokenStream {
            writes_left: self.writes_allowed,
            incoming: self.incoming,
            stalls: self.stalls,
            stalled: Arc::clone(&self.stalled),
            reader: None,
        };
        Box::pin(async move { Ok(Box::new(stream) as Box<dyn ByteStream>) })
    }
}

struct BrokenStream {
    writes_left: usize,
    incoming: &'static [u8],
    stalls: bool,
    stalled: Arc<Notify>,
    reader: Option<Waker>,
}

impl AsyncRead for BrokenStream {
    fn poll_read(
        mut self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut ReadBuf<'_>,
    ) -> Poll<io::Result<()>> {
        if self.writes_left > 0 || self.incoming.is_empty() {
            self.reader = Some(cx.waker().clone());
            return Poll::Pending;
        }
        buf.put_slice(std::mem::take(&mut self.incoming));
        Poll::Ready(Ok(()))
    }
}

impl AsyncWrite for BrokenStream {
    fn poll_write(
        mut self: Pin<&mut Self>,
        _: &mut Context<'_>,
        bytes: &[u8],
    ) -> Poll<io::Result<usize>> {
        if self.stalls {
            self.stalled.notify_one();
            return Poll::Pending;
        }
        if self.writes_left == 0 {
            return Poll::Ready(Err(io::ErrorKind::BrokenPipe.into()));
        }
        self.writes_left -= 1;
        if self.writes_left == 0
            && let Some(reader) = self.reader.take()
        {
            reader.wake();
        }
        Poll::Ready(Ok(bytes.len()))
    }

    fn poll_flush(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }

    fn poll_shutdown(self: Pin<&mut Self>, _: &mut Context<'_>) -> Poll<io::Result<()>> {
        Poll::Ready(Ok(()))
    }
}

/// The world `alpha/aria` on `transport`, with no login, no password, `autoconnect` and no
/// reconnect.
pub fn bare_world(transport: impl Transport) -> WorldSetup {
    let world = ResolvedWorld {
        autoconnect: true,
        reconnect: Reconnect::Off,
        ..ResolvedWorld::new(world_name("alpha/aria"))
    };
    WorldSetup::new(world, None, Arc::new(transport))
}

/// A started portal whose only world is up on `setup`, and the name of that world.
pub async fn broken_world(setup: WorldSetup) -> (Portal, WorldName) {
    let aria = world_name("alpha/aria");
    let portal = portal(vec![setup], Vec::new());
    portal.connect_at_start().await;
    wait_state(&portal, &aria, WorldState::Connected).await;
    (portal, aria)
}

/// `bytes` split into reads that end at `points`. Points out of order or past the end are
/// sorted and clamped.
pub fn reads<'a>(bytes: &'a [u8], points: &[usize]) -> Vec<&'a [u8]> {
    let mut points: Vec<usize> = points
        .iter()
        .map(|point| (*point).min(bytes.len()))
        .collect();
    points.sort_unstable();
    let mut out = Vec::new();
    let mut start = 0;
    for point in points.into_iter().chain([bytes.len()]) {
        out.push(&bytes[start..point]);
        start = point;
    }
    out
}

/// The text of each transcript under `tests/fixtures/telnet`, with its file name.
pub fn transcripts() -> Vec<(String, String)> {
    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/telnet");
    let mut files: Vec<(String, String)> = std::fs::read_dir(&dir)
        .unwrap()
        .map(|entry| {
            let path = entry.unwrap().path();
            let name = path.file_name().unwrap().to_string_lossy().into_owned();
            (name, std::fs::read_to_string(&path).unwrap())
        })
        .collect();
    files.sort();
    files
}

/// The telnet events of `events`, with each run of adjacent data events joined into one.
pub fn join_data(
    events: impl IntoIterator<Item = mu_core::telnet::Event>,
) -> Vec<mu_core::telnet::Event> {
    use mu_core::telnet::Event::Data;
    let mut out = Vec::new();
    for event in events {
        match (out.last_mut(), event) {
            (Some(Data(last)), Data(more)) => last.extend(more),
            (_, event) => out.push(event),
        }
    }
    out
}

/// The bytes of a subnegotiation: `IAC SB option`, the escaped payload, `IAC SE`.
pub fn subnegotiation(option: u8, payload: &[u8]) -> Vec<u8> {
    use mu_core::telnet::{IAC, SB, SE, escape};
    [&[IAC, SB, option][..], &escape(payload), &[IAC, SE]].concat()
}

/// Gives each of `reads` to `parser` in order, and gives the joined events and the sent bytes.
pub fn parse_reads(
    parser: &mut mu_core::telnet::Parser,
    reads: &[&[u8]],
) -> (Vec<mu_core::telnet::Event>, Vec<u8>) {
    let mut events = Vec::new();
    let mut output = Vec::new();
    for read in reads {
        parser.receive(read);
        events.extend(std::iter::from_fn(|| parser.poll_event()));
        output.extend(parser.take_output());
    }
    (join_data(events), output)
}

/// Which appends of a [`FlakyJournal`] fail.
enum Failing {
    /// None.
    Nothing,
    /// `ok` appends work, then `fail` appends fail, and then each works.
    Window { ok: u32, fail: u32 },
    /// Each append of this world.
    World(WorldName),
}

/// A journal that fails on command, over a memory journal.
pub struct FlakyJournal {
    inner: MemoryJournal,
    appends: Mutex<Failing>,
    /// The reads and opens that still fail.
    reads: AtomicU32,
    /// Each try of an append: when, for which world, with which text, and whether it worked.
    tries: Mutex<Vec<Try>>,
    /// Each try to open, failed or not.
    opens: AtomicUsize,
    /// The worlds whose id the journal does not give.
    no_id: Mutex<Vec<WorldName>>,
    /// The changes of the streams that still fail.
    changes: AtomicU32,
    /// The reads of the rules of the streams that still fail.
    rules: AtomicU32,
}

/// One try of an append to a [`FlakyJournal`].
#[derive(Clone, Debug)]
pub struct Try {
    pub at: tokio::time::Instant,
    pub world: WorldName,
    pub text: String,
    pub worked: bool,
}

impl FlakyJournal {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            inner: MemoryJournal::new(mu_core::journal::DEFAULT_CAPACITY).unwrap(),
            appends: Mutex::new(Failing::Nothing),
            reads: AtomicU32::new(0),
            tries: Mutex::new(Vec::new()),
            opens: AtomicUsize::new(0),
            no_id: Mutex::new(Vec::new()),
            changes: AtomicU32::new(0),
            rules: AtomicU32::new(0),
        })
    }

    /// Each question for the id of `world` fails.
    pub fn fail_id_of(&self, world: &WorldName) {
        self.no_id
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(world.clone());
    }

    /// The next `count` appends fail.
    pub fn fail_next(&self, count: u32) {
        self.fail_window(0, count);
    }

    /// Each append fails after `count` appends that work.
    pub fn fail_after(&self, count: u32) {
        self.fail_window(count, u32::MAX);
    }

    /// `ok` appends work, then `fail` appends fail, and then each works.
    pub fn fail_window(&self, ok: u32, fail: u32) {
        *self.appends.lock().unwrap_or_else(PoisonError::into_inner) = Failing::Window { ok, fail };
    }

    /// Each append of `world` fails.
    pub fn fail_world(&self, world: &WorldName) {
        *self.appends.lock().unwrap_or_else(PoisonError::into_inner) =
            Failing::World(world.clone());
    }

    /// Each append works again.
    pub fn heal(&self) {
        *self.appends.lock().unwrap_or_else(PoisonError::into_inner) = Failing::Nothing;
    }

    /// The next `count` reads and opens fail.
    pub fn fail_reads(&self, count: u32) {
        self.reads.store(count, Ordering::SeqCst);
    }

    /// The next change of the streams fails.
    pub fn fail_next_change(&self) {
        self.changes.store(1, Ordering::SeqCst);
    }

    /// The next `count` reads of the rules of the streams fail.
    pub fn fail_rules(&self, count: u32) {
        self.rules.store(count, Ordering::SeqCst);
    }

    /// Each try of an append, in order.
    pub fn tries(&self) -> Vec<Try> {
        self.tries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .clone()
    }

    /// The count of tries to open, failed or not.
    pub fn opens(&self) -> usize {
        self.opens.load(Ordering::SeqCst)
    }

    /// Each event that the journal holds.
    pub fn events(&self) -> Vec<Event> {
        self.inner.read(Seq(0), usize::MAX).unwrap().events
    }

    fn failing(&self, world: &WorldName) -> bool {
        let mut appends = self.appends.lock().unwrap_or_else(PoisonError::into_inner);
        match &mut *appends {
            Failing::Window { ok, .. } if *ok > 0 => {
                *ok -= 1;
                false
            }
            Failing::Window { fail, .. } if *fail > 0 => {
                *fail -= 1;
                true
            }
            Failing::Nothing | Failing::Window { .. } => false,
            Failing::World(failing) => failing == world,
        }
    }

    fn read_fails(&self) -> Result<(), JournalError> {
        Self::fails(&self.reads)
    }

    /// Fails if `count` is above 0, and then counts it down.
    fn fails(count: &AtomicU32) -> Result<(), JournalError> {
        let left = count.load(Ordering::SeqCst);
        if left == 0 {
            return Ok(());
        }
        count.store(left - 1, Ordering::SeqCst);
        Err(JournalError::Failed(Box::new(io::Error::other(
            "the disk is full",
        ))))
    }
}

impl Journal for FlakyJournal {
    fn append(&self, event: &NewEvent) -> Result<Event, JournalError> {
        let failed = self.failing(&event.world);
        self.tries
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .push(Try {
                at: tokio::time::Instant::now(),
                world: event.world.clone(),
                text: event.text.clone(),
                worked: !failed,
            });
        if failed {
            return Err(JournalError::Failed(Box::new(io::Error::other(
                "the disk is full",
            ))));
        }
        self.inner.append(event)
    }

    fn read(&self, from: Seq, limit: usize) -> Result<Page, JournalError> {
        self.read_fails()?;
        self.inner.read(from, limit)
    }

    fn read_world(
        &self,
        world: &WorldName,
        from: Seq,
        limit: usize,
    ) -> Result<Vec<Event>, JournalError> {
        self.read_fails()?;
        self.inner.read_world(world, from, limit)
    }

    fn search(&self, request: &SearchRequest) -> Result<SearchPage, JournalError> {
        self.read_fails()?;
        self.inner.search(request)
    }

    fn rename_world(&self, old: &WorldName, new: &WorldName) -> Result<(), JournalError> {
        self.inner.rename_world(old, new)
    }

    fn world_id(&self, world: &WorldName) -> Result<mu_core::Ulid, JournalError> {
        let fails = self
            .no_id
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .contains(world);
        if fails {
            return Err(JournalError::Failed(Box::new(io::Error::other(
                "the disk is full",
            ))));
        }
        self.inner.world_id(world)
    }

    fn worlds(&self) -> Result<std::collections::BTreeMap<mu_core::Ulid, WorldName>, JournalError> {
        self.inner.worlds()
    }

    fn open(&self, from: Seq, limit: usize) -> Result<Opened, JournalError> {
        self.opens.fetch_add(1, Ordering::SeqCst);
        self.read_fails()?;
        self.inner.open(from, limit)
    }

    fn set_streams(
        &self,
        world: &WorldName,
        change: &mu_core::StreamsChange,
    ) -> Result<(), JournalError> {
        Self::fails(&self.changes)?;
        self.inner.set_streams(world, change)
    }

    fn stream_rules(
        &self,
        world: &WorldName,
    ) -> Result<Option<mu_core::Fingerprint>, JournalError> {
        Self::fails(&self.rules)?;
        self.inner.stream_rules(world)
    }

    fn stream_versions(&self) -> &mu_core::StreamVersions {
        self.inner.stream_versions()
    }

    fn last(&self) -> Seq {
        self.inner.last()
    }

    fn journal_id(&self) -> mu_core::Ulid {
        self.inner.journal_id()
    }
}

/// The log of a test, as text.
#[derive(Clone, Default)]
pub struct Logs(Arc<Mutex<Vec<u8>>>);

impl Logs {
    pub fn text(&self) -> String {
        String::from_utf8_lossy(&self.0.lock().unwrap_or_else(PoisonError::into_inner)).into_owned()
    }
}

impl io::Write for Logs {
    fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
        self.0
            .lock()
            .unwrap_or_else(PoisonError::into_inner)
            .extend_from_slice(bytes);
        Ok(bytes.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        Ok(())
    }
}

impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Logs {
    type Writer = Logs;

    fn make_writer(&'a self) -> Logs {
        self.clone()
    }
}

/// Captures the warnings and the errors of the engine on this thread, until the guard drops.
pub fn capture_logs() -> (Logs, tracing::subscriber::DefaultGuard) {
    capture_logs_from(tracing::Level::WARN)
}

/// Captures the log lines of the engine at `level` and above on this thread, until the guard
/// drops.
pub fn capture_logs_from(level: tracing::Level) -> (Logs, tracing::subscriber::DefaultGuard) {
    let logs = Logs::default();
    let subscriber = tracing_subscriber::fmt()
        .with_writer(logs.clone())
        .with_ansi(false)
        .with_max_level(level)
        .finish();
    (logs, tracing::subscriber::set_default(subscriber))
}

/// A portal on `journal` with `worlds`, and each world connected and greeted.
pub async fn started_on(journal: Arc<dyn Journal>, worlds: Vec<WorldSetup>) -> Portal {
    let portal = Portal::start(journal, worlds, Vec::new());
    portal.connect_at_start().await;
    for (world, _) in portal.worlds() {
        let greeting = format!("Welcome, {}.", world.character());
        wait_event(&portal, |event| {
            event.world == world && event.text == greeting
        })
        .await;
    }
    portal
}
