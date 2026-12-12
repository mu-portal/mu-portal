//! The resume of `PortalClient` after a cut connection, a restart and a clean end, through
//! the relay.

use std::pin::Pin;

use futures::{Stream, StreamExt as _};
use mu_client::{ClientEvent, PortalClient};
use rustix::process::Signal;

use support::process::{
    BOUND, Relay, ServerBuilder, ServerProcess, greeting, private_tempdir, read_until, restart,
    wait_until,
};

mod support;

type Events = Pin<Box<dyn Stream<Item = ClientEvent> + Send>>;

/// A server with a memory journal, so that a restart starts a new journal.
fn builder() -> ServerBuilder {
    ServerBuilder::new()
        .arg("--journal-kind")
        .arg("memory")
        .fake_worlds(&["alpha/aria"])
}

/// The server, a relay in front of it, and a client stream through the relay.
struct Rig {
    server: ServerProcess,
    relay: Relay,
    events: Events,
    seen: Vec<ClientEvent>,
}

impl Rig {
    async fn start() -> Self {
        Self::start_with(builder()).await
    }

    async fn start_with(builder: ServerBuilder) -> Self {
        let server = builder.start().await;
        let relay = Relay::start(&server.dir().path().join("relay.sock"), server.socket());
        let events = Box::pin(PortalClient::unix(relay.socket()).events());
        Self {
            server,
            relay,
            events,
            seen: Vec::new(),
        }
    }

    /// Reads the stream to the first item that `check` accepts, and returns it.
    async fn until(&mut self, what: &str, check: impl Fn(&ClientEvent) -> bool) -> ClientEvent {
        wait_until(BOUND, what, async {
            loop {
                let item = self.events.next().await.expect("the stream has no end");
                self.seen.push(item.clone());
                if check(&item) {
                    return item;
                }
            }
        })
        .await
    }

    async fn line(&mut self, text: &str) {
        self.until(
            text,
            |item| matches!(item, ClientEvent::Event(event) if event.text == text),
        )
        .await;
    }

    /// Sends `text` to the connected world on a direct client, not through the relay.
    async fn send(&self, text: &str) {
        self.server.up("alpha/aria").await;
        self.server.client().send("alpha/aria", text).await.unwrap();
    }

    /// Waits until the server recorded the line `text`, and returns its number. It reads the
    /// events on a direct client, not through the relay.
    async fn recorded(&self, text: &str) -> u64 {
        let events = Box::pin(self.server.client().events()).filter_map(|item| async {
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
}

fn journal_of(item: &ClientEvent) -> String {
    match item {
        ClientEvent::Reset { journal_id, .. } => journal_id.clone(),
        other => panic!("not a reset: {other:?}"),
    }
}

#[tokio::test]
async fn resume_after_cut_connection() {
    let mut rig = Rig::start().await;
    rig.line(&greeting("alpha/aria")).await;
    // The hold keeps the client out until the server recorded the events of the cut.
    rig.relay.hold();
    assert!(rig.relay.cut() >= 1, "no connection to cut");
    rig.until("the loss", |item| *item == ClientEvent::Lost)
        .await;
    rig.send("one").await;
    rig.send("two").await;
    let during = rig.server.client().list_worlds().await.unwrap();
    assert_eq!(during.len(), 1);
    let last_seq = rig.recorded("You say, \"two\"").await;
    rig.relay.release();
    let resumed = rig
        .until("the resume", |item| {
            matches!(item, ClientEvent::Resumed { .. })
        })
        .await;
    assert_eq!(resumed, ClientEvent::Resumed { last_seq });
    rig.line("You say, \"one\"").await;
    rig.line("You say, \"two\"").await;
    let before = Rig::seqs(
        &rig.seen[..rig
            .seen
            .iter()
            .position(|item| *item == ClientEvent::Lost)
            .unwrap()],
    );
    let after = Rig::seqs(
        &rig.seen[rig
            .seen
            .iter()
            .position(|item| *item == ClientEvent::Lost)
            .unwrap()..],
    );
    assert!(
        after.len() >= 4,
        "the client read the events of the cut after the resume: {after:?}"
    );
    assert!(before.iter().all(|seq| !after.contains(seq)));
    let seqs = Rig::seqs(&rig.seen);
    let want: Vec<u64> = (1..=seqs.len() as u64).collect();
    assert_eq!(seqs, want, "each number once, in order, with no gap");
}

/// Reads events 1 to 5, with `before`, stops the server with `signal`, starts a new one on
/// the same socket, and checks that the client resets and holds only the new events.
async fn resets_after(signal: Signal) {
    let mut rig = Rig::start().await;
    let first = rig
        .until("the first hello", |item| {
            matches!(item, ClientEvent::Reset { .. })
        })
        .await;
    rig.send("before").await;
    rig.line("You say, \"before\"").await;
    assert_eq!(Rig::seqs(&rig.seen), [1, 2, 3, 4, 5]);

    rig.server.signal(signal);
    rig.server.wait_exit().await;
    // The old stream ends first. On SIGTERM it carries the disconnect of the world.
    rig.until("the loss", |item| *item == ClientEvent::Lost)
        .await;
    let dir = std::sync::Arc::clone(rig.server.dir());
    rig.server = builder().in_dir(&dir).start().await;
    rig.send("after").await;

    let mark = rig.seen.len();
    let reset = rig
        .until("the reset", |item| {
            matches!(item, ClientEvent::Reset { .. })
        })
        .await;
    assert_ne!(journal_of(&reset), journal_of(&first));
    rig.line("You say, \"after\"").await;
    let after = &rig.seen[mark..];
    assert_eq!(Rig::seqs(after).first(), Some(&1));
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
    let mut rig = Rig::start_with(builder).await;
    rig.until("the first hello", |item| {
        matches!(item, ClientEvent::Reset { .. })
    })
    .await;
    rig.send("before").await;
    rig.line("You say, \"before\"").await;
    assert_eq!(Rig::seqs(&rig.seen), [1, 2, 3, 4, 5]);

    restart(rig.server.socket()).await;
    rig.until("the resume", |item| {
        matches!(item, ClientEvent::Resumed { .. })
    })
    .await;
    rig.send("after").await;
    rig.line("You say, \"after\"").await;

    let resets = rig
        .seen
        .iter()
        .filter(|item| matches!(item, ClientEvent::Reset { .. }))
        .count();
    assert_eq!(resets, 1, "{:?}", rig.seen);
    assert!(
        rig.seen
            .iter()
            .any(|item| matches!(item, ClientEvent::Event(event) if event.text == "before"))
    );
    let seqs = Rig::seqs(&rig.seen);
    let want: Vec<u64> = (1..=seqs.len() as u64).collect();
    assert_eq!(seqs, want, "each number once, in order, with no gap");
    let after = rig
        .seen
        .iter()
        .filter(|item| matches!(item, ClientEvent::Event(event) if event.text == "after"))
        .count();
    assert_eq!(after, 1);
}
