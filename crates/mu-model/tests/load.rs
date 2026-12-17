//! The load of a journal.

mod support;

use mu_model::{LoadInfo, Sent, StatePart};
use support::{ARIA, BRYN, Rig, parts, texts};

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
    let pane = StatePart::Pane(rig.main(ARIA));
    assert_eq!(rig.changed(), [parts(&[StatePart::Notices, pane])]);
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
