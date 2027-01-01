//! The load of a journal.

mod support;

use mu_model::{EditKind, Input, Level, LoadInfo, SearchKinds, Sent, StatePart};
use mu_proto::{ReadPosition, WatchPresenceResponse};
use support::{ARIA, BRYN, JOURNAL, Rig, game_line, id, parts, texts};

/// A core that is attached to a server with an empty journal.
fn attached() -> Rig {
    let rig = Rig::new();
    rig.reset(0);
    rig.take();
    rig
}

#[test]
fn a_load_gives_one_change_at_its_end() {
    let rig = attached();
    rig.reset(3);
    let start = rig.changed();
    for text in ["one", "two", "three"] {
        rig.line(ARIA, text);
    }
    let end = [StatePart::Load, StatePart::Pane(rig.main(ARIA))];
    assert_eq!(
        (start, rig.changed()),
        (vec![parts(&[StatePart::Load])], vec![parts(&end)])
    );
}

#[test]
fn a_snapshot_counts_the_load() {
    let rig = attached();
    rig.reset(3);
    rig.line(ARIA, "one");
    rig.line(ARIA, "two");
    assert_eq!(rig.snapshot().load, Some(LoadInfo { read: 2, all: 3 }));
}

#[test]
fn a_snapshot_after_the_load_counts_it() {
    let rig = attached();
    let before = rig.snapshot().loads;
    rig.reset(1);
    rig.line(ARIA, "one");
    let after = rig.snapshot();
    assert_eq!((after.load, after.loads), (None, before + 1));
}

#[test]
fn the_first_line_after_the_load() {
    let rig = attached();
    rig.reset(1);
    rig.line(ARIA, "one");
    rig.take();
    rig.line(ARIA, "two");
    let changed = rig.changed();
    let got: Vec<_> = changed.iter().map(texts).collect();
    assert_eq!(got, [Some((rig.main(ARIA), vec!["two"]))]);
}

#[test]
fn a_command_during_a_load_goes_out() {
    let rig = attached();
    rig.reset(3);
    rig.line(ARIA, "one");
    rig.take();
    rig.focus(BRYN);
    assert_eq!(rig.changed(), [parts(&[StatePart::Focus])]);
}

#[test]
fn a_notice_during_a_load_names_a_pane_that_the_load_filled() {
    let rig = attached();
    rig.reset(3);
    rig.line(ARIA, "one");
    rig.take();
    assert_eq!(rig.send("/nosuch"), Sent::Refused);
    let main = rig.main(ARIA);
    let changed = rig.changed();
    assert_eq!(
        changed[0],
        parts(&[StatePart::Notices, StatePart::Pane(main)])
    );
    let lines: Vec<_> = changed.iter().skip(1).map(texts).collect();
    assert_eq!(lines, [Some((main, vec!["unknown command /nosuch"]))]);
}

#[test]
fn a_notice_of_the_step_that_ends_a_load_comes_with_its_text() {
    let rig = attached();
    rig.core.say(Level::Warning, "kept".to_owned(), true);
    rig.reset(3);
    rig.line(ARIA, "one");
    rig.take();
    // This Reset clears the pane, writes the kept notice again and ends the load.
    rig.reset(0);
    let main = rig.main(ARIA);
    let changed = rig.changed();
    let lines: Vec<_> = changed.iter().skip(1).map(texts).collect();
    let end = [StatePart::Load, StatePart::Pane(main)];
    assert_eq!(changed[0], parts(&end));
    assert_eq!(lines, [Some((main, vec!["kept"]))]);
}

#[test]
fn the_notice_of_an_edit_that_a_load_ended_comes_with_its_text() {
    let rig = attached();
    assert!(rig.core.begin_edit(EditKind::Arrange).is_some());
    rig.reset(1);
    rig.take();
    rig.line(ARIA, "one");
    let main = rig.main(ARIA);
    let changed = rig.changed();
    let lines: Vec<_> = changed.iter().skip(1).map(texts).collect();
    let notice = "the journal loaded again, so arrange mode ended with no save";
    // The line of the journal gives only the name of its pane.
    let end = [StatePart::Notices, StatePart::Load, StatePart::Pane(main)];
    assert_eq!(changed[0], parts(&end));
    assert_eq!(lines, [Some((main, vec![notice]))]);
}

#[test]
fn a_hint_about_a_line_of_the_journal_waits_for_the_end() {
    let rig = attached();
    rig.reset(2);
    rig.take();
    rig.line_in(ARIA, "one", &["pages"]);
    let during = rig.changed();
    rig.line(ARIA, "two");
    let end = [
        StatePart::Notices,
        StatePart::Load,
        StatePart::Streams,
        StatePart::Pane(rig.main(ARIA)),
    ];
    assert_eq!((during, rig.changed()), (vec![], vec![parts(&end)]));
}

#[test]
fn a_refused_text_during_a_load() {
    let rig = attached();
    let send = rig.sent("one");
    rig.reset(2);
    rig.line(ARIA, "a line");
    rig.take();
    rig.refuse(&send, "down");
    rig.line(ARIA, "a line");
    let end = [StatePart::Load, StatePart::Pane(rig.main(ARIA))];
    assert_eq!(
        rig.changed(),
        [
            parts(&[StatePart::Worlds, StatePart::Returned]),
            parts(&end)
        ]
    );
}

