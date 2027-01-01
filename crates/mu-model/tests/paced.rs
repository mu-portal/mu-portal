//! The paced send: several texts for one world, one after the other, with a wait between two.

mod support;

use std::collections::VecDeque;
use std::time::Duration;

use mu_client::{CALL_LIMIT, ClientError, Refusal, Send, SendAnswer};
use mu_model::{Command, Effect, Input, Level, LineKind, PacedInfo, Sent, StatePart};
use proptest::prelude::*;
use support::{ARIA, BRYN, Rig, id, notice, parts, send_of, sends_of};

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

/// Pairs of a world and a text.
type Pairs = Vec<(String, String)>;

fn pair(world: &str, text: &str) -> (String, String) {
    (world.to_owned(), text.to_owned())
}

/// Starts a paced send of `texts` to `world` with the wait `wait_ms`.
fn start(rig: &Rig, world: &str, lines: &[&str], wait_ms: u32) -> bool {
    rig.core.send_paced(id(world), texts(lines), wait_ms)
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
        world: *world,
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
        (sends_of(&first), *world, *after),
        (
            vec![pair(ARIA, "one")],
            id(ARIA),
            Duration::from_millis(1000)
        )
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
    // The server took `one`, so only the paced send that waits holds the world.
    let one = started(&rig, ARIA, &["one", "two"], 1000);
    accepted(&rig, &one);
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
    // The core has the name of a world only while it holds the world, so the world left the list.
    rig.list_connected(&[ARIA, BRYN, GIL]);
    rig.list_connected(&[ARIA, BRYN]);
    rig.take();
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
    assert!(start(&rig, ARIA, &["/world-switch beta/bryn"], 0));
    assert_eq!(
        (sends_of(&rig.take().0), rig.snapshot().focus),
        (vec![pair(ARIA, "/world-switch beta/bryn")], Some(id(ARIA)))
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
        (paced(&rig, ARIA), rig.core.history(id(ARIA), None)),
        (None, vec!["look".to_owned()])
    );
}

/// The worlds with a returned text.
fn returned(rig: &Rig) -> Vec<String> {
    let returned = rig.snapshot().returned.into_iter();
    returned.map(|each| each.name).collect()
}

// A typed text waits for the end of a paced send

#[test]
fn a_typed_line_during_a_paced_send() {
    let rig = connected();
    let one = started(&rig, ARIA, &["one", "two"], 0);
    let took = rig.send("look");
    let two = send_of(&accepted(&rig, &one)).expect("the send of the second text");
    let after = sends_of(&accepted(&rig, &two));
    assert_eq!(
        (took, rig.core.history(id(ARIA), None)),
        (Sent::Taken, vec!["look".to_owned()])
    );
    assert_eq!(
        (one.text(), two.text(), after),
        ("one", "two", vec![pair(ARIA, "look")])
    );
}

#[test]
fn another_world() {
    let rig = connected();
    started(&rig, ARIA, &["one", "two"], 0);
    rig.send_for(Some(BRYN), "look");
    assert_eq!(sends_of(&rig.take().0), [pair(BRYN, "look")]);
}

#[test]
fn a_command_during_a_paced_send() {
    let rig = connected();
    started(&rig, ARIA, &["one", "two"], 0);
    rig.send("/world-switch beta/bryn");
    assert_eq!(
        (rig.snapshot().focus, paced(&rig, ARIA)),
        (Some(id(BRYN)), Some((1, 2)))
    );
}

// A refusal ends a paced send

#[test]
fn the_server_refuses_the_second_text() {
    let rig = connected();
    let one = started(&rig, ARIA, &["one", "two", "three"], 0);
    rig.send("look");
    let two = send_of(&accepted(&rig, &one)).expect("the send of the second text");
    rig.refuse(&two, "down");
    assert_eq!(
        (
            rig.notices(ARIA, Level::Warning),
            sends_of(&rig.take().0),
            returned(&rig)
        ),
        (
            vec!["the send stopped: 1 of 3 sent (down)".to_owned()],
            vec![pair(ARIA, "look")],
            vec![]
        )
    );
}

