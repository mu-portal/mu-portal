//! The paced send: several texts for one world, one after the other, with a wait between two.

mod support;

use std::time::Duration;

use mu_client::Send;
use mu_model::{Command, Effect, Input, Level, LineKind, PacedInfo, StatePart};
use support::{ARIA, BRYN, Rig, notice, parts, send_of, sends_of};

const GIL: &str = "gamma/gil";

/// A core whose worlds `alpha/aria` and `beta/bryn` are connected.
fn connected() -> Rig {
    let rig = Rig::new();
    rig.list_connected(&[ARIA, BRYN]);
    rig.take();
    rig
}

fn texts(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
}

fn pair(world: &str, text: &str) -> (String, String) {
    (world.to_owned(), text.to_owned())
}

/// Starts a paced send of `texts` to `world` with the wait `wait_ms`.
fn start(rig: &Rig, world: &str, lines: &[&str], wait_ms: u32) -> bool {
    rig.core.send_paced(world.to_owned(), texts(lines), wait_ms)
}

/// Starts a paced send as [`start`] does, and gives the send of its first text.
fn started(rig: &Rig, world: &str, lines: &[&str], wait_ms: u32) -> Send {
    assert!(start(rig, world, lines, wait_ms));
    send_of(&rig.take().0).expect("the send of the first text")
}

/// The server takes `send`. Gives the effects that follow.
fn accepted(rig: &Rig, send: &Send) -> Vec<Effect> {
    rig.accept(send);
    rig.take().0
}

/// The wait of `effect` ends.
fn end_wait(rig: &Rig, effect: &Effect) {
    let Effect::PacedWait { world, run, .. } = effect else {
        panic!("not a wait: {effect:?}");
    };
    rig.port.feed(Input::PacedWait {
        world: world.clone(),
        run: *run,
    });
}

/// The paced send of `world` in a snapshot, as the number of its text and the count of its texts.
fn paced(rig: &Rig, world: &str) -> Option<(u32, u32)> {
    let world = rig.snapshot().world(world).cloned().expect("the world");
    world
        .paced
        .map(|PacedInfo { total, current }| (current, total))
}

/// The text of each notice line of the pane of `main` of `world`.
fn notice_lines(rig: &Rig, world: &str) -> Vec<String> {
    let lines = rig.core.lines(rig.main(world), None, 1000).lines;
    lines
        .into_iter()
        .filter(|line| matches!(line.kind, LineKind::Notice(_)))
        .map(|line| line.text)
        .collect()
}

// A paced send gives its texts in order with a wait

#[test]
fn the_wait_after_the_answer() {
    let rig = connected();
    assert!(start(&rig, ARIA, &["one", "two"], 1000));
    let first = rig.take().0;
    let one = send_of(&first).expect("the send of the first text");
    let after_answer = accepted(&rig, &one);
    let [Effect::PacedWait { world, after, .. }] = &after_answer[..] else {
        panic!("not one wait: {after_answer:?}");
    };
    end_wait(&rig, &after_answer[0]);
    assert_eq!(
        (sends_of(&first), world.as_str(), *after),
        (vec![pair(ARIA, "one")], ARIA, Duration::from_millis(1000))
    );
    assert_eq!(sends_of(&rig.take().0), [pair(ARIA, "two")]);
}

#[test]
fn no_wait() {
    let rig = connected();
    let one = started(&rig, ARIA, &["one", "two"], 0);
    let effects = accepted(&rig, &one);
    assert_eq!(
        (sends_of(&effects), effects.len()),
        (vec![pair(ARIA, "two")], 1)
    );
}

#[test]
fn the_focus_moves() {
    let rig = connected();
    let one = started(&rig, ARIA, &["one", "two"], 1000);
    rig.focus(BRYN);
    let wait = accepted(&rig, &one);
    end_wait(&rig, &wait[0]);
    assert_eq!(sends_of(&rig.take().0), [pair(ARIA, "two")]);
}

// A paced send has limits

#[test]
fn the_edges_of_the_count() {
    let rig = connected();
    rig.list_connected(&[ARIA, BRYN, GIL]);
    let most = vec!["x"; 10_000];
    let over = vec!["x"; 10_001];
    let begun = [
        start(&rig, ARIA, &[], 0),
        start(&rig, BRYN, &most, 0),
        start(&rig, GIL, &over, 0),
    ];
    assert_eq!(begun, [false, true, false]);
    assert_eq!(
        [ARIA, BRYN, GIL].map(|world| paced(&rig, world)),
        [None, Some((1, 10_000)), None]
    );
}

#[test]
fn the_edges_of_the_wait() {
    let rig = connected();
    let begun = [
        start(&rig, ARIA, &["one"], 60_000),
        start(&rig, BRYN, &["one"], 60_001),
    ];
    assert_eq!(begun, [true, false]);
    assert_eq!(sends_of(&rig.take().0), [pair(ARIA, "one")]);
}

// A world has one paced send at a time

