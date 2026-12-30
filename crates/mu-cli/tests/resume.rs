//! The resume of `PortalClient` after a cut connection, a restart and a clean end, through
//! the relay.

use std::path::PathBuf;
use std::pin::Pin;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use futures::future::BoxFuture;
use futures::{Stream, StreamExt as _};
use mu_client::{
    ApiStream, ApiTransport, ClientEvent, JournalId, LostCause, NotAccepted, OpenError,
    PortalClient, Position, UnixTransport,
};
use rustix::process::Signal;
use tokio::sync::watch;

use support::process::{
    BOUND, Relay, ServerBuilder, ServerProcess, Session, greeting, private_tempdir, read_until,
    restart, wait_until,
};

mod support;

use support::SendText as _;

type Events = Pin<Box<dyn Stream<Item = ClientEvent> + Send>>;

/// A server with a memory journal, so that a restart starts a new journal.
fn builder() -> ServerBuilder {
    ServerBuilder::new()
        .arg("--journal-kind")
        .arg("memory")
        .fake_worlds(&["alpha/aria"])
}

/// A session on the server of `builder`, with its stream through a relay in front of it.
async fn relayed(builder: ServerBuilder) -> (Session, Relay) {
    let server = builder.start().await;
    let relay = Relay::before(&server);
    let session = Session::through(server, relay.socket());
    (session, relay)
}

/// Reads the stream of `session` to the next event with the text `text`.
async fn line(session: &mut Session, text: &str) {
    let is_line =
        |item: &ClientEvent| matches!(item, ClientEvent::Event(event) if event.text == text);
    session.next_item(text, is_line).await;
}

/// Waits until `alpha/aria` is connected, then sends `text` to it on a direct client, not
/// through the relay.
async fn send(server: &ServerProcess, text: &str) {
    server.up("alpha/aria").await;
    server.client().send_text("alpha/aria", text).await.unwrap();
}

/// Waits until the server recorded the line `text`, and returns its number. It reads the events
/// on a direct client, not through the relay.
async fn recorded(server: &ServerProcess, text: &str) -> u64 {
    let events = Box::pin(server.client().events(None)).filter_map(|item| async {
        match item {
            ClientEvent::Event(event) => Some(event),
            _ => None,
        }
    });
    let events = Box::pin(events);
    read_until(events, text, |event| event.text == text, &mut Vec::new())
        .await
        .seq
}

fn seqs(items: &[ClientEvent]) -> Vec<u64> {
    items
        .iter()
        .filter_map(|item| match item {
            ClientEvent::Event(event) => Some(event.seq),
            _ => None,
        })
        .collect()
}

fn journal_of(item: &ClientEvent) -> JournalId {
    match item {
        ClientEvent::Reset { journal_id, .. } => journal_id.clone(),
        other => panic!("not a reset: {other:?}"),
    }
}

#[tokio::test]
async fn resume_after_cut_connection() {
    let (mut session, relay) = relayed(builder()).await;
    line(&mut session, &greeting("alpha/aria")).await;
    // The hold keeps the client out until the server recorded the events of the cut.
    relay.hold();
    assert!(relay.cut() >= 1, "no connection to cut");
    session
        .next_item("the loss", |item| matches!(item, ClientEvent::Lost(_)))
        .await;
    send(&session.server, "one").await;
    send(&session.server, "two").await;
    let during = session.server.client().list_worlds().await.unwrap();
    assert_eq!(during.len(), 1);
    let last_seq = recorded(&session.server, "You say, \"two\"").await;
    relay.release();
    let resumed = session
        .next_item("the resume", |item| {
            matches!(item, ClientEvent::Resumed { .. })
        })
        .await;
    assert_eq!(resumed, ClientEvent::Resumed { last_seq });
    line(&mut session, "You say, \"one\"").await;
    line(&mut session, "You say, \"two\"").await;
    let before = seqs(
        &session.items()[..session
            .items()
            .iter()
            .position(|item| matches!(item, ClientEvent::Lost(_)))
            .unwrap()],
    );
    let after = seqs(
        &session.items()[session
            .items()
            .iter()
            .position(|item| matches!(item, ClientEvent::Lost(_)))
            .unwrap()..],
    );
    assert!(
        after.len() >= 4,
        "the client read the events of the cut after the resume: {after:?}"
    );
    assert!(before.iter().all(|seq| !after.contains(seq)));
    let seqs = seqs(session.items());
    let want: Vec<u64> = (1..=seqs.len() as u64).collect();
    assert_eq!(seqs, want, "each number once, in order, with no gap");
}

