//! The framer of the probe input, the read loop of the probe, and what the answers give.

use proptest::prelude::*;
use proptest::sample::Index;
use std::cell::Cell;
use std::io;
use std::time::{Duration, Instant};

use mu_tui::notify::Desktop;
use mu_tui::probe::{
    Answer, GRAPHEMES, KeyboardProtocol, Outcome, PENDING_MAX, Skip, TICK, WAIT, flush, frame,
    is_set, read_answers,
};
use mu_tui::width::{Class, Rule};
use termina::Event;
use termina::escape::csi::{DecModeSetting, DecPrivateMode, DecPrivateModeCode};
use termina::event::{KeyCode, KeyEvent, Modifiers};

const GRAPHEME_MODE: DecPrivateMode = DecPrivateMode::Code(DecPrivateModeCode::GraphemeClustering);

fn mode(setting: DecModeSetting) -> Answer {
    Answer::Mode {
        mode: GRAPHEME_MODE,
        setting,
    }
}

fn key(c: char, modifiers: Modifiers) -> Event {
    Event::Key(KeyEvent::new(KeyCode::Char(c), modifiers))
}

/// What the framer gave for `reads`, and the bytes that it still holds.
#[derive(Default)]
struct Framing {
    answers: Vec<Answer>,
    events: Vec<Event>,
    pending: Vec<u8>,
    skip: Skip,
}

/// Frames each of `reads` in turn, as the probe does.
fn framed(reads: &[&[u8]]) -> Framing {
    let mut framing = Framing::default();
    for read in reads {
        let step = frame(&mut framing.pending, &mut framing.skip, read);
        framing.answers.extend(step.answers);
        framing.events.extend(step.events);
    }
    framing
}

#[test]
fn replies_parse() {
    let framing = framed(&[b"\x1b[?2027;2$y\x1b[1;3R\x1b_Gi=31;OK\x1b\\\x1b[?62;22c"]);
    assert_eq!(
        framing.answers,
        [
            mode(DecModeSetting::Reset),
            Answer::Cursor { row: 1, col: 3 },
            Answer::Graphics(true),
            Answer::Da1,
        ]
    );
}

#[test]
fn replies_come_from_termina() {
    let each = [
        (b"\x1b[12;5R".as_slice(), Answer::Cursor { row: 12, col: 5 }),
        (b"\x1b[?2027;2$y", mode(DecModeSetting::Reset)),
        (b"\x1b[?62;22c", Answer::Da1),
    ];
    for (reply, answer) in each {
        let framing = framed(&[reply]);
        assert_eq!((framing.answers, framing.events), (vec![answer], vec![]));
    }
}

#[test]
fn graphics_error_is_no_graphics() {
    let framing = framed(&[b"\x1b_Gi=31;ENOTSUPPORTED:no\x1b\\"]);
    assert_eq!(framing.answers, [Answer::Graphics(false)]);
}

#[test]
fn graphics_reply_of_another_id_is_dropped() {
    let framing = framed(&[b"\x1b_Gi=7;OK\x1b\\"]);
    assert_eq!((framing.answers, framing.events), (vec![], vec![]));
}

#[test]
fn keys_during_the_probe_are_early_events() {
    let framing = framed(&[b"a\x1b[1;2Rb\x1b[Ac"]);
    assert_eq!(
        framing.events,
        [
            key('a', Modifiers::NONE),
            key('b', Modifiers::NONE),
            Event::Key(KeyCode::Up.into()),
            key('c', Modifiers::NONE),
        ]
    );
}

#[test]
fn a_focus_event_between_two_replies() {
    let framing = framed(&[b"\x1b[?2027;2$y\x1b[I\x1b[1;3R\x1b[O\x1b[?62;22c"]);
    assert_eq!(
        (framing.answers, framing.events),
        (
            vec![
                mode(DecModeSetting::Reset),
                Answer::Cursor { row: 1, col: 3 },
                Answer::Da1,
            ],
            vec![Event::FocusIn, Event::FocusOut]
        )
    );
}

