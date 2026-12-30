//! The unseen mark of a world: which events of a world that is not the current world give it.

mod support;

use mu_config::layout::{LayoutFile, TableFile};
use mu_model::{Effect, Input};
use mu_proto::{
    Event, EventKind, GetClientConfigResponse, ReadPosition, Source, WatchPresenceResponse,
    WorldState,
};
use proptest::prelude::*;
use proptest::sample::subsequence;
use support::{ARIA, BRYN, JOURNAL, Rig, game_line, id, reply, sent_event};

/// Whether `world` has the unseen mark.
fn unseen(rig: &Rig, world: &str) -> bool {
    rig.snapshot().world(world).expect("a world").unseen
}

/// Gives `act` to a core where `alpha/aria` is the current world and `beta/bryn` has no mark yet,
/// and says whether `beta/bryn` has the mark after it.
fn marks(rig: &Rig, act: impl FnOnce(&Rig)) -> bool {
    let snapshot = rig.snapshot();
    assert_eq!(snapshot.focus, Some(id(ARIA)));
    assert!(!unseen(rig, BRYN));
    act(rig);
    unseen(rig, BRYN)
}

/// An event of `beta/bryn`: `kind` from `source`, with `text` in `streams`. [`Rig::next_event`]
/// gives it its number.
fn event(kind: EventKind, source: Source, text: &str, streams: &[&str]) -> Event {
    Event {
        world: BRYN.to_owned(),
        world_id: id(BRYN).to_string(),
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
    with_file(file)
}

/// A core with the layout `file`.
fn with_file(file: LayoutFile) -> Rig {
    let rig = Rig::with_config(GetClientConfigResponse {
        layout_name: "mine".to_owned(),
        layout: mu_model::plan_message(file).into(),
        ..reply("1")
    });
    assert_eq!(rig.port.kept_notices(), []);
    rig
}

fn owned(texts: &[&str]) -> Vec<String> {
    texts.iter().map(ToString::to_string).collect()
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
    assert_eq!(rig.snapshot().focus, Some(id(BRYN)));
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
fn a_prompt_of_only_hidden_characters_does_not_mark() {
    let rig = Rig::new();
    assert!(!marks(&rig, |rig| rig.prompt(BRYN, "\u{202E} ")));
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
    assert_eq!(rig.snapshot().focus, Some(id(ARIA)));
    rig.line(ARIA, "news");
    assert!(!unseen(&rig, ARIA));
}

#[test]
fn a_lost_connection_of_the_current_world_does_not_mark() {
    let rig = Rig::new();
    rig.focus(BRYN);
    assert_eq!(rig.snapshot().focus, Some(id(BRYN)));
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

/// The line `seq` of the game of `beta/bryn` in `streams`.
fn line(rig: &Rig, seq: u64, streams: &[&str]) {
    rig.give_event(Event {
        streams: streams.iter().map(ToString::to_string).collect(),
        ..game_line(BRYN, seq, "news")
    });
}

/// The person read the stream `main` of `beta/bryn` in `journal` up to `seq`.
fn read(rig: &Rig, journal: &str, seq: u64) {
    rig.port
        .feed(Input::Presence(Box::new(WatchPresenceResponse {
            journal_id: journal.to_owned(),
            positions: vec![ReadPosition {
                world: BRYN.to_owned(),
                world_id: id(BRYN).to_string(),
                stream: "main".to_owned(),
                seq,
                ..Default::default()
            }],
            ..Default::default()
        })));
}

/// A core at the live point of the journal [`JOURNAL`].
fn live(rig: Rig) -> Rig {
    rig.reset(0);
    rig
}

/// The positions that the core reports for `beta/bryn`, by their stream.
fn reported(rig: &Rig) -> Vec<(String, u64)> {
    let presence = rig.port.presence();
    let positions = presence.positions.iter();
    positions
        .filter(|((world, _), _)| *world == id(BRYN))
        .map(|((_, stream), seq)| (stream.clone(), *seq))
        .collect()
}

#[test]
fn a_line_that_a_visible_output_of_all_worlds_shows() {
    let rig = with_layout(&["main"], &[], &[], &["chat"]);
    // The pane of an output exists after its first line.
    rig.line_in(ARIA, "news", &["chat"]);
    rig.core.shows(vec![rig.pane("all")]);
    assert!(!marks(&rig, |rig| rig.line_in(BRYN, "news", &["chat"])));
    rig.core.shows(vec![]);
    assert!(marks(&rig, |rig| rig.line_in(BRYN, "news", &["chat"])));
}

#[test]
fn a_disconnect_that_the_person_saw_elsewhere() {
    let rig = live(Rig::new());
    rig.next_event(connected());
    rig.give_event(Event {
        seq: 20,
        ..disconnected()
    });
    assert!(unseen(&rig, BRYN));
    read(&rig, JOURNAL, 20);
    assert!(!unseen(&rig, BRYN));
}

#[test]
fn the_person_read_the_line_elsewhere() {
    let rig = live(Rig::new());
    line(&rig, 10, &["main"]);
    assert!(unseen(&rig, BRYN));
    read(&rig, JOURNAL, 10);
    assert!(!unseen(&rig, BRYN));
}

#[test]
fn one_of_two_lines() {
    let rig = live(Rig::new());
    line(&rig, 10, &["main"]);
    line(&rig, 12, &["main"]);
    read(&rig, JOURNAL, 10);
    assert!(unseen(&rig, BRYN));
    read(&rig, JOURNAL, 12);
    assert!(!unseen(&rig, BRYN));
}

#[test]
fn a_core_that_starts_with_positions() {
    let rig = Rig::new();
    rig.reset(10);
    line(&rig, 10, &["main"]);
    assert!(unseen(&rig, BRYN));
    read(&rig, JOURNAL, 10);
    assert!(!unseen(&rig, BRYN));
}

#[test]
fn positions_that_come_before_the_journal() {
    let rig = Rig::new();
    read(&rig, JOURNAL, 10);
    rig.reset(10);
    line(&rig, 10, &["main"]);
    assert!(!unseen(&rig, BRYN));
}

#[test]
fn positions_between_two_lines_of_the_load() {
    let rig = Rig::new();
    rig.reset(10);
    line(&rig, 9, &["main"]);
    read(&rig, JOURNAL, 10);
    line(&rig, 10, &["main"]);
    assert!(!unseen(&rig, BRYN));
}

#[test]
fn a_text_that_came_back_keeps_its_mark() {
    let rig = live(Rig::new());
    line(&rig, 10, &["main"]);
    rig.focus(BRYN);
    let send = rig.sent("look");
    rig.focus(ARIA);
    assert!(!unseen(&rig, BRYN));
    rig.refuse(&send, "down");
    read(&rig, JOURNAL, 10);
    assert!(unseen(&rig, BRYN));
    rig.focus(BRYN);
    rig.focus(ARIA);
    assert!(!unseen(&rig, BRYN));
}

#[test]
fn a_visit_reports_no_hidden_line() {
    let rig = live(with_layout(&["main"], &[], &[], &["chat"]));
    line(&rig, 10, &["chat"]);
    assert!(unseen(&rig, BRYN));
    rig.focus(BRYN);
    rig.core.shows(vec![rig.main(BRYN)]);
    rig.core.shows(vec![]);
    rig.focus(ARIA);
    assert_eq!((unseen(&rig, BRYN), reported(&rig)), (false, vec![]));
}

#[test]
fn a_line_during_a_visit_that_nobody_saw() {
    let rig = live(Rig::new());
    rig.core.window_focus(false);
    rig.focus(BRYN);
    rig.core.shows(vec![rig.main(BRYN)]);
    line(&rig, 10, &["main"]);
    rig.core.shows(vec![]);
    rig.focus(ARIA);
    assert_eq!((unseen(&rig, BRYN), reported(&rig)), (false, vec![]));
}

#[test]
fn another_journal_clears_the_positions() {
    let rig = live(Rig::new());
    rig.focus(BRYN);
    rig.core.shows(vec![rig.main(BRYN)]);
    line(&rig, 100, &["main"]);
    assert_eq!(reported(&rig), [("main".to_owned(), 100)]);
    read(&rig, JOURNAL, 100);
    rig.reset_to("another", 0);
    assert_eq!(reported(&rig), []);
    line(&rig, 5, &["main"]);
    let journal = rig.port.presence().journal_id;
    assert_eq!(
        (journal.as_str(), reported(&rig)),
        ("another", vec![("main".to_owned(), 5)])
    );
    // The position 100 of the person belongs to the old journal, so it covers no line of this one.
    rig.focus(ARIA);
    rig.core.shows(vec![]);
    line(&rig, 6, &["main"]);
    assert!(unseen(&rig, BRYN));
    read(&rig, JOURNAL, 101);
    assert!(unseen(&rig, BRYN));
}

#[test]
fn a_line_after_an_old_copy_of_the_journal() {
    let rig = Rig::new();
    rig.reset(100);
    line(&rig, 100, &["main"]);
    read(&rig, JOURNAL, 100);
    // The server started again with an old copy, and its positions did not come yet.
    rig.reset(80);
    rig.give_event(game_line(ARIA, 80, "news"));
    assert!(!unseen(&rig, BRYN));
    line(&rig, 85, &["main"]);
    assert!(unseen(&rig, BRYN));
}

#[test]
fn a_world_that_left_the_list() {
    let rig = live(Rig::new());
    rig.focus(BRYN);
    rig.core.shows(vec![rig.main(BRYN)]);
    line(&rig, 100, &["main"]);
    assert_eq!(reported(&rig), [("main".to_owned(), 100)]);
    rig.list(&[ARIA]);
    assert_eq!(reported(&rig), []);
    // Another world can have the name now, so the old position says nothing about its lines.
    rig.list(&[ARIA, BRYN]);
    rig.focus(BRYN);
    rig.core.shows(vec![rig.main(BRYN)]);
    assert_eq!(reported(&rig), []);
}

#[test]
fn a_world_that_comes_back_to_the_list_keeps_its_mark() {
    let rig = live(Rig::new());
    line(&rig, 10, &["main"]);
    rig.list(&[ARIA]);
    rig.list(&[ARIA, BRYN]);
    assert!(unseen(&rig, BRYN));
    rig.focus(BRYN);
    rig.focus(ARIA);
    assert!(!unseen(&rig, BRYN));
}

/// The streams that a generated event and a generated layout name.
const STREAMS: [&str; 3] = ["main", "chat", "news"];

/// Any patterns of `show` or `omit` over [`STREAMS`].
fn patterns() -> impl Strategy<Value = Vec<&'static str>> {
    subsequence(vec!["main", "chat", "news", "*"], 0..=3)
}

/// The patterns of an `omit` that leaves the notices in their output.
fn streams_of_a_game() -> impl Strategy<Value = Vec<&'static str>> {
    subsequence(STREAMS.to_vec(), 0..=STREAMS.len())
}

/// The table of an output: what it shows beside the notices, what it omits, and its worlds.
fn table(
    omitted: impl Strategy<Value = Vec<&'static str>>,
    worlds: Option<&'static str>,
) -> impl Strategy<Value = TableFile> {
    (patterns(), omitted).prop_map(move |(show, omit)| TableFile {
        show: Some(owned(&[&show[..], &["notices"]].concat())),
        omit: owned(&omit),
        worlds: worlds.map(|pattern| vec![pattern.to_owned()]),
        ..Default::default()
    })
}

/// Any layout with the output `main`, perhaps an output of the worlds of one pattern, and any
/// quiet streams.
fn layout() -> impl Strategy<Value = LayoutFile> {
    let other = proptest::sample::select(vec!["*", "alpha/*", "beta/*"])
        .prop_flat_map(|pattern| table(patterns(), Some(pattern)));
    (
        table(streams_of_a_game(), None),
        proptest::option::of(other),
        streams_of_a_game(),
    )
        .prop_map(|(main, other, quiet)| {
            let mut file = LayoutFile {
                place: owned(&["output", "editor below main"]),
                quiet: owned(&quiet),
                ..Default::default()
            };
            file.outputs.insert("main".to_owned(), main);
            if let Some(other) = other {
                file.place.push("output as all right of main".to_owned());
                file.outputs.insert("all".to_owned(), other);
            }
            file
        })
}

/// Whether some pane holds `text`, as a line or as an unfinished line.
fn a_pane_holds(rig: &Rig, text: &str) -> bool {
    rig.snapshot().panes.iter().any(|pane| {
        let page = rig.core.lines(pane.id, None, 1000);
        page.lines.iter().any(|line| line.text == text)
            || page.unfinished.is_some_and(|line| line.text == text)
    })
}

proptest! {
    #[test]
    fn an_event_that_no_pane_shows_gives_no_mark(
        file in layout(),
        streams in subsequence(STREAMS.to_vec(), 1..=STREAMS.len()),
        prompt in any::<bool>(),
    ) {
        let rig = with_file(file);
        let kind = if prompt {
            EventKind::EVENT_KIND_PROMPT
        } else {
            EventKind::EVENT_KIND_LINE
        };
        let text = "the news";
        rig.next_event(event(kind, Source::SOURCE_GAME, text, &streams));
        prop_assert!(!unseen(&rig, BRYN) || a_pane_holds(&rig, text));
    }
}