#[test]
fn no_answer_in_time() {
    let rig = connected();
    let one = started(&rig, ARIA, &["one", "two"], 1000);
    // The answer that the driver gives when the call of a send passes its time limit.
    rig.port.feed(Input::Answer {
        send: one.id(),
        answer: SendAnswer::Refused(ClientError::NoAnswer { limit: CALL_LIMIT }),
    });
    let warnings = rig.notices(ARIA, Level::Warning);
    assert!(
        matches!(&warnings[..], [text] if text.starts_with("the send stopped: 0 of 2 sent")),
        "{warnings:?}"
    );
    assert_eq!(rig.take().0, []);
}

// The end of the stream ends a paced send

#[test]
fn the_server_stops() {
    let rig = connected();
    let one = started(&rig, ARIA, &["one", "two"], 1000);
    rig.accept(&one);
    rig.send("look");
    rig.lose();
    let warnings = rig.notices(ARIA, Level::Warning);
    assert!(
        matches!(&warnings[..], [text] if text.starts_with("the send stopped: 1 of 2 sent")),
        "{warnings:?}"
    );
    assert_eq!(
        (returned(&rig), rig.take_returned(&[(ARIA, "")])),
        (vec![ARIA.to_owned()], vec![pair(ARIA, "look")])
    );
}

#[test]
fn the_stream_ends_with_a_text_at_the_server() {
    let rig = connected();
    let one = started(&rig, ARIA, &["one", "two"], 1000);
    rig.send("look");
    rig.lose();
    rig.refuse(&one, "gone");
    let warnings = rig.notices(ARIA, Level::Warning);
    assert!(
        matches!(&warnings[..], [text] if text.starts_with("the send stopped: 0 of 2 sent")),
        "{warnings:?}"
    );
    assert_eq!(
        (
            rig.take_returned(&[(ARIA, "")]),
            returned(&rig),
            rig.core.history(id(ARIA), None)
        ),
        (vec![pair(ARIA, "look")], vec![], vec!["look".to_owned()])
    );
}

#[test]
fn a_late_text_to_a_world_that_the_server_does_not_know() {
    let rig = connected();
    let one = started(&rig, ARIA, &["one", "two"], 1000);
    rig.lose();
    rig.take();
    rig.port.feed(Input::Answer {
        send: one.id(),
        answer: SendAnswer::Refused(ClientError::Refused {
            refusal: Refusal::NotFound,
            message: "unknown world \"alpha/aria\"".to_owned(),
        }),
    });
    let warnings = rig.warnings();
    let during = rig.take().0;
    rig.resume();
    assert_eq!(
        (warnings.last().map(String::as_str), during, rig.take().0),
        (
            Some("alpha/aria: the server no longer lists this world"),
            vec![],
            vec![Effect::ListWorlds]
        )
    );
}

// The entry editor-send-stop ends the paced send of the current world

#[test]
fn a_stop_between_two_texts() {
    let rig = connected();
    let one = started(&rig, ARIA, &["one", "two", "three"], 1000);
    let wait = accepted(&rig, &one);
    let took = rig.send("/editor-send-stop");
    end_wait(&rig, &wait[0]);
    assert_eq!(
        (took, rig.notices(ARIA, Level::Info), rig.take().0),
        (
            Sent::Taken,
            vec!["the send stopped: 1 of 3 sent".to_owned()],
            vec![]
        )
    );
}

#[test]
fn a_stop_with_a_text_at_the_server() {
    let rig = connected();
    let one = started(&rig, ARIA, &["one", "two"], 1000);
    rig.send("/editor-send-stop");
    let before_the_answer = rig.notices(ARIA, Level::Info);
    let effects = accepted(&rig, &one);
    assert_eq!(
        (before_the_answer, rig.notices(ARIA, Level::Info), effects),
        (
            vec![],
            vec!["the send stopped: 1 of 2 sent".to_owned()],
            vec![]
        )
    );
}

