//! `update` for keys, mouse presses, client events, the probe result and late terminal replies.

use mu_client::{ClientEvent, LayoutVersion, ResetCause, StreamsVersion};
use mu_proto::{Event, EventKind, Source};
use std::cell::Cell;
use std::io;
use std::num::NonZeroU16;
use std::time::{Duration, Instant};

use mu_model::CAPACITY;
use mu_tui::links::Links;
use mu_tui::probe::{Outcome, PENDING_MAX, TICK, WAIT, read_answers};
use mu_tui::screen::Restore;
use mu_tui::width::Profile;
use mu_tui::{LOADING_FRAME, Level, Pending, Position, needs_frame, view};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::CellDiffOption;
use termina::Event as TermEvent;
use termina::event::{KeyCode, Modifiers, MouseButton, MouseEvent, MouseEventKind};

fn model() -> Client {
    support::clocked(unclocked())
}

/// The two worlds, before the first read of the clock: no tick waits.
fn unclocked() -> Client {
    Client::new(["alpha/aria".to_owned(), "beta/bryn".to_owned()])
}

/// The two worlds with a layout that has no statusline. No tick waits.
fn timeless() -> Client {
    let mut model = unclocked();
    model.apply_config(layout_config(NO_STATUSLINE, &[], &["world"], &["idle"]));
    model
}

use support::{
    Client, ControlError, Effect, LayoutError, Msg, Recorder, Timer, block, block_rows, game_line,
    id, numbered, press, reset_to, run_command, start, type_text, update, update_at, world_of,
};

mod support;

/// The message of a press of Ctrl+C.
fn ctrl_c() -> Msg {
    Msg::Terminal(termina::Event::Key(termina::event::KeyEvent::new(
        KeyCode::Char('c'),
        Modifiers::CONTROL,
    )))
}

#[test]
fn alt_right_moves_the_focus_with_no_effect() {
    let mut model = model();
    let effects = press(&mut model, KeyCode::Right, Modifiers::ALT);
    assert_eq!(effects, []);
    assert_eq!(model.focused(), Some("beta/bryn"));
}

#[test]
fn alt_left_moves_the_focus_back_with_no_effect() {
    let mut model = support::clocked(Client::new(
        ["alpha/aria", "beta/bryn", "gamma/gale"].map(str::to_owned),
    ));
    let effects = press(&mut model, KeyCode::Left, Modifiers::ALT);
    assert_eq!((effects, model.focused()), (vec![], Some("gamma/gale")));
}

#[test]
fn enter_returns_send_and_clears_the_input_line() {
    let mut model = model();
    type_text(&mut model, "look");
    let effects = press(&mut model, KeyCode::Enter, Modifiers::NONE);
    assert_eq!(support::sends_of(&effects), [("alpha/aria", "look")]);
    assert_eq!(model.input(), "");
}

fn game_lines(model: &mut Client, lines: std::ops::Range<usize>) {
    for n in lines {
        let event = Event {
            world: "alpha/aria".to_owned(),
            kind: EventKind::EVENT_KIND_LINE.into(),
            source: Source::SOURCE_GAME.into(),
            text: n.to_string(),
            ..Default::default()
        };
        assert_eq!(update(model, Msg::Client(ClientEvent::Event(event))), []);
    }
}

#[test]
fn press_after_a_trim() {
    let mut model = model();
    game_lines(&mut model, 0..CAPACITY);
    let mut terminal = Terminal::new(TestBackend::new(40, 8)).unwrap();
    terminal.draw(|frame| view(&mut model, frame)).unwrap();
    game_lines(&mut model, 0..CAPACITY);
    // Row 0 is the tabs, row 1 the rule below them, and row 2 the first row of the output.
    let press = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: 0,
        row: 2,
        modifiers: Modifiers::NONE,
    };
    assert_eq!(
        update(&mut model, Msg::Terminal(TermEvent::Mouse(press))),
        []
    );
    let pane = model.pane(model.focused_pane()).unwrap();
    let oldest = Position {
        line: pane.first(),
        byte: 0,
    };
    assert_eq!(pane.selection(), Some((oldest, oldest)));
}

/// Feeds `bytes` to `model` as the Termina parser gives them.
fn feed(model: &mut Client, bytes: &[u8]) {
    let mut parser = termina::Parser::default();
    parser.parse(bytes, false);
    for event in std::iter::from_fn(|| parser.pop()) {
        update(model, Msg::Terminal(event));
    }
}

#[test]
fn late_graphics_reply_does_not_reach_the_input_line() {
    let mut model = model();
    probe(&mut model, &incomplete());
    feed(&mut model, b"\x1b_Gi=31;OK\x1b\\\x1b[?62;22c");
    type_text(&mut model, "hi");
    assert_eq!(model.input(), "hi");
}

#[test]
fn alt_underscore_with_no_reply_after_it_keeps_the_next_key() {
    let mut model = model();
    probe(&mut model, &incomplete());
    press(&mut model, KeyCode::Char('_'), Modifiers::ALT);
    type_text(&mut model, "hi");
    assert_eq!(model.input(), "hi");
}

#[test]
fn reply_after_da1_is_input() {
    let mut model = model();
    probe(&mut model, &incomplete());
    feed(&mut model, b"\x1b[?62;22c\x1b_Gx\x1b\\");
    assert_eq!(model.input(), "Gx");
}

/// Sends the probe result with no DA1, then `bytes` as the cut answer.
fn cut_at(model: &mut Client, bytes: &[u8]) {
    probe(model, &incomplete());
    update(model, Msg::CutReply(bytes.to_vec()));
}

#[test]
fn cut_da1_ends_the_wait() {
    let mut model = model();
    cut_at(&mut model, b"\x1b[?62;2");
    type_text(&mut model, "2");
    press(&mut model, KeyCode::Char('c'), Modifiers::NONE);
    assert_eq!(model.input(), "");
    feed(&mut model, b"\x1b_Gx\x1b\\");
    assert_eq!(model.input(), "Gx");
}

#[test]
fn cut_cursor_reply_is_not_typed() {
    let mut model = model();
    cut_at(&mut model, b"\x1b[12;");
    type_text(&mut model, "5");
    press(&mut model, KeyCode::Char('R'), Modifiers::SHIFT);
    assert_eq!(model.input(), "");
}

#[test]
fn other_key_drops_a_cut_reply() {
    let mut model = model();
    cut_at(&mut model, b"\x1b[1");
    type_text(&mut model, "2");
    assert_eq!(model.input(), "");
    press(&mut model, KeyCode::Right, Modifiers::ALT);
    type_text(&mut model, "c");
    assert_eq!(
        (model.focused(), model.input().as_str()),
        (Some("beta/bryn"), "c")
    );
}

#[test]
fn lone_esc_then_bracket_continues_a_cut_reply() {
    let mut model = model();
    cut_at(&mut model, b"\x1b");
    type_text(&mut model, "[?62");
    press(&mut model, KeyCode::Char('c'), Modifiers::NONE);
    assert_eq!(model.input(), "");
    feed(&mut model, b"\x1b_Gx\x1b\\");
    assert_eq!(model.input(), "Gx");
}

#[test]
fn cut_reply_past_the_cap_is_dropped() {
    let mut model = model();
    let held = [b"\x1b[".as_slice(), &vec![b'1'; PENDING_MAX - 2]].concat();
    cut_at(&mut model, &held);
    type_text(&mut model, "1");
    press(&mut model, KeyCode::Char('c'), Modifiers::NONE);
    assert_eq!(model.input(), "1c");
}

#[test]
fn early_keys_come_before_a_cut_reply() {
    let mut model = model();
    probe(&mut model, &incomplete());
    type_text(&mut model, "x");
    update(&mut model, Msg::CutReply(b"\x1b[12;".to_vec()));
    type_text(&mut model, "5");
    press(&mut model, KeyCode::Char('R'), Modifiers::SHIFT);
    assert_eq!(model.input(), "x");
}

#[test]
fn graphics_reply_cut_at_its_end() {
    let mut model = model();
    probe(&mut model, &incomplete());
    press(&mut model, KeyCode::Char('_'), Modifiers::ALT);
    type_text(&mut model, "Gi=31;OK");
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    press(&mut model, KeyCode::Char('\\'), Modifiers::NONE);
    assert_eq!(model.input(), "");
}

#[test]
fn lone_esc_then_underscore_starts_a_graphics_reply() {
    let mut model = model();
    cut_at(&mut model, b"\x1b");
    type_text(&mut model, "_Gi=31;OK");
    press(&mut model, KeyCode::Char('\\'), Modifiers::ALT);
    type_text(&mut model, "hi");
    assert_eq!(model.input(), "hi");
}

/// A clock and a terminal that gives `bytes` in the first read. Each read takes one tick.
fn probed(bytes: &[u8]) -> (Outcome, Vec<TermEvent>) {
    let (start, elapsed) = (Instant::now(), Cell::new(Duration::ZERO));
    let mut bytes = bytes;
    let read = |buf: &mut [u8]| {
        elapsed.set(elapsed.get() + TICK);
        io::Read::read(&mut bytes, buf)
    };
    read_answers(read, || start + elapsed.get(), WAIT).unwrap()
}

#[test]
fn an_osc_answer_cut_at_each_byte() {
    for end in [b"\x1b\\".as_slice(), b"\x07"] {
        let answer = [b"\x1b]99;i=mu:p=?;p=title,body".as_slice(), end].concat();
        for cut in 0..answer.len() {
            let (mut outcome, events) = probed(&answer[..cut]);
            assert_eq!(events, [], "{cut}");
            let open = std::mem::take(&mut outcome.open);
            assert_eq!(open, answer[..cut]);
            let mut model = model();
            probe(&mut model, &outcome);
            update(&mut model, Msg::CutReply(open));
            feed(&mut model, &answer[cut..]);
            type_text(&mut model, "x");
            assert_eq!(model.input(), "x", "{cut} {end:?}");
        }
    }
}

#[test]
fn alt_right_bracket_at_the_end_of_the_probe_keeps_the_next_key() {
    let mut model = model();
    cut_at(&mut model, b"\x1b]");
    type_text(&mut model, "hi");
    assert_eq!(model.input(), "hi");
}

#[test]
fn text_after_alt_right_bracket_at_the_end_of_the_probe_stays() {
    for text in ["9foo", "99 x", "99;i=mu, hi"] {
        let bytes = [b"\x1b]", text.as_bytes()].concat();
        for cut in 1..=bytes.len() {
            let (mut outcome, events) = probed(&bytes[..cut]);
            let open = std::mem::take(&mut outcome.open);
            let mut model = model();
            probe(&mut model, &outcome);
            for event in events {
                update(&mut model, Msg::Terminal(event));
            }
            update(&mut model, Msg::CutReply(open));
            type_text(&mut model, std::str::from_utf8(&bytes[cut..]).unwrap());
            // The next key shows that a text which can start the answer is none.
            type_text(&mut model, "!");
            assert_eq!(model.input(), format!("{text}!"), "{cut}");
        }
    }
}

#[test]
fn a_late_graphics_answer_after_alt_right_bracket_is_not_typed() {
    for text in ["", "9"] {
        let mut model = model();
        cut_at(&mut model, &[b"\x1b]", text.as_bytes()].concat());
        feed(&mut model, b"\x1b_Gi=31;OK\x1b\\\x1b[?62;22c");
        type_text(&mut model, "x");
        assert_eq!(model.input(), format!("{text}x"));
    }
}

#[test]
fn a_late_da1_gives_back_the_text_after_alt_right_bracket() {
    let mut model = model();
    cut_at(&mut model, b"\x1b]");
    type_text(&mut model, "9");
    feed(&mut model, b"\x1b[?62;22c");
    assert_eq!(model.input(), "9");
}

#[test]
fn a_cut_osc_answer_with_no_end_takes_256_characters() {
    let mut model = model();
    cut_at(&mut model, b"\x1b]");
    type_text(&mut model, &format!("99;i=mu:p=?;{}hi", "a".repeat(244)));
    assert_eq!(model.input(), "hi");
}

#[test]
fn another_key_ends_a_cut_osc_answer() {
    let mut model = model();
    cut_at(&mut model, b"\x1b]99;i=mu:p=?;p=ti");
    press(&mut model, KeyCode::Right, Modifiers::ALT);
    type_text(&mut model, "c");
    assert_eq!(model.focused(), Some("beta/bryn"));
    assert_eq!(model.input(), "c");
}

#[test]
fn escape_after_alt_underscore_keeps_the_next_key() {
    let mut model = model();
    probe(&mut model, &incomplete());
    press(&mut model, KeyCode::Char('_'), Modifiers::ALT);
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    type_text(&mut model, "x");
    assert_eq!(model.input(), "x");
}

/// The notice that `Msg::Probe` adds when the outcome has no widths.
const WIDTH_NOTICE: &str =
    "🔶 the terminal gave no character widths, so wide characters can be out of line";

/// The count of rows of `model` on an 80 by 4 screen that read the width notice.
fn notice_rows(model: &mut Client) -> usize {
    let mut terminal = Terminal::new(TestBackend::new(80, 12)).unwrap();
    terminal.draw(|frame| view(model, frame)).unwrap();
    (0..12)
        .filter(|&y| {
            support::text_row(model, terminal.backend().buffer(), y, 0..80) == WIDTH_NOTICE
        })
        .count()
}

/// Outcome with no DA1 answer and no measured width.
fn incomplete() -> Outcome {
    Outcome::default()
}

/// Outcome with a DA1 answer and every width measured.
fn complete() -> Outcome {
    Outcome {
        complete: true,
        measured: true,
        ..Outcome::default()
    }
}

fn probe(model: &mut Client, outcome: &Outcome) {
    assert_eq!(update(model, Msg::Probe(outcome.clone())), []);
}

fn reset() -> Msg {
    Msg::Client(ClientEvent::Reset {
        cause: ResetCause::Journal,
        streams_version: StreamsVersion::default(),
        journal_id: "i".to_owned().into(),
        first_seq: 0,
        last_seq: 0,
    })
}

#[test]
fn notice_with_no_world_shows_once_after_a_reset() {
    let mut model = support::clocked(Client::new([]));
    probe(&mut model, &Outcome::default());
    update(&mut model, reset());
    support::dismiss(&mut model);
    assert_eq!(notice_rows(&mut model), 1);
}

#[test]
fn notice_comes_back_after_a_reset() {
    let mut model = model();
    probe(&mut model, &Outcome::default());
    update(&mut model, reset());
    assert_eq!(notice_rows(&mut model), 1);
}

#[test]
fn unmeasured_probe_shows_the_width_notice() {
    let mut model = model();
    probe(&mut model, &Outcome::default());
    assert_eq!(notice_rows(&mut model), 1);
}

#[test]
fn measured_probe_shows_no_width_notice() {
    let mut model = model();
    probe(&mut model, &complete());
    assert_eq!(notice_rows(&mut model), 0);
}

#[test]
fn incomplete_probe_waits_for_late_replies() {
    let mut model = model();
    probe(&mut model, &incomplete());
    feed(&mut model, b"\x1b_Gi=31;OK\x1b\\");
    feed(&mut model, b"\x1b[?62;22c");
    type_text(&mut model, "hi");
    assert_eq!(model.input(), "hi");
}

#[test]
fn complete_probe_does_not_wait_for_late_replies() {
    let mut model = model();
    probe(&mut model, &complete());
    feed(&mut model, b"\x1b_Gx\x1b\\");
    assert_ne!(model.input(), "");
}

/// True if the first row whose text starts with `①`, right of the status column, has the width
/// of that cell forced to 2.
fn forced_width_of_circled_one(model: &mut Client) -> bool {
    let mut terminal = Terminal::new(TestBackend::new(40, 8)).unwrap();
    terminal.draw(|frame| view(model, frame)).unwrap();
    let buffer = terminal.backend().buffer();
    (0..8)
        .find(|&y| buffer[(1, y)].symbol() == "①")
        .is_some_and(|y| {
            buffer[(1, y)].diff_option == CellDiffOption::ForcedWidth(NonZeroU16::new(2).unwrap())
        })
}

#[test]
fn probe_sets_the_caps_of_every_pane() {
    let mut model = model();
    for world in ["alpha/aria", "beta/bryn"] {
        let event = Event {
            world: world.to_owned(),
            kind: EventKind::EVENT_KIND_LINE.into(),
            source: Source::SOURCE_GAME.into(),
            text: "①x".to_owned(),
            ..Default::default()
        };
        update(&mut model, Msg::Client(ClientEvent::Event(event)));
    }
    probe(
        &mut model,
        &Outcome {
            profile: Profile::learn(&[("①", 2)]),
            ..complete()
        },
    );
    let first = forced_width_of_circled_one(&mut model);
    press(&mut model, KeyCode::Right, Modifiers::ALT);
    let second = forced_width_of_circled_one(&mut model);
    assert_eq!((first, second), (true, true));
}

#[test]
fn late_mode_reply_as_set_keeps_mode_2027() {
    let mut model = model();
    probe(&mut model, &incomplete());
    feed(&mut model, b"\x1b[?2027;1$y\x1b[?62;22c");
    assert!(model.keeps_grapheme_mode());
}

#[test]
fn mode_reply_with_no_late_wait_changes_nothing() {
    let mut model = model();
    feed(&mut model, b"\x1b[?2027;1$y");
    assert!(!model.keeps_grapheme_mode());
}

// The candidates of an argument and the place of the cursor in a command.

#[test]
fn world_candidates_follow_the_top_row() {
    let model = support::clocked(Client::new([
        "beta/bryn".to_owned(),
        "alpha/aria".to_owned(),
    ]));
    assert_eq!(
        mu_tui::candidates(&model, mu_model::ArgKind::World),
        ["alpha/aria", "beta/bryn"]
    );
}

// The parse of a command and its checks.

/// The editor text, the effects and the last row of the screen after `command` and Enter.
fn command(text: &str) -> (String, Vec<Effect>, String) {
    let mut model = model();
    type_text(&mut model, text);
    let effects = press(&mut model, KeyCode::Enter, Modifiers::NONE);
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).expect("a test terminal");
    terminal
        .draw(|frame| view(&mut model, frame))
        .expect("a frame");
    let rows: Vec<String> = terminal
        .backend()
        .buffer()
        .content()
        .chunks(80)
        .map(|row| row.iter().map(ratatui::buffer::Cell::symbol).collect())
        .collect();
    let notice = rows
        .iter()
        .rev()
        .find(|row| support::is_warning(row))
        .map_or_else(String::new, |row| row.trim_end().to_owned());
    (model.input(), effects, notice)
}

#[test]
fn connect_with_a_trailing_space_takes_the_world_in_focus() {
    let (input, effects, _) = command("/world-connect ");
    assert_eq!(
        (input.as_str(), effects),
        (
            "",
            vec![Effect::Connect {
                world: "alpha/aria".to_owned()
            }]
        )
    );
}

#[test]
fn a_slash_alone_is_an_unknown_command() {
    let (input, effects, notice) = command("/");
    assert_eq!(
        (input.as_str(), effects, notice.contains("unknown command")),
        ("/", vec![], true)
    );
}

#[test]
fn a_space_after_the_slash_is_an_unknown_command() {
    let (input, effects, notice) = command("/ focus");
    assert_eq!(
        (input.as_str(), effects, notice.contains("unknown command")),
        ("/ focus", vec![], true)
    );
}

#[test]
fn quit_with_an_argument_is_a_bad_command() {
    let (input, effects, notice) = command("/client-quit now");
    assert_eq!(
        (
            input.as_str(),
            effects,
            notice.contains("takes no argument")
        ),
        ("/client-quit now", vec![], true)
    );
}

#[test]
fn an_editing_entry_is_not_a_command() {
    let (input, effects, notice) = command("/editor-newline");
    assert_eq!(
        (input.as_str(), effects, notice.contains("not a command")),
        ("/editor-newline", vec![], true)
    );
}

proptest::proptest! {
    #[test]
    fn trailing_spaces_are_no_argument(spaces in 0usize..8, world in proptest::bool::ANY) {
        let (text, expected) = if world {
            (format!("/world-disconnect beta/bryn{}", " ".repeat(spaces)), "beta/bryn")
        } else {
            (format!("/world-disconnect{}", " ".repeat(spaces)), "alpha/aria")
        };
        let (input, effects, _) = command(&text);
        proptest::prop_assert_eq!(
            (input.as_str(), effects),
            ("", vec![Effect::Disconnect { world: expected.to_owned() }])
        );
    }
}

// The live change of the client configuration.

