//! The unseen mark of a world: which events of a world that is not the current world give it.

mod support;

use mu_config::layout::{LayoutFile, TableFile};
use mu_model::Effect;
use mu_proto::{Event, EventKind, GetClientConfigResponse, Source, WorldState};
use support::{ARIA, BRYN, Rig, reply, sent_event};

/// Whether `world` has the unseen mark.
fn unseen(rig: &Rig, world: &str) -> bool {
    rig.snapshot().world(world).expect("a world").unseen
}

/// Gives `act` to a core where `alpha/aria` is the current world and `beta/bryn` has no mark yet,
/// and says whether `beta/bryn` has the mark after it.
fn marks(rig: &Rig, act: impl FnOnce(&Rig)) -> bool {
    let snapshot = rig.snapshot();
    assert_eq!(snapshot.focus.as_deref(), Some(ARIA));
    assert!(!unseen(rig, BRYN));
    act(rig);
    unseen(rig, BRYN)
}

/// An event of `beta/bryn`: `kind` from `source`, with `text` in `streams`. [`Rig::next_event`]
/// gives it its number.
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
    with_layout(shown, &[], quiet, &[])
}

/// A core whose layout has the output `main`, which shows `shown` and the notices and omits
/// `omitted`, the quiet streams `quiet`, and, unless `everywhere` is empty, the output `all` of
/// every world, which shows `everywhere`.
fn with_layout(shown: &[&str], omitted: &[&str], quiet: &[&str], everywhere: &[&str]) -> Rig {
    let owned = |texts: &[&str]| texts.iter().map(ToString::to_string).collect::<Vec<_>>();
    let mut place = owned(&["output", "editor below main"]);
    let mut file = LayoutFile {
        quiet: owned(quiet),
        ..Default::default()
    };
    file.outputs.insert(
        "main".to_owned(),
        TableFile {
            show: Some([owned(shown), owned(&["notices"])].concat()),
            omit: owned(omitted),
            ..Default::default()
        },
    );
    if !everywhere.is_empty() {
        place.push("output as all right of main".to_owned());
        file.outputs.insert(
            "all".to_owned(),
            TableFile {
                show: Some(owned(everywhere)),
                worlds: Some(vec!["*".to_owned()]),
                ..Default::default()
            },
        );
    }
    file.place = place;
    let rig = Rig::with_config(GetClientConfigResponse {
        layout_name: "mine".to_owned(),
        layout: mu_model::plan_message(file).into(),
        ..reply("1")
    });
    assert_eq!(rig.port.kept_notices(), []);
    rig
}

fn prompt_in(text: &str, streams: &[&str]) -> Event {
    event(
        EventKind::EVENT_KIND_PROMPT,
        Source::SOURCE_GAME,
        text,
        streams,
    )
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
fn a_line_that_no_output_shows_does_not_mark() {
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
fn a_prompt_that_no_output_shows_does_not_mark() {
    let rig = with_streams(&["main"], &[]);
    assert!(!marks(&rig, |rig| rig.next_event(prompt_in("> ", &["chat"]))));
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
fn a_custom_event_that_an_output_shows_marks() {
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
fn a_custom_event_that_no_output_shows_does_not_mark() {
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
fn the_echo_of_a_send_that_an_output_shows_does_not_mark() {
    let rig = with_streams(&["main", "sent"], &[]);
    assert!(!marks(&rig, |rig| rig.next_event(sent_event(BRYN, 0, "look"))));
}

#[test]
fn an_echo_event_does_not_mark() {
    let rig = with_streams(&["main", "sent"], &[]);
    let echo = event(
        EventKind::EVENT_KIND_ECHO,
        Source::SOURCE_PLAYER,
        "a note",
        &["main"],
    );
    assert!(!marks(&rig, |rig| rig.next_event(echo)));
}

#[test]
fn a_line_that_an_omit_hides_does_not_mark() {
    let rig = with_layout(&["main", "chat"], &["chat"], &["chat"], &[]);
    assert!(!marks(&rig, |rig| rig.line_in(
        BRYN,
        "hidden",
        &["main", "chat"]
    )));
}

#[test]
fn a_line_that_only_an_output_of_all_worlds_shows_marks() {
    let rig = with_layout(&["main"], &[], &[], &["chat"]);
    assert!(marks(&rig, |rig| rig.line_in(BRYN, "news", &["chat"])));
}

#[test]
fn a_prompt_that_only_an_output_of_all_worlds_shows_does_not_mark() {
    let rig = with_layout(&["main"], &[], &[], &["chat"]);
    assert!(!marks(&rig, |rig| rig.next_event(prompt_in("> ", &["chat"]))));
}

#[test]
fn a_prompt_of_only_a_color_code_does_not_mark() {
    let rig = Rig::new();
    assert!(!marks(&rig, |rig| rig.prompt(BRYN, "\u{1b}[1m")));
}

#[test]
fn a_line_with_a_bad_stream_name_marks() {
    let rig = Rig::new();
    assert!(marks(&rig, |rig| rig.line_in(BRYN, "news", &["Bad Name!"])));
}

#[test]
fn a_lost_connection_that_no_output_shows_marks() {
    let rig = with_streams(&["chat"], &[]);
    rig.next_event(connected());
    assert!(marks(&rig, |rig| rig.next_event(disconnected())));
}

#[test]
fn a_line_of_the_current_world_does_not_mark() {
    let rig = Rig::new();
    assert_eq!(rig.snapshot().focus.as_deref(), Some(ARIA));
    rig.line(ARIA, "news");
    assert!(!unseen(&rig, ARIA));
}

#[test]
fn a_lost_connection_of_the_current_world_does_not_mark() {
    let rig = Rig::new();
    rig.focus(BRYN);
    assert_eq!(rig.snapshot().focus.as_deref(), Some(BRYN));
    rig.next_event(connected());
    rig.next_event(disconnected());
    assert!(!unseen(&rig, BRYN));
}

#[test]
fn the_send_of_a_script_does_not_mark() {
    let rig = Rig::new();
    let send = event(
        EventKind::EVENT_KIND_INPUT,
        Source::SOURCE_SCRIPT,
        "look",
        &["main"],
    );
    assert!(!marks(&rig, |rig| rig.next_event(send)));
}

#[test]
fn a_lost_connection_after_a_list_older_than_a_connect_marks() {
    let rig = Rig::new();
    rig.next_event(connected());
    rig.take();
    rig.next_event(disconnected());
    rig.focus(BRYN);
    rig.focus(ARIA);
    // The list that the disconnect asked for is still with the server when the world connects
    // again, and its reply holds the state of before the connect.
    rig.next_event(connected());
    rig.list_states(&[
        (ARIA, WorldState::WORLD_STATE_CONNECTED),
        (BRYN, WorldState::WORLD_STATE_RECONNECTING),
    ]);
    let (effects, _) = rig.take();
    assert!(
        effects
            .iter()
            .any(|effect| matches!(effect, Effect::ListWorlds))
    );
    rig.list_states(&[
        (ARIA, WorldState::WORLD_STATE_CONNECTED),
        (BRYN, WorldState::WORLD_STATE_CONNECTED),
    ]);
    assert!(marks(&rig, |rig| rig.next_event(disconnected())));
}