#[test]
fn alt_bracket_before_a_reply() {
    let framing = framed(&[b"\x1b[\x1b[12;5R"]);
    assert_eq!(
        (framing.events, framing.answers),
        (
            vec![key('[', Modifiers::ALT)],
            vec![Answer::Cursor { row: 12, col: 5 }]
        )
    );
}

#[test]
fn question_csi_before_a_reply() {
    let framing = framed(&[b"\x1b[?\x1b[12;5R\x1b[?62c"]);
    assert_eq!(
        framing.answers,
        [Answer::Cursor { row: 12, col: 5 }, Answer::Da1]
    );
}

/// A clock that only the reads of [`FakeClock::read`] move. `reads` is their count.
struct FakeClock {
    start: Instant,
    elapsed: Cell<Duration>,
    reads: Cell<usize>,
}

impl FakeClock {
    fn new() -> Self {
        Self {
            start: Instant::now(),
            elapsed: Cell::new(Duration::ZERO),
            reads: Cell::new(0),
        }
    }

    fn now(&self) -> Instant {
        self.start + self.elapsed.get()
    }

    /// A read that gives `bytes` once, then no bytes. Each read takes one tick, and the first
    /// read takes 1 millisecond more.
    fn read<'a>(&'a self, bytes: &'a [u8]) -> impl FnMut(&mut [u8]) -> io::Result<usize> + 'a {
        move |buf| {
            let first = self.reads.get() == 0;
            self.reads.set(self.reads.get() + 1);
            let slow = if first {
                Duration::from_millis(1)
            } else {
                Duration::ZERO
            };
            self.elapsed.set(self.elapsed.get() + TICK + slow);
            let given = if first { bytes.len() } else { 0 };
            buf[..given].copy_from_slice(&bytes[..given]);
            Ok(given)
        }
    }
}

#[test]
fn open_apc_does_not_hide_da1() {
    let clock = FakeClock::new();
    let (outcome, events) =
        read_answers(clock.read(b"\x1b_\x1b[?62c"), || clock.now(), WAIT).unwrap();
    assert_eq!(
        (outcome.complete, events, clock.reads.get()),
        (true, vec![key('_', Modifiers::ALT)], 1)
    );
}

#[test]
fn cut_reply_is_open_in_the_outcome() {
    let clock = FakeClock::new();
    let (outcome, events) = read_answers(clock.read(b"\x1b[12;"), || clock.now(), WAIT).unwrap();
    assert_eq!(
        (outcome.complete, outcome.open, events),
        (false, b"\x1b[12;".to_vec(), vec![])
    );
}

#[test]
fn silent_terminal_keeps_the_bound() {
    let clock = FakeClock::new();
    read_answers(clock.read(b""), || clock.now(), WAIT).unwrap();
    assert_eq!(
        (clock.elapsed.get() <= WAIT, clock.reads.get()),
        (true, 4),
        "{:?}",
        clock.elapsed.get()
    );
}

#[test]
fn apc_end_split_across_reads() {
    let framing = framed(&[b"\x1b_Gi=31;OK\x1b", b"\\"]);
    assert_eq!(framing.answers, [Answer::Graphics(true)]);
}

#[test]
fn split_reply_across_reads() {
    let framing = framed(&[b"\x1b[12", b";5R"]);
    assert_eq!(framing.answers, [Answer::Cursor { row: 12, col: 5 }]);
}

#[test]
fn utf8_split_across_reads() {
    let framing = framed(&[b"\xc3", b"\xa9"]);
    assert_eq!(framing.events, [key('é', Modifiers::NONE)]);
    let framing = framed(&[b"\xe2\x82", b"\xac"]);
    assert_eq!(framing.events, [key('€', Modifiers::NONE)]);
    let framing = framed(&[b"\xf0\x9f\x98", b"\x80"]);
    assert_eq!(framing.events, [key('😀', Modifiers::NONE)]);
}

