//! The driver of a core, with a server that never answers or a server of the test.

use std::cell::OnceCell;
use std::future::pending;
use std::sync::{Arc, Mutex, OnceLock, mpsc as blocking};
use std::time::Duration;

use futures::future::BoxFuture;
use mu_client::fake::{FakeServer, Opening, Talk};
use mu_client::{ApiStream, ApiTransport, OpenError, PortalClient, SurfaceAnswer};
use mu_config::Kind;
use mu_model::{
    Call, Change, Changed, Command, Core, Level, Listener, PaneKey, Panic, SendMode, Sent, Setup,
    StatePart, core, drive,
};
use mu_proto::__buffa::oneof::report_presence_request::Current;
use mu_proto::__buffa::oneof::subscribe_response::Message;
use mu_proto::{
    Hello, NoCurrentWorld, ReadPosition, ReportPresenceRequest, SubscribeResponse, SurfaceOpened,
    WatchPresenceResponse,
};
use tokio::sync::mpsc;
use tokio::task::JoinHandle;
use tokio::time::Instant;
use tracing::span::{Attributes, Id};
use tracing_subscriber::layer::{Context, Layer, SubscriberExt as _};

use support::{ARIA, BRYN, JOURNAL, SURFACE, game_line, id, named, notice, reply};

mod support;

/// A transport whose opens never end.
struct Silent;

impl ApiTransport for Silent {
    fn name(&self) -> &'static str {
        "silent"
    }

    fn open(&self) -> BoxFuture<'static, Result<Box<dyn ApiStream>, OpenError>> {
        Box::pin(pending())
    }
}

/// The setup of a core with two worlds.
fn setup() -> Setup {
    Setup {
        configuration: Some(reply("1")),
        worlds: Some(vec![named(ARIA), named(BRYN)]),
        ..Setup::new(Kind::Tui)
    }
}

/// A listener that runs `F` for each change.
struct Run<F>(F);

impl<F: Fn(Change) + Send + Sync> Listener for Run<F> {
    fn changed(&self, change: Change) {
        (self.0)(change);
    }
}

/// Starts the driver of the core of `setup` with `listener`.
fn started(
    setup: Setup,
    listener: impl Fn(Change) + Send + Sync + 'static,
) -> (Core, JoinHandle<Result<(), Panic>>) {
    started_with(Silent, setup, listener)
}

/// Starts the driver of the core of `setup` with `listener` against the server of `transport`.
fn started_with(
    transport: impl ApiTransport,
    setup: Setup,
    listener: impl Fn(Change) + Send + Sync + 'static,
) -> (Core, JoinHandle<Result<(), Panic>>) {
    let (core, port) = core(setup);
    let client = PortalClient::over(transport);
    let driver = tokio::spawn(drive(port, client, None, Arc::new(Run(listener))));
    (core, driver)
}

/// A fake server, and the surfaces that a client opens on it.
type Served = (FakeServer, mpsc::UnboundedReceiver<Opening>);

/// Starts the driver of the core of `setup` with `listener` against `server`, with the surface
/// `chat`, whose open comes to `opens`.
async fn started_on(
    (server, mut opens): Served,
    setup: Setup,
    listener: impl Fn(Change) + Send + Sync + 'static,
) -> (Core, JoinHandle<Result<(), Panic>>, Opening) {
    let client = PortalClient::over(server);
    let open = async {
        let open = opens.recv().await.expect("the open of the surface");
        open.say(SurfaceOpened {
            id: SURFACE.to_owned(),
            name: "chat".to_owned(),
            ..Default::default()
        });
        open
    };
    let (answer, open) = tokio::join!(client.open_surface("chat"), open);
    let Ok(SurfaceAnswer::Opened(surface)) = answer else {
        panic!("the surface is not open");
    };
    let (core, port) = core(Setup {
        surface: Ok(surface.opened().clone()),
        ..setup
    });
    let listener = Arc::new(Run(listener));
    let driver = tokio::spawn(drive(port, client, Some(surface), listener));
    (core, driver, open)
}

/// A core whose listener gives each change to the receiver.
fn heard(setup: Setup) -> (Core, mpsc::UnboundedReceiver<Change>) {
    let (sender, receiver) = mpsc::unbounded_channel();
    let (core, _) = started(setup, move |change| {
        let _ = sender.send(change);
    });
    (core, receiver)
}

/// Runs `command` of a client that has the newest snapshot.
fn run(core: &Core, command: Command) {
    core.run(core.snapshot().seen(), command);
}

