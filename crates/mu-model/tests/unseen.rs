//! The unseen mark of a world: which events of a world without the focus give it.

mod support;

use mu_config::layout::{LayoutFile, TableFile};
use mu_proto::{Event, EventKind, GetClientConfigResponse, Source};
use support::{ARIA, BRYN, Rig, reply, sent_event};

/// Whether `world` has the unseen mark.
fn unseen(rig: &Rig, world: &str) -> bool {
    rig.snapshot().world(world).expect("a world").unseen
}

/// Gives `act` to a core where `alpha/aria` has the focus and `beta/bryn` has no mark yet, and
/// says whether `beta/bryn` has the mark after it.
fn marks(rig: &Rig, act: impl FnOnce(&Rig)) -> bool {
    let snapshot = rig.snapshot();
    assert_eq!(snapshot.focus.as_deref(), Some(ARIA));
    assert!(!unseen(rig, BRYN));
    act(rig);
    unseen(rig, BRYN)
}

/// The next event of `beta/bryn`: `kind` from `source`, with `text` in `streams`.
fn event(kind: EventKind, source: Source, text: &str, streams: &[&str]) -> Event {
    Event {
        world: BRYN.to_owned(),
        kind: kind.into(),
        source: source.into(),
        text: text.to_owned(),
        streams: streams.iter().map(ToString::to_string).collect(),
        ..Default::default()
    }
}

fn connected() -> Event {
    event(
        EventKind::EVENT_KIND_CONNECTED,
        Source::SOURCE_SYSTEM,
        "connected",
        &["main"],
    )
}

fn disconnected() -> Event {
    event(
        EventKind::EVENT_KIND_DISCONNECTED,
        Source::SOURCE_SYSTEM,
        "disconnected",
        &["main"],
    )
}

/// A core whose layout has the one output `main`, which shows `shown` and the notices, and the
/// quiet streams `quiet`.
fn with_streams(shown: &[&str], quiet: &[&str]) -> Rig {
    let owned = |texts: &[&str]| texts.iter().map(ToString::to_string).collect::<Vec<_>>();
    let mut file = LayoutFile {
        place: owned(&["output", "editor below main"]),
        quiet: owned(quiet),
        ..Default::default()
    };
    file.outputs.insert(
        "main".to_owned(),
        TableFile {
            show: Some([owned(shown), owned(&["notices"])].concat()),
            ..Default::default()
        },
    );
    let rig = Rig::with_config(GetClientConfigResponse {
        layout_name: "mine".to_owned(),
        layout: mu_model::plan_message(file).into(),
        ..reply("1")
    });
    assert_eq!(rig.port.kept_notices(), []);
    rig
}

#[test]
fn a_shown_line_marks() {
    let rig = Rig::new();
    assert!(marks(&rig, |rig| rig.line(BRYN, "news")));
}

#[test]
fn a_shown_line_of_another_stream_marks() {
    let rig = with_streams(&["main", "chat"], &[]);
    assert!(marks(&rig, |rig| rig.line_in(BRYN, "news", &["chat"])));
}

#[test]
fn a_line_that_no_pane_shows_does_not_mark() {
    let rig = with_streams(&["main"], &[]);
    assert!(!marks(&rig, |rig| rig.line_in(BRYN, "hidden", &["chat"])));
}

#[test]
fn a_shown_line_of_a_quiet_stream_does_not_mark() {
    let rig = with_streams(&["main", "chat"], &["chat"]);
    assert!(!marks(&rig, |rig| rig.line_in(BRYN, "quiet", &["chat"])));
}

#[test]
fn a_line_of_a_quiet_and_a_loud_stream_marks() {
    let rig = with_streams(&["main", "chat"], &["chat"]);
    assert!(marks(&rig, |rig| rig.line_in(
        BRYN,
        "news",
        &["chat", "main"]
    )));
}

#[test]
fn a_prompt_with_text_marks() {
    let rig = Rig::new();
    assert!(marks(&rig, |rig| rig.prompt(BRYN, "> ")));
}

#[test]
fn a_prompt_that_no_pane_shows_does_not_mark() {
    let rig = with_streams(&["main"], &[]);
    let prompt = event(
        EventKind::EVENT_KIND_PROMPT,
        Source::SOURCE_GAME,
        "> ",
        &["chat"],
    );
    assert!(!marks(&rig, |rig| rig.next_event(prompt)));
}