#[test]
fn ss3_split_across_reads() {
    let framing = framed(&[b"\x1bO", b"P"]);
    assert_eq!(framing.events, [Event::Key(KeyCode::Function(1).into())]);
}

#[test]
fn long_apc_is_dropped() {
    let long = [b"\x1b_".as_slice(), &[b'x'; PENDING_MAX]].concat();
    let framing = framed(&[&long, b"\x1b[?62c"]);
    assert_eq!(
        (framing.answers, framing.events, framing.pending),
        (vec![Answer::Da1], vec![], vec![])
    );
}

#[test]
fn apc_of_the_cap_is_kept() {
    let apc = [b"\x1b_".as_slice(), &[b'x'; PENDING_MAX - 2]].concat();
    let framing = framed(&[&apc]);
    assert_eq!(
        (framing.pending.len(), framing.skip),
        (PENDING_MAX, Skip::Nothing)
    );
}

#[test]
fn apc_one_byte_past_the_cap_is_dropped() {
    let apc = [b"\x1b_".as_slice(), &[b'x'; PENDING_MAX - 1]].concat();
    let framing = framed(&[&apc]);
    assert_eq!((framing.pending, framing.skip), (vec![], Skip::Apc));
}

#[test]
fn long_sequence_tail_is_dropped() {
    let apc = [b"\x1b_".as_slice(), &[b'x'; PENDING_MAX]].concat();
    let framing = framed(&[&apc, b"xxxx", b"\x1b", b"\\", b"\x1b[?62c"]);
    assert_eq!(
        (framing.answers, framing.events, framing.pending),
        (vec![Answer::Da1], vec![], vec![])
    );
    let csi = [b"\x1b[".as_slice(), &[b'1'; PENDING_MAX]].concat();
    let framing = framed(&[&csi, b"11", b"2c", b"\x1b[?62c"]);
    assert_eq!(
        (framing.answers, framing.events, framing.pending),
        (vec![Answer::Da1], vec![], vec![])
    );
}

#[test]
fn dropped_tail_keeps_the_esc_of_the_next_frame() {
    let apc = [b"\x1b_".as_slice(), &[b'x'; PENDING_MAX]].concat();
    let framing = framed(&[&apc, b"xx\x1b", b"[?62c"]);
    assert_eq!(
        (framing.answers, framing.events),
        (vec![Answer::Da1], vec![])
    );
}

#[test]
fn incomplete_reply_stays() {
    let framing = framed(&[b"x\x1b[1;"]);
    assert_eq!(framing.pending, b"\x1b[1;");
}

#[test]
fn incomplete_graphics_reply_stays() {
    let framing = framed(&[b"\x1b_Gi=31;O"]);
    assert_eq!(framing.pending, b"\x1b_Gi=31;O");
}

#[test]
fn open_sequence_at_the_end_becomes_keys() {
    assert_eq!(
        flush(b"\x1b[1"),
        [key('[', Modifiers::ALT), key('1', Modifiers::NONE)]
    );
}

/// The replies of a terminal that gives each probe grapheme the width that `width` returns, with no DA1 if
/// `complete` is false.
fn replies(width: impl Fn(&str) -> u16, complete: bool) -> Vec<Answer> {
    let mut replies: Vec<Answer> = GRAPHEMES
        .iter()
        .map(|g| Answer::Cursor {
            row: 1,
            col: width(g) + 1,
        })
        .collect();
    if complete {
        replies.push(Answer::Da1);
    }
    replies
}

fn eight_wide_zwj(g: &str) -> u16 {
    if Class::of(g) == Class::Zwj { 8 } else { 2 }
}

#[test]
fn widths_come_from_the_cursor_positions() {
    let outcome = Outcome::learn(&replies(eight_wide_zwj, true));
    assert_eq!(outcome.profile.width("👩\u{200D}👩\u{200D}👦"), 8);
}