/// Runs a command that gives a warning.
fn warn(core: &Core) {
    let sent = core.send(
        core.snapshot().seen(),
        "/nosuch".to_owned(),
        SendMode::Whole,
    );
    assert_eq!(sent, Sent::Refused);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_call_returns_while_the_listener_waits() {
    let (entered, mut inside) = mpsc::unbounded_channel();
    let (open, gate) = blocking::channel::<()>();
    let gate = Mutex::new(gate);
    let (core, _) = started(setup(), move |change| {
        let _ = entered.send(change.revision);
        // The end of the test closes the gate, so the thread of the driver does not stay here.
        let _ = gate.lock().unwrap().recv();
    });
    run(&core, Command::Focus(BRYN.to_owned()));
    let first = inside.recv().await.expect("a change");
    // The listener holds the first change until the test opens the gate.
    run(&core, Command::Focus(ARIA.to_owned()));
    let focus = core.snapshot().focus;
    assert_eq!((first, focus), (1, Some(id(ARIA))));
    assert!(inside.is_empty());
    open.send(()).unwrap();
    assert_eq!(inside.recv().await, Some(2));
}

#[tokio::test]
async fn a_listener_takes_a_snapshot() {
    let own: Arc<OnceLock<Core>> = Arc::default();
    let (sender, mut receiver) = mpsc::unbounded_channel();
    let (core, _) = started(setup(), {
        let own = Arc::clone(&own);
        move |change| {
            let snapshot = own.get().expect("the core").snapshot();
            let _ = sender.send((change.revision, snapshot.revision, snapshot.focus));
        }
    });
    own.set(core.clone()).expect("one core");
    run(&core, Command::Focus(BRYN.to_owned()));
    assert_eq!(receiver.recv().await, Some((1, 1, Some(id(BRYN)))));
}

#[tokio::test]
async fn the_listener_gets_the_changes_in_order() {
    let (core, mut receiver) = heard(setup());
    for _ in 0..10 {
        run(&core, Command::FocusNext);
        warn(&core);
    }
    let last = core.snapshot().revision;
    let mut revisions = Vec::new();
    while revisions.last() != Some(&last) {
        revisions.push(receiver.recv().await.expect("a change").revision);
    }
    assert_eq!(revisions, (1..=last).collect::<Vec<_>>());
}

/// The milliseconds of the clock of tokio since the first read of it in this test.
fn tokio_ms() -> i64 {
    thread_local! {
        static START: OnceCell<Instant> = const { OnceCell::new() };
    }
    let start = START.with(|start| *start.get_or_init(Instant::now));
    i64::try_from(start.elapsed().as_millis()).expect("a time of a test")
}

/// The clock is the virtual time of tokio, so the test does not wait for the 10 seconds.
#[tokio::test(start_paused = true)]
async fn an_expired_notice_needs_no_call() {
    let (core, mut receiver) = heard(Setup {
        clock: tokio_ms,
        ..setup()
    });
    warn(&core);
    let mut notices = async || loop {
        let change = receiver.recv().await.expect("a change");
        if matches!(change.what, Changed::Parts(parts) if parts.contains(&StatePart::Notices)) {
            return (core.snapshot().alert.map(|alert| alert.notice), tokio_ms());
        }
    };
    let warning = notice(Level::Warning, "unknown command /nosuch");
    assert_eq!(notices().await, (Some(warning), 0));
    assert_eq!(notices().await, (None, 10_000));
}

/// A layer that panics at the span of a call that lists the worlds.
struct PanicsInAList;

impl<S: tracing::Subscriber> Layer<S> for PanicsInAList {
    fn on_new_span(&self, _: &Attributes<'_>, _: &Id, _: Context<'_, S>) {
        assert_ne!(Call::current(), Some(Call::List), "a panic of the test");
    }
}

#[tokio::test]
async fn a_panic_of_a_call_ends_the_drive() {
    let subscriber = tracing_subscriber::registry().with(PanicsInAList);
    // The runtime of the test has one thread, so each task of the driver sees the subscriber.
    let _guard = tracing::subscriber::set_default(subscriber);
    let (core, driver) = started(setup(), |_| {});
    run(&core, Command::ListWorlds);
    let panic = driver.await.expect("the end of the driver");
    assert_eq!(
        panic.expect_err("a panic").to_string(),
        "the list call panicked"
    );
}

/// A core against a [`FakeServer`], and the side of the test of its talk.
struct Talking {
    core: Core,
    presence: mpsc::UnboundedSender<WatchPresenceResponse>,
    reports: mpsc::UnboundedReceiver<ReportPresenceRequest>,
    driver: JoinHandle<Result<(), Panic>>,
    /// The stream of the events stays open while this lives.
    _events: mpsc::UnboundedSender<SubscribeResponse>,
    /// The surface stays open while this lives.
    _open: Opening,
}

/// A server that ends each call of the reports as `report_ends` says, and the side of the test of
/// its talk: the events, the presence and the reports.
fn fake(
    report_ends: Vec<&'static str>,
) -> (
    Served,
    mpsc::UnboundedSender<SubscribeResponse>,
    mpsc::UnboundedSender<WatchPresenceResponse>,
    mpsc::UnboundedReceiver<ReportPresenceRequest>,
) {
    let (events, heard_events) = mpsc::unbounded_channel();
    let (presence, heard_presence) = mpsc::unbounded_channel();
    let (sent_reports, reports) = mpsc::unbounded_channel();
    let (opens, opened) = mpsc::unbounded_channel();
    // No test of this file reads a request of another call.
    let (asked, _) = mpsc::unbounded_channel();
    let server = FakeServer::new(Talk {
        events: heard_events,
        presence: heard_presence,
        report_ends,
        opens,
        reports: sent_reports,
        asked,
    });
    ((server, opened), events, presence, reports)
}

/// A core whose server has one line of each world, where the main pane of `alpha/aria` is visible,
/// and ends each call of the reports as `report_ends` says. It waits until both lines came.
async fn talking(report_ends: Vec<&'static str>) -> Talking {
    let (server, events, presence, reports) = fake(report_ends);
    let hello = Message::Hello(Box::new(Hello {
        journal_id: JOURNAL.to_owned(),
        first_seq: 1,
        last_seq: 0,
        ..Default::default()
    }));
    let lines = [game_line(ARIA, 1, "a"), game_line(BRYN, 2, "b")];
    let lines = lines.map(|line| Message::Event(Box::new(line)));
    for message in std::iter::once(hello).chain(lines) {
        let message = SubscribeResponse {
            message: Some(message),
            ..Default::default()
        };
        events.send(message).expect("the server");
    }
    let (woke, mut wakes) = mpsc::unbounded_channel();
    let setup = Setup {
        clock: tokio_ms,
        ..setup()
    };
    let woke = move |_| {
        let _ = woke.send(());
    };
    let (core, driver, open) = started_on(server, setup, woke).await;
    while !has_mark(&core, BRYN) {
        wakes.recv().await.expect("a change");
    }
    let main = core.snapshot().pane(&PaneKey::main(Some(id(ARIA))));
    core.shows(vec![main.expect("the main pane")]);
    Talking {
        core,
        presence,
        reports,
        driver,
        _events: events,
        _open: open,
    }
}

fn has_mark(core: &Core, world: &str) -> bool {
    let worlds = core.snapshot().worlds;
    worlds.iter().any(|each| each.name == world && each.unseen)
}

/// The positions of `report`: the id of the world and the number.
fn positions(report: &ReportPresenceRequest) -> Vec<(&str, u64)> {
    let each = report.positions.iter();
    each.map(|position| (position.world_id.as_str(), position.seq))
        .collect()
}

#[tokio::test(start_paused = true)]
async fn a_core_goes_on_after_a_refusal() {
    let mut server = talking(vec!["permission_denied"]).await;
    server.reports.recv().await.expect("the first report");
    tokio::time::sleep(Duration::from_secs(60)).await;
    assert!(server.reports.is_empty());
    assert_eq!(server.core.snapshot().alert, None);
    assert!(has_mark(&server.core, BRYN));
    server
        .presence
        .send(WatchPresenceResponse {
            journal_id: JOURNAL.to_owned(),
            whole: true,
            positions: vec![ReadPosition {
                world: BRYN.to_owned(),
                world_id: id(BRYN).to_string(),
                stream: "main".to_owned(),
                seq: 2,
                ..Default::default()
            }],
            ..Default::default()
        })
        .expect("the server");
    tokio::time::sleep(Duration::from_secs(1)).await;
    assert!(!has_mark(&server.core, BRYN));
}

#[tokio::test(start_paused = true)]
async fn a_core_reports_again_after_a_loss() {
    let mut server = talking(vec!["unavailable", "unavailable"]).await;
    let mut last = None;
    for _ in 0..3 {
        last = server.reports.recv().await;
    }
    let last = last.expect("the third call");
    let aria = id(ARIA).to_string();
    assert_eq!(
        (&last.current, positions(&last)),
        (
            &Some(Current::CurrentWorldId(aria.clone())),
            vec![(aria.as_str(), 1)]
        )
    );
}

#[tokio::test(start_paused = true)]
async fn a_report_with_no_current_world() {
    let (server, _events, _presence, mut reports) = fake(Vec::new());
    let waiting = Setup {
        worlds: None,
        ..setup()
    };
    let (_core, _, _open) = started_on(server, waiting, |_| {}).await;
    let report = reports.recv().await.expect("the first report");
    assert_eq!(report.current, Some(NoCurrentWorld::default().into()));
}

#[tokio::test(start_paused = true)]
async fn the_close_of_a_core_sends_its_last_report() {
    let mut server = talking(Vec::new()).await;
    server.reports.recv().await.expect("the first report");
    run(&server.core, Command::Focus(BRYN.to_owned()));
    server.core.close();
    let end = server.driver.await.expect("the end of the driver");
    assert!(end.is_ok());
    let mut last = None;
    while let Some(report) = server.reports.recv().await {
        last = Some(report);
    }
    let last = last.expect("the last report");
    let bryn = id(BRYN).to_string();
    assert_eq!(last.current, Some(Current::CurrentWorldId(bryn)));
    assert_eq!(last.surface_id, SURFACE);
}

#[tokio::test(start_paused = true)]
async fn a_core_with_no_surface_reports_nothing_and_ends() {
    let ((server, _opens), _events, _presence, mut reports) = fake(Vec::new());
    let (core, driver) = started_with(server, setup(), |_| {});
    tokio::time::sleep(Duration::from_secs(60)).await;
    core.close();
    assert!(driver.await.expect("the end of the driver").is_ok());
    assert!(reports.recv().await.is_none());
}