#[test]
fn an_empty_prompt_does_not_mark() {
    let rig = Rig::new();
    assert!(!marks(&rig, |rig| rig.prompt(BRYN, "")));
}

#[test]
fn a_connect_does_not_mark() {
    let rig = Rig::new();
    assert!(!marks(&rig, |rig| rig.next_event(connected())));
}

#[test]
fn a_lost_connection_marks() {
    let rig = Rig::new();
    rig.next_event(connected());
    assert!(marks(&rig, |rig| rig.next_event(disconnected())));
}

#[test]
fn a_failed_attempt_to_reconnect_does_not_mark() {
    let rig = Rig::new();
    rig.next_event(connected());
    rig.next_event(disconnected());
    rig.focus(BRYN);
    rig.focus(ARIA);
    assert!(!marks(&rig, |rig| rig.next_event(disconnected())));
}

#[test]
fn a_disconnect_of_a_world_that_was_not_connected_does_not_mark() {
    let rig = Rig::new();
    assert!(!marks(&rig, |rig| rig.next_event(disconnected())));
}

#[test]
fn a_returned_send_marks() {
    let rig = Rig::new();
    let send = rig.sent("look");
    rig.focus(BRYN);
    assert_eq!(rig.snapshot().focus.as_deref(), Some(BRYN));
    assert!(!unseen(&rig, ARIA));
    rig.refuse(&send, "down");
    assert!(unseen(&rig, ARIA));
}

#[test]
fn a_login_does_not_mark() {
    let rig = Rig::new();
    let login = event(
        EventKind::EVENT_KIND_LOGIN,
        Source::SOURCE_CREDENTIAL,
        "connect someone ********",
        &["main"],
    );
    assert!(!marks(&rig, |rig| rig.next_event(login)));
}

#[test]
fn a_custom_event_that_a_pane_shows_marks() {
    let rig = Rig::new();
    let custom = event(
        EventKind::EVENT_KIND_CUSTOM,
        Source::SOURCE_SCRIPT,
        "a line of a script",
        &["main"],
    );
    assert!(marks(&rig, |rig| rig.next_event(custom)));
}

#[test]
fn a_custom_event_that_no_pane_shows_does_not_mark() {
    let rig = with_streams(&["main"], &[]);
    let custom = event(
        EventKind::EVENT_KIND_CUSTOM,
        Source::SOURCE_SCRIPT,
        "a line of a script",
        &["chat"],
    );
    assert!(!marks(&rig, |rig| rig.next_event(custom)));
}

#[test]
fn the_echo_of_a_script_marks() {
    let rig = Rig::new();
    let echo = event(
        EventKind::EVENT_KIND_ECHO,
        Source::SOURCE_SCRIPT,
        "a line for the player",
        &["main"],
    );
    assert!(marks(&rig, |rig| rig.next_event(echo)));
}

#[test]
fn a_message_does_not_mark() {
    let rig = Rig::new();
    let message = event(
        EventKind::EVENT_KIND_MESSAGE,
        Source::SOURCE_GAME,
        "Core.Ping {}",
        &["main"],
    );
    assert!(!marks(&rig, |rig| rig.next_event(message)));
}

#[test]
fn a_script_error_does_not_mark() {
    let rig = Rig::new();
    let error = event(
        EventKind::EVENT_KIND_SCRIPT_ERROR,
        Source::SOURCE_SCRIPT,
        "a script failed",
        &["main"],
    );
    assert!(!marks(&rig, |rig| rig.next_event(error)));
}

#[test]
fn the_echo_of_a_send_does_not_mark() {
    let rig = Rig::new();
    assert!(!marks(&rig, |rig| rig.next_event(sent_event(BRYN, 0, "look"))));
}

#[test]
fn the_echo_of_a_send_that_a_pane_shows_does_not_mark() {
    let rig = with_streams(&["main", "sent"], &[]);
    assert!(!marks(&rig, |rig| rig.next_event(sent_event(BRYN, 0, "look"))));
}

#[test]
fn an_echo_event_does_not_mark() {
    let rig = Rig::new();
    let echo = event(
        EventKind::EVENT_KIND_ECHO,
        Source::SOURCE_PLAYER,
        "a note",
        &["main"],
    );
    assert!(!marks(&rig, |rig| rig.next_event(echo)));
}
