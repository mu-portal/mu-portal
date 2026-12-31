//! The marks on the screens of a person, and what the server has as seen.

use std::sync::Arc;

use futures::StreamExt as _;
use mu_client::{PortalClient, PresenceState, ReadPositions};
use tokio::sync::watch;
use tokio::task::JoinHandle;

use super::SendText as _;
use super::process::{BOUND, PtyClient, Session, named, wait_until};

/// Waits until the top row of `client` is `tabs`.
pub async fn wait_tabs(client: &PtyClient, tabs: &str) {
    let what = format!("top row {tabs}");
    client.wait_top(&what, |top| top.trim_end() == tabs).await;
}

/// Waits until a row of `client` holds `text`.
pub async fn wait_text(client: &PtyClient, text: &str) {
    client
        .wait_rows(text, |rows| rows.iter().any(|row| row.contains(text)))
        .await;
}

/// The number of the line `text` that the game of `world` gives now.
pub async fn game_says(session: &mut Session, world: &str, text: &str) -> u64 {
    let client = session.server.client();
    client.send_text(world, text).await.unwrap();
    let line = format!("You say, \"{text}\"");
    session.line(world, &line).await.seq
}

/// The read position of the person in `stream` of `world`, or 0 with none.
pub async fn position(client: &PortalClient, world: &str, stream: &str) -> u64 {
    let mut answers = Box::pin(client.presence());
    let answer = wait_until(BOUND, "the presence", answers.next()).await;
    let positions = answer.expect("a first answer").positions;
    positions
        .iter()
        .find(|position| position.world == world && position.stream == stream)
        .map_or(0, |position| position.seq)
}

/// Waits until the person saw the event `seq` of `stream` of `world`.
pub async fn wait_position(client: &PortalClient, world: &str, stream: &str, seq: u64) {
    wait_until(BOUND, format_args!("position {seq} of {world}"), async {
        while position(client, world, stream).await < seq {
            tokio::task::yield_now().await;
        }
    })
    .await;
}

impl Attached {
    /// Reports that the person saw the event `seq` of the stream `main` of `alpha/aria`, and waits
    /// until the server has it.
    pub async fn sees(&self, list: &PortalClient, seq: u64) {
        self.sees_in(list, "main", seq).await;
    }

    /// Reports that the person saw the event `seq` of `stream` of `alpha/aria`, and waits until the
    /// server has it.
    pub async fn sees_in(&self, list: &PortalClient, stream: &str, seq: u64) {
        let mut answers = Box::pin(list.presence());
        let answer = wait_until(BOUND, "the presence", answers.next()).await;
        let journal = answer.expect("a first answer").journal_id;
        let key = (named(list, "alpha/aria").await.id(), stream.to_owned());
        self.states.send_modify(|state| {
            state.journal_id = journal.into();
            state.positions = Arc::new(ReadPositions::from([(key, seq)]));
        });
        wait_position(list, "alpha/aria", stream, seq).await;
    }
}

/// A client that reports its presence until its drop.
pub struct Attached {
    task: JoinHandle<()>,
    /// What the client reports.
    pub states: watch::Sender<PresenceState>,
}

impl Drop for Attached {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// `client` as an attached client with the device name `device`, which a person uses now. Its
/// current world is `alpha/aria` if the server lists that world, and none if not. `list` is a
/// client on the host of the server.
pub async fn attach(client: PortalClient, list: &PortalClient, device: &str) -> Attached {
    let current = list.world_named("alpha/aria").await.unwrap();
    let (states, watched) = watch::channel(PresenceState {
        current_world: current.map(|world| world.id()),
        ..Default::default()
    });
    let name = device.to_owned();
    let task = tokio::spawn(async move { client.report_presence(name, || 0, watched).await });
    wait_attached(list, device, true).await;
    Attached { task, states }
}

/// Makes the record of a client on the host with the device name `device`, which left.
pub async fn left(client: &PortalClient, device: &str) {
    drop(attach(client.clone(), client, device).await);
    wait_attached(client, device, false).await;
}

/// Waits until a record of `device` exists whose client is attached or not, as `is` says.
async fn wait_attached(list: &PortalClient, device: &str, is: bool) {
    wait_until(BOUND, format_args!("{device} attached: {is}"), async {
        while !list
            .list_devices()
            .await
            .unwrap()
            .iter()
            .any(|record| record.name == device && record.attached == is)
        {
            tokio::task::yield_now().await;
        }
    })
    .await;
}