#[test]
fn replies_with_no_da1_keep_the_default_profile() {
    let outcome = Outcome::learn(&replies(eight_wide_zwj, false));
    assert_eq!(outcome.profile.rule(Class::Zwj), Rule::Unicode);
}

#[test]
fn mode_reset_means_the_probe_turned_it_on() {
    let outcome = Outcome::learn(&[mode(DecModeSetting::Reset), Answer::Da1]);
    assert!(outcome.resets_grapheme_mode());
}

#[test]
fn mode_set_means_the_probe_left_it() {
    let outcome = Outcome::learn(&[mode(DecModeSetting::Set), Answer::Da1]);
    assert!(!outcome.resets_grapheme_mode());
}

#[test]
fn no_mode_reply_means_the_mode_goes_off() {
    assert!(Outcome::learn(&[]).resets_grapheme_mode());
}

#[test]
fn permanently_set_mode_stays() {
    let outcome = Outcome::learn(&[mode(DecModeSetting::PermanentlySet)]);
    assert!(!outcome.resets_grapheme_mode());
}

#[test]
fn cursor_reply_for_each_grapheme_measures_the_widths() {
    assert!(Outcome::learn(&replies(eight_wide_zwj, true)).measured);
}

#[test]
fn extra_cursor_reply_keeps_the_default_profile() {
    let mut extra = replies(eight_wide_zwj, true);
    extra.insert(0, Answer::Cursor { row: 1, col: 3 });
    let outcome = Outcome::learn(&extra);
    assert_eq!(
        (outcome.measured, outcome.profile.rule(Class::Zwj)),
        (false, Rule::Unicode)
    );
}

#[test]
fn only_set_and_permanently_set_are_set() {
    let settings = [
        DecModeSetting::NotRecognized,
        DecModeSetting::Set,
        DecModeSetting::Reset,
        DecModeSetting::PermanentlySet,
        DecModeSetting::PermanentlyReset,
    ];
    assert_eq!(settings.map(is_set), [false, true, false, true, false]);
}

/// The outcome of the answers that the framer gives for `bytes`.
fn outcome_of(bytes: &[u8]) -> Outcome {
    Outcome::learn(&framed(&[bytes]).answers)
}

#[test]
fn keyboard_answer_before_da1_means_the_protocol() {
    let framing = framed(&[b"\x1b[?0u\x1b[?62;22c"]);
    assert_eq!(framing.answers, [Answer::Keyboard, Answer::Da1]);
    assert_eq!(framing.events, []);
    assert_eq!(
        outcome_of(b"\x1b[?0u\x1b[?62;22c").keyboard,
        KeyboardProtocol::Kitty
    );
}

#[test]
fn no_keyboard_answer_means_no_protocol() {
    assert_eq!(
        outcome_of(b"\x1b[?62;22c").keyboard,
        KeyboardProtocol::Legacy
    );
}

#[test]
fn keyboard_answer_of_two_digits_means_the_protocol() {
    assert_eq!(
        outcome_of(b"\x1b[?15u\x1b[?62;22c").keyboard,
        KeyboardProtocol::Kitty
    );
}

#[test]
fn queries_ask_for_the_keyboard_flags_before_da1() {
    let queries = mu_tui::probe::queries();
    let at = |needle: &[u8]| {
        queries
            .windows(needle.len())
            .position(|window| window == needle)
    };
    let (keyboard, da1) = (at(b"\x1b[?u"), at(b"\x1b[c"));
    assert!(keyboard.is_some() && keyboard < da1, "{keyboard:?} {da1:?}");
}

// The query for OSC 99.

/// The two ends of an OSC: ESC `\`, and BEL.
const OSC_ENDS: [&[u8]; 2] = [b"\x1b\\", b"\x07"];

/// An answer with the id `mu` and the end `end`.
fn osc_99(end: &[u8]) -> Vec<u8> {
    [b"\x1b]99;i=mu:p=?;p=title,body".as_slice(), end].concat()
}