/// Reads events 1 to 5, with `before`, stops the server with `signal`, starts a new one on
/// the same socket, and checks that the client resets and holds only the new events.
async fn resets_after(signal: Signal) {
    let (mut session, _relay) = relayed(builder()).await;
    let first = session
        .next_item("the first hello", |item| {
            matches!(item, ClientEvent::Reset { .. })
        })
        .await;
    send(&session.server, "before").await;
    line(&mut session, "You say, \"before\"").await;
    assert_eq!(seqs(session.items()), [1, 2, 3, 4, 5]);

    session.server.signal(signal);
    session.server.wait_exit().await;
    // The old stream ends first. On SIGTERM it carries the disconnect of the world.
    session
        .next_item("the loss", |item| matches!(item, ClientEvent::Lost(_)))
        .await;
    let dir = std::sync::Arc::clone(session.server.dir());
    session.server = builder().in_dir(&dir).start().await;
    send(&session.server, "after").await;

    let mark = session.items().len();
    let reset = session
        .next_item("the reset", |item| {
            matches!(item, ClientEvent::Reset { .. })
        })
        .await;
    assert_ne!(journal_of(&reset), journal_of(&first));
    line(&mut session, "You say, \"after\"").await;
    let after = &session.items()[mark..];
    assert_eq!(seqs(after).first(), Some(&1));
    assert!(
        after.iter().all(
            |item| !matches!(item, ClientEvent::Event(event) if event.text.contains("before"))
        )
    );
}

#[tokio::test]
async fn resume_after_server_restart() {
    resets_after(Signal::KILL).await;
}

#[tokio::test]
async fn resume_after_clean_end() {
    resets_after(Signal::TERM).await;
}

#[tokio::test]
async fn resume_after_restart_with_a_journal_file() {
    let dir = std::sync::Arc::new(private_tempdir());
    let builder = ServerBuilder::new()
        .in_dir(&dir)
        .journal_in(dir.path())
        .fake_worlds(&["alpha/aria"]);
    let (mut session, _relay) = relayed(builder).await;
    session
        .next_item("the first hello", |item| {
            matches!(item, ClientEvent::Reset { .. })
        })
        .await;
    send(&session.server, "before").await;
    line(&mut session, "You say, \"before\"").await;
    assert_eq!(seqs(session.items()), [1, 2, 3, 4, 5]);

    restart(session.server.socket()).await;
    session
        .next_item("the resume", |item| {
            matches!(item, ClientEvent::Resumed { .. })
        })
        .await;
    send(&session.server, "after").await;
    line(&mut session, "You say, \"after\"").await;

    let resets = session
        .items()
        .iter()
        .filter(|item| matches!(item, ClientEvent::Reset { .. }))
        .count();
    assert_eq!(resets, 1, "{:?}", session.items());
    assert!(
        session
            .items()
            .iter()
            .any(|item| matches!(item, ClientEvent::Event(event) if event.text == "before"))
    );
    let seqs = seqs(session.items());
    let want: Vec<u64> = (1..=seqs.len() as u64).collect();
    assert_eq!(seqs, want, "each number once, in order, with no gap");
    let after = session
        .items()
        .iter()
        .filter(|item| matches!(item, ClientEvent::Event(event) if event.text == "after"))
        .count();
    assert_eq!(after, 1);
}

/// A server whose journal holds the events 1 to 5, and the id of its journal.
async fn five_events() -> (ServerProcess, JournalId) {
    let (mut session, _relay) = relayed(builder()).await;
    let first = session
        .next_item("the first hello", |item| {
            matches!(item, ClientEvent::Reset { .. })
        })
        .await;
    send(&session.server, "before").await;
    line(&mut session, "You say, \"before\"").await;
    assert_eq!(seqs(session.items()), [1, 2, 3, 4, 5]);
    (session.server, journal_of(&first))
}

