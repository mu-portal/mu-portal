//! The marks on the screens of a person, and what the server has as seen.

use futures::StreamExt as _;
use mu_client::PortalClient;

use super::SendText as _;
use super::process::{BOUND, PtyClient, Session, wait_until};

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