#[test]
fn a_second_paced_send_to_the_same_world() {
    let rig = connected();
    started(&rig, ARIA, &["one", "two"], 0);
    let begun = [
        start(&rig, ARIA, &["three"], 0),
        start(&rig, BRYN, &["four"], 0),
    ];
    assert_eq!(begun, [false, true]);
    assert_eq!(
        (rig.alert(), sends_of(&rig.take().0)),
        (
            Some(notice(Level::Warning, "a send to alpha/aria still runs")),
            vec![pair(BRYN, "four")]
        )
    );
}

#[test]
fn a_typed_text_with_no_answer() {
    let rig = connected();
    let look = rig.sent("look");
    let begun = start(&rig, ARIA, &["one", "two"], 0);
    let alert = rig.alert();
    let after_answer = accepted(&rig, &look);
    assert_eq!(
        (begun, alert, sends_of(&after_answer)),
        (
            false,
            Some(notice(Level::Warning, "a send to alpha/aria still runs")),
            vec![]
        )
    );
}

// A paced send needs a connected world

#[test]
fn a_world_that_is_down() {
    let rig = Rig::new();
    rig.event(ARIA, mu_proto::EventKind::EVENT_KIND_DISCONNECTED, "", &[]);
    rig.take();
    let begun = start(&rig, ARIA, &["one"], 0);
    assert_eq!(
        (begun, sends_of(&rig.take().0), rig.alert()),
        (
            false,
            vec![],
            Some(notice(Level::Warning, "alpha/aria is not connected"))
        )
    );
}

#[test]
fn a_world_that_the_core_does_not_have() {
    let rig = connected();
    let begun = start(&rig, GIL, &["one"], 0);
    assert_eq!(
        (begun, sends_of(&rig.take().0), rig.alert()),
        (
            false,
            vec![],
            Some(notice(Level::Warning, "no world is named gamma/gil"))
        )
    );
}

// A text of a paced send is no command and no history

#[test]
fn a_text_that_starts_with_a_slash() {
    let rig = connected();
    assert!(start(&rig, ARIA, &["/focus beta/bryn"], 0));
    assert_eq!(
        (sends_of(&rig.take().0), rig.snapshot().focus.as_deref()),
        (vec![pair(ARIA, "/focus beta/bryn")], Some(ARIA))
    );
}

#[test]
fn the_history() {
    let rig = connected();
    let look = rig.sent("look");
    rig.accept(&look);
    let one = started(&rig, ARIA, &["one", "two"], 0);
    let two = send_of(&accepted(&rig, &one)).expect("the send of the second text");
    rig.accept(&two);
    assert_eq!(
        (paced(&rig, ARIA), rig.core.history(ARIA.to_owned())),
        (None, vec!["look".to_owned()])
    );
}

// A paced send that ends by itself gives no notice

#[test]
fn the_last_text() {
    let rig = connected();
    let one = started(&rig, ARIA, &["one"], 1000);
    let effects = accepted(&rig, &one);
    assert_eq!(
        (effects, notice_lines(&rig, ARIA), paced(&rig, ARIA)),
        (vec![], vec![], None)
    );
}

// A snapshot names each paced send

#[test]
fn the_second_of_three_texts() {
    let rig = connected();
    let one = started(&rig, ARIA, &["one", "two", "three"], 1000);
    rig.accept(&one);
    assert_eq!(paced(&rig, ARIA), Some((2, 3)));
}

#[test]
fn a_change_for_each_step() {
    let rig = connected();
    let worlds = vec![parts(&[StatePart::Worlds])];
    assert!(start(&rig, ARIA, &["one", "two"], 0));
    let (effects, at_start) = rig.take();
    rig.accept(&send_of(&effects).expect("the send of the first text"));
    let (effects, at_second) = rig.take();
    rig.accept(&send_of(&effects).expect("the send of the second text"));
    let at_end = rig.take().1;
    let what = |changes: Vec<mu_model::Change>| -> Vec<_> {
        changes.into_iter().map(|change| change.what).collect()
    };
    assert_eq!(
        [what(at_start), what(at_second), what(at_end)],
        [worlds.clone(), worlds.clone(), worlds]
    );
}

// I5

#[test]
fn a_wait_of_an_ended_send_sends_nothing() {
    let rig = connected();
    let one = started(&rig, ARIA, &["one", "two"], 1000);
    let old_wait = accepted(&rig, &one);
    rig.run(Command::SendStop);
    rig.take();
    end_wait(&rig, &old_wait[0]);
    let after_the_end = sends_of(&rig.take().0);
    // The same world has a new paced send, which waits before its second text.
    let three = started(&rig, ARIA, &["three", "four"], 1000);
    let new_wait = accepted(&rig, &three);
    end_wait(&rig, &old_wait[0]);
    let with_a_new_one = sends_of(&rig.take().0);
    end_wait(&rig, &new_wait[0]);
    assert_eq!(
        (after_the_end, with_a_new_one, sends_of(&rig.take().0)),
        (vec![], vec![], vec![pair(ARIA, "four")])
    );
}