#[test]
fn an_empty_journal_starts_no_load() {
    let rig = attached();
    rig.reset(0);
    assert_eq!((rig.changed(), rig.snapshot().load), (vec![], None));
}

const BEEP: &str = "Bob beeps you.";

/// A core at the live point, with the pane `pages` of the stream `pages` beside `main`.
fn with_pages() -> Rig {
    let rig = Rig::with_layout(
        &[
            "output",
            "output as pages right of main",
            "editor below main",
        ],
        &[
            ("main", &["main", "notices"], &[]),
            ("pages", &["pages"], &[]),
        ],
    );
    rig.reset(0);
    rig.take();
    rig
}

/// The texts of the lines of the pane `name`.
fn held(rig: &Rig, name: &str) -> Vec<String> {
    let lines = rig.lines(rig.pane(name)).into_iter();
    lines.map(|(_, text)| text).collect()
}

#[test]
fn a_line_moves_to_another_pane() {
    let rig = with_pages();
    rig.line(ARIA, "Bob waves.");
    rig.line(ARIA, BEEP);
    rig.streams_changed(2);
    rig.line(ARIA, "Bob waves.");
    rig.line_in(ARIA, BEEP, &["pages"]);
    assert_eq!(
        (held(&rig, "main"), held(&rig, "pages")),
        (vec!["Bob waves.".to_owned()], vec![BEEP.to_owned()])
    );
    let after = rig.snapshot();
    assert_eq!(
        (after.focus, after.alert, after.status),
        (Some(id(ARIA)), None, None)
    );
}

#[test]
fn the_lines_of_the_client_stay() {
    let rig = with_pages();
    rig.line(ARIA, "Bob waves.");
    // No output shows this stream, so the client says so one time.
    rig.line_in(ARIA, "Bob hums.", &["quiet"]);
    let held_before = held(&rig, "main");
    assert_eq!(held_before.len(), 2, "{held_before:?}");
    let alert = rig.snapshot().alert;
    rig.streams_changed(2);
    rig.line(ARIA, "Bob waves.");
    rig.line_in(ARIA, "Bob hums.", &["quiet"]);
    assert_eq!(held(&rig, "main"), [held_before[1].as_str(), "Bob waves."]);
    assert_eq!(rig.snapshot().alert, alert);
}

#[test]
fn a_scrolled_pane_goes_to_the_newest_line() {
    let rig = with_pages();
    rig.line(ARIA, "one");
    rig.line(ARIA, "two");
    let main = rig.main(ARIA);
    let newest = rig.lines(main).last().unwrap().0;
    rig.streams_changed(2);
    rig.line(ARIA, "one");
    rig.line(ARIA, "two");
    // A client drops its place in a pane that lost each line which it held.
    assert!(rig.lines(main)[0].0 > newest);
}

#[test]
fn an_edit_of_the_layout_goes_on() {
    let rig = with_pages();
    let edit = rig.core.begin_edit(EditKind::Arrange);
    assert!(edit.is_some());
    let before = rig.snapshot().loads;
    rig.streams_changed(1);
    rig.line(ARIA, "one");
    let after = rig.snapshot();
    assert_eq!((after.load, after.loads), (None, before));
    assert_eq!((after.edit.map(|edit| edit.id), after.status), (edit, None));
}

#[test]
fn a_waiting_text_stays() {
    let rig = with_pages();
    let first = rig.sent("one");
    assert_eq!(rig.send("two"), Sent::Taken);
    rig.streams_changed(1);
    rig.line(ARIA, "a line");
    assert_eq!(rig.take_returned(&[(ARIA, "")]), []);
    rig.take();
    rig.accept(&first);
    let sends = support::sends_of(&rig.take().0);
    assert_eq!(sends, [(ARIA.to_owned(), "two".to_owned())]);
}

#[test]
fn an_open_search_stays() {
    let rig = with_pages();
    rig.core
        .search(Some(id(ARIA)), "dragon".to_owned(), SearchKinds::All);
    rig.found(vec![game_line(ARIA, 1, "a dragon")], 0, 1);
    rig.streams_changed(1);
    rig.line_in(ARIA, "a dragon", &["pages"]);
    let found = rig.core.search_page(None, 10);
    let texts: Vec<_> = found.iter().map(|line| line.text.as_str()).collect();
    assert_eq!(texts, ["a dragon"]);
}

#[test]
fn a_moved_line_that_another_client_read() {
    let rig = with_pages();
    let unseen = || rig.snapshot().world(BRYN).unwrap().unseen;
    rig.line(BRYN, BEEP);
    assert!(unseen());
    rig.port
        .feed(Input::Presence(Box::new(WatchPresenceResponse {
            journal_id: JOURNAL.to_owned(),
            positions: vec![ReadPosition {
                world: BRYN.to_owned(),
                world_id: id(BRYN).to_string(),
                stream: "pages".to_owned(),
                seq: 1,
                ..Default::default()
            }],
            ..Default::default()
        })));
    rig.streams_changed(1);
    rig.line_in(BRYN, BEEP, &["pages"]);
    assert!(!unseen());
}