#[test]
fn an_osc_99_answer() {
    for end in OSC_ENDS {
        let bytes = [osc_99(end).as_slice(), b"x\x1b[?62;22c"].concat();
        let framing = framed(&[&bytes]);
        assert_eq!(framing.answers, [Answer::Osc99, Answer::Da1]);
        assert_eq!(framing.events, [key('x', Modifiers::NONE)]);
        assert_eq!(outcome_of(&bytes).desktop, Desktop::Osc99);
    }
}

#[test]
fn no_osc_99_answer() {
    assert_eq!(outcome_of(b"\x1b[?62;22c").desktop, Desktop::Osc9);
    let late = [b"\x1b[?62;22c", osc_99(b"\x07").as_slice()].concat();
    assert_eq!(outcome_of(&late).desktop, Desktop::Osc9);
}

#[test]
fn an_osc_answer_of_another_id_is_dropped() {
    for end in OSC_ENDS {
        let bytes = [b"\x1b]99;i=mu2:p=?;p=title".as_slice(), end, b"x"].concat();
        let framing = framed(&[&bytes]);
        assert_eq!(framing.answers, []);
        assert_eq!(framing.events, [key('x', Modifiers::NONE)]);
    }
}

#[test]
fn alt_right_bracket_before_a_reply() {
    let framing = framed(&[b"\x1b]\x1b[12;5R"]);
    assert_eq!(framing.events, [key(']', Modifiers::ALT)]);
    assert_eq!(framing.answers, [Answer::Cursor { row: 12, col: 5 }]);
}

#[test]
fn queries_ask_for_osc_99_before_da1() {
    let queries = mu_tui::probe::queries();
    assert!(queries.ends_with(b"\x1b]99;i=mu:p=?;\x1b\\\x1b[c"));
}

#[test]
fn an_osc_sequence_past_the_cap() {
    let osc = [b"\x1b]".as_slice(), &[b'x'; PENDING_MAX - 1]].concat();
    let framing = framed(&[&osc]);
    assert_eq!((framing.pending, framing.skip), (vec![], Skip::Osc));
    let ends: [&[&[u8]]; 3] = [&[b"\x1b\\"], &[b"\x1b", b"\\"], &[b"\x07"]];
    for end in ends {
        let reads = [&[osc.as_slice(), b"xx"], end, &[b"y\x1b[?62c"]].concat();
        let framing = framed(&reads);
        assert_eq!(framing.answers, [Answer::Da1]);
        assert_eq!(framing.events, [key('y', Modifiers::NONE)]);
    }
}

// A bracketed paste during the probe.

#[test]
fn paste_is_one_paste_event() {
    let framing = framed(&[b"\x1b[200~one\rtwo\x1b[201~x"]);
    assert_eq!(
        framing.events,
        [
            Event::Paste("one\rtwo".to_owned()),
            key('x', Modifiers::NONE)
        ]
    );
}

#[test]
fn paste_holds_no_reply() {
    let framing = framed(&[b"\x1b[200~\x1b[?62c\x1b[201~"]);
    assert_eq!(
        (framing.answers, framing.events),
        (vec![], vec![Event::Paste("\x1b[?62c".to_owned())])
    );
}

#[test]
fn paste_longer_than_the_cap_goes_through() {
    let text = "a".repeat(PENDING_MAX * 3);
    let bytes = [b"\x1b[200~", text.as_bytes(), b"\x1b[201~"].concat();
    let reads: Vec<&[u8]> = bytes.chunks(1000).collect();
    let framing = framed(&reads);
    assert_eq!(framing.events, [Event::Paste(text)]);
    assert_eq!((framing.pending, framing.skip), (vec![], Skip::Nothing));
}