/// The first item of a new stream of `server` from `from`, and the number of its first event.
async fn opened_from(server: &ServerProcess, from: Option<Position>) -> (ClientEvent, u64) {
    let mut events = Box::pin(server.client().events(from));
    wait_until(BOUND, "the first event", async {
        let first = events.next().await.expect("the stream has no end");
        loop {
            if let ClientEvent::Event(event) = events.next().await.expect("the stream has no end") {
                return (first, event.seq);
            }
        }
    })
    .await
}

/// Whether `item` is a reset to the journal `journal`.
fn resets_to(item: &ClientEvent, journal: &JournalId) -> bool {
    matches!(item, ClientEvent::Reset { journal_id, .. } if journal_id == journal)
}

#[tokio::test]
async fn a_stream_from_a_position_resumes() {
    let (server, journal) = five_events().await;
    let (first, seq) = opened_from(&server, Some(Position { journal, last: 3 })).await;
    assert_eq!((first, seq), (ClientEvent::Resumed { last_seq: 5 }, 4));
}

#[tokio::test]
async fn a_position_of_another_journal_starts_again() {
    let (server, journal) = five_events().await;
    let older = Position {
        journal: "01BX5ZZKBKACTAV9WEVGEMMVRZ".to_owned().into(),
        last: 3,
    };
    let (first, seq) = opened_from(&server, Some(older)).await;
    assert_eq!((resets_to(&first, &journal), seq), (true, 1), "{first:?}");
}

#[tokio::test]
async fn a_position_past_the_end_starts_again() {
    let (server, journal) = five_events().await;
    let past = Position {
        journal: journal.clone(),
        last: 9,
    };
    let (first, seq) = opened_from(&server, Some(past)).await;
    assert_eq!((resets_to(&first, &journal), seq), (true, 1), "{first:?}");
}

#[tokio::test]
async fn a_position_at_the_largest_number_starts_again() {
    let (server, journal) = five_events().await;
    let largest = Position {
        journal: journal.clone(),
        last: u64::MAX,
    };
    let (first, seq) = opened_from(&server, Some(largest)).await;
    assert_eq!((resets_to(&first, &journal), seq), (true, 1), "{first:?}");
}

#[tokio::test]
async fn a_stream_with_no_position_starts_from_the_first_event() {
    let (server, journal) = five_events().await;
    let (first, seq) = opened_from(&server, None).await;
    assert_eq!((resets_to(&first, &journal), seq), (true, 1), "{first:?}");
}

#[tokio::test]
async fn a_cut_connection_names_an_error() {
    let (mut session, relay) = relayed(builder()).await;
    line(&mut session, &greeting("alpha/aria")).await;
    assert!(relay.cut() >= 1, "no connection to cut");
    let lost = session
        .next_item("the loss", |item| matches!(item, ClientEvent::Lost(_)))
        .await;
    assert!(
        matches!(lost, ClientEvent::Lost(LostCause::Failed(_))),
        "{lost:?}"
    );
}

#[tokio::test]
async fn a_clean_end_names_no_error() {
    let (mut session, _relay) = relayed(builder()).await;
    line(&mut session, &greeting("alpha/aria")).await;
    session.server.signal(Signal::TERM);
    let lost = session
        .next_item("the loss", |item| matches!(item, ClientEvent::Lost(_)))
        .await;
    assert_eq!(lost, ClientEvent::Lost(LostCause::Ended));
}

/// A transport to a Unix socket that counts its opens.
struct Counted {
    socket: PathBuf,
    opens: Arc<watch::Sender<usize>>,
}

impl ApiTransport for Counted {
    fn name(&self) -> &'static str {
        "counted"
    }

    fn open(&self) -> BoxFuture<'static, Result<Box<dyn ApiStream>, OpenError>> {
        self.opens.send_modify(|opens| *opens += 1);
        UnixTransport::new(&self.socket).open()
    }
}

