//! The scenarios of the call `RecordTyped` of the capability input-history, run on the built
//! binary.

use mu_client::{ClientError, NamedWorld, Refusal};
use mu_proto::{EventKind, LineKind, SearchLinesRequest, Source};
use support::process::{Session, unlisted};

mod support;

use support::SendText as _;

const ARIA: &str = "alpha/aria";

/// The refusal of a call of `RecordTyped` for `world` with `text`.
async fn refused(session: &Session, world: &NamedWorld, text: &str) -> Refusal {
    match session.client.record_typed(world, text).await {
        Err(ClientError::Refused { refusal, .. }) => refusal,
        other => panic!("not a refusal: {other:?}"),
    }
}

/// The texts of the `typed` events of `alpha/aria`, the newest first.
async fn typed_texts(session: &Session) -> Vec<String> {
    let request = SearchLinesRequest {
        kinds: vec![LineKind::LINE_KIND_TYPED.into()],
        ..Default::default()
    };
    let aria = session.named(ARIA).await;
    let reply = session.client.search_lines(Some(&aria), request);
    let reply = reply.await.unwrap();
    reply.events.into_iter().map(|event| event.text).collect()
}

/// Checks that the refused call of `text` writes no event: the next typed text gets the number
/// after the one before the refusal.
async fn writes_no_event(session: &Session, text: &str) {
    let aria = session.named(ARIA).await;
    let before = session.client.record_typed(&aria, "before").await.unwrap();
    assert_eq!(
        refused(session, &aria, text).await,
        Refusal::InvalidArgument
    );
    let after = session.client.record_typed(&aria, "after").await.unwrap();
    assert_eq!(after, before + 1);
}

// RecordTyped writes a typed event

#[tokio::test]
async fn a_typed_text_of_a_connected_world() {
    let mut session = Session::with_worlds(&[ARIA]).await;
    let aria = session.named(ARIA).await;
    let seq = session.client.record_typed(&aria, "look").await.unwrap();
    let event = session.kind(ARIA, EventKind::EVENT_KIND_TYPED, 0).await;
    assert_eq!(
        (event.seq, event.text.as_str(), event.source),
        (seq, "look", Source::SOURCE_PLAYER.into())
    );
    // The game answers each line in order, so the answer to `ping` comes after any answer to
    // `look`.
    session.client.send_text(ARIA, "ping").await.unwrap();
    session.line(ARIA, "You say, \"ping\"").await;
    let looked = session
        .seen()
        .iter()
        .any(|event| event.text.contains("look") && event.kind != EventKind::EVENT_KIND_TYPED);
    assert!(!looked, "the game got `look`");
}

#[tokio::test]
async fn a_typed_text_of_a_disconnected_world() {
    let mut session = Session::with_worlds(&[ARIA]).await;
    let aria = session.named(ARIA).await;
    session.client.disconnect(&aria).await.unwrap();
    session
        .kind(ARIA, EventKind::EVENT_KIND_DISCONNECTED, 0)
        .await;
    let text = "/world-connect alpha/aria";
    let seq = session.client.record_typed(&aria, text).await.unwrap();
    let event = session.kind(ARIA, EventKind::EVENT_KIND_TYPED, 0).await;
    assert_eq!((event.seq, event.text.as_str()), (seq, text));
}

#[tokio::test]
async fn the_source_of_a_typed_text() {
    let mut session = Session::with_worlds(&[ARIA]).await;
    let aria = session.named(ARIA).await;
    session.client.record_typed(&aria, "look").await.unwrap();
    let event = session.kind(ARIA, EventKind::EVENT_KIND_TYPED, 0).await;
    assert_eq!(event.source, Source::SOURCE_PLAYER);
}

#[tokio::test]
async fn a_tab_is_kept() {
    let session = Session::with_worlds(&[ARIA]).await;
    let aria = session.named(ARIA).await;
    session.client.record_typed(&aria, "a\tb").await.unwrap();
    assert_eq!(typed_texts(&session).await, ["a\tb"]);
}

// RecordTyped refuses a bad request

#[tokio::test]
async fn an_unknown_world() {
    let session = Session::with_worlds(&[ARIA]).await;
    assert_eq!(
        refused(&session, &unlisted("zeta/zed"), "look").await,
        Refusal::NotFound
    );
}

#[tokio::test]
async fn an_empty_text() {
    let session = Session::with_worlds(&[ARIA]).await;
    writes_no_event(&session, "").await;
}

#[tokio::test]
async fn a_text_at_the_size_limit() {
    let session = Session::with_worlds(&[ARIA]).await;
    let limit = "x".repeat(65_536);
    let aria = session.named(ARIA).await;
    session.client.record_typed(&aria, &limit).await.unwrap();
    writes_no_event(&session, &"x".repeat(65_537)).await;
}

#[tokio::test]
async fn a_carriage_return() {
    let session = Session::with_worlds(&[ARIA]).await;
    writes_no_event(&session, "one\rtwo").await;
}