/// `bytes` as the reads of a terminal that cuts them at each of `cuts`.
fn reads_of<'a>(bytes: &'a [u8], cuts: &[Index]) -> Vec<&'a [u8]> {
    let mut cuts: Vec<usize> = cuts.iter().map(|cut| cut.index(bytes.len() + 1)).collect();
    cuts.sort_unstable();
    let mut from = 0;
    cuts.into_iter()
        .chain([bytes.len()])
        .map(|to| &bytes[std::mem::replace(&mut from, to)..to])
        .collect()
}

/// The replies of a terminal that answers each query, in the order of the queries. DA1 is last.
fn reply_stream() -> Vec<(Vec<u8>, Answer)> {
    let mut replies = vec![(b"\x1b[?2027;2$y".to_vec(), mode(DecModeSetting::Reset))];
    replies.extend((2..).take(GRAPHEMES.len()).map(|col| {
        (
            format!("\x1b[1;{col}R").into_bytes(),
            Answer::Cursor { row: 1, col },
        )
    }));
    replies.push((b"\x1b_Gi=31;OK\x1b\\".to_vec(), Answer::Graphics(true)));
    replies.push((b"\x1b[?0u".to_vec(), Answer::Keyboard));
    replies.extend(OSC_ENDS.map(|end| (osc_99(end), Answer::Osc99)));
    replies.push((b"\x1b[?62;22c".to_vec(), Answer::Da1));
    replies
}

/// Input that a user can give while the probe waits for a reply, and the event of each when a
/// reply comes after it.
fn typed_inputs() -> Vec<(&'static str, Event)> {
    let code = |code: KeyCode| Event::Key(code.into());
    vec![
        ("a", key('a', Modifiers::NONE)),
        ("\r", code(KeyCode::Enter)),
        ("\u{e9}", key('é', Modifiers::NONE)),
        ("\u{1f44d}", key('👍', Modifiers::NONE)),
        ("\x1b", code(KeyCode::Escape)),
        ("\x1bx", key('x', Modifiers::ALT)),
        // The ESC of the reply breaks each of these three.
        ("\x1b[", key('[', Modifiers::ALT)),
        ("\x1b_", key('_', Modifiers::ALT)),
        ("\x1b]", key(']', Modifiers::ALT)),
        ("\x1bOP", code(KeyCode::Function(1))),
        ("\x1b[A", code(KeyCode::Up)),
        ("\x1b[200~one\x1b[201~", Event::Paste("one".to_owned())),
    ]
}

