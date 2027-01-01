//! The texts that come back, and the walk of the history.

mod support;

use mu_model::{Changed, Level, ReturnedFor, Sent, StatePart};
use support::{ARIA, BRYN, Rig, block, id};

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

/// The worlds with a returned text.
fn returned(rig: &Rig) -> Vec<String> {
    let returned = rig.snapshot().returned.into_iter();
    returned.map(|each| each.name).collect()
}

fn history(rig: &Rig, world: &str) -> Vec<String> {
    rig.core.history(id(world), None)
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
    assert_eq!(returned(&with_a_refusal()), [ARIA]);
}

#[test]
fn a_returned_text_of_a_world_that_left_the_list() {
    let lines = ["output", "editor as notes below main"];
    let rig = Rig::with_layout(&lines, &[]);
    let one = rig.sent("one");
    rig.list(&[BRYN]);
    rig.refuse(&one, "down");
    let snapshot = rig.snapshot();
    assert_eq!(
        (snapshot.world(ARIA).is_some(), snapshot.returned),
        (
            false,
            vec![ReturnedFor {
                world: id(ARIA),
                name: ARIA.to_owned(),
                editors: vec![block("notes")],
                bound: Vec::new(),
            }]
        )
    );
}

#[test]
fn a_second_take_gives_nothing() {
    let rig = with_a_refusal();
    rig.take_returned(&[(ARIA, "")]);
    rig.take();
    assert_eq!(rig.take_returned(&[(ARIA, "one")]), []);
    assert_eq!((rig.changed(), returned(&rig)), (vec![], vec![]));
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
        (rig.take_returned(&[(BRYN, "")]), returned(&rig)),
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
        (
            rig.core.older(id(ARIA), None, "draft".to_owned()),
            rig.core.newer(id(ARIA), None)
        ),
        (Some("two".to_owned()), Some("draft".to_owned()))
    );
}

#[test]
fn an_ended_walk_gives_no_draft_back() {
    let rig = Rig::new();
    rig.send("one");
    rig.send("two");
    let older = || rig.core.older(id(ARIA), None, "draft".to_owned());
    older();
    older();
    rig.core.end_walk(id(ARIA), None, vec!["draft".to_owned()]);
    assert_eq!(rig.core.newer(id(ARIA), None), None);
    assert_eq!(older().as_deref(), Some("two"));
}

#[test]
fn an_ended_walk_keeps_a_draft_that_the_client_does_not_know() {
    let rig = Rig::new();
    rig.send("one");
    let older = || rig.core.older(id(ARIA), None, "draft".to_owned());
    older();
    rig.core
        .end_walk(id(ARIA), None, vec!["another".to_owned()]);
    assert_eq!(older().as_deref(), Some("draft"));
}

#[test]
fn the_end_of_a_walk_names_the_history_only_with_a_new_entry() {
    let rig = Rig::new();
    rig.send("one");
    let history = Changed::Parts(vec![StatePart::History]);
    for (known, changes) in [("draft", vec![]), ("another", vec![history])] {
        let shown = rig.core.older(id(ARIA), None, "draft".to_owned());
        assert_eq!(shown.as_deref(), Some("one"));
        rig.changed();
        rig.core.end_walk(id(ARIA), None, vec![known.to_owned()]);
        assert_eq!(rig.changed(), changes, "{known}");
    }
}

#[test]
fn a_walk_is_in_the_named_world() {
    let rig = Rig::new();
    rig.send("/world-switch beta/bryn");
    rig.send("b1");
    let older = rig.core.older(id(ARIA), None, "draft".to_owned());
    assert_eq!(
        (older.as_deref(), rig.core.newer(id(BRYN), None)),
        (Some("/world-switch beta/bryn"), None)
    );
}

#[test]
fn a_returned_text_ends_a_walk() {
    let rig = with_a_refusal();
    assert_eq!(rig.send("two"), Sent::Taken);
    let older = rig
        .core
        .older(id(ARIA), None, "draft".to_owned())
        .expect("an older text");
    // During the walk, the editor holds the entry, and the draft is the text of the user.
    assert_eq!(rig.take_returned(&[(ARIA, &older)]), [pair(ARIA, "one")]);
    assert_eq!(
        (
            history(&rig, ARIA).last().cloned(),
            rig.core.newer(id(ARIA), None)
        ),
        (Some("draft".to_owned()), None)
    );
}

#[test]
fn an_empty_history_gives_no_text() {
    assert_eq!(
        Rig::new().core.older(id(ARIA), None, "draft".to_owned()),
        None
    );
}