#[test]
fn no_paced_send() {
    let rig = connected();
    rig.send("/editor-send-stop");
    assert_eq!(
        rig.alert(),
        Some(notice(Level::Warning, "no send runs for alpha/aria"))
    );
}

#[test]
fn the_paced_send_of_another_world_goes_on() {
    let rig = connected();
    started(&rig, ARIA, &["one", "two"], 0);
    rig.focus(BRYN);
    rig.send("/editor-send-stop");
    assert_eq!(paced(&rig, ARIA), Some((1, 2)));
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

// A snapshot counts the texts of a paced send that did not go yet

#[test]
fn the_texts_that_did_not_go_yet() {
    let rig = connected();
    let one = started(&rig, ARIA, &["one", "two", "three"], 1000);
    let at_the_start = rig.snapshot().unsent;
    rig.accept(&one);
    assert_eq!((at_the_start, rig.snapshot().unsent), (3, 2));
}

#[test]
fn the_texts_after_a_stop_with_a_text_at_the_server() {
    let rig = connected();
    let _ = started(&rig, ARIA, &["one", "two", "three"], 1000);
    rig.send("/editor-send-stop");
    assert_eq!(rig.snapshot().unsent, 1);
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

// A wait of a paced send that ended sends nothing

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

// A typed text survives each end of a paced send

/// A way that a paced send ends.
#[derive(Clone, Copy, Debug)]
enum End {
    LastText,
    Refusal,
    Stream,
    Stop,
}

/// Where the typed text `look` is after a paced send with the one text `one` ended by `end`: the
/// texts that went to the server after `one`, and the texts that the client gets for its editor.
fn look_after(end: End) -> (Pairs, Pairs) {
    let rig = connected();
    let one = started(&rig, ARIA, &["one"], 1000);
    rig.send("look");
    match end {
        End::LastText => rig.accept(&one),
        End::Refusal => rig.refuse(&one, "down"),
        End::Stream => rig.lose(),
        End::Stop => {
            rig.send("/editor-send-stop");
            rig.accept(&one);
        }
    }
    (sends_of(&rig.take().0), rig.take_returned(&[(ARIA, "")]))
}

#[test]
fn a_typed_text_survives_each_end() {
    let at_server = (vec![pair(ARIA, "look")], vec![]);
    let with_client = (vec![], vec![pair(ARIA, "look")]);
    assert_eq!(
        [End::LastText, End::Refusal, End::Stream, End::Stop].map(look_after),
        [at_server.clone(), at_server.clone(), with_client, at_server]
    );
}

// No order of steps loses a typed text or gives the client a text of a paced send

/// One step of a client, of the server or of the driver.
#[derive(Clone, Debug)]
enum Step {
    /// The client gives a typed text.
    Type,
    /// The server answers the oldest text that it has: it takes it if `taken`.
    Answer { taken: bool },
    /// The stream of the server ends.
    Lost,
    /// The client runs `editor-send-stop`.
    Stop,
    /// A wait ends: the one with the number `index` of all the waits so far, also an old one.
    Wait { index: usize },
    /// A paced send of `count` texts starts, with a wait if `waits`.
    Start { count: usize, waits: bool },
}

fn step() -> impl Strategy<Value = Step> {
    prop_oneof![
        3 => Just(Step::Type),
        4 => any::<bool>().prop_map(|taken| Step::Answer { taken }),
        1 => Just(Step::Lost),
        1 => Just(Step::Stop),
        3 => (0..8usize).prop_map(|index| Step::Wait { index }),
        3 => (1..4usize, any::<bool>()).prop_map(|(count, waits)| Step::Start { count, waits }),
    ]
}

/// What a run of steps did, as the test sees it from outside the core. A typed text starts with
/// `t`, and a text of a paced send starts with `p`.
struct Run {
    rig: Rig,
    /// The typed texts that the core took.
    typed: Vec<String>,
    /// Each text that went to the server.
    sent: Vec<String>,
    /// The sends that the server did not answer yet, oldest first.
    at_server: VecDeque<Send>,
    /// Each wait that the core asked for.
    waits: Vec<Effect>,
    /// The count of the typed texts that came back to the client and never went to the server.
    came_back: usize,
    /// The count of the texts that the run made.
    texts: usize,
}

impl Run {
    fn new() -> Self {
        Self {
            rig: connected(),
            typed: Vec::new(),
            sent: Vec::new(),
            at_server: VecDeque::new(),
            waits: Vec::new(),
            came_back: 0,
            texts: 0,
        }
    }

    fn text(&mut self, start: char) -> String {
        self.texts += 1;
        format!("{start}{}", self.texts)
    }

    /// Does `step`, and gives the first broken invariant.
    fn step(&mut self, step: &Step) -> Result<(), String> {
        match *step {
            Step::Type => {
                let text = self.text('t');
                if self.rig.send(&text) == Sent::Taken {
                    self.typed.push(text);
                }
            }
            Step::Answer { taken } => match self.at_server.pop_front() {
                Some(send) if taken => self.rig.accept(&send),
                Some(send) => self.rig.refuse(&send, "down"),
                None => {}
            },
            Step::Lost => self.rig.lose(),
            Step::Stop => self.rig.run(Command::SendStop),
            Step::Wait { index } => {
                if let Some(wait) = self.waits.get(index % self.waits.len().max(1)) {
                    end_wait(&self.rig, wait);
                }
            }
            Step::Start { count, waits } => {
                let texts: Vec<String> = (0..count).map(|_| self.text('p')).collect();
                let wait_ms = if waits { 1000 } else { 0 };
                let _ = self.rig.core.send_paced(id(ARIA), texts, wait_ms);
            }
        }
        self.check()
    }

    /// Reads what the step gave, and checks the three rules of a paced send.
    fn check(&mut self) -> Result<(), String> {
        for effect in self.rig.take().0 {
            match effect {
                Effect::Send(send) => {
                    self.sent.push(send.text().to_owned());
                    self.at_server.push_back(send);
                }
                wait @ Effect::PacedWait { .. } => self.waits.push(wait),
                _ => {}
            }
        }
        let snapshot = self.rig.snapshot();
        let world = snapshot.world(ARIA).cloned().ok_or("no world")?;
        let waiting = usize::try_from(world.waiting).map_err(|error| error.to_string())?;

        // While a paced send runs, the server has at most one text of the world, and it is
        // a text of the paced send.
        let with_server: Vec<&str> = self.at_server.iter().map(Send::text).collect();
        if world.paced.is_some()
            && (with_server.len() > 1 || with_server.iter().any(|text| !text.starts_with('p')))
        {
            return Err(format!(
                "the server has {with_server:?} during a paced send"
            ));
        }

        // A typed text went to the server, waits in the core, or came back to the client.
        let not_sent = self
            .typed
            .iter()
            .filter(|text| !self.sent.contains(text))
            .count();
        let new_back = not_sent
            .checked_sub(waiting + self.came_back)
            .ok_or_else(|| format!("{waiting} texts wait, but only {not_sent} did not go"))?;
        let names_world = snapshot.returned.iter().any(|each| each.world == id(ARIA));
        if new_back > 0 && !names_world {
            return Err(format!("{new_back} typed texts are lost"));
        }
        self.came_back += new_back;

        // No text of a paced send comes back to the client or enters the history.
        let editor = self.rig.take_returned(&[(ARIA, "")]);
        if editor.iter().any(|(_, text)| !self.typed.contains(text)) {
            return Err(format!("the client got {editor:?} for its editor"));
        }
        let history = self.rig.core.history(id(ARIA), None);
        if let Some(text) = history.iter().find(|text| text.starts_with('p')) {
            return Err(format!("the history holds {text}"));
        }
        Ok(())
    }
}

proptest! {
    #[test]
    fn a_paced_send_loses_no_typed_text(steps in prop::collection::vec(step(), 0..60)) {
        let mut run = Run::new();
        for (index, step) in steps.iter().enumerate() {
            let result = run.step(step);
            prop_assert!(result.is_ok(), "after step {index}, {step:?}: {result:?}");
        }
    }
}