/// A client configuration with `hash`, `revision` and a notice for each of `notices`.
fn reply(hash: &str, revision: &str, notices: &[&str]) -> mu_proto::GetClientConfigResponse {
    mu_proto::GetClientConfigResponse {
        store_hash: hash.to_owned(),
        revision: revision.to_owned(),
        theme: support::builtin_theme(),
        echo: "dim".to_owned(),
        notices: notices
            .iter()
            .map(|text| mu_proto::Notice {
                path: "clients/global.toml".to_owned(),
                text: (*text).to_owned(),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

/// A model that applied `first`.
fn configured(first: mu_proto::GetClientConfigResponse) -> Client {
    let mut model = model();
    model.apply_config(first);
    model
}

fn store_hash(model: &mut Client, hash: &str) -> Vec<Effect> {
    update(
        model,
        Msg::Client(ClientEvent::StoreHash(hash.to_owned().into())),
    )
}

/// Sends the store hash of `reply`, then `reply`.
fn new_config(model: &mut Client, reply: mu_proto::GetClientConfigResponse) {
    store_hash(model, &reply.store_hash);
    update(model, Msg::Config(Ok(Box::new(reply))));
}

fn revision(model: &Client) -> Option<&str> {
    model.config().map(|config| config.revision.as_str())
}

/// How many notice lines hold `text`.
fn notices_of(model: &Client, text: &str) -> usize {
    model
        .notices()
        .iter()
        .filter(|line| line.contains(text))
        .count()
}

/// `reply` with the theme entries `theme`.
fn themed(
    mut reply: mu_proto::GetClientConfigResponse,
    theme: &[(&str, &str)],
) -> mu_proto::GetClientConfigResponse {
    reply.theme = theme
        .iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect();
    reply
}

#[test]
fn a_bad_theme_from_the_server_keeps_the_last() {
    let mut model = configured(themed(reply("h1", "r1", &[]), &[("tab.fg", "\"green\"")]));
    let good = model.theme().clone();
    new_config(
        &mut model,
        themed(reply("h2", "r2", &[]), &[("tab.fg", "\"#12345\"")]),
    );
    assert_eq!(
        (model.theme() == &good, notices_of(&model, "theme.tab.fg")),
        (true, 1)
    );
}

#[test]
fn the_same_hash_fetches_nothing() {
    let mut model = configured(reply("h1", "r1", &[]));
    assert_eq!(store_hash(&mut model, "h1"), []);
}

#[test]
fn a_new_hash_fetches_the_configuration() {
    let mut model = configured(reply("h1", "r1", &[]));
    assert_eq!(store_hash(&mut model, "h2"), [Effect::FetchConfig]);
}

#[test]
fn a_stale_reply_is_dropped() {
    let mut model = configured(reply("h1", "r1", &[]));
    store_hash(&mut model, "h2");
    store_hash(&mut model, "h3");
    update(
        &mut model,
        Msg::Config(Ok(Box::new(reply("h2", "r2", &[])))),
    );
    let stale = revision(&model).map(str::to_owned);
    update(
        &mut model,
        Msg::Config(Ok(Box::new(reply("h3", "r3", &[])))),
    );
    assert_eq!(
        (stale.as_deref(), revision(&model)),
        (Some("r1"), Some("r3"))
    );
}

#[test]
fn the_same_revision_changes_nothing() {
    let mut model = configured(reply("h1", "r1", &[]));
    new_config(&mut model, reply("h2", "r1", &["clients/global.toml: bad"]));
    assert_eq!(notices_of(&model, "bad"), 0);
}

#[test]
fn a_notice_shows_once_across_two_revisions() {
    let mut model = configured(reply("h1", "r1", &["laptop.toml: bad"]));
    new_config(&mut model, reply("h2", "r2", &["laptop.toml: bad"]));
    assert_eq!(notices_of(&model, "laptop.toml: bad"), 1);
}

#[test]
fn a_notice_shows_again_after_a_fix() {
    let mut model = configured(reply("h1", "r1", &["laptop.toml: bad"]));
    new_config(&mut model, reply("h2", "r2", &[]));
    new_config(&mut model, reply("h3", "r3", &["laptop.toml: bad"]));
    assert_eq!(notices_of(&model, "laptop.toml: bad"), 2);
}

#[test]
fn the_attach_notices_seed_the_last_reply() {
    let mut model = support::clocked(Client::starting());
    model.apply_config(reply("h1", "r1", &["laptop.toml: bad"]));
    let at_attach = notices_of(&model, "laptop.toml: bad");
    new_config(&mut model, reply("h2", "r2", &["laptop.toml: bad"]));
    assert_eq!((at_attach, notices_of(&model, "laptop.toml: bad")), (1, 1));
}

/// One message of the live change: a store hash, or the reply of that hash.
#[derive(Clone, Debug)]
enum Step {
    Hash(u8),
    Reply(u8),
}

fn step() -> impl proptest::strategy::Strategy<Value = Step> {
    use proptest::prelude::*;
    prop_oneof![
        (0_u8..4).prop_map(Step::Hash),
        (0_u8..4).prop_map(Step::Reply)
    ]
}

proptest::proptest! {
    #[test]
    fn the_latest_hash_wins(steps in proptest::collection::vec(step(), 0..24)) {
        let mut model = configured(reply("start", "start", &[]));
        let mut latest = None;
        for each in steps {
            match each {
                Step::Hash(n) => {
                    latest = Some(format!("h{n}"));
                    store_hash(&mut model, &format!("h{n}"));
                }
                Step::Reply(n) => {
                    let before = revision(&model).map(str::to_owned);
                    update(
                        &mut model,
                        Msg::Config(Ok(Box::new(reply(&format!("h{n}"), &format!("r{n}"), &[])))),
                    );
                    if revision(&model).map(str::to_owned) != before {
                        let applied = model.config().map(|config| config.store_hash.clone());
                        proptest::prop_assert_eq!(applied, latest.clone());
                    }
                }
            }
        }
    }
}

#[test]
fn a_failed_fetch_fetches_again() {
    let mut model = configured(reply("h1", "r1", &[]));
    store_hash(&mut model, "h2");
    let failed = update(&mut model, Msg::Config(Err("unavailable".to_owned())));
    let again = update(&mut model, Msg::RetryConfig);
    assert_eq!(
        (failed, again, notices_of(&model, "unavailable")),
        (
            vec![Effect::Wait {
                after: Duration::from_millis(100),
                then: Timer::RetryConfig,
            }],
            vec![Effect::FetchConfig],
            1
        )
    );
}

#[test]
fn each_failed_fetch_waits_longer_until_an_apply() {
    let mut model = configured(reply("h1", "r1", &[]));
    store_hash(&mut model, "h2");
    let mut effects = Vec::new();
    for _ in 0..3 {
        effects.extend(update(
            &mut model,
            Msg::Config(Err("unavailable".to_owned())),
        ));
        update(&mut model, Msg::RetryConfig);
    }
    update(
        &mut model,
        Msg::Config(Ok(Box::new(reply("h2", "r2", &[])))),
    );
    store_hash(&mut model, "h3");
    effects.extend(update(
        &mut model,
        Msg::Config(Err("unavailable".to_owned())),
    ));
    let millis: Vec<Option<u128>> = effects
        .iter()
        .map(|effect| match effect {
            Effect::Wait { after, .. } => Some(after.as_millis()),
            _ => None,
        })
        .collect();
    assert_eq!(
        (millis, notices_of(&model, "unavailable")),
        (vec![Some(100), Some(200), Some(400), Some(100)], 2)
    );
}

#[test]
fn a_failed_fetch_of_an_applied_hash_fetches_nothing() {
    let mut model = configured(reply("h1", "r1", &[]));
    store_hash(&mut model, "h1");
    let failed = update(&mut model, Msg::Config(Err("unavailable".to_owned())));
    let again = update(&mut model, Msg::RetryConfig);
    assert_eq!((failed, again), (vec![], vec![]));
}

#[test]
fn a_late_failure_of_an_old_fetch_does_not_count() {
    let mut model = configured(reply("h1", "r1", &[]));
    store_hash(&mut model, "h2");
    update(
        &mut model,
        Msg::Config(Ok(Box::new(reply("h2", "r2", &[])))),
    );
    let late = update(&mut model, Msg::Config(Err("old".to_owned())));
    store_hash(&mut model, "h3");
    let failed = update(&mut model, Msg::Config(Err("unavailable".to_owned())));
    assert_eq!(
        (
            late,
            failed,
            notices_of(&model, "old"),
            notices_of(&model, "unavailable")
        ),
        (
            vec![],
            vec![Effect::Wait {
                after: Duration::from_millis(100),
                then: Timer::RetryConfig,
            }],
            0,
            1
        )
    );
}

#[test]
fn a_hash_back_to_the_applied_one_resets_the_failures() {
    let mut model = configured(reply("h1", "r1", &[]));
    store_hash(&mut model, "h2");
    update(&mut model, Msg::Config(Err("unavailable".to_owned())));
    update(&mut model, Msg::RetryConfig);
    store_hash(&mut model, "h1");
    store_hash(&mut model, "h3");
    let failed = update(&mut model, Msg::Config(Err("unavailable".to_owned())));
    assert_eq!(
        (failed, notices_of(&model, "unavailable")),
        (
            vec![Effect::Wait {
                after: Duration::from_millis(100),
                then: Timer::RetryConfig,
            }],
            2
        )
    );
}

// The world state, the times and the tick of the clock.

use mu_proto::{GetClientConfigResponse, NamedLayout};
use proptest::prelude::*;

const NO_STATUSLINE: &[&str] = &["output", "tabs above main", "editor below main"];
/// The lines of the built-in layout `default`.
const DEFAULT: &[&str] = &[
    "output",
    "tabs above main",
    "editor below main",
    "statusline below editor",
    r#"quiet = ["sent"]"#,
];

fn texts(lines: &[&str]) -> Vec<String> {
    lines.iter().map(ToString::to_string).collect()
}

/// A configuration with the layout `lines`, the layout of each key of `worlds`, and the two
/// lists of segments.
fn layout_config(
    lines: &[&str],
    worlds: &[(&str, &[&str])],
    left: &[&str],
    right: &[&str],
) -> GetClientConfigResponse {
    GetClientConfigResponse {
        store_hash: "h".to_owned(),
        revision: format!("{lines:?}{worlds:?}{left:?}{right:?}"),
        theme: support::builtin_theme(),
        echo: "dim".to_owned(),
        layout_name: "test".to_owned(),
        layout: support::plan(lines).into(),
        tab_label: "{world}".to_owned(),
        statusline_left: texts(left),
        statusline_right: texts(right),
        world_layouts: worlds
            .iter()
            .map(|(key, lines)| NamedLayout {
                key: (*key).to_owned(),
                name: format!("of-{}", key.replace('/', "-")),
                plan: support::plan(lines).into(),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

/// Gives `config` to the model through `update`, and returns the effects of the reply.
fn configure(model: &mut Client, config: GetClientConfigResponse) -> Vec<Effect> {
    store_hash(model, &config.store_hash);
    update(model, Msg::Config(Ok(Box::new(config))))
}

/// A model of two worlds with the layout `default` and these segments. The tick of the clock
/// waits.
fn status_model(left: &[&str], right: &[&str]) -> Client {
    let mut model = model();
    configure(&mut model, layout_config(DEFAULT, &[], left, right));
    model
}

fn world_event(kind: EventKind, source: Source, time_ms: i64) -> Msg {
    Msg::Client(ClientEvent::Event(Event {
        world: "alpha/aria".to_owned(),
        kind: kind.into(),
        source: source.into(),
        time_ms,
        ..Default::default()
    }))
}

fn tick() -> Effect {
    Effect::Wait {
        after: mu_tui::TICK,
        then: Timer::Tick,
    }
}

fn status_row(model: &Client) -> String {
    mu_tui::statusline::row(model, 80)
}

#[test]
fn a_connect_event_sets_the_connect_time() {
    let mut model = status_model(&["connected"], &[]);
    update(
        &mut model,
        world_event(
            EventKind::EVENT_KIND_CONNECTED,
            Source::SOURCE_SYSTEM,
            10_000,
        ),
    );
    update(&mut model, Msg::Tick(13_000));
    assert_eq!(status_row(&model), "0:03");
}

#[test]
fn a_disconnect_event_clears_the_connect_time() {
    let mut model = status_model(&["connected"], &[]);
    update(
        &mut model,
        world_event(
            EventKind::EVENT_KIND_CONNECTED,
            Source::SOURCE_SYSTEM,
            10_000,
        ),
    );
    update(
        &mut model,
        world_event(
            EventKind::EVENT_KIND_DISCONNECTED,
            Source::SOURCE_SYSTEM,
            12_000,
        ),
    );
    update(&mut model, Msg::Tick(13_000));
    assert_eq!(status_row(&model), "");
}

#[test]
fn a_send_from_any_client_sets_the_send_time() {
    let mut model = status_model(&[], &["idle"]);
    update(
        &mut model,
        world_event(EventKind::EVENT_KIND_INPUT, Source::SOURCE_PLAYER, 5_000),
    );
    update(&mut model, Msg::Tick(8_000));
    assert!(
        status_row(&model).ends_with("0:03"),
        "{:?}",
        status_row(&model)
    );
}

#[test]
fn a_connect_event_lists_again() {
    let mut model = model();
    let effects = update(
        &mut model,
        world_event(
            EventKind::EVENT_KIND_CONNECTED,
            Source::SOURCE_SYSTEM,
            10_000,
        ),
    );
    assert_eq!(effects, [Effect::ListWorlds]);
}

#[test]
fn a_reset_clears_the_times() {
    let mut model = status_model(&["connected"], &["idle"]);
    update(
        &mut model,
        world_event(
            EventKind::EVENT_KIND_CONNECTED,
            Source::SOURCE_SYSTEM,
            10_000,
        ),
    );
    update(
        &mut model,
        world_event(EventKind::EVENT_KIND_INPUT, Source::SOURCE_PLAYER, 11_000),
    );
    update(
        &mut model,
        Msg::Client(ClientEvent::Reset {
            cause: ResetCause::Journal,
            streams_version: StreamsVersion::default(),
            journal_id: "i".to_owned().into(),
            first_seq: 0,
            last_seq: 0,
        }),
    );
    update(&mut model, Msg::Tick(13_000));
    assert_eq!(status_row(&model), "");
}

#[test]
fn a_tick_moves_the_idle_time() {
    let mut model = status_model(&[], &["idle"]);
    update(
        &mut model,
        world_event(EventKind::EVENT_KIND_INPUT, Source::SOURCE_PLAYER, 20_000),
    );
    update(&mut model, Msg::Tick(23_000));
    assert!(
        status_row(&model).ends_with("0:03"),
        "{:?}",
        status_row(&model)
    );
    update(&mut model, Msg::Tick(24_000));
    assert!(
        status_row(&model).ends_with("0:04"),
        "{:?}",
        status_row(&model)
    );
}

#[test]
fn no_tick_without_a_time_segment() {
    let mut model = timeless();
    assert_eq!(
        configure(
            &mut model,
            layout_config(NO_STATUSLINE, &[], &["world"], &["idle"])
        ),
        []
    );
    assert_eq!(update(&mut model, Msg::Tick(1_000)), []);
    // The layout `default` with no time segment asks for no tick.
    assert_eq!(
        configure(
            &mut model,
            layout_config(DEFAULT, &[], &["world"], &["typed"])
        ),
        []
    );
}

#[test]
fn the_first_clock_read_starts_no_second_tick() {
    let mut model = timeless();
    assert_eq!(
        configure(
            &mut model,
            layout_config(DEFAULT, &[], &["world"], &["idle"])
        ),
        [tick()]
    );
    // The wait of the tick is pending. The first read of the clock sets the time only.
    assert_eq!(update(&mut model, Msg::Clock(5_000)), []);
    assert_eq!(press(&mut model, KeyCode::Char('a'), Modifiers::NONE), []);
    // The end of the one wait starts the next one.
    assert_eq!(update(&mut model, Msg::Tick(6_000)), [tick()]);
}

#[test]
fn one_tick_waits_at_a_time() {
    let mut model = timeless();
    assert_eq!(
        configure(
            &mut model,
            layout_config(DEFAULT, &[], &["world"], &["idle"])
        ),
        [tick()]
    );
    assert_eq!(press(&mut model, KeyCode::Char('a'), Modifiers::NONE), []);
    assert_eq!(update(&mut model, Msg::Tick(1_000)), [tick()]);
}

#[test]
fn a_new_layout_with_a_time_segment_starts_the_tick() {
    let mut model = timeless();
    assert_eq!(
        configure(
            &mut model,
            layout_config(NO_STATUSLINE, &[], &["world"], &["idle"])
        ),
        []
    );
    assert_eq!(
        configure(
            &mut model,
            layout_config(DEFAULT, &[], &["world"], &["idle"])
        ),
        [tick()]
    );
}

#[test]
fn a_focus_change_to_a_status_layout_starts_the_tick() {
    let mut model = timeless();
    let config = layout_config(
        NO_STATUSLINE,
        &[("beta/bryn", DEFAULT)],
        &["world"],
        &["idle"],
    );
    assert_eq!(configure(&mut model, config), []);
    assert_eq!(press(&mut model, KeyCode::Right, Modifiers::ALT), [tick()]);
}

#[test]
fn a_tick_takes_the_time_of_the_clock() {
    let message = mu_tui::ended(mu_tui::Timer::Tick, || 42_000);
    assert!(matches!(message, mu_tui::Msg::Tick(42_000)), "{message:?}");
}

/// One step of the property test of the input focus.
#[derive(Clone, Debug)]
enum FocusStep {
    Layout(usize),
    EditorNext,
    WorldNext,
    WorldPrev,
}

const EDITOR_LAYOUTS: &[&[&str]] = &[
    &["output", "editor below main"],
    &[
        "output",
        "editor below main",
        "editor as scratch right of editor",
    ],
    &[
        "output",
        "editor as scratch below main",
        "editor as notes right of scratch",
        "editor right of notes",
    ],
];

fn focus_step() -> impl Strategy<Value = FocusStep> {
    prop_oneof![
        (0..EDITOR_LAYOUTS.len()).prop_map(FocusStep::Layout),
        Just(FocusStep::EditorNext),
        Just(FocusStep::WorldNext),
        Just(FocusStep::WorldPrev),
    ]
}

proptest! {
    #[test]
    fn the_input_focus_is_an_editor_of_the_plan(
        steps in prop::collection::vec(focus_step(), 0..40),
        other in 0..EDITOR_LAYOUTS.len(),
    ) {
        let mut model = model();
        for step in steps {
            match step {
                FocusStep::Layout(index) => {
                    // The world `beta/bryn` has a layout of its own.
                    let config = layout_config(
                        EDITOR_LAYOUTS[index],
                        &[("beta/bryn", EDITOR_LAYOUTS[other])],
                        &["world"],
                        &[],
                    );
                    configure(&mut model, config);
                }
                FocusStep::EditorNext => {
                    press(&mut model, KeyCode::Char('e'), Modifiers::ALT);
                }
                FocusStep::WorldNext => {
                    press(&mut model, KeyCode::Right, Modifiers::ALT);
                }
                FocusStep::WorldPrev => {
                    press(&mut model, KeyCode::Left, Modifiers::ALT);
                }
            }
            let input = model.input_block();
            prop_assert!(
                model
                    .layout()
                    .holds(mu_config::layout::BlockKind::Editor, &input),
                "{} is no editor of {:?}",
                input,
                model.layout().lines()
            );
        }
    }
}

// The commands of the layout and the save.

use mu_config::Choice;

/// The choice of the entry of the world `alpha/aria`.
fn aria_entry() -> Choice {
    Choice::Entry("alpha/aria".parse().expect("a world key"))
}

/// Types `text` and presses Enter, and returns the effects of the Enter.
fn laptop() -> Client {
    model().with_device("laptop")
}

#[test]
fn a_block_argument_lists_the_names_of_the_plan() {
    let mut model = laptop();
    configure(
        &mut model,
        layout_config(EDITOR_LAYOUTS[1], &[], &["world"], &[]),
    );
    assert_eq!(
        mu_tui::candidates(&model, mu_model::ArgKind::Block),
        ["main", "editor", "scratch"]
    );
}

#[test]
fn a_layout_argument_lists_the_layouts() {
    let mut model = laptop();
    assert_eq!(
        mu_tui::candidates(&model, mu_model::ArgKind::Layout),
        ["default"]
    );
    update(
        &mut model,
        Msg::Layouts {
            next: None,
            names: Ok(vec!["default".to_owned(), "mine".to_owned()]),
        },
    );
    assert_eq!(
        mu_tui::candidates(&model, mu_model::ArgKind::Layout),
        ["default", "mine"]
    );
}

#[test]
fn a_save_from_a_built_in_layout_takes_the_device_name() {
    let mut model = laptop();
    let effects = run_command(&mut model, "/block-hide tabs");
    assert_eq!(
        effects,
        [Effect::SaveLayout {
            name: "laptop".to_owned(),
            plan: support::layout_file(&[
                "output",
                "editor below main",
                "statusline below editor",
                r#"quiet = ["sent"]"#,
            ]),
            base: None,
            then: Some(Choice::Default),
        }]
    );
    assert_eq!(model.layout_name(), "laptop");
}

#[test]
fn a_save_from_the_built_in_layout_of_a_world_sets_its_entry() {
    let mut model = laptop();
    let config = layout_config(DEFAULT, &[("alpha/aria", DEFAULT)], &["world"], &[]);
    let mut config = config;
    "default".clone_into(&mut config.world_layouts[0].name);
    configure(&mut model, config);
    let effects = run_command(&mut model, "/block-hide tabs");
    assert_eq!(
        effects,
        [Effect::SaveLayout {
            name: "laptop.alpha.aria".to_owned(),
            plan: support::layout_file(&[
                "output",
                "editor below main",
                "statusline below editor",
                r#"quiet = ["sent"]"#,
            ]),
            base: None,
            then: Some(aria_entry()),
        }]
    );
    // The other world keeps the layout of the field `layout`.
    press(&mut model, KeyCode::Right, Modifiers::ALT);
    assert_eq!(model.layout().lines(), DEFAULT[..4]);
}

#[test]
fn a_save_to_a_player_layout_keeps_its_name() {
    let mut model = laptop();
    let mut config = layout_config(&["output", "editor below main"], &[], &["world"], &[]);
    "mine".clone_into(&mut config.layout_name);
    configure(&mut model, config);
    let effects = run_command(&mut model, "/block-place tabs at top");
    assert_eq!(
        effects,
        [Effect::SaveLayout {
            name: "mine".to_owned(),
            plan: support::layout_file(&["output", "editor below main", "tabs at top"]),
            base: None,
            then: None,
        }]
    );
}

#[test]
fn a_failed_save_puts_the_layout_back() {
    let mut model = laptop();
    let mut config = layout_config(DEFAULT, &[], &["world"], &[]);
    "default".clone_into(&mut config.layout_name);
    configure(&mut model, config);
    run_command(&mut model, "/block-hide tabs");
    assert_eq!(model.layout_name(), "laptop");
    let effects = update(
        &mut model,
        Msg::LayoutSaved(Err(LayoutError::Failed(
            "clients/devices/laptop.toml: bad".to_owned(),
        ))),
    );
    // The screen shows what the server holds, and the client asks for it again.
    assert_eq!(effects, [Effect::FetchConfig]);
    assert_eq!(model.layout().lines(), DEFAULT[..4]);
    assert_eq!(model.layout_name(), "default");
    assert_eq!(notices_of(&model, "clients/devices/laptop.toml"), 1);
}

#[test]
fn a_change_after_a_failed_save_sets_the_choice_again() {
    let mut model = laptop();
    let mut config = layout_config(DEFAULT, &[], &["world"], &[]);
    "default".clone_into(&mut config.layout_name);
    configure(&mut model, config);
    run_command(&mut model, "/block-hide tabs");
    update(
        &mut model,
        Msg::LayoutSaved(Err(LayoutError::Failed("down".to_owned()))),
    );
    // The layout is the built-in one again, so the next save sets the choice of the surface.
    let effects = run_command(&mut model, "/block-hide tabs");
    assert!(
        matches!(
            effects.as_slice(),
            [Effect::SaveLayout { name, then: Some(Choice::Default), .. }] if name == "laptop"
        ),
        "{effects:?}"
    );
}

#[test]
fn a_failed_save_with_no_configuration_gives_the_default_layout() {
    let mut model = laptop();
    run_command(&mut model, "/block-hide tabs");
    let effects = update(
        &mut model,
        Msg::LayoutSaved(Err(LayoutError::Failed("down".to_owned()))),
    );
    assert_eq!(effects, [Effect::FetchConfig]);
    assert_eq!(model.layout_name(), "default");
    assert_eq!(model.layout().lines(), DEFAULT[..4]);
}

#[test]
fn a_device_with_no_good_layout_name_does_not_save() {
    let mut model = model().with_device("default");
    let effects = run_command(&mut model, "/block-hide tabs");
    assert_eq!(effects, []);
    assert_eq!(
        model.layout().lines(),
        ["output", "editor below main", "statusline below editor",]
    );
    assert_eq!(notices_of(&model, "/layout-save"), 1);
}

#[test]
fn layout_list_asks_the_server() {
    let mut model = laptop();
    assert_eq!(
        run_command(&mut model, "/layout-list"),
        [Effect::ListLayouts { next: None }]
    );
}

#[test]
fn a_list_for_show_makes_no_use_call() {
    let mut model = laptop();
    let effects = update(
        &mut model,
        Msg::Layouts {
            next: None,
            names: Ok(vec!["default".to_owned(), "focus".to_owned()]),
        },
    );
    assert_eq!(effects, []);
}

#[test]
fn the_next_layout_wraps() {
    let mut model = laptop();
    let names = vec!["default".to_owned(), "focus".to_owned()];
    let next = |model: &mut Client| {
        let asked = run_command(model, "/layout-next");
        let [Effect::ListLayouts { next: Some(next) }] = &asked[..] else {
            panic!("{asked:?}");
        };
        update(
            model,
            Msg::Layouts {
                next: Some(next.clone()),
                names: Ok(names.clone()),
            },
        )
    };
    let use_of = |name: &str| Effect::UseLayout {
        name: Some(name.to_owned()),
        choice: Choice::Default,
    };
    assert_eq!(next(&mut model), [use_of("focus")]);
    update(&mut model, Msg::LayoutSaved(Ok(None)));
    let mut config = layout_config(&["output", "editor below main"], &[], &["world"], &[]);
    "focus".clone_into(&mut config.layout_name);
    configure(&mut model, config);
    assert_eq!(next(&mut model), [use_of("default")]);
}

#[test]
fn layout_use_world_sets_the_entry_of_the_current_world() {
    let mut model = laptop();
    assert_eq!(
        run_command(&mut model, "/layout-use-world focus"),
        [Effect::UseLayout {
            name: Some("focus".to_owned()),
            choice: aria_entry(),
        }]
    );
}

#[test]
fn layout_forget_removes_the_entry_of_the_current_world() {
    let mut model = laptop();
    assert_eq!(
        run_command(&mut model, "/layout-forget"),
        [Effect::UseLayout {
            name: None,
            choice: aria_entry(),
        }]
    );
}

#[test]
fn a_list_that_says_disconnected_clears_the_connect_time() {
    let mut model = status_model(&["state", "connected"], &[]);
    update(
        &mut model,
        world_event(
            EventKind::EVENT_KIND_CONNECTED,
            Source::SOURCE_SYSTEM,
            40_000,
        ),
    );
    update(&mut model, Msg::Tick(100_000));
    assert_eq!(status_row(&model), "connected | 1:00");
    // The list says that the world is not connected, and no disconnect event came.
    let world = |name: &str| mu_proto::World {
        name: name.to_owned(),
        state: mu_proto::WorldState::WORLD_STATE_DISCONNECTED.into(),
        ..Default::default()
    };
    update(
        &mut model,
        Msg::Listed(Ok(vec![world("alpha/aria"), world("beta/bryn")])),
    );
    assert_eq!(status_row(&model), "disconnected");
}

#[test]
fn the_last_good_layout_comes_back() {
    let mut model = laptop();
    let mut good = layout_config(DEFAULT, &[], &["world"], &[]);
    "default".clone_into(&mut good.layout_name);
    configure(&mut model, good);
    // The next reply holds a layout that this client cannot read, so the layout stays.
    let mut bad = layout_config(&["bogus"], &[], &["world"], &[]);
    "h2".clone_into(&mut bad.store_hash);
    store_hash(&mut model, "h2");
    update(&mut model, Msg::Config(Ok(Box::new(bad))));
    assert_eq!(model.layout().lines(), DEFAULT[..4]);
    run_command(&mut model, "/block-hide tabs");
    update(
        &mut model,
        Msg::LayoutSaved(Err(LayoutError::Failed("down".to_owned()))),
    );
    assert_eq!(model.layout().lines(), DEFAULT[..4]);
    assert_eq!(model.layout_name(), "default");
    // The notice of the bad layout shows one time, not again at the restore.
    assert_eq!(notices_of(&model, "the bad layout"), 1);
}

// The routing of lines and notices by the streams of each event.

/// A configuration with the layout `lines`, and the layout of each key of `worlds`. The echo of
/// a sent line shows as the line itself.
fn layouts(lines: &[&str], worlds: &[(&str, &[&str])]) -> GetClientConfigResponse {
    GetClientConfigResponse {
        echo: "show".to_owned(),
        ..layout_config(lines, worlds, &[], &[])
    }
}

/// Gives `model` the layout `lines`, and the layout of each key of `worlds`.
fn with_layouts(model: &mut Client, lines: &[&str], worlds: &[(&str, &[&str])]) {
    let config = layouts(lines, worlds);
    model.apply_config(config.clone());
    assert_eq!(model.config(), Some(&config));
}

/// A notice that a reset keeps: a failed list of the layouts with the reason `reason`.
fn kept_notice(model: &mut Client, reason: &str) {
    update(
        model,
        Msg::Layouts {
            next: None,
            names: Err(reason.to_owned()),
        },
    );
}

/// A line of the game of `world` with the streams `streams`.
fn send_line(model: &mut Client, world: &str, text: &str, streams: &[&str]) {
    update(model, game_line(world, text, streams));
}

/// The rows of the pane of `name` by [`block_rows`], with no title row.
fn rows_of(model: &mut Client, name: &str) -> Vec<String> {
    let title = format!("[{name}]");
    block_rows(model, name)
        .into_iter()
        .filter(|row| !row.starts_with(&title))
        .collect()
}

fn count(rows: &[String], check: impl Fn(&str) -> bool) -> usize {
    rows.iter().filter(|row| check(row)).count()
}

fn notices(rows: &[String]) -> usize {
    count(rows, support::is_notice)
}

fn focus_next(model: &mut Client) {
    press(model, KeyCode::Right, Modifiers::ALT);
}

const CHAT_OF_ALL: &[&str] = &[
    "output",
    "editor below main",
    "output as chat right of main",
    "[outputs.chat]",
    "worlds = [\"*\"]",
];

const NOTICES_OF_ALL: &[&str] = &[
    "output",
    "editor below main",
    "output as notices right of main",
    "[outputs.main]",
    r#"show = ["main"]"#,
    "[outputs.notices]",
    "worlds = [\"*\"]",
];

const NOTICES_BESIDE: &[&str] = &[
    "output",
    "editor below main",
    "output as notices right of main",
    "[outputs.main]",
    r#"show = ["main"]"#,
];

#[test]
fn a_line_goes_to_each_matching_output() {
    let mut model = model();
    with_layouts(
        &mut model,
        &[
            "output",
            "editor below main",
            "output as comms right of main",
            "output as log below comms",
            "[outputs.comms]",
            r#"show = ["chan-*", "pages"]"#,
            "[outputs.log]",
            r#"show = ["pages"]"#,
        ],
        &[],
    );
    send_line(&mut model, "alpha/aria", "Bob pages: hi", &["pages"]);
    let shown =
        |model: &mut Client, name| count(&rows_of(model, name), |row| row == "Bob pages: hi");
    assert_eq!(
        (
            shown(&mut model, "comms"),
            shown(&mut model, "log"),
            shown(&mut model, "main")
        ),
        (1, 1, 0)
    );
}

#[test]
fn a_line_shows_once_in_one_output() {
    let mut model = model();
    with_layouts(
        &mut model,
        &[
            "output",
            "editor below main",
            "[outputs.main]",
            r#"show = ["main", "notices", "pages"]"#,
        ],
        &[],
    );
    send_line(
        &mut model,
        "alpha/aria",
        "Bob pages: hi",
        &["pages", "main"],
    );
    let rows = rows_of(&mut model, "main");
    assert_eq!(count(&rows, |row| row == "Bob pages: hi"), 1, "{rows:?}");
}

#[test]
fn two_outputs_show_main() {
    let mut model = model();
    with_layouts(
        &mut model,
        &[
            "output",
            "editor below main",
            "output as log right of main",
            "[outputs.log]",
            r#"show = ["main"]"#,
        ],
        &[],
    );
    send_line(&mut model, "alpha/aria", "A bell rings.", &["main"]);
    let shown =
        |model: &mut Client, name| count(&rows_of(model, name), |row| row == "A bell rings.");
    assert_eq!(
        (shown(&mut model, "main"), shown(&mut model, "log")),
        (1, 1)
    );
}

#[test]
fn a_stream_with_no_output_gives_one_notice() {
    let mut model = model();
    send_line(&mut model, "alpha/aria", "[Public] one", &["chan-public"]);
    send_line(&mut model, "alpha/aria", "[Public] two", &["chan-public"]);
    support::dismiss(&mut model);
    let rows = rows_of(&mut model, "main");
    let named = count(&rows, |row| {
        support::is_warning(row) && row.contains("chan-public") && row.contains("alpha/aria")
    });
    assert_eq!(
        (
            named,
            notices(&rows),
            count(&rows, |row| row.starts_with("[Public]"))
        ),
        (1, 1, 0),
        "{rows:?}"
    );
}

#[test]
fn a_line_that_one_output_shows_gives_no_notice() {
    let mut model = model();
    send_line(
        &mut model,
        "alpha/aria",
        "Bob pages: hi",
        &["pages", "main"],
    );
    support::dismiss(&mut model);
    let rows = rows_of(&mut model, "main");
    assert_eq!(
        (
            count(&rows, |row| row == "Bob pages: hi"),
            count(&rows, |row| support::is_warning(row)
                && row.contains("pages"))
        ),
        (1, 0),
        "{rows:?}"
    );
}

#[test]
fn a_stream_alone_after_a_line_that_showed() {
    let mut model = model();
    send_line(
        &mut model,
        "alpha/aria",
        "Bob pages: hi",
        &["pages", "main"],
    );
    send_line(&mut model, "alpha/aria", "Ann pages: yo", &["pages"]);
    support::dismiss(&mut model);
    let rows = rows_of(&mut model, "main");
    assert_eq!(
        count(&rows, |row| support::is_warning(row)
            && row.contains("pages")
            && row.contains("alpha/aria")),
        1,
        "{rows:?}"
    );
}

#[test]
fn an_event_with_no_streams_goes_to_main() {
    let mut model = model();
    send_line(&mut model, "alpha/aria", "A bell rings.", &[]);
    let rows = rows_of(&mut model, "main");
    assert_eq!(count(&rows, |row| row == "A bell rings."), 1, "{rows:?}");
}

#[test]
fn a_refused_line_notice_belongs_to_its_world() {
    let mut model = model();
    with_layouts(&mut model, NOTICES_BESIDE, &[]);
    support::refuse_a_line(&mut model, "beta/bryn", "down");
    let before = notices(&rows_of(&mut model, "notices"));
    focus_next(&mut model);
    let after = rows_of(&mut model, "notices");
    assert_eq!(
        (before, after.last().map(String::as_str)),
        (0, Some("🔶 down")),
        "{after:?}"
    );
}

#[test]
fn a_refused_line_notice_comes_back_after_a_reset() {
    let mut model = model();
    update(&mut model, reset());
    with_layouts(&mut model, NOTICES_BESIDE, &[]);
    support::refuse_a_line(&mut model, "alpha/aria", "down");
    update(&mut model, reset());
    let rows = rows_of(&mut model, "notices");
    assert_eq!(count(&rows, |row| row == "🔶 down"), 1, "{rows:?}");
}

#[test]
fn a_kept_notice_of_all_the_worlds_comes_back_once_after_a_reset() {
    let mut model = model();
    update(&mut model, reset());
    with_layouts(&mut model, NOTICES_OF_ALL, &[]);
    support::refuse_a_line(&mut model, "alpha/aria", "down");
    update(&mut model, reset());
    let rows = rows_of(&mut model, "notices");
    assert_eq!(count(&rows, |row| row.ends_with("🔶 down")), 1, "{rows:?}");
}

#[test]
fn a_notice_of_no_world_has_the_owner_client() {
    let mut model = support::clocked(Client::new([]));
    with_layouts(&mut model, NOTICES_OF_ALL, &[]);
    run_command(&mut model, "hi");
    let rows = rows_of(&mut model, "notices");
    assert_eq!(
        count(&rows, |row| row
            .strip_prefix("client: ")
            .is_some_and(support::is_warning)),
        1,
        "{rows:?}"
    );
}

#[test]
fn a_kept_notice_keeps_its_owner() {
    let mut model = model();
    update(&mut model, reset());
    kept_notice(&mut model, "nowhere/nobody");
    support::dismiss(&mut model);
    focus_next(&mut model);
    update(&mut model, reset());
    let of_beta = notices(&rows_of(&mut model, "main"));
    focus_next(&mut model);
    let of_alpha = rows_of(&mut model, "main");
    assert_eq!(
        (
            of_beta,
            count(&of_alpha, |row| row.contains("nowhere/nobody"))
        ),
        (0, 1),
        "{of_alpha:?}"
    );
}

/// The layout `lines` in use, and a prompt `HP 10>` of `alpha/aria` in the stream `main`.
fn prompt_in(lines: &[&str]) -> Client {
    let mut model = model();
    with_layouts(&mut model, lines, &[]);
    update(
        &mut model,
        Msg::Client(ClientEvent::Event(Event {
            world: "alpha/aria".to_owned(),
            kind: EventKind::EVENT_KIND_PROMPT.into(),
            source: Source::SOURCE_GAME.into(),
            text: "HP 10>".to_owned(),
            streams: texts(&["main"]),
            ..Default::default()
        })),
    );
    model
}

#[test]
fn a_prompt_goes_to_each_output_that_shows_its_stream() {
    let mut model = prompt_in(&[
        "output",
        "editor below main",
        "output as log right of main",
        "output as chat below log",
        "[outputs.log]",
        r#"show = ["main"]"#,
        "[outputs.chat]",
        r#"show = ["chan-*"]"#,
    ]);
    let shown = |model: &mut Client, name| count(&rows_of(model, name), |row| row == "HP 10>");
    assert_eq!(
        (
            shown(&mut model, "main"),
            shown(&mut model, "log"),
            shown(&mut model, "chat")
        ),
        (1, 1, 0)
    );
}

#[test]
fn an_output_of_all_the_worlds_shows_no_prompt() {
    let mut model = prompt_in(&[
        "output",
        "editor below main",
        "output as log right of main",
        "[outputs.log]",
        r#"show = ["main"]"#,
        "worlds = [\"*\"]",
    ]);
    let rows = rows_of(&mut model, "log");
    assert_eq!(count(&rows, |row| row.contains("HP 10>")), 0, "{rows:?}");
}

#[test]
fn an_output_of_one_world_shows_no_prompt() {
    let mut model = prompt_in(&[
        "output",
        "editor below main",
        "output as log right of main",
        "[outputs.log]",
        r#"show = ["main"]"#,
        r#"worlds = ["alpha/aria"]"#,
    ]);
    let log = rows_of(&mut model, "log");
    let main = rows_of(&mut model, "main");
    assert_eq!(
        (
            count(&log, |row| row.contains("HP 10>")),
            count(&main, |row| row.contains("HP 10>")),
        ),
        (0, 1),
        "{log:?} {main:?}"
    );
}

#[test]
fn a_pane_of_all_the_worlds_is_shared() {
    let mut model = model();
    with_layouts(&mut model, CHAT_OF_ALL, &[]);
    send_line(&mut model, "alpha/aria", "one", &["chat"]);
    send_line(&mut model, "beta/bryn", "two", &["chat"]);
    assert_eq!(
        rows_of(&mut model, "chat"),
        ["alpha/aria: one", "beta/bryn: two"]
    );
}

#[test]
fn a_pane_of_all_the_worlds_stays_at_a_focus_change() {
    let mut model = model();
    with_layouts(&mut model, CHAT_OF_ALL, &[]);
    send_line(&mut model, "alpha/aria", "one", &["chat"]);
    focus_next(&mut model);
    assert_eq!(rows_of(&mut model, "chat"), ["alpha/aria: one"]);
}

#[test]
fn a_place_command_with_the_scope() {
    let mut model = model();
    run_command(&mut model, "/block-place output as notices right of main");
    run_command(&mut model, "/output-set notices worlds all");
    run_command(&mut model, "/world-switch nowhere/nobody");
    let rows = rows_of(&mut model, "notices");
    let text: String = rows.concat().split_whitespace().collect();
    assert!(
        rows.iter().any(|row| row
            .strip_prefix("alpha/aria: ")
            .is_some_and(support::is_warning))
            && text.contains("nowhere/nobody"),
        "{rows:?}"
    );
}

#[test]
fn the_current_world_in_an_output_command() {
    let mut model = model();
    run_command(&mut model, "/block-place output as notices right of main");
    run_command(&mut model, "/output-set notices worlds all");
    run_command(&mut model, "/output-set notices worlds focus");
    run_command(&mut model, "/output-set notices worlds current");
    run_command(&mut model, "/world-switch nowhere/nobody");
    let rows = rows_of(&mut model, "notices");
    assert!(
        notices_of(&model, "worlds focus: focus: a world pattern") == 1
            && rows.iter().any(|row| row.contains("nowhere/nobody"))
            && !rows.iter().any(|row| row.starts_with("alpha/aria: ")),
        "{rows:?} {:?}",
        model.notices()
    );
}

#[test]
fn a_notice_in_a_pane_of_all_the_worlds_has_its_world() {
    let mut model = model();
    with_layouts(&mut model, NOTICES_OF_ALL, &[]);
    run_command(&mut model, "/world-switch nowhere/nobody");
    let rows = rows_of(&mut model, "notices");
    assert_eq!(
        count(&rows, |row| row
            .strip_prefix("alpha/aria: ")
            .is_some_and(support::is_warning)),
        1,
        "{rows:?}"
    );
}

#[test]
fn a_focus_change_replays_no_notice() {
    let mut model = model();
    kept_notice(&mut model, "down");
    support::dismiss(&mut model);
    focus_next(&mut model);
    let of_beta = notices(&rows_of(&mut model, "main"));
    focus_next(&mut model);
    let of_alpha = notices(&rows_of(&mut model, "main"));
    assert_eq!((of_beta, of_alpha), (0, 1));
}

/// A model before its first list of the worlds, with the width notice of no world.
fn starting_with_a_notice() -> Client {
    let mut model = support::clocked(Client::starting());
    probe(&mut model, &incomplete());
    model
}

fn list(model: &mut Client) {
    let worlds = ["alpha/aria", "beta/bryn"].map(world_of);
    update(model, Msg::Listed(Ok(worlds.to_vec())));
    assert_eq!(model.focused(), Some("alpha/aria"));
}

#[test]
fn the_first_focus_carries_the_notices_of_no_world() {
    let mut model = starting_with_a_notice();
    list(&mut model);
    support::dismiss(&mut model);
    focus_next(&mut model);
    let of_beta = notices(&rows_of(&mut model, "main"));
    focus_next(&mut model);
    let of_alpha = rows_of(&mut model, "main");
    assert_eq!(
        (of_beta, count(&of_alpha, |row| row == WIDTH_NOTICE)),
        (0, 1),
        "{of_alpha:?}"
    );
}

#[test]
fn a_replay_skips_a_pane_that_holds_the_notice() {
    let mut model = support::clocked(Client::starting());
    with_layouts(&mut model, NOTICES_OF_ALL, &[]);
    probe(&mut model, &incomplete());
    list(&mut model);
    let rows = rows_of(&mut model, "notices");
    assert_eq!(
        count(&rows, |row| row.contains("🔶 the terminal gave no")),
        1,
        "{rows:?}"
    );
}

#[test]
fn the_first_focus_fills_a_shared_pane_that_lacks_the_notice() {
    let mut model = support::clocked(Client::starting());
    with_layouts(
        &mut model,
        &["output", "editor below main"],
        &[("alpha/aria", NOTICES_OF_ALL)],
    );
    probe(&mut model, &incomplete());
    list(&mut model);
    let rows = rows_of(&mut model, "notices");
    assert_eq!(
        (
            count(&rows, |row| row
                .starts_with("alpha/aria: 🔶 the terminal gave no")),
            count(&rows, |row| row
                .split_once(": ")
                .is_some_and(|(_, rest)| support::is_warning(rest)))
        ),
        (1, 1),
        "{rows:?}"
    );
}

#[test]
fn a_reset_clears_the_panes_of_all_the_worlds() {
    let mut model = model();
    with_layouts(&mut model, CHAT_OF_ALL, &[]);
    send_line(&mut model, "alpha/aria", "one", &["chat"]);
    update(&mut model, reset());
    assert_eq!(rows_of(&mut model, "chat"), [] as [String; 0]);
}

/// The rows of the hint of no worlds in 80 columns.
const HINT_ROWS: usize = 4;

#[test]
fn a_reset_keeps_the_pane_of_no_world() {
    let mut model = support::clocked(Client::new([]));
    run_command(&mut model, "hi");
    let before = rows_of(&mut model, "main");
    update(&mut model, reset());
    // The hint of no worlds takes the first rows, and the line of the command is below it.
    assert_eq!(
        (rows_of(&mut model, "main"), before.len()),
        (before, HINT_ROWS + 1)
    );
}

#[test]
fn a_reset_shows_a_notice_of_no_world_once() {
    let mut model = support::clocked(Client::new([]));
    probe(&mut model, &incomplete());
    update(&mut model, reset());
    update(&mut model, reset());
    support::dismiss(&mut model);
    let rows = rows_of(&mut model, "main");
    assert_eq!(count(&rows, |row| row == WIDTH_NOTICE), 1, "{rows:?}");
}

#[test]
fn a_reset_replays_a_notice_by_the_layout_of_its_owner() {
    let mut model = model();
    with_layouts(
        &mut model,
        &["output", "editor below main"],
        &[("alpha/aria", NOTICES_BESIDE)],
    );
    kept_notice(&mut model, "nowhere/nobody");
    update(&mut model, reset());
    support::dismiss(&mut model);
    assert_eq!(
        (
            notices(&rows_of(&mut model, "notices")),
            notices(&rows_of(&mut model, "main"))
        ),
        (1, 0)
    );
}

#[test]
fn a_reset_puts_each_kept_notice_back_once() {
    let mut model = model();
    kept_notice(&mut model, "nowhere/nobody");
    kept_notice(&mut model, "nowhere/else");
    update(&mut model, reset());
    update(&mut model, reset());
    support::dismiss(&mut model);
    let rows = rows_of(&mut model, "main");
    assert_eq!(
        (
            count(&rows, |row| row.contains("nowhere/nobody")),
            count(&rows, |row| row.contains("nowhere/else"))
        ),
        (1, 1),
        "{rows:?}"
    );
}

#[test]
fn the_focused_pane_is_main_of_the_world_in_focus() {
    let mut model = model();
    let of_alpha = model.focused_pane();
    focus_next(&mut model);
    assert_eq!(
        (
            Some(of_alpha) != model.pane_of_block(&block("main")),
            Some(model.focused_pane()) == model.pane_of_block(&block("main"))
        ),
        (true, true)
    );
}

#[test]
fn a_world_with_another_layout_keeps_its_line() {
    let mut model = model();
    with_layouts(
        &mut model,
        &["output", "editor below main"],
        &[("alpha/aria", CHAT_OF_ALL)],
    );
    focus_next(&mut model);
    send_line(&mut model, "alpha/aria", "one", &["chat"]);
    focus_next(&mut model);
    assert_eq!(rows_of(&mut model, "chat"), ["alpha/aria: one"]);
}

#[test]
fn the_hint_of_a_stream_with_no_output_comes_back_after_a_reset() {
    let mut model = model();
    send_line(&mut model, "alpha/aria", "[Public] one", &["chan-public"]);
    update(&mut model, reset());
    send_line(&mut model, "alpha/aria", "[Public] one", &["chan-public"]);
    // The alert bar shows the hint too, so the dismiss leaves the line of the pane alone.
    support::dismiss(&mut model);
    let rows = rows_of(&mut model, "main");
    assert_eq!(
        count(&rows, |row| row.contains("chan-public")),
        1,
        "{rows:?}"
    );
}

#[test]
fn the_hint_of_a_stream_with_no_output_goes_to_the_world_of_the_line() {
    let mut model = model();
    send_line(&mut model, "beta/bryn", "[Public] one", &["chan-public"]);
    support::dismiss(&mut model);
    let before = count(&rows_of(&mut model, "main"), |row| {
        row.contains("chan-public")
    });
    focus_next(&mut model);
    support::dismiss(&mut model);
    let rows = rows_of(&mut model, "main");
    assert_eq!(
        (before, count(&rows, |row| row.contains("chan-public"))),
        (0, 1),
        "{rows:?}"
    );
}

/// The rows of the pane of `main`, with no whitespace, in one string.
fn packed_main(model: &mut Client) -> String {
    rows_of(model, "main").concat().split_whitespace().collect()
}

/// Whether the last hint in the pane of `main` names the stream `stream`.
fn last_hint_names(model: &mut Client, stream: &str) -> bool {
    let packed = packed_main(model);
    let start = packed.rfind("🔶nooutput").expect("a hint");
    packed[start..].contains(&format!("thestream{stream},"))
}

#[test]
fn the_oldest_stream_with_no_output_gives_its_hint_again() {
    let mut model = model();
    for number in 0..=256 {
        send_line(
            &mut model,
            "alpha/aria",
            "a line",
            &[&format!("chan-{number}")],
        );
    }
    // The pair of chan-1 is still in the memory, and the pair of chan-0 is not.
    send_line(&mut model, "alpha/aria", "a line", &["chan-1"]);
    let kept = last_hint_names(&mut model, "chan-256");
    send_line(&mut model, "alpha/aria", "a line", &["chan-0"]);
    assert_eq!((kept, last_hint_names(&mut model, "chan-0")), (true, true));
}

// The quiet streams.

/// The echo of `text`: a player event of `world`, in the stream `main` of the server.
fn send_echo(model: &mut Client, world: &str, text: &str) {
    update(
        model,
        Msg::Client(ClientEvent::Event(Event {
            world: world.to_owned(),
            kind: EventKind::EVENT_KIND_INPUT.into(),
            source: Source::SOURCE_PLAYER.into(),
            text: text.to_owned(),
            streams: vec!["main".to_owned()],
            ..Default::default()
        })),
    );
}

/// How many notices in the pane of `main` say that no output of `world` shows `stream`.
fn hints_of(model: &mut Client, world: &str, stream: &str) -> usize {
    packed_main(model)
        .matches(&format!("{world}showsthestream{stream},"))
        .count()
}

/// The rows of the whole screen, in one string.
fn whole_screen(model: &mut Client) -> String {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| view(model, frame)).unwrap();
    let buffer = terminal.backend().buffer();
    (0..24)
        .map(|y| support::text_row(model, buffer, y, 0..80))
        .collect::<Vec<_>>()
        .join("\n")
}

const QUIET_CHANNELS: &[&str] = &[
    "output",
    "editor below main",
    r#"quiet = ["sent", "chan-*"]"#,
];

#[test]
fn a_quiet_stream_by_a_glob() {
    let mut model = model();
    with_layouts(&mut model, QUIET_CHANNELS, &[]);
    send_echo(&mut model, "alpha/aria", "[Public] one");
    send_line(
        &mut model,
        "alpha/aria",
        "You say, \"[Public] one\"",
        &["chan-public"],
    );
    let screen = whole_screen(&mut model);
    assert!(
        !screen.contains("chan-public") && !screen.contains("sent"),
        "{screen}"
    );
}

#[test]
fn an_exclusion_keeps_the_notice() {
    let mut model = model();
    with_layouts(
        &mut model,
        &[
            "output",
            "editor below main",
            r#"quiet = ["sent", "chan-public"]"#,
        ],
        &[],
    );
    send_line(&mut model, "alpha/aria", "[Public] one", &["chan-public"]);
    send_line(&mut model, "alpha/aria", "[Ooc] two", &["chan-ooc"]);
    support::dismiss(&mut model);
    assert_eq!(
        (
            hints_of(&mut model, "alpha/aria", "chan-ooc"),
            hints_of(&mut model, "alpha/aria", "chan-public")
        ),
        (1, 0)
    );
}

#[test]
fn the_echo_with_no_quiet_line() {
    let mut model = model();
    with_layouts(&mut model, &["output", "editor below main"], &[]);
    send_echo(&mut model, "alpha/aria", "one");
    send_echo(&mut model, "alpha/aria", "two");
    support::dismiss(&mut model);
    assert_eq!(hints_of(&mut model, "alpha/aria", "sent"), 1);
}

#[test]
fn a_hidden_echo_gives_no_notice() {
    let mut model = model();
    let mut config = layouts(&["output", "editor below main"], &[]);
    "hide".clone_into(&mut config.echo);
    model.apply_config(config);
    send_echo(&mut model, "alpha/aria", "hello");
    send_line(&mut model, "alpha/aria", "You say, \"hello\"", &["main"]);
    let screen = whole_screen(&mut model);
    assert!(
        screen.contains("You say, \"hello\"") && !screen.contains("sent"),
        "{screen}"
    );
}

#[test]
fn a_quiet_stream_does_not_fill_the_memory_of_the_notices() {
    let mut model = model();
    with_layouts(&mut model, QUIET_CHANNELS, &[]);
    send_line(&mut model, "alpha/aria", "a line", &["other"]);
    for number in 0..300 {
        send_line(
            &mut model,
            "alpha/aria",
            "a line",
            &[&format!("chan-{number}")],
        );
    }
    send_line(&mut model, "alpha/aria", "a line", &["other"]);
    support::dismiss(&mut model);
    assert_eq!(hints_of(&mut model, "alpha/aria", "other"), 1);
}

#[test]
fn the_quiet_streams_of_the_layout_of_the_world_of_the_line() {
    let mut model = model();
    with_layouts(
        &mut model,
        DEFAULT,
        &[("beta/bryn", &["output", "editor below main"])],
    );
    send_echo(&mut model, "beta/bryn", "one");
    send_echo(&mut model, "alpha/aria", "two");
    support::dismiss(&mut model);
    let aria = packed_main(&mut model);
    focus_next(&mut model);
    support::dismiss(&mut model);
    assert_eq!(
        (
            aria.contains("sent"),
            hints_of(&mut model, "beta/bryn", "sent")
        ),
        (false, 1)
    );
}

// The levels and the kinds of the lines of the client.

/// The text and the style of each cell of the first row of the screen of `model` that starts
/// with `start`. A wide grapheme counts as one cell.
fn line_starting(model: &mut Client, start: &str) -> Option<(String, Vec<ratatui::style::Style>)> {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| view(model, frame)).unwrap();
    let buffer = terminal.backend().buffer();
    (0..24).find_map(|y| {
        let row = support::text_row(model, buffer, y, 0..80);
        row.starts_with(start).then(|| {
            let mut styles = Vec::new();
            let mut x = u16::from(support::status_columns(model, buffer, y).contains(&0));
            while x < 80 && styles.len() < row.chars().count() {
                let cell = &buffer[(x, y)];
                styles.push(cell.style());
                x += u16::try_from(unicode_width::UnicodeWidthStr::width(cell.symbol()).max(1))
                    .unwrap_or(1);
            }
            (row, styles)
        })
    })
}

/// Whether the screen of `model` shows a row that starts with `start` and holds `text`.
fn shows(model: &mut Client, start: &str, text: &str) -> bool {
    line_starting(model, start).is_some_and(|(row, _)| row.contains(text))
}

#[test]
fn the_leader_and_the_style_of_a_warning() {
    let mut model = model();
    run_command(&mut model, "/nosuch");
    // The alert bar shows the same text, so the check reads the line after a dismiss.
    support::dismiss(&mut model);
    let (row, styles) = line_starting(&mut model, support::WARNING).expect("a warning line");
    assert!(
        row.contains("unknown command")
            && styles[0]
                .fg
                .is_some_and(|fg| fg != ratatui::style::Color::Reset)
            && styles.iter().all(|style| style.fg == styles[0].fg),
        "{row}: {styles:?}"
    );
}

#[test]
fn a_bad_command_is_a_warning() {
    let mut model = model();
    run_command(&mut model, "/nosuch");
    assert!(shows(&mut model, support::WARNING, "unknown command"));
}

#[test]
fn a_system_line() {
    let mut model = model();
    update(
        &mut model,
        Msg::Client(ClientEvent::Event(Event {
            world: "alpha/aria".to_owned(),
            kind: EventKind::EVENT_KIND_LOGIN.into(),
            source: Source::SOURCE_CREDENTIAL.into(),
            text: "connect aria ****".to_owned(),
            ..Default::default()
        })),
    );
    assert!(line_starting(&mut model, &support::system("connect aria ****")).is_some());
}

/// Deletes each char of the editor.
fn clear_input(model: &mut Client) {
    for _ in 0..model.input().chars().count() {
        press(model, KeyCode::Backspace, Modifiers::NONE);
    }
}

#[test]
fn an_empty_leader() {
    let mut reply = reply("h1", "r1", &[]);
    reply
        .theme
        .insert("notice-warning.leader".to_owned(), "\"\"".to_owned());
    let mut model = configured(reply);
    run_command(&mut model, "/nosuch");
    // The alert bar shows the same line, so the check reads the pane after a dismiss.
    support::dismiss(&mut model);
    assert!(line_starting(&mut model, "unknown command").is_some());
}

#[test]
fn a_reply_leader_with_a_control_character() {
    let mut model = configured(reply("h1", "r1", &[]));
    let good = model.theme().clone();
    let mut bad = reply("h2", "r2", &[]);
    bad.theme
        .insert("notice-warning.leader".to_owned(), "\"\\u001b\"".to_owned());
    new_config(&mut model, bad);
    assert_eq!(
        (
            model.theme() == &good,
            notices_of(&model, "theme.notice-warning.leader")
        ),
        (true, 1)
    );
}

#[test]
fn no_mark() {
    let mut model = model();
    with_layouts(&mut model, NOTICES_OF_ALL, &[]);
    run_command(&mut model, "/nosuch");
    support::dismiss(&mut model);
    clear_input(&mut model);
    run_command(&mut model, "/layout-list");
    update(
        &mut model,
        Msg::Layouts {
            next: None,
            names: Ok(vec!["default".to_owned()]),
        },
    );
    update(
        &mut model,
        Msg::Client(ClientEvent::Event(Event {
            world: "alpha/aria".to_owned(),
            kind: EventKind::EVENT_KIND_LOGIN.into(),
            source: Source::SOURCE_CREDENTIAL.into(),
            text: "connect aria ****".to_owned(),
            ..Default::default()
        })),
    );
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| view(&mut model, frame)).unwrap();
    let rows: Vec<String> = (0..24)
        .map(|y| support::row_of(terminal.backend().buffer(), y, 0..80))
        .collect();
    let holds = |text: &str| rows.iter().any(|row| row.contains(text));
    assert!(
        holds("unknown command")
            && holds("layouts: default")
            && holds("connect aria ****")
            && !holds("-- "),
        "{rows:#?}"
    );
}

#[test]
fn a_failed_list_is_an_error() {
    let mut model = support::clocked(Client::starting());
    update(&mut model, Msg::Listed(Err("boom".to_owned())));
    assert!(shows(&mut model, support::ERROR, "boom"));
}

#[test]
fn a_bad_layer_is_a_warning() {
    let model = &mut configured(reply(
        "h1",
        "r1",
        &["clients/devices/laptop.toml: echo is no string"],
    ));
    assert!(shows(
        model,
        support::WARNING,
        "clients/devices/laptop.toml"
    ));
}

#[test]
fn the_list_of_the_layouts() {
    let mut model = model();
    update(
        &mut model,
        Msg::Layouts {
            next: None,
            names: Ok(vec!["default".to_owned()]),
        },
    );
    assert!(shows(&mut model, support::INFO, "layouts: default"));
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| view(&mut model, frame)).unwrap();
    let statusline = support::row_of(terminal.backend().buffer(), 23, 0..80);
    assert!(
        statusline.starts_with("alpha/aria") && !statusline.contains("layouts:"),
        "{statusline}"
    );
}

// A Reset and the places of the notices.

#[test]
fn a_reset_after_a_dismiss() {
    let mut model = model();
    // The first Reset clears no pane.
    update(&mut model, reset());
    support::refuse_a_line(&mut model, "alpha/aria", "down");
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    update(&mut model, reset());
    let rows = rows_of(&mut model, "main");
    assert_eq!(
        (
            count(&rows, |row| row == support::warning("down")),
            model.shows_an_alert()
        ),
        (1, false),
        "{rows:?}"
    );
}

#[test]
fn a_reset_while_lines_wait() {
    let mut model = model();
    support::type_lines(&mut model, &["one", "two", "three"]);
    press(&mut model, KeyCode::Enter, Modifiers::ALT);
    update(&mut model, reset());
    let top = block_rows(&mut model, "main").remove(0);
    assert!(
        model.shows_an_alert()
            && top.starts_with(support::ERROR)
            && top.contains("2 lines that waited"),
        "{top}"
    );
}

#[test]
fn a_reset_shows_no_alert() {
    let mut model = model();
    update(&mut model, reset());
    support::refuse_a_line(&mut model, "alpha/aria", "down");
    update(&mut model, Msg::Tick(10_000));
    let before = model.shows_an_alert();
    update(&mut model, reset());
    assert_eq!((before, model.shows_an_alert()), (false, false));
}

#[test]
fn the_notice_comes_back_after_256_newer_pairs() {
    let mut model = model();
    // The lines of the streams with no output do not show, so the end of main is the newest
    // warning. A warning wraps, so the rows join first.
    let last = |model: &mut Client| {
        support::dismiss(model);
        let text = rows_of(model, "main").join(" ");
        text.rsplit(support::WARNING)
            .next()
            .unwrap_or_default()
            .to_owned()
    };
    send_line(&mut model, "alpha/aria", "[Public] one", &["chan-public"]);
    for n in 0..mu_model::NO_OUTPUT_MAX - 1 {
        send_line(&mut model, "alpha/aria", "x", &[&format!("chan-{n}")]);
    }
    send_line(&mut model, "alpha/aria", "[Public] two", &["chan-public"]);
    let after_255 = last(&mut model);
    send_line(&mut model, "alpha/aria", "x", &["chan-last"]);
    send_line(&mut model, "alpha/aria", "[Public] three", &["chan-public"]);
    let after_256 = last(&mut model);
    assert!(after_255.contains("chan-254"), "{after_255}");
    assert!(after_256.contains("chan-public"), "{after_256}");
}

#[test]
fn a_warning_of_the_first_configuration_shows() {
    let now = 1_800_000_000_000;
    let mut model = start(
        "laptop",
        reply(
            "h1",
            "r1",
            &["clients/devices/laptop.toml: echo is no string"],
        ),
        now,
    );
    support::step(&mut model, &|| now + 1, Msg::Clock(now + 1));
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| view(&mut model, frame)).unwrap();
    let buffer = terminal.backend().buffer();
    let alert = (0..24).find(|&y| {
        buffer[(0, y)]
            .modifier
            .contains(ratatui::style::Modifier::REVERSED)
    });
    let row = alert.map(|y| support::row_of(buffer, y, 0..80));
    assert!(
        row.as_deref()
            .is_some_and(|row| row.starts_with(support::WARNING)
                && row.contains("clients/devices/laptop.toml")),
        "{row:?}"
    );
}

#[test]
fn a_failed_control_comes_back_after_a_reset() {
    let mut model = model();
    update(&mut model, reset());
    update(
        &mut model,
        Msg::Control {
            world: "alpha/aria".to_owned(),
            result: Err(ControlError::Failed("boom".to_owned())),
        },
    );
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    update(&mut model, reset());
    let rows = rows_of(&mut model, "main");
    assert_eq!(
        count(&rows, |row| row == support::error("alpha/aria: boom")),
        1,
        "{rows:?}"
    );
}

// The modal: its key context, the mouse, and the entry view of the help and the palette.

use mu_tui::entry_view::{Layout as ViewLayout, Row};

/// Draws `model` on a screen of `width` by `height`, so the model knows the size of the screen.
fn draw_at(model: &mut Client, width: u16, height: u16) -> ratatui::buffer::Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| view(model, frame)).unwrap();
    terminal.backend().buffer().clone()
}

/// The entry view of the open modal.
fn entry_view(model: &Client) -> &mu_tui::entry_view::EntryView {
    model
        .modal()
        .expect("a modal")
        .view()
        .expect("the entry view")
}

/// Presses F1 and checks that the view opens in the help layout.
fn open_help(model: &mut Client) {
    assert_eq!(press(model, KeyCode::Function(1), Modifiers::NONE), []);
    assert_eq!(
        model
            .modal()
            .map(|open| open.view().expect("the entry view").layout()),
        Some(ViewLayout::Help)
    );
}

/// Presses Ctrl+Shift+P.
fn ctrl_shift_p(model: &mut Client) -> Vec<Effect> {
    press(
        model,
        KeyCode::Char('p'),
        Modifiers::CONTROL.union(Modifiers::SHIFT),
    )
}

/// Presses Ctrl+Shift+P and checks that the view opens in the palette layout.
fn open_palette(model: &mut Client) {
    assert_eq!(ctrl_shift_p(model), []);
    assert_eq!(
        model
            .modal()
            .map(|open| open.view().expect("the entry view").layout()),
        Some(ViewLayout::Palette)
    );
}

/// The view in the help layout, open on a screen of `width` by `height` that the model drew.
fn help_at(width: u16, height: u16) -> Client {
    let mut model = model();
    draw_at(&mut model, width, height);
    open_help(&mut model);
    draw_at(&mut model, width, height);
    model
}

/// The offset of the open modal.
fn offset(model: &Client) -> usize {
    model.modal().expect("a modal").offset()
}

/// The title of the open modal, or `none`.
fn title(model: &Client) -> String {
    model
        .modal()
        .map_or_else(|| "none".to_owned(), |open| open.title().to_owned())
}

/// The text of the selected row.
fn selected(model: &Client) -> String {
    entry_view(model).selected_text().unwrap_or_default()
}

/// The text of each row of the list.
fn row_texts(model: &Client) -> Vec<String> {
    entry_view(model).texts()
}

/// The text of the first row of an entry or a value.
fn first_entry(model: &Client) -> String {
    let view = entry_view(model);
    view.rows()
        .iter()
        .zip(view.texts())
        .find(|(row, _)| matches!(row, Row::Entry { .. } | Row::Value { .. }))
        .map_or_else(String::new, |(_, text)| text)
}

/// The text of the filter row, as the view draws it on a screen of 80 by 24.
fn filter_row(model: &mut Client) -> String {
    let buffer = draw_at(model, 80, 24);
    let area = model.modal().expect("a modal").area(buffer.area);
    support::row_of(&buffer, area.y + 1, area.x + 2..area.right() - 2)
}

/// Presses Down until the selected row starts with `name` and a space, or is `name`.
fn select(model: &mut Client, name: &str) {
    for _ in 0..80 {
        let now = selected(model);
        if now.starts_with(&format!("{name} ")) || now == name {
            return;
        }
        press(model, KeyCode::Down, Modifiers::NONE);
    }
    panic!("no row of {name}");
}

/// Opens the palette, types `filter`, selects the row of `name` and presses Enter.
fn run_in_palette(model: &mut Client, filter: &str, name: &str) -> Vec<Effect> {
    open_palette(model);
    type_text(model, filter);
    select(model, name);
    press(model, KeyCode::Enter, Modifiers::NONE)
}

fn paste(model: &mut Client, text: &str) -> Vec<Effect> {
    update(model, Msg::Terminal(TermEvent::Paste(text.to_owned())))
}

fn mouse(model: &mut Client, kind: MouseEventKind, column: u16, row: u16) -> Vec<Effect> {
    let event = MouseEvent {
        kind,
        column,
        row,
        modifiers: Modifiers::NONE,
    };
    update(model, Msg::Terminal(TermEvent::Mouse(event)))
}

#[test]
fn typed_text_does_not_reach_the_editor() {
    let mut model = model();
    type_text(&mut model, "draft");
    open_help(&mut model);
    type_text(&mut model, "xyz");
    let mut effects = paste(&mut model, "pasted");
    effects.extend(press(&mut model, KeyCode::Enter, Modifiers::NONE));
    let open = model.modal().is_some();
    let filter = filter_row(&mut model);
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    assert_eq!(
        (open, effects, filter.as_str(), model.input().as_str()),
        (true, vec![], "> xyzpasted", "draft")
    );
}

#[test]
fn an_entry_of_the_panes_does_nothing() {
    let mut model = model();
    open_help(&mut model);
    press(&mut model, KeyCode::Right, Modifiers::ALT);
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    assert_eq!(
        (model.modal().is_none(), model.focused()),
        (true, Some("alpha/aria"))
    );
}

#[test]
fn a_modal_entry_is_no_command() {
    let (input, effects, notice) = command("/modal-run");
    assert!(
        input == "/modal-run" && effects.is_empty() && notice.contains("/modal-run"),
        "{notice}"
    );
}

#[test]
fn esc_closes_the_modal_and_keeps_the_alert_bar() {
    let mut model = model();
    update(
        &mut model,
        Msg::Control {
            world: "alpha/aria".to_owned(),
            result: Err(ControlError::Failed("boom".to_owned())),
        },
    );
    open_help(&mut model);
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    let first = (model.modal().is_none(), model.shows_an_alert());
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    assert_eq!((first, model.shows_an_alert()), ((true, true), false));
}

#[test]
fn esc_with_no_modal_still_dismisses_the_alert_bar() {
    let mut model = model();
    support::refuse_a_line(&mut model, "alpha/aria", "down");
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    assert!(!model.shows_an_alert());
}

/// One input to the client: a key with modifiers, or a paste.
#[derive(Clone, Debug)]
enum Input {
    Key(KeyCode, Modifiers),
    Paste(String),
}

fn any_code() -> impl Strategy<Value = KeyCode> {
    prop_oneof![
        proptest::char::any().prop_map(KeyCode::Char),
        (1u8..=12).prop_map(KeyCode::Function),
        proptest::sample::select(vec![
            KeyCode::Enter,
            KeyCode::Tab,
            KeyCode::BackTab,
            KeyCode::Backspace,
            KeyCode::Escape,
            KeyCode::Up,
            KeyCode::Down,
            KeyCode::Left,
            KeyCode::Right,
            KeyCode::Home,
            KeyCode::End,
            KeyCode::PageUp,
            KeyCode::PageDown,
            KeyCode::Insert,
            KeyCode::Delete,
        ]),
    ]
}

fn any_modifiers() -> impl Strategy<Value = Modifiers> {
    proptest::sample::subsequence(
        vec![
            Modifiers::SHIFT,
            Modifiers::CONTROL,
            Modifiers::ALT,
            Modifiers::SUPER,
        ],
        0..=4,
    )
    .prop_map(|held| held.into_iter().fold(Modifiers::NONE, Modifiers::union))
}

fn any_input() -> impl Strategy<Value = Input> {
    prop_oneof![
        4 => (any_code(), any_modifiers()).prop_map(|(code, held)| Input::Key(code, held)),
        1 => ".{0,12}".prop_map(Input::Paste),
    ]
}

/// Whether the modal context binds `code` with `held` to an entry that closes the modal before
/// it acts, or that leaves the client.
fn closes_or_quits(code: KeyCode, held: Modifiers) -> bool {
    let event = termina::event::KeyEvent::new(code, held);
    mu_tui::Keymap::modal().get(&event).is_some_and(|bound| {
        [
            "modal-run",
            "modal-close",
            "help-toggle",
            "commands-toggle",
            "client-quit",
        ]
        .contains(&bound.entry.entry().name)
    })
}

proptest! {
    #[test]
    fn no_input_reaches_a_pane_while_a_modal_is_open(
        inputs in proptest::collection::vec(any_input(), 1..24),
    ) {
        let mut model = model();
        type_text(&mut model, "draft");
        update(&mut model, Msg::Run { entry: mu_tui::EntryId::named("editor-send").unwrap(), arg: None });
        type_text(&mut model, "kept");
        draw_at(&mut model, 80, 24);
        open_help(&mut model);
        let before = (model.input(), model.focused().map(str::to_owned));
        for input in inputs {
            let effects = match input {
                Input::Key(code, held) => {
                    if closes_or_quits(code, held) {
                        continue;
                    }
                    press(&mut model, code, held)
                }
                Input::Paste(text) => paste(&mut model, &text),
            };
            prop_assert!(effects.is_empty(), "{:?}", effects);
            prop_assert!(model.modal().is_some());
            prop_assert_eq!(&(model.input(), model.focused().map(str::to_owned)), &before);
        }
        // The history of sends was not walked: Up after the close gives the last send.
        press(&mut model, KeyCode::Escape, Modifiers::NONE);
        prop_assert_eq!(model.input(), "kept");
        press(&mut model, KeyCode::Up, Modifiers::NONE);
        prop_assert_eq!(model.input(), "draft");
    }
}

#[test]
fn a_click_under_the_modal() {
    let mut model = timeless();
    model.apply_config(layout_config(
        &[
            "output",
            "editor below main",
            "editor as scratch right of editor",
        ],
        &[],
        &[],
        &[],
    ));
    draw_at(&mut model, 80, 24);
    let first = model.input_block();
    let (left, _, top, _) = support::rect_of(&model, "scratch");
    open_help(&mut model);
    draw_at(&mut model, 80, 24);
    let effects = mouse(
        &mut model,
        MouseEventKind::Down(MouseButton::Left),
        left - 1,
        top - 1,
    );
    let open = model.modal().is_some();
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    assert_eq!((effects, open, model.input_block()), (vec![], true, first));
}

#[test]
fn the_wheel_scrolls_the_modal() {
    let mut model = help_at(80, 24);
    mouse(&mut model, MouseEventKind::ScrollDown, 40, 12);
    assert!(
        selected(&model).starts_with("editor-send-lines "),
        "{}",
        selected(&model)
    );
}

#[test]
fn the_wheel_moves_the_selection() {
    let mut model = model();
    draw_at(&mut model, 80, 24);
    open_palette(&mut model);
    mouse(&mut model, MouseEventKind::ScrollDown, 40, 12);
    assert!(
        selected(&model).starts_with("editor-send-lines "),
        "{}",
        selected(&model)
    );
}

#[test]
fn page_down_in_the_help() {
    let mut model = help_at(80, 24);
    press(&mut model, KeyCode::PageDown, Modifiers::NONE);
    press(&mut model, KeyCode::PageDown, Modifiers::NONE);
    let buffer = draw_at(&mut model, 80, 24);
    let open = model.modal().unwrap();
    let area = open.area(buffer.area);
    let rows = open.rows_in_view(buffer.area);
    let at = open.view().expect("the entry view").selected().unwrap();
    let bottom = support::row_of(&buffer, area.bottom() - 1, area.x..area.right());
    assert!(
        offset(&model) > 0
            && (offset(&model)..offset(&model) + rows).contains(&at)
            && !bottom
                .rsplit('─')
                .next()
                .unwrap_or_default()
                .starts_with("1-"),
        "{bottom}"
    );
}

#[test]
fn down_moves_one_line() {
    let mut model = model();
    type_text(&mut model, "draft");
    update(
        &mut model,
        Msg::Run {
            entry: mu_tui::EntryId::named("editor-send").unwrap(),
            arg: None,
        },
    );
    type_text(&mut model, "kept");
    press(&mut model, KeyCode::Up, Modifiers::NONE);
    let walked = model.input();
    draw_at(&mut model, 80, 24);
    open_help(&mut model);
    draw_at(&mut model, 80, 24);
    press(&mut model, KeyCode::Down, Modifiers::NONE);
    let (moved, row) = (offset(&model), selected(&model));
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    assert!(
        walked == "draft"
            && moved == 0
            && row.starts_with("editor-send-lines ")
            && model.input() == "draft",
        "{row}"
    );
}

#[test]
fn down_moves_the_selection() {
    let mut model = model();
    type_text(&mut model, "kept");
    open_palette(&mut model);
    let first = selected(&model);
    press(&mut model, KeyCode::Down, Modifiers::NONE);
    let second = selected(&model);
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    assert!(
        first.starts_with("editor-send ")
            && second.starts_with("editor-send-lines ")
            && model.input() == "kept",
        "{first} / {second}"
    );
}

#[test]
fn down_skips_the_empty_row_and_the_heading() {
    let mut model = help_at(80, 200);
    let rows = entry_view(&model).rows().to_vec();
    let last_editor = rows
        .iter()
        .rposition(
            |row| matches!(row, Row::Entry { id, .. } if id.entry().group == mu_tui::Group::Editor),
        )
        .unwrap();
    let Row::Entry { id, .. } = &rows[last_editor] else {
        unreachable!()
    };
    select(&mut model, id.entry().name);
    press(&mut model, KeyCode::Down, Modifiers::NONE);
    let first_completion = mu_tui::ENTRIES
        .iter()
        .find(|entry| entry.group == mu_tui::Group::Completion)
        .unwrap()
        .name;
    assert!(
        selected(&model).starts_with(&format!("{first_completion} ")),
        "{}",
        selected(&model)
    );
}

#[test]
fn every_move_selects_an_entry() {
    let mut model = help_at(80, 24);
    for key in [
        KeyCode::Down,
        KeyCode::PageDown,
        KeyCode::Up,
        KeyCode::PageUp,
        KeyCode::End,
        KeyCode::Home,
    ] {
        for _ in 0..120 {
            press(&mut model, key, Modifiers::NONE);
            let view = entry_view(&model);
            let row = view.selected().and_then(|at| view.rows().get(at));
            assert!(matches!(row, Some(Row::Entry { .. })), "{key:?}: {row:?}");
        }
    }
}

#[test]
fn end_selects_the_last_entry() {
    let mut model = help_at(80, 24);
    press(&mut model, KeyCode::End, Modifiers::NONE);
    let buffer = draw_at(&mut model, 80, 24);
    let area = model.modal().unwrap().area(buffer.area);
    let last = mu_tui::ENTRIES.last().unwrap().name;
    let shown = (area.y + 2..area.bottom() - 1)
        .any(|y| support::row_of(&buffer, y, area.x + 2..area.right() - 2).starts_with(last));
    assert!(
        selected(&model).starts_with(last) && shown,
        "{}",
        selected(&model)
    );
}

#[test]
fn the_scroll_stops_at_the_end() {
    let mut model = help_at(80, 24);
    press(&mut model, KeyCode::End, Modifiers::NONE);
    press(&mut model, KeyCode::PageDown, Modifiers::NONE);
    let buffer = draw_at(&mut model, 80, 24);
    let area = model.modal().unwrap().area(buffer.area);
    let rows = model.modal().unwrap().rows_in_view(buffer.area);
    let count = entry_view(&model).rows().len();
    let last_row = support::row_of(
        &buffer,
        area.y + 1 + u16::try_from(rows).unwrap(),
        area.x + 2..area.right() - 2,
    );
    let bottom = support::row_of(&buffer, area.bottom() - 1, area.x..area.right());
    assert!(
        offset(&model) == count - rows
            && last_row.starts_with(mu_tui::ENTRIES.last().unwrap().name)
            && bottom.contains(&format!("/{count}")),
        "{last_row} / {bottom}"
    );
}

#[test]
fn up_at_the_first_entry() {
    let mut model = help_at(80, 24);
    let first = selected(&model);
    for code in [KeyCode::Up, KeyCode::PageUp, KeyCode::Home] {
        press(&mut model, code, Modifiers::NONE);
    }
    assert!(
        offset(&model) == 0 && selected(&model) == first && first.starts_with("editor-send "),
        "{first}"
    );
}

#[test]
fn a_modal_that_fits_does_not_scroll() {
    let mut model = help_at(200, 150);
    for code in [KeyCode::Down, KeyCode::PageDown, KeyCode::End] {
        press(&mut model, code, Modifiers::NONE);
    }
    let buffer = draw_at(&mut model, 200, 150);
    let area = model.modal().unwrap().area(buffer.area);
    let bottom = support::row_of(&buffer, area.bottom() - 1, area.x..area.right());
    assert!(offset(&model) == 0 && !bottom.contains('/'), "{bottom}");
}

proptest! {
    #[test]
    fn the_selection_stays_on_an_entry_in_view(
        width in 40u16..=200,
        height in 8u16..=80,
        palette in any::<bool>(),
        inputs in proptest::collection::vec(
            prop_oneof![
                proptest::sample::select(vec!['a', 'e', 'l', 'o', 's', 'z', '-']).prop_map(KeyCode::Char),
                proptest::sample::select(vec![
                    KeyCode::Up,
                    KeyCode::Down,
                    KeyCode::PageUp,
                    KeyCode::PageDown,
                    KeyCode::Home,
                    KeyCode::End,
                    KeyCode::Backspace,
                ]),
            ],
            0..30,
        ),
    ) {
        let mut model = model();
        draw_at(&mut model, width, height);
        if palette { open_palette(&mut model) } else { open_help(&mut model) }
        let screen = ratatui::layout::Rect::new(0, 0, width, height);
        for code in inputs {
            press(&mut model, code, Modifiers::NONE);
            let open = model.modal().unwrap();
            let rows = open.view().expect("the entry view").rows();
            match open.view().expect("the entry view").selected() {
                None => prop_assert_eq!(rows, &[Row::NoMatch][..]),
                Some(at) => {
                    prop_assert!(matches!(rows[at], Row::Entry { .. }), "row {}", at);
                    let shown = open.rows_in_view(screen);
                    prop_assert!((open.offset()..open.offset() + shown).contains(&at));
                }
            }
        }
    }
}

#[test]
fn slash_help_opens_the_help_layout() {
    let mut model = model();
    let before = block_rows(&mut model, "main");
    run_command(&mut model, "/help-toggle");
    let rows = row_texts(&model);
    let worlds = rows.iter().position(|row| row == "── Worlds ");
    let connect = rows
        .iter()
        .position(|row| row.starts_with("world-connect [world]"));
    let title = title(&model);
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    let after = block_rows(&mut model, "main");
    assert!(
        title == "Help"
            && worlds.is_some()
            && connect > worlds
            && model.input().is_empty()
            && after == before
            && !after.iter().any(|row| row.contains("connect [world]")),
        "{rows:?}"
    );
}

#[test]
fn the_groups_are_in_order() {
    let model = help_at(120, 200);
    let headings: Vec<&str> = entry_view(&model)
        .rows()
        .iter()
        .filter_map(|row| match row {
            Row::Heading(group) => Some(group.heading()),
            _ => None,
        })
        .collect();
    assert_eq!(
        headings,
        [
            "Editor",
            "Completion",
            "History",
            "Scroll",
            "Search",
            "Worlds",
            "Blocks",
            "Layouts",
            "Arrange",
            "Modal",
            "Client"
        ]
    );
}

#[test]
fn the_keys_of_an_entry() {
    let mut model = model();
    open_help(&mut model);
    let rows = row_texts(&model);
    let row_of = |name: &str| {
        rows.iter()
            .find(|row| row.starts_with(&format!("{name} ")))
            .cloned()
            .unwrap_or_default()
    };
    let (send, quit) = (row_of("editor-send"), row_of("client-quit"));
    assert!(
        send.contains("enter, ctrl+m") && quit.contains("ctrl+c, ctrl+d"),
        "{send} / {quit}"
    );
}

#[test]
fn f1_closes_the_help() {
    let mut model = model();
    open_help(&mut model);
    press(&mut model, KeyCode::Function(1), Modifiers::NONE);
    assert!(model.modal().is_none());
}

#[test]
fn no_help_in_arrange_mode() {
    let mut model = model();
    press(&mut model, KeyCode::Char('l'), Modifiers::ALT);
    assert!(model.arranges(), "arrange mode is on");
    press(&mut model, KeyCode::Function(1), Modifiers::NONE);
    assert!(model.modal().is_none() && model.arranges());
}

#[test]
fn ctrl_shift_p_opens_the_palette() {
    let mut model = model();
    open_palette(&mut model);
    let rows = row_texts(&model);
    assert!(
        title(&model) == "Commands"
            && first_entry(&model).starts_with("editor-send ")
            && !rows.iter().any(|row| row.contains("──")),
        "{rows:?}"
    );
}

#[test]
fn the_palette_lists_no_modal_entry() {
    let mut model = model();
    draw_at(&mut model, 120, 200);
    open_palette(&mut model);
    let palette = row_texts(&model);
    ctrl_shift_p(&mut model);
    let closed = model.modal().is_none();
    open_help(&mut model);
    let help = row_texts(&model);
    assert!(
        !palette.iter().any(|row| row.starts_with("modal-")
            || (row.starts_with("arrange-") && !row.starts_with("arrange-start")))
            && palette.iter().any(|row| row.starts_with("arrange-start"))
            && closed
            && help.iter().any(|row| row.starts_with("modal-run"))
            && help.iter().any(|row| row.starts_with("arrange-save")),
        "{palette:?}"
    );
}

#[test]
fn switch_from_the_help_to_the_palette() {
    let mut model = model();
    open_help(&mut model);
    type_text(&mut model, "lay");
    ctrl_shift_p(&mut model);
    assert_eq!(
        (title(&model), filter_row(&mut model)),
        ("Commands".to_owned(), "> lay".to_owned())
    );
}

#[test]
fn ctrl_shift_p_closes_the_palette() {
    let mut model = model();
    open_palette(&mut model);
    ctrl_shift_p(&mut model);
    assert!(model.modal().is_none());
}

#[test]
fn typed_text_goes_to_the_filter() {
    let mut model = model();
    type_text(&mut model, "draft");
    open_palette(&mut model);
    type_text(&mut model, "foc");
    let filter = filter_row(&mut model);
    let effects = press(&mut model, KeyCode::Escape, Modifiers::NONE);
    assert_eq!(
        (filter.as_str(), model.input().as_str(), effects),
        ("> foc", "draft", vec![])
    );
}

#[test]
fn backspace_removes_a_character() {
    let mut model = model();
    open_help(&mut model);
    type_text(&mut model, "foc");
    press(&mut model, KeyCode::Backspace, Modifiers::NONE);
    assert_eq!(filter_row(&mut model), "> fo");
}

#[test]
fn backspace_on_an_empty_filter() {
    let mut model = model();
    open_palette(&mut model);
    press(&mut model, KeyCode::Down, Modifiers::NONE);
    press(&mut model, KeyCode::Backspace, Modifiers::NONE);
    let filter = filter_row(&mut model);
    assert!(
        filter.contains("type to filter") && selected(&model).starts_with("editor-send-lines "),
        "{filter} / {}",
        selected(&model)
    );
}

#[test]
fn a_paste_goes_to_the_filter() {
    let mut model = model();
    open_help(&mut model);
    paste(&mut model, "layout\nx");
    assert_eq!(filter_row(&mut model), "> layout");
}

#[test]
fn a_paste_with_a_carriage_return() {
    let mut model = model();
    open_help(&mut model);
    paste(&mut model, "lay\tout\rx");
    assert_eq!(filter_row(&mut model), "> layout");
}

#[test]
fn a_filter_in_the_help() {
    let mut model = model();
    open_help(&mut model);
    type_text(&mut model, "discon");
    let rows = row_texts(&model);
    assert!(
        first_entry(&model).starts_with("world-disconnect")
            && !rows.iter().any(|row| row.contains("──")),
        "{rows:?}"
    );
}

#[test]
fn an_uppercase_letter_makes_the_match_read_case() {
    let mut model = model();
    open_palette(&mut model);
    type_text(&mut model, "UNDO");
    let upper = row_texts(&model);
    for _ in 0..4 {
        press(&mut model, KeyCode::Backspace, Modifiers::NONE);
    }
    type_text(&mut model, "editor-undo");
    assert!(
        upper == ["no match"] && first_entry(&model).starts_with("editor-undo "),
        "{upper:?} / {}",
        first_entry(&model)
    );
}

#[test]
fn no_match() {
    let mut model = model();
    open_palette(&mut model);
    type_text(&mut model, "zzzz");
    let rows = row_texts(&model);
    let effects = press(&mut model, KeyCode::Enter, Modifiers::NONE);
    assert!(
        rows == ["no match"] && effects.is_empty() && model.modal().is_some(),
        "{rows:?}"
    );
}

#[test]
fn enter_in_the_help_runs_nothing() {
    let mut model = model();
    type_text(&mut model, "hi");
    open_help(&mut model);
    let effects = press(&mut model, KeyCode::Enter, Modifiers::NONE);
    let shown = title(&model);
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    assert_eq!(
        (shown.as_str(), effects, model.input().as_str()),
        ("editor-send", vec![], "hi")
    );
}

/// Opens the help at 80 by 24, types `conn`, selects `world-connect` and opens its page.
fn page_of_connect() -> Client {
    let mut model = help_at(80, 24);
    type_text(&mut model, "conn");
    select(&mut model, "world-connect");
    assert_eq!(press(&mut model, KeyCode::Enter, Modifiers::NONE), []);
    assert_eq!(title(&model), "world-connect");
    model
}

#[test]
fn esc_returns_to_the_help() {
    let mut model = page_of_connect();
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    assert!(
        title(&model) == "Help"
            && filter_row(&mut model) == "> conn"
            && selected(&model).starts_with("world-connect "),
        "{}",
        selected(&model)
    );
}

#[test]
fn enter_on_no_match() {
    let mut model = model();
    open_help(&mut model);
    type_text(&mut model, "zzzz");
    let effects = press(&mut model, KeyCode::Enter, Modifiers::NONE);
    assert_eq!(
        (effects, title(&model), row_texts(&model)),
        (vec![], "Help".to_owned(), vec!["no match".to_owned()])
    );
}

#[test]
fn keys_do_nothing_on_the_page() {
    let mut model = page_of_connect();
    let mut effects = Vec::new();
    for code in [
        KeyCode::Down,
        KeyCode::PageDown,
        KeyCode::End,
        KeyCode::Enter,
        KeyCode::Backspace,
    ] {
        effects.extend(press(&mut model, code, Modifiers::NONE));
    }
    effects.extend(mouse(&mut model, MouseEventKind::ScrollDown, 40, 12));
    effects.extend(paste(&mut model, "x"));
    type_text(&mut model, "x");
    let shown = title(&model);
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    assert!(
        effects.is_empty()
            && shown == "world-connect"
            && filter_row(&mut model) == "> conn"
            && selected(&model).starts_with("world-connect "),
        "{shown} {effects:?} {}",
        selected(&model)
    );
}

#[test]
fn f1_on_the_page_closes_the_view() {
    let mut model = page_of_connect();
    press(&mut model, KeyCode::Function(1), Modifiers::NONE);
    assert!(model.modal().is_none());
}

#[test]
fn ctrl_shift_p_on_the_page() {
    let mut model = page_of_connect();
    assert_eq!(ctrl_shift_p(&mut model), []);
    assert_eq!(
        (title(&model), filter_row(&mut model)),
        ("Commands".to_owned(), "> conn".to_owned())
    );
}

#[test]
fn run_an_entry_from_the_palette() {
    let mut model = model();
    let effects = run_in_palette(&mut model, "world-next", "world-next");
    assert_eq!(
        (model.modal().is_none(), effects, model.focused()),
        (true, vec![], Some("beta/bryn"))
    );
}

#[test]
fn run_an_editing_entry() {
    let mut model = model();
    paste(&mut model, "hi");
    run_in_palette(&mut model, "editor-undo", "editor-undo");
    assert_eq!(
        (model.modal().is_none(), model.input().as_str()),
        (true, "")
    );
}

#[test]
fn help_from_the_palette() {
    let mut model = model();
    run_in_palette(&mut model, "help-toggle", "help-toggle");
    assert_eq!(title(&model), "Help");
}

#[test]
fn quit_from_the_palette() {
    let mut model = model();
    let effects = run_in_palette(&mut model, "client-quit", "client-quit");
    assert_eq!(effects, [Effect::Quit]);
}

#[test]
fn a_prefix_ranks_first() {
    let texts = ["a-n", "xan", "anx"];
    let order: Vec<&str> = mu_model::rank::rank_words("an", &texts)
        .into_iter()
        .map(|(place, _)| texts[place])
        .collect();
    assert_eq!(order, ["anx", "xan"]);
}

#[test]
fn the_argument_step_ranks_prefixes_first() {
    let mut model = support::clocked(Client::new([
        "a-n/x".to_owned(),
        "xan/x".to_owned(),
        "anx/x".to_owned(),
    ]));
    run_in_palette(&mut model, "world-switch", "world-switch");
    type_text(&mut model, "an");
    assert_eq!(row_texts(&model), ["anx/x", "xan/x"]);
}

#[test]
fn the_title_of_the_step() {
    let mut model = model();
    run_in_palette(&mut model, "world-connect", "world-connect");
    assert_eq!(
        (title(&model), row_texts(&model)),
        (
            "world-connect".to_owned(),
            vec!["alpha/aria".to_owned(), "beta/bryn".to_owned()]
        )
    );
}

#[test]
fn esc_returns_to_the_list() {
    let mut model = model();
    run_in_palette(&mut model, "conn", "world-connect");
    let step = title(&model);
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    assert!(
        step == "world-connect"
            && title(&model) == "Commands"
            && filter_row(&mut model) == "> conn"
            && selected(&model).starts_with("world-connect "),
        "{}",
        selected(&model)
    );
}

#[test]
fn f1_in_the_argument_step() {
    let mut model = model();
    run_in_palette(&mut model, "conn", "world-connect");
    press(&mut model, KeyCode::Function(1), Modifiers::NONE);
    assert_eq!(
        (title(&model), filter_row(&mut model)),
        ("Help".to_owned(), "> conn".to_owned())
    );
}

#[test]
fn pick_a_world() {
    let mut model = model();
    run_in_palette(&mut model, "world-switch", "world-switch");
    type_text(&mut model, "bry");
    let effects = press(&mut model, KeyCode::Enter, Modifiers::NONE);
    assert_eq!(
        (model.modal().is_none(), effects, model.focused()),
        (true, vec![], Some("beta/bryn"))
    );
}

#[test]
fn text_for_a_text_argument() {
    let mut model = model();
    run_in_palette(&mut model, "layout-save", "layout-save");
    let values = row_texts(&model);
    type_text(&mut model, "mine");
    let effects = press(&mut model, KeyCode::Enter, Modifiers::NONE);
    let saved = effects
        .iter()
        .any(|effect| matches!(effect, Effect::SaveLayout { name, .. } if name == "mine"));
    assert!(
        values.is_empty() && model.modal().is_none() && saved,
        "{effects:?}"
    );
}

#[test]
fn an_optional_argument_left_empty() {
    let mut model = model();
    run_in_palette(&mut model, "world-disconnect", "world-disconnect");
    let effects = press(&mut model, KeyCode::Enter, Modifiers::NONE);
    assert_eq!(
        (model.modal().is_none(), effects),
        (
            true,
            vec![Effect::Disconnect {
                world: "alpha/aria".to_owned()
            }]
        )
    );
}

#[test]
fn a_required_argument_left_empty() {
    let mut model = model();
    let before = model.layout().lines();
    run_in_palette(&mut model, "block-hide", "block-hide");
    let effects = press(&mut model, KeyCode::Enter, Modifiers::NONE);
    assert_eq!(
        (title(&model), effects, model.layout().lines()),
        ("block-hide".to_owned(), vec![], before)
    );
}

#[test]
fn text_that_matches_no_value() {
    let mut model = model();
    run_in_palette(&mut model, "world-switch", "world-switch");
    type_text(&mut model, "zzz");
    press(&mut model, KeyCode::Enter, Modifiers::NONE);
    let rows = block_rows(&mut model, "main");
    let alert = rows.first().cloned().unwrap_or_default();
    assert!(
        model.modal().is_none()
            && support::is_warning(&alert)
            && alert.contains("zzz")
            && model.focused() == Some("alpha/aria"),
        "{alert}"
    );
}

#[test]
fn down_selects_the_first_value() {
    let mut model = model();
    press(&mut model, KeyCode::Right, Modifiers::ALT);
    assert_eq!(model.focused(), Some("beta/bryn"));
    run_in_palette(&mut model, "world-switch", "world-switch");
    press(&mut model, KeyCode::Down, Modifiers::NONE);
    press(&mut model, KeyCode::Enter, Modifiers::NONE);
    assert_eq!(
        (model.modal().is_none(), model.focused()),
        (true, Some("alpha/aria"))
    );
}

#[test]
fn up_selects_the_last_value() {
    let mut model = model();
    run_in_palette(&mut model, "world-switch", "world-switch");
    press(&mut model, KeyCode::Up, Modifiers::NONE);
    press(&mut model, KeyCode::Enter, Modifiers::NONE);
    assert_eq!(
        (model.modal().is_none(), model.focused()),
        (true, Some("beta/bryn"))
    );
}

/// The tier of `entry` for the lowercase `filter` of one word: 0 for a name that starts with it,
/// 1 for a name that holds it, 2 for a description that holds it, and 3 for the rest.
fn tier(entry: &mu_tui::Entry, filter: &str) -> u8 {
    if entry.name.starts_with(filter) {
        0
    } else if entry.name.contains(filter) {
        1
    } else if entry.description.contains(filter) {
        2
    } else {
        3
    }
}

#[test]
fn home_shows_the_first_heading() {
    let mut model = help_at(80, 24);
    assert_eq!(press(&mut model, KeyCode::End, Modifiers::NONE), []);
    assert_eq!(press(&mut model, KeyCode::Home, Modifiers::NONE), []);
    assert!(
        offset(&model) == 0 && selected(&model).starts_with("editor-send "),
        "{}",
        offset(&model)
    );
}

#[test]
fn a_wheel_bind_is_a_key() {
    let mut model = model();
    open_help(&mut model);
    let view = entry_view(&model);
    let row = view
        .texts()
        .into_iter()
        .find(|text| text.starts_with("scroll-up "))
        .unwrap_or_default();
    assert!(row.contains("wheel-up"), "{row}");
}

#[test]
fn a_mark_on_a_combined_character() {
    use mu_tui::entry_view::{EntryView, Styles};
    use mu_tui::{EntryId, Keymap};
    use ratatui::style::{Modifier, Style};
    let mut view = EntryView::new(
        ViewLayout::Palette,
        &Keymap::default(),
        &Keymap::modal(),
        &Keymap::arrange(),
    );
    // The second value holds `e` and a combining acute accent: two characters, one grapheme.
    view.open_step(
        EntryId::named("world-connect").expect("world-connect"),
        vec!["cafe\u{301}x".to_owned()],
    );
    view.type_text("x");
    let styles = Styles {
        matched: Style::new().add_modifier(Modifier::BOLD),
        ..Styles::default()
    };
    let row = view.rows().first().cloned().expect("a row");
    let marked: String = view
        .line(&row, &styles, 0)
        .spans
        .iter()
        .filter(|span| span.style.add_modifier.contains(Modifier::BOLD))
        .map(|span| span.content.to_string())
        .collect();
    assert_eq!(marked, "x");
}

#[test]
fn each_group_is_in_its_order() {
    use mu_tui::{ENTRIES, Group};
    assert!(
        Group::ALL.windows(2).all(|pair| pair[0] < pair[1])
            && ENTRIES
                .iter()
                .all(|entry| Group::ALL.contains(&entry.group))
    );
}

#[test]
fn the_tiers_of_the_ranking() {
    for filter in ["lay", "next", "edit", "line", "sc", "top", "world"] {
        let mut model = model();
        open_help(&mut model);
        type_text(&mut model, filter);
        let tiers: Vec<u8> = entry_view(&model)
            .rows()
            .iter()
            .filter_map(|row| match row {
                Row::Entry { id, .. } => Some(tier(id.entry(), filter)),
                _ => None,
            })
            .collect();
        assert!(
            !tiers.is_empty() && tiers.is_sorted(),
            "{filter}: {tiers:?} {:?}",
            row_texts(&model)
        );
    }
    let mut model = model();
    open_help(&mut model);
    type_text(&mut model, "search");
    let names: Vec<String> = row_texts(&model)
        .into_iter()
        .map(|row| row.split(' ').next().unwrap_or_default().to_owned())
        .collect();
    assert_eq!(
        (
            names.first().map(String::as_str),
            names.last().map(String::as_str)
        ),
        (Some("search-open"), Some("history-search"))
    );
}

#[test]
fn a_whole_name_ranks_first() {
    use mu_model::rank::rank_words;
    let texts = ["layout-use-world", "layout-use"];
    let ranked: Vec<&str> = rank_words("layout-use", &texts)
        .into_iter()
        .map(|(place, _)| texts[place])
        .collect();
    assert_eq!(ranked, ["layout-use", "layout-use-world"]);
}

#[test]
fn a_click_into_another_editor_forgets_the_completion() {
    let two = &[
        "output",
        "editor below main",
        "editor as scratch right of editor",
    ];
    let after_tab = |held: bool| {
        let mut model = model();
        configure(&mut model, layout_config(two, &[], &["world"], &[]));
        if held {
            type_text(&mut model, "/world-switch be");
            for generation in 0..64 {
                update(&mut model, Msg::Ghost(generation));
            }
        }
        draw_at(&mut model, 80, 24);
        let (left, _, top, _) = support::rect_of(&model, "scratch");
        mouse(
            &mut model,
            MouseEventKind::Down(MouseButton::Left),
            left - 1,
            top - 1,
        );
        assert_eq!(model.input_block().to_string(), "scratch");
        press(&mut model, KeyCode::Tab, Modifiers::NONE);
        (model.input(), block_rows(&mut model, "scratch"))
    };
    assert_eq!(after_tab(true), after_tab(false));
}

/// A model whose editor `scratch` holds `text`, with the input focus on its other editor, which is
/// empty.
fn two_editors(text: &str) -> Client {
    let two = &[
        "output",
        "editor below main",
        "editor as scratch right of editor",
    ];
    let mut model = model();
    configure(&mut model, layout_config(two, &[], &["world"], &[]));
    editor_next(&mut model);
    type_text(&mut model, text);
    editor_next(&mut model);
    model
}

/// Presses Alt+E, the key of `editor-next`.
fn editor_next(model: &mut Client) {
    press(model, KeyCode::Char('e'), Modifiers::ALT);
}

#[test]
fn editor_next_forgets_the_completion() {
    // The completion takes two steps of the history of its editor, and one undo takes both back.
    let after_undo = |typed: &str, completes: bool| {
        let mut model = two_editors("/world-disconnect ");
        type_text(&mut model, typed);
        if completes {
            press(&mut model, KeyCode::Tab, Modifiers::NONE);
        }
        assert_eq!(model.input(), "/world-disconnect ");
        editor_next(&mut model);
        assert_eq!(model.input_block().to_string(), "scratch");
        press(&mut model, KeyCode::Char('z'), Modifiers::CONTROL);
        model.input()
    };
    assert_eq!(
        after_undo("/isconn", true),
        after_undo("/world-disconnect ", false)
    );
}

#[test]
fn a_click_into_an_editor_with_the_same_text_forgets_the_completion() {
    let after_click = |shown: bool| {
        let mut model = two_editors("/world-switch be");
        type_text(&mut model, "/world-switch be");
        if shown {
            for generation in 0..64 {
                update(&mut model, Msg::Ghost(generation));
            }
            assert_ne!(block_rows(&mut model, "editor"), ["/world-switch be"]);
        }
        draw_at(&mut model, 80, 24);
        let (left, _, top, _) = support::rect_of(&model, "scratch");
        let down = MouseEventKind::Down(MouseButton::Left);
        mouse(&mut model, down, left - 1, top - 1);
        assert_eq!(model.input_block().to_string(), "scratch");
        block_rows(&mut model, "scratch")
    };
    assert_eq!(after_click(true), after_click(false));
}

#[test]
fn a_click_into_the_same_editor_keeps_the_completion() {
    let mut model = model();
    let text = "/layout-";
    type_text(&mut model, text);
    let cursor = u32::try_from(text.len()).unwrap();
    let matches = model.core.matches(text.to_owned(), cursor).unwrap();
    let third = format!("/{}", matches.found[2].text);
    press(&mut model, KeyCode::BackTab, Modifiers::SHIFT);
    draw_at(&mut model, 80, 24);
    let editor = model.input_block().to_string();
    let (left, _, top, _) = support::rect_of(&model, &editor);
    mouse(
        &mut model,
        MouseEventKind::Down(MouseButton::Left),
        left - 1,
        top - 1,
    );
    press(&mut model, KeyCode::BackTab, Modifiers::SHIFT);
    assert_eq!(block_rows(&mut model, &editor), [third]);
}

// A list of the worlds that changes while the client runs.

fn listed(worlds: &[&str]) -> Msg {
    Msg::Listed(Ok(worlds.iter().map(|world| world_of(world)).collect()))
}

/// The message of the watch: `count` changes of the list of the server instance `instance`.
fn changes_of(model: &mut Client, instance: &str, count: u64) -> Vec<Effect> {
    update(
        model,
        Msg::Client(ClientEvent::ListChanges {
            instance_id: instance.to_owned().into(),
            count,
        }),
    )
}

/// `count` changes of the list of the server instance `instance-a`.
fn list_changes(model: &mut Client, count: u64) -> Vec<Effect> {
    changes_of(model, "instance-a", count)
}

#[test]
fn a_change_during_a_list_asks_again() {
    let mut model = model();
    let first = list_changes(&mut model, 1);
    let during = list_changes(&mut model, 2);
    let after = update(&mut model, listed(&["alpha/aria", "beta/bryn"]));
    let same = list_changes(&mut model, 2);
    assert_eq!(
        (first, during, after, same),
        (
            vec![Effect::ListWorlds],
            vec![],
            vec![Effect::ListWorlds],
            vec![]
        )
    );
}

#[test]
fn a_new_instance_with_the_same_count_asks_again() {
    let mut model = model();
    list_changes(&mut model, 1);
    update(&mut model, listed(&["alpha/aria", "beta/bryn"]));
    let restarted = changes_of(&mut model, "instance-b", 1);
    update(&mut model, listed(&["beta/bryn"]));
    let again = changes_of(&mut model, "instance-b", 1);
    assert_eq!((restarted, again), (vec![Effect::ListWorlds], vec![]));
}

#[test]
fn a_removed_world_loses_its_tab_and_focus() {
    let mut model = model();
    press(&mut model, KeyCode::Right, Modifiers::ALT);
    update(&mut model, listed(&["alpha/aria"]));
    let after_list = (
        model.focused().map(str::to_owned),
        model.world_names().len(),
    );
    press(&mut model, KeyCode::Right, Modifiers::ALT);
    let tabs = support::row_of(&draw_at(&mut model, 80, 24), 0, 0..80);
    assert_eq!(
        (after_list, model.focused(), tabs.contains("bryn")),
        (
            (Some("alpha/aria".to_owned()), 1),
            Some("alpha/aria"),
            false
        ),
        "{tabs}"
    );
}

#[test]
fn a_focus_that_moves_from_a_removed_world_is_told() {
    let mut model = model();
    press(&mut model, KeyCode::Right, Modifiers::ALT);
    update(&mut model, listed(&["alpha/aria"]));
    assert_eq!(
        notices_of(
            &model,
            "beta/bryn left the list, so alpha/aria is the current world"
        ),
        1
    );
}

#[test]
fn a_failed_list_after_a_change_asks_again_at_the_next_message() {
    let mut model = model();
    list_changes(&mut model, 1);
    update(&mut model, Msg::Listed(Err("down".to_owned())));
    assert_eq!(list_changes(&mut model, 1), vec![Effect::ListWorlds]);
}

#[test]
fn a_world_that_comes_back_keeps_its_lines() {
    let mut model = model();
    press(&mut model, KeyCode::Right, Modifiers::ALT);
    send_line(&mut model, "beta/bryn", "hello", &[]);
    type_text(&mut model, "half a pose");
    update(&mut model, listed(&["alpha/aria"]));
    update(&mut model, listed(&["alpha/aria", "beta/bryn"]));
    press(&mut model, KeyCode::Right, Modifiers::ALT);
    let rows = block_rows(&mut model, "main");
    assert!(
        model.focused() == Some("beta/bryn")
            && model.input() == "half a pose"
            && rows.iter().any(|row| row.contains("hello")),
        "{rows:?}"
    );
}

#[test]
fn text_typed_with_no_focus_keeps_the_text_of_a_returning_world() {
    let mut model = model();
    type_text(&mut model, "kept");
    update(&mut model, listed(&[]));
    type_text(&mut model, "typed");
    update(&mut model, listed(&["alpha/aria"]));
    assert_eq!(model.input(), "kept\ntyped");
}

#[test]
fn old_events_show_no_removed_world() {
    let mut model = support::clocked(Client::starting());
    // The journal can give an event of the removed world before the list or after it.
    send_line(&mut model, "beta/bryn", "old", &[]);
    update(&mut model, listed(&["alpha/aria"]));
    update(&mut model, listed(&["alpha/aria"]));
    send_line(&mut model, "beta/bryn", "older", &[]);
    assert_eq!(
        (model.world_names(), model.focused()),
        (vec!["alpha/aria"], Some("alpha/aria"))
    );
}

#[test]
fn a_failed_list_hides_no_world() {
    let mut model = model();
    update(&mut model, Msg::Listed(Err("down".to_owned())));
    assert_eq!(model.world_names(), ["alpha/aria", "beta/bryn"]);
}

#[test]
fn the_last_world_leaves() {
    let mut model = model();
    update(&mut model, listed(&[]));
    type_text(&mut model, "hi");
    let effects = press(&mut model, KeyCode::Enter, Modifiers::NONE);
    let rows = block_rows(&mut model, "main");
    assert!(
        effects.is_empty()
            && model.focused().is_none()
            && rows
                .iter()
                .any(|row| row.contains("there is no current world")),
        "{effects:?} {rows:?}"
    );
}

// Below the minimum only a quit and its answer act.

/// A key, a paste or a mouse event that is not a quit.
fn input_that_is_not_quit() -> impl proptest::strategy::Strategy<Value = Msg> {
    use proptest::prelude::*;
    let code = prop_oneof![
        proptest::char::range('a', 'z').prop_map(KeyCode::Char),
        proptest::sample::select(vec![
            KeyCode::Enter,
            KeyCode::Tab,
            KeyCode::Escape,
            KeyCode::Backspace,
            KeyCode::PageUp,
            KeyCode::PageDown,
            KeyCode::Up,
            KeyCode::Function(1),
        ]),
    ];
    let modifiers = proptest::sample::select(vec![
        Modifiers::NONE,
        Modifiers::CONTROL,
        Modifiers::ALT,
        Modifiers::SHIFT,
    ]);
    let key = (code, modifiers)
        .prop_filter("Ctrl+C and Ctrl+D are the quit", |(code, modifiers)| {
            !(matches!(code, KeyCode::Char('c' | 'd')) && *modifiers == Modifiers::CONTROL)
        })
        .prop_map(|(code, modifiers)| {
            Msg::Terminal(TermEvent::Key(termina::event::KeyEvent::new(
                code, modifiers,
            )))
        });
    let paste = "[a-z /]{1,12}".prop_map(|text| Msg::Terminal(TermEvent::Paste(text)));
    let kind = proptest::sample::select(vec![
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Drag(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
        MouseEventKind::ScrollUp,
        MouseEventKind::ScrollDown,
    ]);
    let mouse = (kind, 0u16..200, 0u16..200).prop_map(|(kind, column, row)| {
        Msg::Terminal(TermEvent::Mouse(MouseEvent {
            kind,
            column,
            row,
            modifiers: Modifiers::NONE,
        }))
    });
    prop_oneof![key, paste, mouse]
}

proptest::proptest! {
    #[test]
    fn no_input_acts_below_the_minimum(
        size in proptest::prop_oneof![(1u16..40, 1u16..=200), (40u16..=200, 1u16..8)],
        inputs in proptest::collection::vec(input_that_is_not_quit(), 1..16),
    ) {
        let mut model = model();
        draw_at(&mut model, size.0, size.1);
        for input in inputs {
            proptest::prop_assert_eq!(update(&mut model, input), []);
        }
        proptest::prop_assert_eq!(model.input(), "");
    }

    #[test]
    fn a_letter_acts_at_or_over_the_minimum(size in (40u16..=200, 8u16..=200)) {
        let mut model = model();
        draw_at(&mut model, size.0, size.1);
        press(&mut model, KeyCode::Char('a'), Modifiers::NONE);
        proptest::prop_assert_eq!(model.input(), "a");
    }
}

// The catch-up: the replay of the journal after a reset.

/// Gives `item` of the event stream to `model`, and says whether the loop then draws a frame.
fn stream(model: &mut Client, item: ClientEvent) -> bool {
    update(model, Msg::Client(item));
    needs_frame(model, false)
}

/// Gives `model` the events `seqs` of `alpha/aria`, and says for each whether the loop then draws.
fn replay(model: &mut Client, seqs: impl IntoIterator<Item = u64>) -> Vec<bool> {
    seqs.into_iter()
        .map(|seq| stream(model, numbered("alpha/aria", seq)))
        .collect()
}

/// The two worlds after a Reset to the events 1 to `last`.
fn catching_up(last: u64) -> Client {
    let mut model = model();
    assert!(!stream(&mut model, reset_to(1, last)));
    model
}

/// Whether `effects` hold the wait of the next frame of the box.
fn waits_for_the_box(effects: &[Effect]) -> bool {
    effects.contains(&Effect::Wait {
        after: LOADING_FRAME,
        then: Timer::Loading,
    })
}

#[test]
fn an_empty_journal_starts_no_catch_up() {
    let mut model = model();
    let effects = update(&mut model, Msg::Client(reset_to(0, 0)));
    assert!(!waits_for_the_box(&effects), "{effects:?}");
    assert!(needs_frame(&model, false));
    type_text(&mut model, "x");
    assert_eq!(model.input(), "x");
}

/// A journal whose events all went to an archive has a last number and no first one.
#[test]
fn a_journal_with_only_archived_events_starts_no_catch_up() {
    let mut model = model();
    assert!(stream(&mut model, reset_to(0, 7)));
    type_text(&mut model, "x");
    assert_eq!(model.input(), "x");
}

#[test]
fn a_reset_to_an_empty_journal_ends_the_catch_up() {
    let mut model = catching_up(3);
    assert_eq!(replay(&mut model, [1]), [false]);
    assert!(stream(&mut model, reset_to(0, 0)));
    let rows = block_rows(&mut model, "main");
    assert!(rows.iter().all(|row| !row.contains("line 1")), "{rows:?}");
}

#[test]
fn a_resume_moves_the_end_of_the_catch_up() {
    let mut model = catching_up(6);
    replay(&mut model, [1, 2]);
    assert!(!stream(
        &mut model,
        ClientEvent::Lost(mu_client::LostCause::Ended)
    ));
    assert!(!stream(&mut model, ClientEvent::Resumed { last_seq: 8 }));
    assert_eq!(
        replay(&mut model, 3..=8),
        [false, false, false, false, false, true]
    );
}

#[test]
fn a_resume_with_nothing_to_read_ends_the_catch_up() {
    let mut model = catching_up(6);
    replay(&mut model, 1..=4);
    stream(&mut model, ClientEvent::Lost(mu_client::LostCause::Ended));
    assert!(stream(&mut model, ClientEvent::Resumed { last_seq: 4 }));
}

#[test]
fn a_resume_after_dropped_events() {
    let mut model = catching_up(6);
    replay(&mut model, [1, 2]);
    stream(&mut model, ClientEvent::Lost(mu_client::LostCause::Ended));
    stream(&mut model, ClientEvent::Resumed { last_seq: 9 });
    assert_eq!(
        replay(&mut model, 5..=9),
        [false, false, false, false, true]
    );
}

#[test]
fn an_event_past_the_last_number_ends_the_catch_up() {
    let mut model = catching_up(3);
    assert_eq!(replay(&mut model, [1, 4]), [false, true]);
}

#[test]
fn a_reset_in_the_middle_of_a_session() {
    let mut model = model();
    type_text(&mut model, "draft");
    assert!(!stream(&mut model, reset_to(1, 3)));
    assert_eq!(replay(&mut model, 1..=3), [false, false, true]);
    let rows = block_rows(&mut model, "main");
    let lines: Vec<&String> = rows.iter().filter(|row| row.starts_with("line")).collect();
    assert_eq!(lines, ["line 1", "line 2", "line 3"]);
    assert_eq!(model.input(), "draft");
}

#[test]
fn a_live_event_after_the_live_point_draws() {
    let mut model = catching_up(3);
    assert_eq!(replay(&mut model, 1..=5), [false, false, true, true, true]);
}

#[test]
fn a_short_catch_up_shows_no_box() {
    let mut model = model();
    let effects = update(&mut model, Msg::Client(reset_to(1, 3)));
    assert!(waits_for_the_box(&effects), "{effects:?}");
    assert_eq!(replay(&mut model, 1..=3), [false, false, true]);
    let rows = screen_rows(&mut model);
    assert!(
        rows[0].starts_with("[alpha/aria]")
            && rows.iter().all(|row| !row.contains("loading the journal")),
        "{rows:#?}"
    );
}

/// The rows of an 80 by 24 screen.
fn screen_rows(model: &mut Client) -> Vec<String> {
    let buffer = draw_at(model, 80, 24);
    (0..24)
        .map(|y| support::text_row(model, &buffer, y, 0..80))
        .collect()
}

#[test]
fn a_reply_during_a_catch_up_draws_nothing() {
    let mut model = catching_up(3);
    update(&mut model, Msg::Listed(Ok(vec![world_of("alpha/aria")])));
    assert!(!needs_frame(&model, false));
}

#[test]
fn a_gap_after_a_lost_stream_draws_each_event() {
    let mut model = catching_up(6);
    replay(&mut model, 1..=6);
    stream(&mut model, ClientEvent::Lost(mu_client::LostCause::Ended));
    assert!(stream(&mut model, ClientEvent::Resumed { last_seq: 9 }));
    assert_eq!(replay(&mut model, [7]), [true]);
    type_text(&mut model, "x");
    assert_eq!(model.input(), "x");
}

#[test]
fn the_first_list_ends_during_a_catch_up() {
    let mut model = support::clocked(Client::starting());
    assert!(!stream(&mut model, reset_to(1, 3)));
    // The first reply can be older than the Reset, so the client asks again.
    let listed = || Msg::Listed(Ok(vec![world_of("alpha/aria")]));
    assert_eq!(update(&mut model, listed()), [Effect::ListWorlds]);
    update(&mut model, listed());
    assert_eq!(replay(&mut model, 1..=3), [false, false, true]);
    let rows = screen_rows(&mut model);
    assert!(rows[0].starts_with("[alpha/aria]"), "{rows:#?}");
}

#[test]
fn one_wait_of_the_box_at_a_time() {
    let mut model = model();
    let start = update(&mut model, Msg::Client(reset_to(1, 3)));
    let event = update(&mut model, Msg::Client(numbered("alpha/aria", 1)));
    let again = update(&mut model, Msg::Client(reset_to(1, 3)));
    let frame = update(&mut model, Msg::Loading);
    replay(&mut model, 1..=3);
    let after = update(&mut model, Msg::Loading);
    assert_eq!(
        [start, event, again, frame, after].map(|effects| waits_for_the_box(&effects)),
        [true, false, false, true, false]
    );
}

#[test]
fn a_key_sequence_quits_during_a_catch_up() {
    let mut model = model();
    let keys: &[(&str, &str)] = &[("leader q", "client-quit")];
    support::bind_keys(&mut model, &[(mu_config::KeyContext::Panes, keys)]);
    stream(&mut model, reset_to(1, 3));
    press(&mut model, KeyCode::Char('g'), Modifiers::CONTROL);
    let asked = press(&mut model, KeyCode::Char('q'), Modifiers::NONE);
    assert!(!asked.contains(&Effect::Quit), "{asked:?}");
    assert_eq!(enter(&mut model), [Effect::Quit]);
}

#[test]
fn a_key_sequence_does_not_cross_the_live_point() {
    let mut model = catching_up(1);
    press(&mut model, KeyCode::Char('g'), Modifiers::CONTROL);
    replay(&mut model, [1]);
    type_text(&mut model, "hi");
    assert_eq!(model.input(), "hi");
}

/// Whether the screen asks if the user wants to leave the client.
fn asks(model: &mut Client) -> bool {
    let rows = screen_rows(model);
    rows.iter().any(|row| row.contains("leave"))
}

#[test]
fn a_quit_crosses_the_live_point() {
    let mut model = catching_up(1);
    update(&mut model, ctrl_c());
    replay(&mut model, [1]);
    assert!(asks(&mut model));
    let effects = update(&mut model, ctrl_c());
    assert!(!effects.contains(&Effect::Quit), "{effects:?}");
    assert!(asks(&mut model));
}

#[test]
fn esc_keeps_the_client_during_a_catch_up() {
    let mut model = catching_up(3);
    update(&mut model, ctrl_c());
    assert!(asks(&mut model));
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    assert!(!asks(&mut model));
    assert_eq!(replay(&mut model, 1..=3), [false, false, true]);
}

#[test]
fn a_letter_while_the_quit_of_a_catch_up_waits() {
    let mut model = catching_up(3);
    update(&mut model, ctrl_c());
    type_text(&mut model, "x");
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    replay(&mut model, 1..=3);
    assert_eq!(model.input(), "");
    assert!(says_dropped(&mut model) && !asks(&mut model));
}

#[test]
fn a_paste_while_the_quit_of_a_catch_up_waits() {
    let mut model = catching_up(3);
    update(&mut model, ctrl_c());
    paste(&mut model, "hello");
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    replay(&mut model, 1..=3);
    assert_eq!(model.input(), "");
    assert!(says_dropped(&mut model));
}

#[test]
fn keys_act_after_the_live_point() {
    let mut model = catching_up(3);
    type_text(&mut model, "lost");
    replay(&mut model, 1..=3);
    type_text(&mut model, "hi");
    assert_eq!(model.input(), "hi");
}

/// Whether the screen shows the warning of a catch-up that dropped text.
fn says_dropped(model: &mut Client) -> bool {
    let rows = screen_rows(model);
    rows.iter()
        .any(|row| row.contains("typed text was dropped"))
}

/// The two worlds after a catch-up that dropped `page bob=`, with `secret` in the editor.
fn cut_line() -> Client {
    let mut model = catching_up(3);
    type_text(&mut model, "page bob=");
    replay(&mut model, 1..=3);
    type_text(&mut model, "secret");
    model
}

fn enter(model: &mut Client) -> Vec<Effect> {
    press(model, KeyCode::Enter, Modifiers::NONE)
}

#[test]
fn a_line_typed_across_the_live_point() {
    let mut model = cut_line();
    assert_eq!(model.input(), "secret");
    assert!(says_dropped(&mut model));
}

#[test]
fn a_dropped_paste_says_so() {
    let mut model = catching_up(1);
    paste(&mut model, "hello");
    replay(&mut model, [1]);
    assert!(says_dropped(&mut model));
}

#[test]
fn a_second_reset_keeps_the_dropped_text() {
    for (last, events) in [(2, 2), (0, 0)] {
        let mut model = catching_up(3);
        type_text(&mut model, "x");
        stream(&mut model, reset_to(u64::from(last > 0), last));
        replay(&mut model, 1..=events);
        assert!(says_dropped(&mut model), "a Reset to {last}");
    }
}

#[test]
fn keys_that_type_no_text_drop_none() {
    let mut model = catching_up(1);
    update(&mut model, ctrl_c());
    for (code, modifiers) in [
        (KeyCode::Up, Modifiers::NONE),
        (KeyCode::Escape, Modifiers::NONE),
        (KeyCode::Enter, Modifiers::NONE),
        (KeyCode::Char('g'), Modifiers::CONTROL),
    ] {
        press(&mut model, code, modifiers);
    }
    mouse(&mut model, MouseEventKind::ScrollUp, 1, 1);
    paste(&mut model, "");
    replay(&mut model, [1]);
    assert!(!says_dropped(&mut model));
    type_text(&mut model, "look");
    assert_eq!(
        support::sends_of(&enter(&mut model)),
        [("alpha/aria", "look")]
    );
}

#[test]
fn the_first_send_after_dropped_text_is_held() {
    let mut model = cut_line();
    assert_eq!(enter(&mut model), []);
    assert_eq!(model.input(), "secret");
    let rows = screen_rows(&mut model);
    assert!(
        rows.iter()
            .any(|row| row.contains("not sent") && row.contains("press enter again")),
        "{rows:#?}"
    );
    assert_eq!(
        support::sends_of(&enter(&mut model)),
        [("alpha/aria", "secret")]
    );
}

#[test]
fn a_held_send_of_lines_keeps_the_lines() {
    let mut model = catching_up(1);
    type_text(&mut model, "x");
    replay(&mut model, [1]);
    paste(&mut model, "one\ntwo");
    let entry = mu_tui::EntryId::named("editor-send-lines").unwrap();
    let effects = update(&mut model, Msg::Run { entry, arg: None });
    assert!(
        !effects.iter().any(|e| matches!(e, Effect::Send(_))),
        "{effects:?}"
    );
    assert_eq!(model.input(), "one\ntwo");
}

#[test]
fn a_command_leaves_the_held_send() {
    let mut model = catching_up(1);
    type_text(&mut model, "x");
    replay(&mut model, [1]);
    assert_ne!(run_command(&mut model, "/world-connect"), []);
    assert_eq!(model.input(), "");
    let effects = run_command(&mut model, "look");
    assert_eq!(model.input(), "look");
    assert!(
        !effects.iter().any(|e| matches!(e, Effect::Send(_))),
        "{effects:?}"
    );
}

#[test]
fn a_send_in_another_world_leaves_the_held_send() {
    let mut model = cut_line();
    press(&mut model, KeyCode::Right, Modifiers::ALT);
    assert_eq!(
        support::sends_of(&run_command(&mut model, "hi")),
        [("beta/bryn", "hi")]
    );
    press(&mut model, KeyCode::Left, Modifiers::ALT);
    assert_eq!(enter(&mut model), []);
    assert_eq!(
        support::sends_of(&enter(&mut model)),
        [("alpha/aria", "secret")]
    );
}

#[test]
fn a_load_with_no_world_in_focus_holds_the_first_send() {
    let mut model = support::clocked(Client::starting());
    stream(&mut model, reset_to(1, 1));
    type_text(&mut model, "x");
    replay(&mut model, [1]);
    let listed = || Msg::Listed(Ok(vec![world_of("alpha/aria")]));
    update(&mut model, listed());
    update(&mut model, listed());
    type_text(&mut model, "look");
    assert_eq!(enter(&mut model), []);
    assert_eq!(
        support::sends_of(&enter(&mut model)),
        [("alpha/aria", "look")]
    );
}

#[test]
fn a_late_answer_during_a_catch_up() {
    let mut model = model();
    probe(&mut model, &incomplete());
    stream(&mut model, reset_to(1, 1));
    feed(&mut model, b"\x1b_Gi=31;");
    replay(&mut model, [1]);
    feed(&mut model, b"OK\x1b\\\x1b[?62;22c");
    assert_eq!(model.input(), "");
}

/// A change of the event stream.
#[derive(Clone, Copy, Debug)]
enum Change {
    /// A Reset to a journal that ends at this number.
    Reset(u64),
    /// The end of the stream.
    Lost,
    /// A resume whose last number is this far past the last event that the client read.
    Resumed(u64),
    /// An event this far past the last one.
    Event(u64),
}

fn change() -> impl proptest::strategy::Strategy<Value = Change> {
    use proptest::prelude::*;
    prop_oneof![
        1 => (0u64..6).prop_map(Change::Reset),
        1 => Just(Change::Lost),
        1 => (0u64..4).prop_map(Change::Resumed),
        6 => (1u64..3).prop_map(Change::Event),
    ]
}

/// The two worlds with a border between the outputs, and the column and the row of a cell of the
/// border. A frame of 80 by 24 is drawn.
fn bordered() -> (Client, (u16, u16)) {
    let mut model = model();
    with_layouts(&mut model, support::sidebar_lines(), &[]);
    draw_at(&mut model, 80, 24);
    let notices = mu_tui::solved_now(&model)
        .pane_of(&block("notices"))
        .expect("the pane of the notices")
        .area;
    (model, (notices.x - 1, notices.y + 3))
}

/// A report of the mouse in a cell.
fn mouse_at(kind: MouseEventKind, (column, row): (u16, u16)) -> Msg {
    Msg::Terminal(TermEvent::Mouse(MouseEvent {
        kind,
        column,
        row,
        modifiers: Modifiers::NONE,
    }))
}

#[test]
fn a_press_on_the_border_moves_it_with_no_catch_up() {
    let (mut model, border) = bordered();
    let before = model.layout().lines();
    update(
        &mut model,
        mouse_at(MouseEventKind::Down(MouseButton::Left), border),
    );
    let to = (border.0 - 9, border.1);
    update(
        &mut model,
        mouse_at(MouseEventKind::Drag(MouseButton::Left), to),
    );
    assert_ne!(model.layout().lines(), before);
}

/// Presses the border, gives `news` to the core alone, and drags and releases the button before
/// the model takes the change of `news`. Asserts that the drag moves and saves nothing.
fn assert_no_drag_behind(news: Vec<mu_model::Input>) {
    let (mut model, border) = bordered();
    let to = (border.0 - 9, border.1);
    let left = MouseButton::Left;
    update(&mut model, mouse_at(MouseEventKind::Down(left), border));
    for input in news {
        model.port.feed(input);
    }
    let core = model.core.clone();
    let before = core.snapshot().layout.layout.lines();
    let Msg::Terminal(drag) = mouse_at(MouseEventKind::Drag(left), to) else {
        unreachable!("a report of the mouse")
    };
    mu_tui::update_at(&mut model, 0, mu_tui::Msg::Terminal(drag));
    let effects = update(&mut model, mouse_at(MouseEventKind::Up(left), to));
    let after = core.snapshot();
    assert_eq!(
        (after.edit, after.layout.layout.lines()),
        (None, before.clone())
    );
    assert_eq!(model.layout().lines(), before);
    let saves = |effect: &Effect| matches!(effect, Effect::SaveLayout { .. });
    assert!(!effects.iter().any(saves), "{effects:?}");
}

#[test]
fn a_drag_behind_a_moved_focus_moves_nothing() {
    let worlds = vec![world_of("beta/bryn")];
    assert_no_drag_behind(vec![mu_model::Input::Listed(Ok(worlds))]);
}

#[test]
fn a_drag_behind_a_new_configuration_moves_nothing() {
    let lines = [
        "output",
        "editor below main",
        "output as west right of main",
    ];
    let config = GetClientConfigResponse {
        store_hash: "h9".to_owned(),
        revision: "r9".to_owned(),
        ..layouts(&lines, &[])
    };
    assert_no_drag_behind(vec![
        mu_model::Input::Event(ClientEvent::StoreHash("h9".to_owned().into())),
        mu_model::Input::Config(Ok(Box::new(config))),
    ]);
}

/// An input of a catch-up that is not a quit, with more of the inputs that act on a screen with
/// the border at `border`.
fn input_of_a_catch_up(border: (u16, u16)) -> impl proptest::strategy::Strategy<Value = Msg> {
    use proptest::prelude::*;
    let to = (border.0 - 9, border.1);
    let acts = proptest::sample::select(vec![
        mouse_at(MouseEventKind::Down(MouseButton::Left), border),
        mouse_at(MouseEventKind::Drag(MouseButton::Left), to),
        mouse_at(MouseEventKind::Up(MouseButton::Left), to),
        mouse_at(MouseEventKind::ScrollUp, (5, 6)),
        // The title row of the notices, and the tab of the second world.
        mouse_at(
            MouseEventKind::Down(MouseButton::Left),
            (border.0 + 2, border.1 - 3),
        ),
        mouse_at(MouseEventKind::Down(MouseButton::Left), (15, 0)),
        mouse_at(MouseEventKind::Up(MouseButton::Left), (15, 0)),
        Msg::Terminal(TermEvent::Key(termina::event::KeyEvent::new(
            KeyCode::Home,
            Modifiers::ALT,
        ))),
    ]);
    prop_oneof![acts, input_that_is_not_quit()]
}

proptest::proptest! {
    #[test]
    fn a_catch_up_ends_at_the_last_number(changes in proptest::collection::vec(change(), 1..40)) {
        let mut model = model();
        let mut read = 0;
        let mut target: Option<u64> = None;
        for change in changes {
            let item = match change {
                Change::Reset(last) => {
                    read = 0;
                    target = Some(last);
                    reset_to(1, last)
                }
                Change::Lost => ClientEvent::Lost(mu_client::LostCause::Ended),
                Change::Resumed(more) => {
                    target = target.map(|_| read + more);
                    ClientEvent::Resumed { last_seq: read + more }
                }
                Change::Event(step) => {
                    read += step;
                    numbered("alpha/aria", read)
                }
            };
            target = target.filter(|last| read < *last);
            proptest::prop_assert_eq!(stream(&mut model, item), target.is_none());
        }
    }

    #[test]
    fn frames_during_a_catch_up(
        inputs in proptest::collection::vec(input_that_is_not_quit(), 0..8),
        last in 1u64..8,
    ) {
        let mut model = catching_up(last);
        for seq in 1..last {
            stream(&mut model, numbered("alpha/aria", seq));
            proptest::prop_assert!(!needs_frame(&model, false));
            for input in inputs.clone() {
                update(&mut model, input);
                proptest::prop_assert!(!needs_frame(&model, false));
            }
            update(&mut model, Msg::Loading);
            proptest::prop_assert!(needs_frame(&model, true));
        }
        stream(&mut model, numbered("alpha/aria", last));
        for input in inputs {
            proptest::prop_assert!(needs_frame(&model, false));
            update(&mut model, input);
        }
    }

    #[test]
    fn no_input_acts_during_a_catch_up(
        inputs in proptest::collection::vec(input_of_a_catch_up(bordered().1), 1..16),
        frames in proptest::bool::ANY,
    ) {
        let (mut quiet, _) = bordered();
        let (mut model, _) = bordered();
        stream(&mut quiet, reset_to(1, 60));
        stream(&mut model, reset_to(1, 60));
        // Both drop text, so both warn and hold a send, whatever the inputs drop.
        type_text(&mut quiet, "x");
        type_text(&mut model, "x");
        // More lines than the pane has rows, so that the wheel and Alt+Home have an effect.
        replay(&mut quiet, 1..=40);
        replay(&mut model, 1..=40);
        for (seq, input) in (41..).zip(inputs) {
            replay(&mut quiet, [seq]);
            replay(&mut model, [seq]);
            if frames {
                draw_at(&mut model, 80, 24);
            }
            proptest::prop_assert_eq!(update(&mut model, input), []);
        }
        replay(&mut quiet, 57..=60);
        replay(&mut model, 57..=60);
        proptest::prop_assert_eq!(model.layout().lines(), quiet.layout().lines());
        proptest::prop_assert_eq!(model.input(), quiet.input());
        proptest::prop_assert_eq!(model.input_block(), quiet.input_block());
        // The frame shows the current world and the scroll position.
        proptest::prop_assert_eq!(draw_at(&mut model, 80, 24), draw_at(&mut quiet, 80, 24));
    }
}

// The tables of a layout: what an output shows and omits, `/output-set` and `/quiet-set`.

const COMMS_BESIDE: &[&str] = &[
    "output",
    "editor below main",
    "output as comms right of main",
    "[outputs.comms]",
    r#"show = ["chan-*"]"#,
    r#"omit = ["chan-ooc"]"#,
];

/// An output `comms` right of `main` that shows `chan-*` of every world.
const COMMS_OF_EVERY_WORLD: &[&str] = &[
    "output",
    "editor below main",
    "output as comms right of main",
    "[outputs.comms]",
    r#"show = ["chan-*"]"#,
    r#"worlds = ["*"]"#,
];

/// The rows of the pane of `main` that end with `end`.
fn main_ends(model: &mut Client, end: &str) -> usize {
    count(&rows_of(model, "main"), |row| row.ends_with(end))
}

#[test]
fn a_page_stays_out_of_main() {
    let mut model = model();
    with_layouts(
        &mut model,
        &[
            "output",
            "editor below main",
            "output as pages right of main",
            "[outputs.main]",
            r#"omit = ["pages"]"#,
        ],
        &[],
    );
    send_line(
        &mut model,
        "alpha/aria",
        "Bob pages: hi",
        &["pages", "main"],
    );
    let shown =
        |model: &mut Client, name| count(&rows_of(model, name), |row| row == "Bob pages: hi");
    assert_eq!(
        (shown(&mut model, "pages"), shown(&mut model, "main")),
        (1, 0)
    );
}

#[test]
fn a_channel_left_out_of_a_wildcard() {
    let mut model = model();
    with_layouts(&mut model, COMMS_BESIDE, &[]);
    send_line(&mut model, "alpha/aria", "one", &["chan-public"]);
    send_line(&mut model, "alpha/aria", "two", &["chan-ooc"]);
    assert_eq!(rows_of(&mut model, "comms"), ["one"]);
}

#[test]
fn a_line_that_each_output_omits_names_the_omitted_stream() {
    let mut model = model();
    with_layouts(
        &mut model,
        &[
            "output",
            "editor below main",
            "[outputs.main]",
            r#"omit = ["pages"]"#,
        ],
        &[],
    );
    send_line(
        &mut model,
        "alpha/aria",
        "Bob pages: hi",
        &["pages", "main"],
    );
    support::dismiss(&mut model);
    assert_eq!(
        (
            hints_of(&mut model, "alpha/aria", "pages"),
            hints_of(&mut model, "alpha/aria", "main"),
            main_ends(&mut model, "Bob pages: hi")
        ),
        (1, 0, 0)
    );
}

#[test]
fn an_omitted_stream_that_is_quiet_gives_nothing() {
    let mut model = model();
    with_layouts(
        &mut model,
        &[
            "output",
            "editor below main",
            r#"quiet = ["sent", "chan-ooc"]"#,
            "[outputs.main]",
            r#"show = ["main", "notices", "chan-*"]"#,
            r#"omit = ["chan-ooc"]"#,
        ],
        &[],
    );
    send_line(&mut model, "alpha/aria", "[Ooc] two", &["chan-ooc", "main"]);
    let screen = whole_screen(&mut model);
    assert!(
        !screen.contains("chan-ooc") && !screen.contains("[Ooc]"),
        "{screen}"
    );
}

#[test]
fn a_table_of_no_line_takes_no_line() {
    let mut model = model();
    with_layouts(
        &mut model,
        &[
            "output",
            "editor below main",
            "[outputs.gone]",
            r#"show = ["pages"]"#,
        ],
        &[],
    );
    send_line(&mut model, "alpha/aria", "Ann pages: yo", &["pages"]);
    support::dismiss(&mut model);
    assert_eq!(hints_of(&mut model, "alpha/aria", "pages"), 1);
}

#[test]
fn a_bad_table_from_the_server_keeps_the_layout() {
    let mut model = model();
    with_layouts(
        &mut model,
        &[
            "output",
            "editor below main",
            "[outputs.main]",
            r#"show = ["!chan"]"#,
        ],
        &[],
    );
    assert_eq!(model.layout().lines(), DEFAULT[..4]);
    let rows = rows_of(&mut model, "main");
    assert!(
        rows.iter()
            .any(|row| support::is_error(row) && row.contains("layout")),
        "{rows:?}"
    );
}

#[test]
fn name_the_streams_of_a_new_pane() {
    let mut model = laptop();
    run_command(&mut model, "/block-place output as comms right of main");
    let version = LayoutVersion::named("v1".to_owned());
    update(&mut model, Msg::LayoutSaved(Ok(version)));
    let effects = run_command(&mut model, "/output-set comms show chan-*, pages");
    let saved = effects.iter().find_map(|effect| match effect {
        Effect::SaveLayout { plan, .. } => plan.outputs.get("comms"),
        _ => None,
    });
    assert_eq!(
        saved.and_then(|table| table.show.clone()),
        Some(texts(&["chan-*", "pages"]))
    );
    run_command(&mut model, "/output-set comms");
    let screen = whole_screen(&mut model);
    assert!(screen.contains(r#"show = ["chan-*", "pages"]"#), "{screen}");
}

#[test]
fn back_to_the_default_drops_the_table() {
    let mut model = laptop();
    with_layouts(&mut model, COMMS_BESIDE, &[]);
    run_command(&mut model, "/output-set comms show");
    run_command(&mut model, "/output-set comms omit");
    assert!(model.layout().outputs().is_empty());
}

#[test]
fn the_table_of_an_absent_output_is_refused_with_its_checked_name() {
    let mut model = laptop();
    run_command(&mut model, "/output-set COMMS");
    let warnings = model.notices_of(Level::Warning);
    assert!(
        warnings.contains(&"comms: no output of the layout has this name"),
        "{warnings:?}"
    );
}

#[test]
fn a_table_change_that_is_refused_changes_nothing() {
    for (command, word) in [
        ("/output-set comm show chan-*", "comm"),
        ("/output-set main omit notices", "notices"),
        ("/output-set main omit !pages", "!pages"),
        ("/output-set main worlds some", "worlds"),
        (
            "/block-place output as comms showing chan-* right of main",
            "showing",
        ),
        ("/quiet-set !sent", "!sent"),
    ] {
        let mut model = laptop();
        let effects = run_command(&mut model, command);
        let warnings = model.notices_of(Level::Warning);
        assert_eq!(effects, [], "{command}");
        assert_eq!(model.layout().lines(), DEFAULT[..4], "{command}");
        assert!(model.layout().outputs().is_empty(), "{command}");
        assert!(
            warnings.iter().any(|line| line.contains(word)),
            "{command}: {warnings:?}"
        );
    }
}

#[test]
fn a_hidden_output_keeps_its_table() {
    let mut model = laptop();
    with_layouts(&mut model, COMMS_OF_EVERY_WORLD, &[]);
    let table = model.layout().outputs().clone();
    run_command(&mut model, "/block-hide comms");
    run_command(&mut model, "/block-place output as comms right of main");
    assert_eq!(model.layout().outputs(), &table);
}

/// The table of the output `name` of the layout on the screen.
fn table_of(model: &Client, name: &str) -> mu_config::layout::OutputTable {
    model
        .layout()
        .table(&mu_config::layout::BlockName::new(name).expect("a name"))
}

#[test]
fn a_list_of_worlds() {
    let mut model = laptop();
    run_command(&mut model, "/block-place output as comms right of main");
    let version = LayoutVersion::named("v1".to_owned());
    update(&mut model, Msg::LayoutSaved(Ok(version)));
    let effects = run_command(&mut model, "/output-set comms worlds alpha/*, beta/bryn");
    let saved = effects.iter().find_map(|effect| match effect {
        Effect::SaveLayout { plan, .. } => plan.outputs.get("comms"),
        _ => None,
    });
    assert_eq!(
        saved.and_then(|table| table.worlds.clone()),
        Some(texts(&["alpha/*", "beta/bryn"]))
    );
    run_command(&mut model, "/output-set comms");
    let screen = whole_screen(&mut model);
    assert!(
        screen.contains(r#"worlds = ["alpha/*", "beta/bryn"]"#),
        "{screen}"
    );
}

#[test]
fn every_world_by_a_word() {
    let mut model = laptop();
    with_layouts(&mut model, COMMS_BESIDE, &[]);
    run_command(&mut model, "/output-set comms worlds all");
    run_command(&mut model, "/output-set comms");
    let screen = whole_screen(&mut model);
    assert!(screen.contains(r#"worlds = ["*"]"#), "{screen}");
}

#[test]
fn back_to_the_current_world() {
    let mut model = laptop();
    with_layouts(&mut model, COMMS_OF_EVERY_WORLD, &[]);
    run_command(&mut model, "/output-set comms worlds current");
    let table = table_of(&model, "comms");
    assert_eq!(
        (table.show.map(|show| show.to_texts()), table.worlds),
        (Some(texts(&["chan-*"])), None)
    );
}

/// Runs `command` on the layout `lines`, and asserts that it gives a warning that holds `word`,
/// no effect and no change of the layout.
fn refused_on(lines: &[&str], command: &str, word: &str) {
    let mut model = laptop();
    with_layouts(&mut model, lines, &[]);
    let before = model.layout().clone();
    let effects = run_command(&mut model, command);
    let warnings = model.notices_of(Level::Warning);
    assert_eq!(effects, [], "{command}");
    assert_eq!(model.layout(), &before, "{command}");
    assert!(
        warnings.iter().any(|line| line.contains(word)),
        "{command}: {warnings:?}"
    );
}

#[test]
fn a_list_of_worlds_for_main() {
    refused_on(DEFAULT, "/output-set main worlds all", "worlds");
}

#[test]
fn a_bad_world_pattern() {
    refused_on(COMMS_BESIDE, "/output-set comms worlds alpha", "alpha");
}

#[test]
fn worlds_with_no_value() {
    refused_on(COMMS_BESIDE, "/output-set comms worlds", "worlds");
}

#[test]
fn a_command_that_narrows_the_only_notices_output() {
    let mut model = laptop();
    with_layouts(
        &mut model,
        &[
            "output as side",
            "editor below side",
            "[outputs.side]",
            r#"show = ["pages", "notices"]"#,
            r#"worlds = ["*"]"#,
        ],
        &[],
    );
    run_command(&mut model, "/output-set side worlds alpha/*");
    let rows = rows_of(&mut model, "side");
    assert!(
        rows.iter()
            .any(|row| row.contains("🔶") && row.contains("notices")),
        "{rows:?}"
    );
    assert_eq!(
        table_of(&model, "side").worlds.map(|list| list.to_texts()),
        Some(texts(&["*"]))
    );
}

#[test]
fn set_and_print_the_quiet_streams() {
    let mut model = laptop();
    run_command(&mut model, "/quiet-set sent chan-*");
    run_command(&mut model, "/quiet-set");
    let screen = whole_screen(&mut model);
    assert!(screen.contains(r#"quiet = ["sent", "chan-*"]"#), "{screen}");
}

#[test]
fn no_quiet_stream_gives_the_notice_of_sent() {
    let mut model = laptop();
    run_command(&mut model, "/quiet-set -");
    send_echo(&mut model, "alpha/aria", "hello");
    support::dismiss(&mut model);
    assert_eq!(hints_of(&mut model, "alpha/aria", "sent"), 1);
}

#[test]
fn the_plan_shows_the_quiet_streams_and_the_tables() {
    let mut model = laptop();
    with_layouts(&mut model, COMMS_BESIDE, &[]);
    run_command(&mut model, "/quiet-set sent");
    run_command(&mut model, "/plan-show");
    let screen = whole_screen(&mut model);
    let places = [
        "3. output as comms right of main",
        r#"quiet = ["sent"]"#,
        "[outputs.comms]",
        r#"omit = ["chan-ooc"]"#,
    ]
    .map(|line| screen.find(line));
    assert!(
        places.iter().all(Option::is_some) && places.is_sorted(),
        "{places:?}: {screen}"
    );
}

#[test]
fn a_rewrite_keeps_the_quiet_streams_and_the_tables() {
    let mut model = laptop();
    with_layouts(
        &mut model,
        &[
            "output",
            "output as notices right of main",
            "tabs above notices",
            "editor at bottom",
            r#"quiet = ["sent"]"#,
            "[outputs.notices]",
            r#"show = ["notices", "pages"]"#,
        ],
        &[],
    );
    let kept = (
        model.layout().quiet().clone(),
        model.layout().outputs().clone(),
    );
    run_command(&mut model, "/block-hide notices");
    assert_eq!(
        (
            model.layout().quiet().clone(),
            model.layout().outputs().clone()
        ),
        kept
    );
}

#[test]
fn a_new_pane_of_all_the_worlds_names_the_owner_of_a_notice() {
    let mut model = laptop();
    run_command(&mut model, "/block-place output as notices right of main");
    run_command(&mut model, "/output-set notices worlds all");
    run_command(&mut model, "/world-switch nowhere/nobody");
    // The pane is narrow, so the notice takes two rows.
    let notice = rows_of(&mut model, "notices").join(" ");
    assert!(
        notice.starts_with("alpha/aria: 🔶 ") && notice.contains("nowhere/nobody"),
        "{notice}"
    );
}

/// The kept error notices of `model` that name a loss of the server.
fn losses(model: &Client) -> Vec<&str> {
    model
        .notices_of(Level::Error)
        .into_iter()
        .filter(|text| text.starts_with("the client lost the server: "))
        .collect()
}

/// The count of the rows of `main` that name a loss of the server, with no alert bar over them.
fn loss_rows(model: &mut Client) -> usize {
    support::dismiss(model);
    block_rows(model, "main")
        .iter()
        .filter(|row| row.contains("the client lost the server: "))
        .count()
}

fn lost_with(cause: mu_client::LostCause) -> Msg {
    Msg::Client(ClientEvent::Lost(cause))
}

#[test]
fn a_clean_end_names_the_closed_stream() {
    let mut model = model();
    update(&mut model, lost_with(mu_client::LostCause::Ended));
    assert_eq!(
        losses(&model),
        ["the client lost the server: the server closed the stream"]
    );
}

#[test]
fn an_error_of_the_stream_names_its_text() {
    let mut model = model();
    let error = mu_client::ClientError::Failed {
        code: mu_client::Code::Unavailable,
        message: "connection reset".to_owned(),
    };
    update(&mut model, lost_with(mu_client::LostCause::Failed(error)));
    assert_eq!(
        losses(&model),
        ["the client lost the server: unavailable: connection reset"]
    );
}

#[test]
fn a_second_loss_adds_no_notice() {
    let mut model = model();
    update(&mut model, lost_with(mu_client::LostCause::Ended));
    update(&mut model, lost_with(mu_client::LostCause::Ended));
    assert_eq!(losses(&model).len(), 1);
}

#[test]
fn a_loss_after_a_resume_adds_a_notice() {
    let mut model = model();
    update(&mut model, lost_with(mu_client::LostCause::Ended));
    update(
        &mut model,
        Msg::Client(ClientEvent::Resumed { last_seq: 0 }),
    );
    update(&mut model, lost_with(mu_client::LostCause::Ended));
    assert_eq!((losses(&model).len(), loss_rows(&mut model)), (2, 2));
}

#[test]
fn the_notice_of_a_loss_stays_after_a_reset() {
    // Only a Reset after a first journal clears the panes.
    let mut model = catching_up(3);
    replay(&mut model, 1..=3);
    update(&mut model, lost_with(mu_client::LostCause::Ended));
    update(&mut model, Msg::Client(reset_to(1, 3)));
    replay(&mut model, 1..=3);
    assert_eq!((losses(&model).len(), loss_rows(&mut model)), (1, 1));
}

// The changes of the core.

/// Takes the next change of the core of `model` and gives it to no one, as a full queue does.
fn drop_change(model: &Client) {
    assert!(model.port.take().change.is_some());
}

/// Feeds the line `text` of `alpha/aria` to the core of `model`.
fn feed_line(model: &Client, text: &str) {
    let line = support::game_event("alpha/aria", text, &[]);
    model.port.feed(mu_model::Input::Event(line));
}

#[test]
fn a_gap_takes_a_new_snapshot() {
    let mut model = model();
    let seen = model.core.snapshot().seen();
    model.core.run(seen, mu_model::Command::FocusNext);
    drop_change(&model);
    assert_eq!(model.focused(), Some("alpha/aria"));
    // The next change names no focus, but its number shows the gap.
    update(&mut model, game_line("alpha/aria", "A bell rings.", &[]));
    assert_eq!(model.focused(), Some("beta/bryn"));
}

/// Moves the focus of the core to `beta/bryn`. The client still shows `alpha/aria`, because the change
/// does not reach it.
fn move_the_core(model: &Client) {
    let seen = model.core.snapshot().seen();
    model.core.run(seen, mu_model::Command::FocusNext);
    drop_change(model);
    assert_eq!(
        (model.focused(), model.core.snapshot().focus),
        (Some("alpha/aria"), Some(id("beta/bryn")))
    );
}

/// The call that connects `alpha/aria`.
fn connect_aria() -> Effect {
    Effect::Connect {
        world: "alpha/aria".to_owned(),
    }
}

#[test]
fn esc_keeps_an_alert_that_the_screen_did_not_show() {
    let mut model = model();
    run_command(&mut model, "/nosuch");
    assert!(model.shows_an_alert());
    model.port.feed(mu_model::Input::Control {
        world: id("alpha/aria"),
        result: Err(support::ControlError::Failed("boom".to_owned())),
    });
    while model.port.take().change.is_some() {}
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    let alert = model.core.snapshot().alert.expect("the newer alert");
    assert!(alert.notice.text.contains("boom"), "{alert:?}");
}

#[test]
fn a_key_connects_the_world_on_the_screen() {
    let mut keymap = mu_tui::Keymap::default();
    keymap.bind(
        mu_tui::Chord::with(KeyCode::Char('c'), Modifiers::ALT),
        mu_tui::EntryId::named("world-connect").expect("world-connect"),
    );
    let mut model = model().with_keymap(keymap);
    move_the_core(&model);
    let effects = press(&mut model, KeyCode::Char('c'), Modifiers::ALT);
    assert_eq!(effects, [connect_aria()]);
}

#[test]
fn a_typed_command_is_for_the_world_on_the_screen() {
    let mut model = model();
    type_text(&mut model, "/world-connect");
    move_the_core(&model);
    let effects = press(&mut model, KeyCode::Enter, Modifiers::NONE);
    assert!(effects.contains(&connect_aria()), "{effects:?}");
}

#[test]
fn a_dropped_line_change_fills_the_window() {
    let mut model = model();
    draw_at(&mut model, 80, 24);
    feed_line(&model, "one");
    drop_change(&model);
    update(&mut model, game_line("alpha/aria", "two", &[]));
    assert_eq!(rows_of(&mut model, "main"), ["one", "two"]);
}

#[test]
fn the_drop_of_the_last_change_takes_a_new_snapshot() {
    let mut model = model();
    feed_line(&model, "one");
    drop_change(&model);
    assert_eq!(mu_tui::update_at(&mut model, 0, mu_tui::Msg::Behind), []);
    assert_eq!(rows_of(&mut model, "main"), ["one"]);
}

#[test]
fn a_lost_surface_ends_the_client_with_no_question() {
    let mut model = model();
    type_text(&mut model, "hi");
    assert_eq!(model.lose_surface(), [Effect::Quit]);
}

#[test]
fn a_returned_text_fills_the_editor() {
    let mut model = model();
    type_text(&mut model, "hi");
    let effects = press(&mut model, KeyCode::Enter, Modifiers::NONE);
    let send = support::send_of(&effects);
    assert_eq!(model.input(), "");
    update(&mut model, Msg::Reply(support::refused(&send, "down")));
    assert_eq!(model.input(), "hi");
}

#[test]
fn a_returned_text_waits_in_an_editor_of_the_layout_of_its_world() {
    let mut model = model();
    let lines = ["output", "editor as notes below main"];
    model.apply_config(layout_config(&lines, &[], &[], &[]));
    type_text(&mut model, "hi");
    let effects = press(&mut model, KeyCode::Enter, Modifiers::NONE);
    let send = support::send_of(&effects);
    update(&mut model, listed(&["beta/bryn"]));
    update(&mut model, Msg::Reply(support::refused(&send, "down")));
    update(&mut model, listed(&["alpha/aria", "beta/bryn"]));
    assert_eq!(model.input_of("alpha/aria").as_deref(), Some("hi"));
}

/// A client with the text `a b c` in the editor of `alpha/aria`. Its core took a list without that
/// world, so `beta/bryn` with the history `xy` is the current world there. The model did not take
/// the change yet.
fn behind_a_moved_focus() -> Client {
    let mut model = model();
    for text in ["/world-switch beta/bryn", "xy", "/world-switch alpha/aria"] {
        run_command(&mut model, text);
    }
    type_text(&mut model, "a b c");
    let worlds = vec![world_of("beta/bryn")];
    model.port.feed(mu_model::Input::Listed(Ok(worlds)));
    model
}

/// Gives the key `code` to the model before the changes of the core.
fn press_first(model: &mut Client, code: KeyCode) {
    let key = termina::event::KeyEvent::new(code, Modifiers::NONE);
    mu_tui::update_at(model, 0, mu_tui::Msg::Terminal(TermEvent::Key(key)));
}

#[test]
fn a_walk_stays_in_the_world_of_its_editor() {
    let mut model = behind_a_moved_focus();
    press_first(&mut model, KeyCode::Up);
    press(&mut model, KeyCode::Down, Modifiers::NONE);
    update(&mut model, listed(&["alpha/aria", "beta/bryn"]));
    let texts = ["alpha/aria", "beta/bryn"].map(|world| model.input_of(world).unwrap());
    // The text of the walk stays in the editor where the walk began.
    assert_eq!(texts, ["/world-switch beta/bryn", ""]);
}

#[test]
fn a_line_never_goes_to_another_world() {
    let mut model = behind_a_moved_focus();
    press_first(&mut model, KeyCode::Enter);
    update(&mut model, listed(&["alpha/aria", "beta/bryn"]));
    let bryn = model.history("beta/bryn").unwrap();
    assert_eq!(
        (
            model.input_of("alpha/aria").as_deref(),
            bryn.contains(&"a b c")
        ),
        (Some("a b c"), false)
    );
}

// The tabs of a pane with a group.

/// The layout of the tabs: `comms` right of `main` with the streams `chan-*`, with the table
/// lines `table` after `[outputs.comms]`.
fn comms_lines(table: &[&'static str]) -> Vec<&'static str> {
    let mut lines = vec![
        "output",
        "editor below main",
        "output as comms right of main, 60%",
        "[outputs.comms]",
        r#"show = ["chan-*"]"#,
    ];
    lines.extend(table);
    lines
}

/// A model whose layout has `comms` with `group = "stream"`, after the lines `[Public] Bob: hi`
/// and `[Weather] Rain`.
fn with_comms() -> Client {
    let mut model = model();
    with_layouts(&mut model, &comms_lines(&[r#"group = "stream""#]), &[]);
    send_line(
        &mut model,
        "alpha/aria",
        "[Public] Bob: hi",
        &["chan-public"],
    );
    send_line(
        &mut model,
        "alpha/aria",
        "[Weather] Rain",
        &["chan-weather"],
    );
    model
}

/// The title row of the pane of `name`.
fn title_row(model: &mut Client, name: &str) -> String {
    block_rows(model, name).first().cloned().unwrap_or_default()
}

/// The line `text` of a page of the game of `world` with the other persons `persons`.
fn page_line(model: &mut Client, world: &str, text: &str, persons: &[&str]) {
    let ClientEvent::Event(mut event) = support::game_event(world, text, &["pages"]) else {
        unreachable!("a game event");
    };
    event.page_names = persons.iter().map(ToString::to_string).collect();
    update(model, Msg::Client(ClientEvent::Event(event)));
}

/// Whether a row of the pane of `name` contains `text`.
fn pane_shows(model: &mut Client, name: &str, text: &str) -> bool {
    block_rows(model, name).iter().any(|row| row.contains(text))
}

#[test]
fn one_text_pane_with_a_group() {
    let mut model = model();
    with_layouts(
        &mut model,
        &[
            "output",
            "editor below main",
            "[outputs.main]",
            r#"group = "stream""#,
        ],
        &[],
    );
    assert_eq!(title_row(&mut model, "main"), "[main] | [all]");
}

#[test]
fn all_lines_in_the_tab_all() {
    let mut model = with_comms();
    assert_eq!(
        title_row(&mut model, "comms"),
        "[comms] | [all] chan-public chan-weather"
    );
    assert!(pane_shows(&mut model, "comms", "[Public] Bob: hi"));
    assert!(pane_shows(&mut model, "comms", "[Weather] Rain"));
}

#[test]
fn an_output_with_no_group_has_no_tabs() {
    let mut model = model();
    with_layouts(&mut model, &comms_lines(&[]), &[]);
    send_line(
        &mut model,
        "alpha/aria",
        "[Public] Bob: hi",
        &["chan-public"],
    );
    assert_eq!(title_row(&mut model, "comms"), "[comms]");
}

#[test]
fn a_click_on_a_tab() {
    let mut model = with_comms();
    let title = title_row(&mut model, "comms");
    let (left, _, top, _) = support::rect_of(&model, "comms");
    let at = title
        .find("chan-weather")
        .expect("the tab in the title row");
    let column = left - 1 + u16::try_from(at).expect("a column") + 2;
    mouse(
        &mut model,
        MouseEventKind::Down(MouseButton::Left),
        column,
        top - 1,
    );
    mouse(
        &mut model,
        MouseEventKind::Up(MouseButton::Left),
        column,
        top - 1,
    );
    assert_eq!(
        title_row(&mut model, "comms"),
        "[comms] | all chan-public [chan-weather]"
    );
    assert!(pane_shows(&mut model, "comms", "[Weather] Rain"));
    assert!(!pane_shows(&mut model, "comms", "[Public] Bob: hi"));
}

#[test]
fn a_click_on_the_divider_changes_nothing() {
    let mut model = with_comms();
    let title = title_row(&mut model, "comms");
    let (left, _, top, _) = support::rect_of(&model, "comms");
    let at = title.find('|').expect("the divider");
    let column = left - 1 + u16::try_from(at).expect("a column");
    mouse(
        &mut model,
        MouseEventKind::Down(MouseButton::Left),
        column,
        top - 1,
    );
    mouse(
        &mut model,
        MouseEventKind::Up(MouseButton::Left),
        column,
        top - 1,
    );
    assert_eq!(title_row(&mut model, "comms"), title);
}

#[test]
fn pane_next_leaves_the_tab() {
    let mut model = model();
    with_layouts(
        &mut model,
        &[
            "output",
            "editor below main",
            "output as notices with main",
            "[outputs.main]",
            r#"show = ["main", "chan-*"]"#,
            r#"group = "stream""#,
        ],
        &[],
    );
    send_line(
        &mut model,
        "alpha/aria",
        "[Public] Bob: hi",
        &["chan-public"],
    );
    run_command(&mut model, "/pane-tab-next");
    run_command(&mut model, "/pane-next");
    assert_eq!(title_row(&mut model, "notices"), "main [notices]");
    run_command(&mut model, "/pane-next");
    assert_eq!(
        title_row(&mut model, "main"),
        "[main] notices | all [chan-public]"
    );
}

#[test]
fn step_through_the_tabs() {
    let mut model = with_comms();
    let mut titles = Vec::new();
    for _ in 0..3 {
        run_command(&mut model, "/pane-tab-next");
        titles.push(title_row(&mut model, "comms"));
    }
    assert_eq!(
        titles,
        [
            "[comms] | all [chan-public] chan-weather",
            "[comms] | all chan-public [chan-weather]",
            "[comms] | [all] chan-public chan-weather",
        ]
    );
}

#[test]
fn two_panes_with_a_group() {
    let mut model = model();
    with_layouts(
        &mut model,
        &[
            "output",
            "editor below main",
            "output as comms right of main, 60%",
            "output as pages below comms",
            "[outputs.comms]",
            r#"show = ["chan-*"]"#,
            r#"group = "stream""#,
            "[outputs.pages]",
            r#"show = ["pages"]"#,
            r#"group = "player""#,
        ],
        &[],
    );
    send_line(
        &mut model,
        "alpha/aria",
        "[Public] Bob: hi",
        &["chan-public"],
    );
    page_line(&mut model, "alpha/aria", "Bob pages: hi", &["Bob"]);
    run_command(&mut model, "/pane-tab-next");
    assert_eq!(
        title_row(&mut model, "comms"),
        "[comms] | all [chan-public]"
    );
    assert_eq!(title_row(&mut model, "pages"), "[pages] | [all] Bob");
}

/// The tables of `chat` and `dm`, each with a group.
const CHAT_AND_DM: [&str; 6] = [
    "[outputs.chat]",
    r#"show = ["chan-*"]"#,
    r#"group = "stream""#,
    "[outputs.dm]",
    r#"show = ["pages"]"#,
    r#"group = "player""#,
];

/// A model whose layout has the lines `plan` and the tables of [`CHAT_AND_DM`]. The game sent the
/// lines of two channels and a page of each of two persons.
fn with_chat_and_dm(plan: &[&str]) -> Client {
    let mut model = model();
    with_layouts(&mut model, &[plan, CHAT_AND_DM.as_slice()].concat(), &[]);
    for (text, stream) in [
        ("[Public] Bob: hi", "chan-public"),
        ("[Weather] Rain", "chan-weather"),
    ] {
        send_line(&mut model, "alpha/aria", text, &[stream]);
    }
    page_line(&mut model, "alpha/aria", "Bob pages: hi", &["Bob"]);
    page_line(&mut model, "alpha/aria", "Carol pages: yo", &["Carol"]);
    // The scroll keys go by the panes of the last frame.
    drawn(&mut model, 80, 24);
    model
}

/// The model of [`with_chat_and_dm`] with `chat` right of `main`, and `dm` below `chat`.
fn chat_and_dm() -> Client {
    with_chat_and_dm(&[
        "output",
        "editor below main",
        "output as chat right of main, 60%",
        "output as dm below chat",
    ])
}

/// The title rows of `chat` and of `dm`.
fn both_titles(model: &mut Client) -> [String; 2] {
    ["chat", "dm"].map(|name| title_row(model, name))
}

const CHAT_ALL: &str = "[chat] | [all] chan-public chan-weather";
const CHAT_PUBLIC: &str = "[chat] | all [chan-public] chan-weather";
const CHAT_WEATHER: &str = "[chat] | all chan-public [chan-weather]";
const DM_ALL: &str = "[dm] | [all] Bob Carol";
const DM_BOB: &str = "[dm] | all [Bob] Carol";
const DM_CAROL: &str = "[dm] | all Bob [Carol]";

/// Gives the scroll keys to `dm` in the model of [`chat_and_dm`], where it is the second output pane
/// after `main`.
fn scroll_keys_to_dm(model: &mut Client) {
    press(model, KeyCode::Char('s'), Modifiers::ALT);
    press(model, KeyCode::Char('s'), Modifiers::ALT);
    assert_eq!(reversed(&drawn(model, 80, 24)), "[dm]");
}

/// Asserts that `command` shows the warning `text` in the alert bar, on a screen with room for it.
fn warns(model: &mut Client, command: &str, text: &str) {
    run_command(model, command);
    let alert = reversed(&drawn(model, 240, 24));
    assert_eq!(alert.trim_end(), support::warning(text));
    support::dismiss(model);
}

#[test]
fn the_pane_with_the_scroll_keys() {
    let mut model = chat_and_dm();
    scroll_keys_to_dm(&mut model);
    run_command(&mut model, "/pane-tab-next");
    assert_eq!(both_titles(&mut model), [CHAT_ALL, DM_BOB]);
}

#[test]
fn the_pane_with_the_scroll_keys_has_no_tabs() {
    let mut model = chat_and_dm();
    // The pane of the world has the scroll keys by default, and shows no mark for it.
    assert_eq!(reversed(&drawn(&mut model, 80, 24)), "");
    run_command(&mut model, "/pane-tab-next");
    assert_eq!(both_titles(&mut model), [CHAT_PUBLIC, DM_ALL]);
}

#[test]
fn step_back_through_the_tabs() {
    let mut model = with_comms();
    let titles = [(); 3].map(|()| {
        run_command(&mut model, "/pane-tab-prev");
        title_row(&mut model, "comms")
    });
    assert_eq!(
        titles,
        [
            "[comms] | all chan-public [chan-weather]",
            "[comms] | all [chan-public] chan-weather",
            "[comms] | [all] chan-public chan-weather",
        ]
    );
}

#[test]
fn a_step_back_in_the_pane_with_the_scroll_keys() {
    let mut model = chat_and_dm();
    scroll_keys_to_dm(&mut model);
    run_command(&mut model, "/pane-tab-prev");
    assert_eq!(both_titles(&mut model), [CHAT_ALL, DM_CAROL]);
}

#[test]
fn a_step_back_with_only_the_tab_all() {
    let mut model = model();
    with_layouts(&mut model, &comms_lines(&[r#"group = "stream""#]), &[]);
    run_command(&mut model, "/pane-tab-prev");
    assert_eq!(title_row(&mut model, "comms"), "[comms] | [all]");
}

#[test]
fn a_step_back_with_no_pane_with_a_group() {
    let mut model = model();
    warns(
        &mut model,
        "/pane-tab-prev",
        "the screen shows no tabs, so /pane-tab-prev changed nothing",
    );
}

#[test]
fn a_step_of_the_second_pane() {
    let mut model = chat_and_dm();
    run_command(&mut model, "/pane-tab-next dm");
    assert_eq!(both_titles(&mut model), [CHAT_ALL, DM_BOB]);
}

#[test]
fn a_step_back_of_the_second_pane() {
    let mut model = chat_and_dm();
    run_command(&mut model, "/pane-tab-prev dm");
    assert_eq!(both_titles(&mut model), [CHAT_ALL, DM_CAROL]);
}

#[test]
fn another_pane_has_the_scroll_keys() {
    let mut model = chat_and_dm();
    scroll_keys_to_dm(&mut model);
    run_command(&mut model, "/pane-tab-next chat");
    assert_eq!(both_titles(&mut model), [CHAT_PUBLIC, DM_ALL]);
    assert_eq!(reversed(&drawn(&mut model, 80, 24)), "[dm]");
}

#[test]
fn the_name_in_capital_letters() {
    let mut model = chat_and_dm();
    run_command(&mut model, "/pane-tab-next DM");
    assert_eq!(title_row(&mut model, "dm"), DM_BOB);
}

#[test]
fn no_block_has_the_name() {
    let mut model = chat_and_dm();
    warns(
        &mut model,
        "/pane-tab-next notes",
        "no block on the screen is named notes, so /pane-tab-next changed nothing",
    );
    assert_eq!(both_titles(&mut model), [CHAT_ALL, DM_ALL]);
}

#[test]
fn the_block_is_behind_another_one() {
    let mut model = with_chat_and_dm(&[
        "output",
        "editor below main",
        "output as chat right of main, 60%",
        "output as dm with chat",
    ]);
    warns(
        &mut model,
        "/pane-tab-next dm",
        "dm is behind another block, so /pane-tab-next changed nothing",
    );
    assert_eq!(
        title_row(&mut model, "chat"),
        "[chat] dm | [all] chan-public chan-weather"
    );
}

#[test]
fn the_block_has_no_group() {
    let mut model = chat_and_dm();
    warns(
        &mut model,
        "/pane-tab-prev main",
        "main has no tabs, so /pane-tab-prev changed nothing",
    );
    assert_eq!(both_titles(&mut model), [CHAT_ALL, DM_ALL]);
}

#[test]
fn a_text_that_is_no_name_of_a_block() {
    let mut model = chat_and_dm();
    warns(
        &mut model,
        "/pane-tab-next 2",
        "no block on the screen is named 2, so /pane-tab-next changed nothing",
    );
    assert_eq!(both_titles(&mut model), [CHAT_ALL, DM_ALL]);
}

#[test]
fn a_key_and_a_typed_step_take_the_pane_with_the_scroll_keys() {
    let mut model = chat_and_dm();
    scroll_keys_to_dm(&mut model);
    press(&mut model, KeyCode::Char('g'), Modifiers::CONTROL);
    press(&mut model, KeyCode::Char('t'), Modifiers::NONE);
    press(&mut model, KeyCode::Char('n'), Modifiers::NONE);
    assert_eq!(both_titles(&mut model), [CHAT_ALL, DM_BOB]);
    run_command(&mut model, "/pane-tab-next");
    assert_eq!(both_titles(&mut model), [CHAT_ALL, DM_CAROL]);
}

#[test]
fn the_scroll_keys_at_a_stack() {
    // The pane of the world has the scroll keys, and `dm` is in front of `main` there.
    let mut model = with_chat_and_dm(&[
        "output",
        "editor below main",
        "output as chat right of main, 60%",
        "output as dm with main",
    ]);
    run_command(&mut model, "/pane-next");
    run_command(&mut model, "/pane-tab-next");
    assert_eq!(title_row(&mut model, "dm"), format!("main {DM_BOB}"));
    assert_eq!(title_row(&mut model, "chat"), CHAT_ALL);

    // The keys went to the stack while `chat` was in front, and then `dm` came to the front.
    let mut model = with_chat_and_dm(&[
        "output",
        "editor below main",
        "output as chat right of main, 60%",
        "output as dm with chat",
        "[outputs.main]",
        r#"group = "stream""#,
    ]);
    press(&mut model, KeyCode::Char('s'), Modifiers::ALT);
    run_command(&mut model, "/pane-next");
    let main = title_row(&mut model, "main");
    run_command(&mut model, "/pane-tab-next");
    assert_eq!(title_row(&mut model, "dm"), format!("chat {DM_BOB}"));
    assert_eq!(title_row(&mut model, "main"), main);
}

/// A model before its first list of the worlds, whose layout shares the pane `pages` between the
/// worlds. The game of `beta/bryn` sent a page of Bob, so the pane shows its tab with no current
/// world.
fn starting_with_a_shared_tab() -> Client {
    let mut model = Client::starting();
    with_layouts(
        &mut model,
        &[
            "output",
            "editor below main",
            "output as pages right of main",
            "[outputs.pages]",
            r#"show = ["pages"]"#,
            r#"group = "player""#,
            r#"worlds = ["*"]"#,
        ],
        &[],
    );
    page_line(&mut model, "beta/bryn", "Bob pages: hi", &["Bob"]);
    assert_eq!(model.focused(), None);
    assert_eq!(title_row(&mut model, "pages"), "[pages] | [all] bryn:Bob");
    model
}

#[test]
fn the_first_list_between_a_command_and_its_enter() {
    let mut model = starting_with_a_shared_tab();
    type_text(&mut model, "/pane-tab-next");
    // The core has the first current world, and the model did not take that change yet.
    let worlds = ["alpha/aria", "beta/bryn"].map(world_of);
    model
        .port
        .feed(mu_model::Input::Listed(Ok(worlds.to_vec())));
    press_first(&mut model, KeyCode::Enter);
    let screen = screen_rows(&mut model).join("\n");
    let title = title_row(&mut model, "pages");
    assert_eq!(
        (model.focused(), title.as_str(), model.input().as_str()),
        (Some("alpha/aria"), "[pages] | all [bryn:Bob]", ""),
        "{screen}"
    );
}

#[test]
fn no_pane_with_a_group() {
    let mut model = model();
    run_command(&mut model, "/pane-tab-next");
    assert!(pane_shows(&mut model, "main", "no tabs"));
}

#[test]
fn set_and_remove_a_group() {
    let mut model = model();
    run_command(&mut model, "/output-set main group player");
    run_command(&mut model, "/output-set main");
    assert!(pane_shows(&mut model, "main", r#"group = "player""#));
    assert_eq!(title_row(&mut model, "main"), "[main] | [all]");
    run_command(&mut model, "/output-set main group none");
    assert!(!model.layout().outputs().contains_key(&block("main")));
}

#[test]
fn a_bad_group() {
    for text in ["/output-set main group world", "/output-set main group"] {
        let mut model = model();
        let before = model.layout().clone();
        run_command(&mut model, text);
        let warned = block_rows(&mut model, "main")
            .iter()
            .any(|row| support::is_warning(row) && row.contains("group"));
        assert!(warned, "{text}");
        assert_eq!(model.layout(), &before, "{text}");
    }
}

#[test]
fn the_leader_steps_a_tab() {
    let mut model = with_comms();
    press(&mut model, KeyCode::Char('g'), Modifiers::CONTROL);
    press(&mut model, KeyCode::Char('t'), Modifiers::NONE);
    press(&mut model, KeyCode::Char('n'), Modifiers::NONE);
    assert_eq!(
        title_row(&mut model, "comms"),
        "[comms] | all [chan-public] chan-weather"
    );
}

#[test]
fn the_leader_steps_a_tab_back() {
    let mut model = with_comms();
    press(&mut model, KeyCode::Char('g'), Modifiers::CONTROL);
    press(&mut model, KeyCode::Char('t'), Modifiers::NONE);
    press(&mut model, KeyCode::Char('p'), Modifiers::NONE);
    assert_eq!(
        title_row(&mut model, "comms"),
        "[comms] | all chan-public [chan-weather]"
    );
}

#[test]
fn forward_and_back_with_the_default_keys() {
    let mut model = chat_and_dm();
    let titles = ['.', '.', ','].map(|key| {
        press(&mut model, KeyCode::Char(key), Modifiers::ALT);
        title_row(&mut model, "chat")
    });
    assert_eq!(titles, [CHAT_PUBLIC, CHAT_WEATHER, CHAT_PUBLIC]);
    assert_eq!(model.input(), "");
}

/// The layout with the output `pages` of `group` on the line `place`.
fn pages_at(model: &mut Client, place: &str, group: &str) {
    let group = format!(r#"group = "{group}""#);
    with_layouts(
        model,
        &[
            "output",
            "editor below main",
            place,
            "[outputs.pages]",
            r#"show = ["pages"]"#,
            &group,
        ],
        &[],
    );
}

#[test]
fn a_new_layout_drops_the_state_of_each_tab() {
    let mut model = model();
    let pages = block("pages");
    let place = "output as pages right of main, 60%";
    // The new layout gives the tabs of the output another group, then has no output `pages`.
    for (new_place, new_group) in [
        (place, "stream"),
        ("output as notes right of main", "player"),
    ] {
        pages_at(&mut model, place, "player");
        page_line(&mut model, "alpha/aria", "Bob pages: hi", &["Bob"]);
        let bob = model.tabs_of_block(&pages)[1].pane;
        assert!(model.pane(bob).is_some());
        pages_at(&mut model, new_place, new_group);
        assert!(model.pane(bob).is_none(), "{new_place} {new_group}");
    }
}

#[test]
fn a_click_on_a_tab_after_a_wide_name() {
    let mut model = model();
    with_layouts(
        &mut model,
        &[
            "output",
            "editor below main",
            "output as pages right of main, 60%",
            "[outputs.pages]",
            r#"show = ["pages"]"#,
            r#"group = "player""#,
        ],
        &[],
    );
    // The é of José takes two bytes and one column.
    page_line(&mut model, "alpha/aria", "José pages: hi", &["José"]);
    page_line(&mut model, "alpha/aria", "Bob pages: yo", &["Bob"]);
    let title = title_row(&mut model, "pages");
    let (left, _, top, _) = support::rect_of(&model, "pages");
    let at = title.find("Bob").expect("the tab in the title row");
    let column = left - 1 + u16::try_from(title[..at].chars().count()).expect("a column");
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        mouse(&mut model, kind, column, top - 1);
    }
    assert_eq!(title_row(&mut model, "pages"), "[pages] | all José [Bob]");
}

#[test]
fn a_focus_event_is_a_use() {
    let mut model = model();
    let mut used_at = |now, event| {
        update_at(&mut model, now, Msg::Terminal(event));
        model.port.presence().used_ms
    };
    let press = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: 0,
        row: 0,
        modifiers: Modifiers::NONE,
    };
    assert_eq!(used_at(1_000, TermEvent::FocusIn), 1_000);
    assert_eq!(used_at(2_000, TermEvent::Key(KeyCode::Up.into())), 2_000);
    assert_eq!(used_at(3_000, TermEvent::Mouse(press)), 3_000);
    assert_eq!(used_at(4_000, TermEvent::Paste("a".to_owned())), 4_000);
    // A person who leaves the window does not use it.
    assert_eq!(used_at(5_000, TermEvent::FocusOut), 4_000);
}

#[test]
fn an_answer_of_the_terminal_is_no_use() {
    let mut model = model();
    probe(&mut model, &incomplete());
    update_at(&mut model, 1_000, ctrl_c());
    update_at(&mut model, 2_000, Msg::Clock(2_000));
    feed(&mut model, b"\x1b_Gi=256;ENOMEM:no space\x1b\\");
    let after_answer = model.port.presence().used_ms;
    type_text(&mut model, "a");
    assert_eq!(
        (after_answer, model.port.presence().used_ms),
        (1_000, 2_000)
    );
}

/// A client on a terminal of 40 by 12, and the number of the last event that it got.
struct Watched {
    model: Client,
    terminal: Terminal<Links<Recorder>>,
    seq: u64,
}

impl Watched {
    /// A client with the layout of `lines`, after the load of an empty journal.
    fn new(lines: &[&str]) -> Self {
        let mut model = model();
        with_layouts(&mut model, lines, &[]);
        update(&mut model, Msg::Client(reset_to(0, 0)));
        let terminal = Terminal::new(Links::new(Recorder::new(40, 12))).expect("a terminal");
        let mut watched = Self {
            model,
            terminal,
            seq: 0,
        };
        watched.frame();
        watched
    }

    /// Draws a frame as the loop does.
    fn frame(&mut self) {
        let mut pending = Pending {
            frame: true,
            ..Pending::default()
        };
        let restore = Restore::default();
        let settled = pending.settle(&mut self.terminal, &mut self.model, &|| 0, &restore);
        assert!(settled.expect("a frame").is_some());
    }

    /// A line of `alpha/aria` in `streams`, and the frame after it.
    fn line(&mut self, streams: &[&str]) {
        self.seq += 1;
        let ClientEvent::Event(event) = support::game_event("alpha/aria", "a", streams) else {
            unreachable!("a game event is an event");
        };
        let seq = self.seq;
        let event = ClientEvent::Event(Event { seq, ..event });
        update(&mut self.model, Msg::Client(event));
        self.frame();
    }

    fn press(&mut self, code: KeyCode, modifiers: Modifiers) {
        press(&mut self.model, code, modifiers);
        self.frame();
    }

    fn run(&mut self, command: &str) {
        run_command(&mut self.model, command);
        self.frame();
    }

    /// The position of `stream` of `alpha/aria`.
    fn position(&self, stream: &str) -> Option<u64> {
        let key = (id("alpha/aria"), stream.to_owned());
        self.model.port.presence().positions.get(&key).copied()
    }
}

#[test]
fn the_drawn_panes_at_their_newest_row() {
    let mut client = Watched::new(&["output", "editor below main"]);
    for _ in 0..30 {
        client.line(&["main"]);
    }
    assert_eq!(client.position("main"), Some(30));
    client.press(KeyCode::PageUp, Modifiers::NONE);
    client.line(&["main"]);
    assert_eq!(client.position("main"), Some(30));
    // With the new line, the newest row is more than one page down.
    for _ in 0..2 {
        client.press(KeyCode::PageDown, Modifiers::NONE);
    }
    assert_eq!(client.position("main"), Some(31));
}

#[test]
fn a_pane_under_the_search_view() {
    let mut client = Watched::new(&["output", "editor below main"]);
    client.line(&["main"]);
    client.run("/search-open a");
    client.line(&["main"]);
    assert_eq!(client.position("main"), Some(1));
    client.press(KeyCode::Escape, Modifiers::NONE);
    assert_eq!(client.position("main"), Some(2));
}

#[test]
fn a_pane_beside_the_search_view() {
    let mut client = Watched::new(&[
        "output",
        "editor below main",
        "output as chat below editor, 50%",
        "[outputs.chat]",
        r#"show = ["chat"]"#,
    ]);
    client.run("/search-open a");
    client.line(&["main"]);
    client.line(&["chat"]);
    let positions = (client.position("main"), client.position("chat"));
    // The search view has no room above the editor, so it covers the pane of chat.
    assert_eq!(positions, (Some(1), None));
}

#[test]
fn a_pane_that_no_frame_draws() {
    let mut client = Watched::new(&[
        "output",
        "output as chat with main",
        "editor below main",
        "[outputs.chat]",
        r#"show = ["chat"]"#,
    ]);
    client.line(&["main"]);
    client.line(&["chat"]);
    let positions = |client: &Watched| (client.position("main"), client.position("chat"));
    assert_eq!(positions(&client), (Some(1), None));
    client.run("/pane-next");
    client.line(&["main"]);
    // Nobody saw the line 3 of main, so the position is the number before it.
    assert_eq!(positions(&client), (Some(2), Some(2)));
}

// The pane that the wheel and the scroll keys move.

/// The entries that scroll a pane.
const SCROLL_ENTRIES: [&str; 6] = [
    "scroll-up",
    "scroll-down",
    "scroll-page-up",
    "scroll-page-down",
    "scroll-top",
    "scroll-bottom",
];

/// Layouts whose outputs show each line of the game.
const SCROLL_LAYOUTS: &[&[&str]] = &[
    &["output", "editor below main"],
    &[
        "output",
        "editor below main",
        "output as chat right of main",
        "output as dm below chat",
        "[outputs.chat]",
        r#"show = ["main"]"#,
        "[outputs.dm]",
        r#"show = ["main"]"#,
    ],
    &[
        "output",
        "editor below main",
        "output as dm with main",
        "output as chat right of main",
        "[outputs.dm]",
        r#"show = ["main"]"#,
        "[outputs.chat]",
        r#"show = ["main"]"#,
    ],
];

/// The layout of the property test of the wheel: a stack, and an output with no line.
const WHEEL_LAYOUT: &[&str] = &[
    "tabs",
    "output below tabs",
    "editor below main",
    "output as chat right of main",
    "output as dm with chat",
    "output as empty below chat",
    "[outputs.chat]",
    r#"show = ["main"]"#,
    "[outputs.dm]",
    r#"show = ["main"]"#,
    "[outputs.empty]",
    r#"show = ["pages"]"#,
];

/// The screen of `model` on `columns` by `rows`.
fn drawn(model: &mut Client, columns: u16, rows: u16) -> ratatui::buffer::Buffer {
    let mut terminal = Terminal::new(TestBackend::new(columns, rows)).unwrap();
    terminal.draw(|frame| view(model, frame)).unwrap();
    terminal.backend().buffer().clone()
}

/// The cells of `buffer` in reverse. With no alert and no selection, only a title row has one.
fn reversed(buffer: &ratatui::buffer::Buffer) -> String {
    buffer
        .content()
        .iter()
        .filter(|cell| cell.modifier.contains(ratatui::style::Modifier::REVERSED))
        .map(ratatui::buffer::Cell::symbol)
        .collect()
}

/// The top row of the pane of each output of the layout, also of one behind another, or none for
/// a pane at its bottom or with no line.
fn anchors(model: &Client) -> Vec<(String, Option<Position>)> {
    model
        .layout()
        .names_of(mu_config::layout::BlockKind::Output)
        .map(|block| {
            let pane = model.pane_of_block(block).and_then(|pane| model.pane(pane));
            (block.to_string(), pane.and_then(mu_tui::PaneState::anchor))
        })
        .collect()
}

/// The outputs whose top row differs between `before` and now.
fn moved(model: &Client, before: &[(String, Option<Position>)]) -> Vec<String> {
    anchors(model)
        .into_iter()
        .zip(before)
        .filter(|(now, then)| now != *then)
        .map(|((name, _), _)| name)
        .collect()
}

/// Gives each of the two worlds `count` lines of the game.
fn long_worlds(model: &mut Client, count: u32) {
    for n in 1..=count {
        for world in ["alpha/aria", "beta/bryn"] {
            update(model, game_line(world, &format!("line {n}"), &[]));
        }
    }
}

/// One step of the property test of the pane that has the scroll keys.
#[derive(Clone, Debug)]
enum ScrollStep {
    Layout(usize),
    Next,
    Front,
    Hide,
    Rename,
    World,
    Resize(u16, u16),
}

fn scroll_step() -> impl Strategy<Value = ScrollStep> {
    prop_oneof![
        (0..SCROLL_LAYOUTS.len()).prop_map(ScrollStep::Layout),
        Just(ScrollStep::Next),
        Just(ScrollStep::Next),
        Just(ScrollStep::Front),
        Just(ScrollStep::Hide),
        Just(ScrollStep::Rename),
        Just(ScrollStep::World),
        (mu_tui::MIN_COLUMNS..90, mu_tui::MIN_ROWS..30)
            .prop_map(|(columns, rows)| ScrollStep::Resize(columns, rows)),
    ]
}

proptest! {
    #[test]
    fn a_wheel_step_moves_one_pane(
        column in 0u16..80,
        row in 0u16..24,
        up in any::<bool>(),
        entry in prop::sample::select(SCROLL_ENTRIES.to_vec()),
        nexts in 0usize..4,
        back in any::<bool>(),
    ) {
        let kind = if up { MouseEventKind::ScrollUp } else { MouseEventKind::ScrollDown };
        let mut model = model();
        let mut config = layout_config(WHEEL_LAYOUT, &[], &["world"], &[]);
        let bound = |key: &str, entry: &str| mu_proto::Binding {
            key: key.to_owned(),
            entry: entry.to_owned(),
            ..Default::default()
        };
        config.bindings = vec![
            bound(if up { "wheel-up" } else { "wheel-down" }, entry),
            bound("f2", "scroll-next"),
            bound("f3", "scroll-page-up"),
        ];
        configure(&mut model, config);
        long_worlds(&mut model, 100);
        drawn(&mut model, 80, 24);
        for _ in 0..nexts {
            press(&mut model, KeyCode::Function(2), Modifiers::NONE);
            if back {
                press(&mut model, KeyCode::Function(3), Modifiers::NONE);
            }
        }
        let titles = reversed(&drawn(&mut model, 80, 24));
        let before = anchors(&model);
        update(&mut model, Msg::Terminal(TermEvent::Mouse(MouseEvent {
            kind,
            column,
            row,
            modifiers: Modifiers::NONE,
        })));
        let moved = moved(&model, &before);
        let solved = mu_tui::solved_now(&model);
        let is_output = |pane: &&mu_config::layout::Placed| {
            pane.blocks[0].kind == mu_config::layout::BlockKind::Output
        };
        let wanted = solved
            .pane_at(column, row)
            .filter(is_output)
            .or_else(|| solved.pane_of(&block("main")))
            .expect("a pane");
        prop_assert!(moved.len() <= 1, "{:?}", moved);
        // Each pane is above its newest line or at it, and never at its oldest one.
        let has_lines = wanted.blocks[0].name.as_str() != "empty";
        let is_back = ["scroll-up", "scroll-page-up", "scroll-top"].contains(&entry);
        if is_back {
            prop_assert_eq!(moved.len() == 1, has_lines, "{:?}", moved);
        }
        for name in &moved {
            prop_assert!(wanted.blocks.iter().any(|block| block.name.as_str() == name), "{}", name);
        }
        prop_assert_eq!(reversed(&drawn(&mut model, 80, 24)), titles);
    }

    #[test]
    fn the_scroll_keys_have_a_pane(steps in prop::collection::vec(scroll_step(), 1..8)) {
        let mut model = model();
        long_worlds(&mut model, 40);
        let (mut columns, mut rows) = (80, 24);
        for step in steps {
            drawn(&mut model, columns, rows);
            match step {
                ScrollStep::Layout(index) => {
                    let other = SCROLL_LAYOUTS[(index + 1) % SCROLL_LAYOUTS.len()];
                    let worlds = [("beta/bryn", other)];
                    configure(
                        &mut model,
                        layout_config(SCROLL_LAYOUTS[index], &worlds, &["world"], &[]),
                    );
                    long_worlds(&mut model, 40);
                }
                ScrollStep::Next => {
                    press(&mut model, KeyCode::Char('s'), Modifiers::ALT);
                }
                ScrollStep::Front => {
                    run_command(&mut model, "/pane-next");
                }
                ScrollStep::Hide => {
                    run_command(&mut model, "/block-hide dm");
                }
                ScrollStep::Rename => {
                    run_command(&mut model, "/block-rename dm pages");
                }
                ScrollStep::World => {
                    press(&mut model, KeyCode::Right, Modifiers::ALT);
                }
                ScrollStep::Resize(width, height) => (columns, rows) = (width, height),
            }
            // Esc removes a warning of a command, which the alert bar shows.
            press(&mut model, KeyCode::Escape, Modifiers::NONE);
            drawn(&mut model, columns, rows);
            press(&mut model, KeyCode::End, Modifiers::ALT);
            let bottom = drawn(&mut model, columns, rows);
            let before = anchors(&model);
            press(&mut model, KeyCode::Home, Modifiers::ALT);
            let moved = moved(&model, &before);
            let solved = mu_tui::solved_now(&model);
            // A pane with no row below its title can have the scroll keys, and then nothing moves.
            let is_bare = |pane: &mu_config::layout::Placed| {
                pane.blocks[0].kind == mu_config::layout::BlockKind::Output
                    && pane.area.height <= u16::from(pane.title)
            };
            if solved.panes.iter().any(is_bare) {
                continue;
            }
            prop_assert_eq!(moved.len(), 1, "{:?}", solved);
            prop_assert!(drawn(&mut model, columns, rows) != bottom, "{:?}", moved);
            press(&mut model, KeyCode::End, Modifiers::ALT);
        }
    }
}

// The clicks on the world tabs.

/// A client with the worlds `alpha/aria`, `beta/bryn` and `gamma/cy`, after a frame. The top row
/// shows `[alpha/aria] beta/bryn gamma/cy`, so the tabs take the columns 0 to 11, 13 to 21 and
/// 23 to 30.
fn three_tabs() -> Client {
    let worlds = ["alpha/aria", "beta/bryn", "gamma/cy"];
    let mut model = support::clocked(Client::new(worlds.map(str::to_owned)));
    assert_eq!(top_row(&mut model), "[alpha/aria] beta/bryn gamma/cy");
    model
}

/// The top row of a new frame of 80 by 24.
fn top_row(model: &mut Client) -> String {
    support::row_of(&draw_at(model, 80, 24), 0, 0..80)
        .trim_end()
        .to_owned()
}

/// Presses the left button at the cell `from`, moves the mouse to `to` and releases the button
/// there.
fn press_and_release(model: &mut Client, from: (u16, u16), to: (u16, u16)) {
    mouse(
        model,
        MouseEventKind::Down(MouseButton::Left),
        from.0,
        from.1,
    );
    if from != to {
        mouse(model, MouseEventKind::Drag(MouseButton::Left), to.0, to.1);
    }
    mouse(model, MouseEventKind::Up(MouseButton::Left), to.0, to.1);
}

/// A click of the left button at the cell.
fn click(model: &mut Client, column: u16, row: u16) {
    press_and_release(model, (column, row), (column, row));
}

/// The current world after a click at `column` of the top row of `model`.
fn world_after_a_click(mut model: Client, column: u16) -> Option<String> {
    click(&mut model, column, 0);
    model.focused().map(str::to_owned)
}

#[test]
fn a_click_on_a_world_tab() {
    let mut model = model();
    send_line(&mut model, "beta/bryn", "Bryn waves.", &[]);
    press(&mut model, KeyCode::Right, Modifiers::ALT);
    press(&mut model, KeyCode::Left, Modifiers::ALT);
    let mut rows = vec![top_row(&mut model)];
    mouse(&mut model, MouseEventKind::Down(MouseButton::Left), 13, 0);
    rows.push(top_row(&mut model));
    mouse(&mut model, MouseEventKind::Up(MouseButton::Left), 21, 0);
    rows.push(top_row(&mut model));
    assert_eq!(
        rows,
        [
            "[alpha/aria] beta/bryn",
            "[alpha/aria] beta/bryn",
            "alpha/aria [beta/bryn]"
        ]
    );
    assert!(pane_shows(&mut model, "main", "Bryn waves."));
}

#[test]
fn a_click_on_the_mark_of_a_tab() {
    let mut model = three_tabs();
    send_line(&mut model, "beta/bryn", "Bryn waves.", &[]);
    assert_eq!(top_row(&mut model), "[alpha/aria] beta/bryn* gamma/cy");
    assert_eq!(world_after_a_click(model, 22).as_deref(), Some("beta/bryn"));
}

#[test]
fn a_click_on_a_tab_after_a_tab_with_a_count() {
    let mut model = model();
    for line in ["look", "wave"] {
        type_text(&mut model, line);
        press(&mut model, KeyCode::Enter, Modifiers::NONE);
    }
    assert_eq!(top_row(&mut model), "[alpha/aria] (1 waiting) beta/bryn");
    assert_eq!(world_after_a_click(model, 25).as_deref(), Some("beta/bryn"));
}

/// The current world after a click on the space before the tab of `beta/bryn`, on its first cell,
/// on the first cell of the name in it, and on its last cell. The label of each tab is `lead` and
/// the world.
fn worlds_with_a_label(lead: &str) -> [Option<String>; 4] {
    let labeled = || {
        let mut model = model();
        let mut config = layout_config(NO_STATUSLINE, &[], &["world"], &["idle"]);
        config.tab_label = format!("{lead}{{world}}");
        model.apply_config(config);
        let buffer = draw_at(&mut model, 80, 24);
        (model, buffer)
    };
    let (_, buffer) = labeled();
    let column_of = |symbol: &str| (0..80).find(|&x| buffer[(x, 0)].symbol() == symbol);
    let bracket = column_of("]").expect("the end of the first tab");
    let name = column_of("b").expect("the name `beta/bryn`");
    [bracket + 1, bracket + 2, name, name + 8]
        .map(|column| world_after_a_click(labeled().0, column))
}

/// The worlds that [`worlds_with_a_label`] gives if the click acts on the tab that the user sees.
fn worlds_of_the_drawn_tab() -> [Option<String>; 4] {
    ["alpha/aria", "beta/bryn", "beta/bryn", "beta/bryn"].map(|world| Some(world.to_owned()))
}

#[test]
fn a_click_on_a_tab_after_a_label_of_wide_characters() {
    assert_eq!(worlds_with_a_label("日"), worlds_of_the_drawn_tab());
}

#[test]
fn a_click_on_a_tab_after_a_label_with_a_voicing_mark() {
    assert_eq!(worlds_with_a_label("ｶﾞ"), worlds_of_the_drawn_tab());
}

#[test]
fn a_click_on_the_tab_of_the_current_world() {
    let mut model = three_tabs();
    click(&mut model, 0, 0);
    assert_eq!(top_row(&mut model), "[alpha/aria] beta/bryn gamma/cy");
}

/// A client with the block `tabs` right of the output, after a frame, and the column and the row
/// of the first cell of the tab of `beta/bryn`.
fn tabs_at_the_right() -> (Client, u16, u16) {
    let mut model = model();
    let lines = ["output", "editor below main", "tabs right of main"];
    with_layouts(&mut model, &lines, &[]);
    draw_at(&mut model, 80, 24);
    // `rect_of` counts from 1, and the mouse from 0.
    let (left, _, top, bottom) = support::rect_of(&model, "tabs");
    assert!(left > 1 && bottom > top, "{left} {top} {bottom}");
    (model, left - 1 + 13, top - 1)
}

#[test]
fn a_tabs_block_to_the_right_of_another_block() {
    let (mut model, column, row) = tabs_at_the_right();
    click(&mut model, column, row);
    assert_eq!(model.focused(), Some("beta/bryn"));
}

#[test]
fn a_change_of_the_world_between_the_press_and_the_release() {
    let mut model = three_tabs();
    mouse(&mut model, MouseEventKind::Down(MouseButton::Left), 23, 0);
    press(&mut model, KeyCode::Right, Modifiers::ALT);
    assert_eq!(top_row(&mut model), "alpha/aria [beta/bryn] gamma/cy");
    mouse(&mut model, MouseEventKind::Up(MouseButton::Left), 23, 0);
    assert_eq!(model.focused(), Some("gamma/cy"));
}

#[test]
fn a_release_on_another_tab() {
    let mut model = three_tabs();
    press_and_release(&mut model, (13, 0), (23, 0));
    assert_eq!(model.focused(), Some("alpha/aria"));
}

#[test]
fn a_release_below_the_row() {
    let mut model = three_tabs();
    press_and_release(&mut model, (13, 0), (13, 5));
    assert_eq!(model.focused(), Some("alpha/aria"));
}

#[test]
fn a_press_outside_the_row() {
    let mut model = three_tabs();
    press_and_release(&mut model, (13, 5), (13, 0));
    assert_eq!(model.focused(), Some("alpha/aria"));
}

#[test]
fn a_click_beside_the_tabs() {
    let worlds = [12, 22].map(|column| {
        let mut model = model();
        assert_eq!(top_row(&mut model), "[alpha/aria] beta/bryn");
        world_after_a_click(model, column)
    });
    assert_eq!(worlds, [(); 2].map(|()| Some("alpha/aria".to_owned())));
}

#[test]
fn a_tab_that_moves_under_the_mouse() {
    let mut model = three_tabs();
    mouse(&mut model, MouseEventKind::Down(MouseButton::Left), 23, 0);
    send_line(&mut model, "beta/bryn", "Bryn waves.", &[]);
    assert_eq!(top_row(&mut model), "[alpha/aria] beta/bryn* gamma/cy");
    mouse(&mut model, MouseEventKind::Up(MouseButton::Left), 23, 0);
    assert_eq!(model.focused(), Some("alpha/aria"));
}

#[test]
fn a_click_below_the_row_of_a_tall_block() {
    let (mut model, column, row) = tabs_at_the_right();
    click(&mut model, column, row + 1);
    assert_eq!(model.focused(), Some("alpha/aria"));
}

#[test]
fn a_click_with_a_modal_open() {
    let mut model = three_tabs();
    open_help(&mut model);
    click(&mut model, 13, 0);
    assert_eq!(
        (model.focused(), model.modal().is_some()),
        (Some("alpha/aria"), true)
    );
}

#[test]
fn a_second_press_with_a_modal_open() {
    let mut model = three_tabs();
    mouse(&mut model, MouseEventKind::Down(MouseButton::Left), 13, 0);
    open_help(&mut model);
    mouse(&mut model, MouseEventKind::Up(MouseButton::Left), 13, 0);
    mouse(&mut model, MouseEventKind::Down(MouseButton::Left), 13, 5);
    press(&mut model, KeyCode::Escape, Modifiers::NONE);
    assert!(model.modal().is_none());
    mouse(&mut model, MouseEventKind::Up(MouseButton::Left), 13, 0);
    assert_eq!(model.focused(), Some("alpha/aria"));
}

#[test]
fn a_small_screen_between_the_press_and_the_release() {
    let mut model = three_tabs();
    mouse(&mut model, MouseEventKind::Down(MouseButton::Left), 13, 0);
    draw_at(&mut model, 30, 24);
    draw_at(&mut model, 80, 24);
    mouse(&mut model, MouseEventKind::Up(MouseButton::Left), 13, 0);
    assert_eq!(model.focused(), Some("alpha/aria"));
}