proptest! {
    #[test]
    fn paste_split_anywhere_gives_its_text(
        text in "[a-z\r\n\u{e9}\u{6f22}\u{1f44d}]{0,40}",
        cuts in proptest::collection::vec(any::<Index>(), 0..6),
    ) {
        let bytes = [b"\x1b[200~", text.as_bytes(), b"\x1b[201~", b"z"].concat();
        let framing = framed(&reads_of(&bytes, &cuts));
        prop_assert_eq!(
            framing.events,
            vec![Event::Paste(text), key('z', Modifiers::NONE)]
        );
    }

    // The paste is still open when the probe ends: the input stops at any byte of the text or of
    // the end mark, before the mark is whole. The text holds no ESC.
    #[test]
    fn open_paste_cut_anywhere_gives_its_whole_characters(
        text in "[a-z0-9\\[~\r\n\u{e9}\u{6f22}\u{1f44d}]{0,40}",
        cut in any::<Index>(),
    ) {
        let pasted = [text.as_bytes(), b"\x1b[201~"].concat();
        // Each cut but the one that keeps the whole end mark.
        let cut = cut.index(pasted.len());
        let bytes = [b"\x1b[?62c\x1b[200~", &pasted[..cut]].concat();
        let clock = FakeClock::new();
        let (_, events) = read_answers(clock.read(&bytes), || clock.now(), WAIT).unwrap();
        let mut end = cut.min(text.len());
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        let expected = (end > 0).then(|| Event::Paste(text[..end].to_owned()));
        prop_assert_eq!(events, Vec::from_iter(expected));
    }

    #[test]
    fn replies_and_keys_split_anywhere_frame_as_one_read(
        typed in proptest::collection::vec(
            proptest::option::of(proptest::sample::select(typed_inputs())),
            reply_stream().len(),
        ),
        cuts in proptest::collection::vec(any::<Index>(), 0..12),
    ) {
        let replies = reply_stream();
        let mut bytes = Vec::new();
        let mut events = Vec::new();
        for ((reply, _), typed) in replies.iter().zip(typed) {
            if let Some((input, event)) = typed {
                bytes.extend_from_slice(input.as_bytes());
                events.push(event);
            }
            bytes.extend_from_slice(reply);
        }
        let whole = framed(&[&bytes]);
        let split = framed(&reads_of(&bytes, &cuts));
        let answers: Vec<Answer> = replies.into_iter().map(|(_, answer)| answer).collect();
        prop_assert_eq!(&whole.answers, &answers);
        prop_assert_eq!(&whole.events, &events);
        prop_assert_eq!(split.answers, whole.answers);
        prop_assert_eq!(split.events, whole.events);
    }

    // A silent terminal: each read takes from 1 ms to TICK, and up to WAIT passes before the
    // first one.
    #[test]
    fn silent_terminal_keeps_the_bound_for_each_schedule(
        before in 0..=millis(WAIT),
        reads in proptest::collection::vec(1..=millis(TICK), 1..20),
    ) {
        let start = Instant::now();
        let elapsed = Cell::new(Duration::ZERO);
        let calls = Cell::new(0);
        let mut times = reads.iter().cycle();
        read_answers(
            |_| {
                elapsed.set(elapsed.get() + Duration::from_millis(*times.next().unwrap()));
                Ok(0)
            },
            || {
                // The first call sets the deadline, and `before` passes after it.
                if calls.replace(calls.get() + 1) == 1 {
                    elapsed.set(Duration::from_millis(before));
                }
                start + elapsed.get()
            },
            WAIT,
        )
        .unwrap();
        let elapsed = elapsed.get();
        // The probe stops by the deadline, and only when a read of a full TICK can no longer end
        // by it.
        prop_assert!(elapsed <= WAIT && elapsed + TICK > WAIT, "{elapsed:?}");
    }
}

fn millis(time: Duration) -> u64 {
    u64::try_from(time.as_millis()).unwrap()
}

#[test]
fn open_paste_keeps_the_probe_reading() {
    let clock = FakeClock::new();
    let (outcome, events) =
        read_answers(clock.read(b"\x1b[?62c\x1b[200~one"), || clock.now(), WAIT).unwrap();
    assert!(outcome.complete);
    assert_eq!(events, [Event::Paste("one".to_owned())]);
    assert!(clock.reads.get() > 1);
    assert!(clock.elapsed.get() <= WAIT * 2, "{:?}", clock.elapsed.get());
}

#[test]
fn ended_paste_does_not_hold_the_probe() {
    let clock = FakeClock::new();
    let (_, events) = read_answers(
        clock.read(b"\x1b[200~one\x1b[201~\x1b[?62c"),
        || clock.now(),
        WAIT,
    )
    .unwrap();
    assert_eq!(events, [Event::Paste("one".to_owned())]);
    assert_eq!(clock.reads.get(), 1);
}

#[test]
fn cut_end_mark_is_not_text_of_the_paste() {
    let clock = FakeClock::new();
    let (_, events) = read_answers(
        clock.read(b"\x1b[?62c\x1b[200~one\x1b[20"),
        || clock.now(),
        WAIT,
    )
    .unwrap();
    assert_eq!(events, [Event::Paste("one".to_owned())]);
}

#[test]
fn cut_character_is_not_text_of_the_paste() {
    let clock = FakeClock::new();
    let bytes = b"\x1b[?62c\x1b[200~one\xf0\x9f\x91";
    let (_, events) = read_answers(clock.read(bytes), || clock.now(), WAIT).unwrap();
    assert_eq!(events, [Event::Paste("one".to_owned())]);
}
