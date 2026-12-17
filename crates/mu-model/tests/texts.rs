//! The texts that come back, and the walk of the history.

mod support;

use mu_model::{Level, Sent};
use support::{ARIA, BRYN, Rig};

fn pair(world: &str, text: &str) -> (String, String) {
    (world.to_owned(), text.to_owned())
}

/// A core where the server refused `one` of `alpha/aria`.
fn with_a_refusal() -> Rig {
    let rig = Rig::new();
    let one = rig.sent("one");
    rig.refuse(&one, "down");
    rig
}

fn history(rig: &Rig, world: &str) -> Vec<String> {
    rig.core.history(world.to_owned())
}

#[test]
fn a_refused_text_goes_to_the_editor() {
    let rig = Rig::new();
    let one = rig.sent("one");
    assert_eq!(rig.send("two"), Sent::Taken);
    rig.refuse(&one, "down");
    assert_eq!(rig.take_returned(&[(ARIA, "three")]), [pair(ARIA, "one")]);
    assert_eq!(
        (history(&rig, ARIA), rig.notices(ARIA, Level::Warning)),
        (
            // The sends put the first two entries there.
            ["one", "two", "three", "two"].map(str::to_owned).to_vec(),
            vec!["down (2 in history)".to_owned()]
        )
    );
}

#[test]
fn a_snapshot_names_a_returned_text() {
    assert_eq!(with_a_refusal().snapshot().returned, [ARIA]);
}

#[test]
fn a_second_take_gives_nothing() {
    let rig = with_a_refusal();
    rig.take_returned(&[(ARIA, "")]);
    rig.take();
    assert_eq!(rig.take_returned(&[(ARIA, "one")]), []);
    assert_eq!((rig.changed(), rig.snapshot().returned), (vec![], vec![]));
}

#[test]
fn two_worlds_in_one_take() {
    let rig = with_a_refusal();
    rig.focus(BRYN);
    let send = rig.sent("b1");
    rig.refuse(&send, "gone");
    assert_eq!(
        rig.take_returned(&[(ARIA, ""), (BRYN, "")]),
        [pair(ARIA, "one"), pair(BRYN, "b1")]
    );
    assert_eq!(
        [ARIA, BRYN].map(|world| rig.notices(world, Level::Warning)),
        [vec!["down".to_owned()], vec!["gone".to_owned()]]
    );
}

#[test]
fn a_world_that_the_client_does_not_name_keeps_its_text() {
    let rig = with_a_refusal();
    assert_eq!(
        (rig.take_returned(&[(BRYN, "")]), rig.snapshot().returned),
        (vec![], vec![ARIA.to_owned()])
    );
}

#[test]
fn a_lost_stream_returns_the_waiting_texts() {
    let rig = Rig::new();
    for text in ["one", "two", "three"] {
        assert_eq!(rig.send(text), Sent::Taken);
    }
    rig.lose();
    // The server can have `one`, so only its answer gives it back.
    assert_eq!(rig.take_returned(&[(ARIA, "")]), [pair(ARIA, "two")]);
    let errors = rig.notices(ARIA, Level::Error);
    assert_eq!(
        errors.last().map(String::as_str),
        Some(
            "the client lost the server, so 2 lines that waited went back to the editor: \
             2 lines of alpha/aria"
        )
    );
}

#[test]
fn a_walk_gives_the_draft_back() {
    let rig = Rig::new();
    rig.send("one");
    rig.send("two");
    assert_eq!(
        (rig.core.older("draft".to_owned()), rig.core.newer()),
        (Some("two".to_owned()), Some("draft".to_owned()))
    );
}

#[test]
fn a_returned_text_ends_a_walk() {
    let rig = with_a_refusal();
    assert_eq!(rig.send("two"), Sent::Taken);
    let older = rig.core.older("draft".to_owned()).expect("an older text");
    // During the walk, the editor holds the entry, and the draft is the text of the user.
    assert_eq!(rig.take_returned(&[(ARIA, &older)]), [pair(ARIA, "one")]);
    assert_eq!(
        (history(&rig, ARIA).last().cloned(), rig.core.newer()),
        (Some("draft".to_owned()), None)
    );
}

#[test]
fn an_empty_history_gives_no_text() {
    assert_eq!(Rig::new().core.older("draft".to_owned()), None);
}