/// Reads `events` to the first item that `check` accepts, and keeps each item in `seen`.
async fn read_to(
    events: &mut Events,
    seen: &mut Vec<ClientEvent>,
    check: impl Fn(&ClientEvent) -> bool,
) {
    loop {
        let item = events.next().await.expect("the stream has no end");
        let done = check(&item);
        seen.push(item);
        if done {
            return;
        }
    }
}

#[tokio::test]
async fn a_server_that_stays_away_reports_one_loss() {
    let mut server = builder().start().await;
    let opens = Arc::new(watch::channel(0).0);
    let mut counted = opens.subscribe();
    let client = PortalClient::over(Counted {
        socket: server.socket().to_owned(),
        opens: Arc::clone(&opens),
    });
    let mut events: Events = Box::pin(client.events(None));
    let mut seen = Vec::new();
    let reset = |item: &ClientEvent| matches!(item, ClientEvent::Reset { .. });
    wait_until(
        BOUND,
        "the first reset",
        read_to(&mut events, &mut seen, reset),
    )
    .await;
    server.signal(Signal::KILL);
    server.wait_exit().await;
    let lost = |item: &ClientEvent| matches!(item, ClientEvent::Lost(_));
    wait_until(BOUND, "the loss", read_to(&mut events, &mut seen, lost)).await;
    let before = *counted.borrow_and_update();
    // The stream makes its opens only while it is read, so a task reads it during the wait.
    let reading = tokio::spawn(async move {
        let back = |item: &ClientEvent| {
            matches!(
                item,
                ClientEvent::Reset { .. } | ClientEvent::Resumed { .. }
            )
        };
        read_to(&mut events, &mut seen, back).await;
        seen
    });
    wait_until(
        BOUND,
        "three failed opens",
        counted.wait_for(|opens| *opens >= before + 3),
    )
    .await
    .unwrap();
    let dir = Arc::clone(server.dir());
    let _server = builder().in_dir(&dir).start().await;
    let seen = wait_until(BOUND, "the stream is back", reading)
        .await
        .unwrap();
    let losses = seen
        .iter()
        .filter(|item| matches!(item, ClientEvent::Lost(_)))
        .count();
    assert_eq!(losses, 1, "{seen:?}");
}

/// A transport to a Unix socket whose server accepts the client one time. It counts its opens.
struct AcceptedOnce {
    socket: PathBuf,
    opens: Arc<AtomicUsize>,
}

impl ApiTransport for AcceptedOnce {
    fn name(&self) -> &'static str {
        "accepted once"
    }

    fn open(&self) -> BoxFuture<'static, Result<Box<dyn ApiStream>, OpenError>> {
        if self.opens.fetch_add(1, Ordering::SeqCst) == 0 {
            return UnixTransport::new(&self.socket).open();
        }
        let refused = NotAccepted("run mu pair".to_owned());
        Box::pin(std::future::ready(Err(refused.into())))
    }
}

#[tokio::test]
async fn a_stream_reports_a_refusal_one_time() {
    let mut server = builder().start().await;
    let opens = Arc::new(AtomicUsize::new(0));
    let client = PortalClient::over(AcceptedOnce {
        socket: server.socket().to_owned(),
        opens: Arc::clone(&opens),
    });
    let mut events: Events = Box::pin(client.events(None));
    let mut seen = Vec::new();
    let reset = |item: &ClientEvent| matches!(item, ClientEvent::Reset { .. });
    wait_until(
        BOUND,
        "the first reset",
        read_to(&mut events, &mut seen, reset),
    )
    .await;
    server.signal(Signal::KILL);
    server.wait_exit().await;
    let states = events.filter(|item| {
        let is_state = !matches!(item, ClientEvent::Event(_));
        std::future::ready(is_state)
    });
    let last: Vec<ClientEvent> = wait_until(BOUND, "the end of the stream", states.collect()).await;
    assert!(
        matches!(
            last.as_slice(),
            [ClientEvent::Lost(_), ClientEvent::NotAccepted(_)]
        ),
        "{last:?}"
    );
    assert_eq!(opens.load(Ordering::SeqCst), 2);
}
