//! The scenarios of the terminal-client capability on `update` and `view`, drawn on a
//! `TestBackend`.

use std::time::Duration;

use mu_client::{ClientError, ClientEvent, Refusal, Send, SendAnswer};
use mu_model::history::HISTORY_LIMIT;
use mu_proto::{Event, EventKind, Source, World};
use mu_tui::{Level, MIN_COLUMNS, MIN_ROWS, view};
use proptest::prelude::*;
use ratatui::Terminal;
use ratatui::backend::{Backend, TestBackend};
use ratatui::buffer::{Buffer, Cell};
use ratatui::layout::Rect;
use ratatui::style::{Color, Modifier, Style};
use termina::Event as TermEvent;
use termina::event::{KeyCode, KeyEvent, Modifiers, MouseButton, MouseEvent, MouseEventKind};

use support::{
    Client, ControlError, Effect, Msg, Reply, block, block_rows, game_event, id, rect_of, refused,
    reset_to, run_command, sidebar_lines, taken, type_lines, type_text, update, update_at,
    world_of, xterm,
};

mod support;

fn app(worlds: &[&str]) -> Client {
    support::clocked(Client::new(worlds.iter().map(|world| (*world).to_owned())))
}

/// A model of `run`, before its first list of the worlds ends.
fn starting() -> Client {
    support::clocked(Client::starting())
}

/// A model of `run` after its first list of the worlds ends with `listed`.
fn after_list(listed: Result<Vec<World>, String>) -> Client {
    let mut app = starting();
    assert_eq!(update(&mut app, Msg::Listed(listed)), []);
    app
}

/// A rule of rows across a screen of 80 columns.
const RULE: &str =
    "────────────────────────────────────────────────────────────────────────────────";

/// An 80 by 24 screen.
fn draw(app: &mut Client) -> Buffer {
    draw_sized(app, 24)
}

/// A screen 80 cells wide and `height` rows high.
fn draw_sized(app: &mut Client, height: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(80, height)).unwrap();
    terminal.draw(|frame| view(app, frame)).unwrap();
    terminal.backend().buffer().clone()
}

/// The rows of `buffer`, with no trailing spaces.
fn text_rows(buffer: &Buffer) -> Vec<String> {
    (0..buffer.area.height)
        .map(|y| support::row_of(buffer, y, 0..buffer.area.width))
        .collect()
}

/// The rows of an 80 by 24 screen, with no status column of an output and no trailing spaces.
fn screen(app: &mut Client) -> Vec<String> {
    let buffer = draw(app);
    (0..buffer.area.height)
        .map(|y| support::text_row(app, &buffer, y, 0..buffer.area.width))
        .collect()
}

/// The cells of the first row of the screen that starts with `text`, one for each char of
/// `text`. The row can start after a status column.
fn cells_of(app: &mut Client, text: &str) -> Vec<Cell> {
    let buffer = draw(app);
    let y = screen(app)
        .iter()
        .position(|row| row.starts_with(text))
        .unwrap_or_else(|| panic!("no row starts with {text:?}"));
    let y = u16::try_from(y).unwrap();
    let left = u16::from(support::status_columns(app, &buffer, y).contains(&0));
    (left..left + u16::try_from(text.chars().count()).unwrap())
        .map(|x| buffer[(x, y)].clone())
        .collect()
}

/// The foreground color and the modifiers of each cell.
fn looks(cells: &[Cell]) -> Vec<(Color, Modifier)> {
    cells.iter().map(|cell| (cell.fg, cell.modifier)).collect()
}

fn plain(count: usize) -> Vec<(Color, Modifier)> {
    vec![(Color::Reset, Modifier::empty()); count]
}

fn top(app: &mut Client) -> String {
    screen(app).remove(0)
}

/// The rows of the pane of `main`, with no empty row.
fn rows(app: &mut Client) -> Vec<String> {
    support::block_rows(app, "main")
}

/// The layout of the scenarios that show the echo: an output of `sent` right of `main`.
const SENT_BESIDE: &[&str] = &[
    "output",
    "editor below main",
    "output as sent right of main",
];

/// An output of `sent` below `main`, with the tabs, for a test that reads the label of a tab.
/// Each output is as wide as the screen, so that a line of `no_control_character_is_drawn`, of
/// at most 40 characters and its prefix, takes one row.
const SENT_WITH_TABS: &[&str] = &[
    "output",
    "tabs above main",
    "editor below main",
    "output as sent below main",
];

/// Uses the layout of `lines`, with the echo style `echo`.
fn with_echo_layout(app: &mut Client, lines: &[&str], echo: &str) {
    let mut config = config_with(lines, &[], "{world}", &["world", "state"], &["idle"]);
    echo.clone_into(&mut config.echo);
    app.apply_config(config);
}

/// Uses the layout [`SENT_BESIDE`], with the echo style `echo`.
fn with_sent(app: &mut Client, echo: &str) {
    with_echo_layout(app, SENT_BESIDE, echo);
}

/// The rows of the pane of `name` below its title row, with no empty row. A layout of two
/// outputs gives each pane a title row.
fn pane_lines(app: &mut Client, name: &str) -> Vec<String> {
    let title = format!("[{name}]");
    support::block_rows(app, name)
        .into_iter()
        .skip_while(|row| *row == title)
        .collect()
}

/// The rows of the pane of `sent` below its title row.
fn sent_rows(app: &mut Client) -> Vec<String> {
    pane_lines(app, "sent")
}

/// The cells of the first row of the pane of `sent` that starts with `text`, one for each
/// char of `text`.
fn sent_cells(app: &mut Client, text: &str) -> Vec<Cell> {
    let buffer = draw(app);
    let (left, right, top, bottom) = support::rect_of(app, "sent");
    let y = (top - 1..bottom)
        .find(|&y| support::text_row(app, &buffer, y, left - 1..right).starts_with(text))
        .unwrap_or_else(|| panic!("no row of sent starts with {text:?}"));
    // The first column of the pane is its status column.
    (0..u16::try_from(text.chars().count()).unwrap())
        .map(|x| buffer[(left + x, y)].clone())
        .collect()
}

fn event(world: &str, source: Source, text: &str) -> ClientEvent {
    let kind = match source {
        Source::SOURCE_PLAYER => EventKind::EVENT_KIND_INPUT,
        Source::SOURCE_CREDENTIAL => EventKind::EVENT_KIND_LOGIN,
        _ => EventKind::EVENT_KIND_LINE,
    };
    ClientEvent::Event(Event {
        world: world.to_owned(),
        kind: kind.into(),
        source: source.into(),
        text: text.to_owned(),
        ..Default::default()
    })
}

fn game(world: &str, text: &str) -> ClientEvent {
    game_event(world, text, &[])
}

fn key(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, Modifiers::NONE)
}

/// Presses Up, which runs no effect.
fn up(app: &mut Client) {
    assert_eq!(press(app, key(KeyCode::Up)), []);
}

/// Presses Down, which runs no effect.
fn down(app: &mut Client) {
    assert_eq!(press(app, key(KeyCode::Down)), []);
}

fn ctrl(c: char) -> KeyEvent {
    KeyEvent::new(KeyCode::Char(c), Modifiers::CONTROL)
}

/// Presses `key` and returns the effects.
fn press(app: &mut Client, key: KeyEvent) -> Vec<Effect> {
    update(app, Msg::Terminal(TermEvent::Key(key)))
}

/// Gives `item` to the model. Its only effect can be a list of the worlds.
fn on_event(app: &mut Client, item: ClientEvent) {
    let effects = update(app, Msg::Client(item));
    assert!(
        effects.iter().all(|effect| *effect == Effect::ListWorlds),
        "{effects:?}"
    );
}

fn on_reply(app: &mut Client, reply: Reply) {
    assert_eq!(update(app, Msg::Reply(reply)), []);
}

/// Two worlds, each with its greeting.
fn two_worlds() -> Client {
    let mut app = app(&["alpha/aria", "beta/bryn"]);
    on_event(&mut app, game("alpha/aria", "Welcome, aria."));
    on_event(&mut app, game("beta/bryn", "Welcome, bryn."));
    app
}

#[test]
fn the_first_view() {
    let mut app = two_worlds();
    assert!(
        top(&mut app).starts_with("[alpha/aria] beta/bryn"),
        "{}",
        top(&mut app)
    );
    assert_eq!(rows(&mut app), ["Welcome, aria."]);
    // The editor takes only the row above the rule over the statusline.
    type_text(&mut app, "look");
    let screen = screen(&mut app);
    assert_eq!(screen[19..22], ["", RULE, "look"]);
    assert!(screen[23].starts_with("alpha/aria"), "{screen:?}");
}

#[test]
fn first_view_snapshot() {
    let mut app = two_worlds();
    type_text(&mut app, "look");
    // The screen has the minimum size: the tabs, a rule, 2 rows of output, a rule, the editor, a
    // rule and the statusline.
    let mut terminal = Terminal::new(TestBackend::new(40, 8)).unwrap();
    terminal.draw(|frame| view(&mut app, frame)).unwrap();
    let rows = text_rows(terminal.backend().buffer());
    assert!(rows[0].starts_with("[alpha/aria] beta/bryn"), "{}", rows[0]);
    assert_eq!(rows[2], " Welcome, aria.");
    assert!(rows.iter().all(|row| !row.contains("Welcome, bryn.")));
    insta::assert_snapshot!(terminal.backend());
}

#[test]
fn world_order() {
    let mut app = app(&["alpha-2/cy", "alpha/bea", "alpha/aria"]);
    assert_eq!(top(&mut app), "[alpha/aria] alpha/bea alpha-2/cy");
}

#[test]
fn no_worlds() {
    assert_eq!(top(&mut app(&[])), "no worlds");
}

#[test]
fn listed_worlds_are_the_worlds() {
    let worlds = ["beta/bryn", "alpha/aria"].map(world_of);
    let mut app = after_list(Ok(worlds.to_vec()));
    assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");
}

#[test]
fn a_renamed_world_keeps_its_screen() {
    let mut app = app(&["alpha/aria", "beta/bryn"]);
    on_event(&mut app, game("alpha/aria", "hello"));
    type_text(&mut app, "draft");
    let renamed = support::world_as("alpha/cara", id("alpha/aria"));
    update(
        &mut app,
        Msg::Listed(Ok(vec![renamed, world_of("beta/bryn")])),
    );
    assert_eq!(top(&mut app), "[alpha/cara] beta/bryn");
    assert_eq!(rows(&mut app), ["hello"]);
    assert_eq!(block_rows(&mut app, "editor"), ["draft"]);
}

#[test]
fn a_world_with_another_id_keeps_its_typed_text() {
    let mut app = app(&["alpha/aria", "beta/bryn"]);
    press(&mut app, alt(KeyCode::Right));
    type_text(&mut app, "draft");
    on_event(&mut app, reset_to(0, 0));
    let restored = support::world_as("beta/bryn", support::other_id("beta/bryn"));
    update(
        &mut app,
        Msg::Listed(Ok(vec![world_of("alpha/aria"), restored])),
    );
    assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");
    assert_eq!(block_rows(&mut app, "editor"), ["draft"]);
}

const LIST_FAILED: &str = "⛔ could not list the worlds: unavailable: no server";

fn failed_listing() -> Client {
    after_list(Err("unavailable: no server".to_owned()))
}

#[test]
fn failed_list_of_worlds_shows_its_error() {
    let mut app = failed_listing();
    assert_eq!(top(&mut app), "no worlds");
    assert_eq!(rows(&mut app), [LIST_FAILED]);
}

#[test]
fn notice_stays_when_the_first_world_event_comes() {
    let mut app = failed_listing();
    on_event(&mut app, game("alpha/aria", "hello"));
    assert_eq!(rows(&mut app), [LIST_FAILED, "hello"]);
}

#[test]
fn notice_shows_once_after_a_reset_that_follows_the_first_world_event() {
    let mut app = failed_listing();
    on_event(&mut app, game("alpha/aria", "hello"));
    on_event(
        &mut app,
        ClientEvent::Reset {
            journal_id: "i".to_owned().into(),
            first_seq: 0,
            last_seq: 0,
        },
    );
    assert_eq!(rows(&mut app), [LIST_FAILED]);
}

#[test]
fn line_prefixes() {
    let mut app = app(&["alpha/aria"]);
    with_sent(&mut app, "dim");
    on_event(
        &mut app,
        event("alpha/aria", Source::SOURCE_CREDENTIAL, "connect aria ****"),
    );
    on_event(
        &mut app,
        event("alpha/aria", Source::SOURCE_PLAYER, "hello"),
    );
    on_event(&mut app, game("alpha/aria", "You say, \"hello\""));
    assert_eq!(sent_rows(&mut app), ["> hello"]);
    assert_eq!(
        pane_lines(&mut app, "main"),
        ["🔌 connect aria ****", "You say, \"hello\""]
    );
}

#[test]
fn control_characters_are_replaced() {
    let mut app = app(&["alpha/aria"]);
    on_event(
        &mut app,
        game("alpha/aria", "\u{1b}[2Jhi\tthere\u{7}\u{7f}\u{9b}~\u{a0}."),
    );
    let reason = "bad\u{1b}]0;title\u{7}";
    assert_eq!(support::refuse_a_line(&mut app, "alpha/aria", reason), []);
    support::dismiss(&mut app);
    assert_eq!(
        rows(&mut app),
        [
            "hi there\u{fffd}\u{fffd}\u{fffd}~\u{a0}.",
            "🔶 bad\u{fffd}]0;title\u{fffd}"
        ]
    );
}

#[test]
fn control_characters_are_replaced_in_every_part() {
    let world = "alpha/a\u{1b}x";
    let mut app = app(&[world]);
    with_echo_layout(&mut app, SENT_WITH_TABS, "dim");
    on_event(&mut app, event(world, Source::SOURCE_PLAYER, "hi\u{7}"));
    on_event(&mut app, event(world, Source::SOURCE_SYSTEM, "up\u{9b}"));
    on_event(
        &mut app,
        event(world, Source::SOURCE_CREDENTIAL, "pw\u{7f}"),
    );
    assert_eq!(top(&mut app), "[alpha/a\u{fffd}x]");
    assert_eq!(sent_rows(&mut app), ["> hi\u{fffd}"]);
    assert_eq!(
        pane_lines(&mut app, "main"),
        ["🔌 up\u{fffd}", "🔌 pw\u{fffd}"]
    );
}

#[test]
fn a_line_goes_to_the_world_in_focus() {
    let mut app = two_worlds();
    press(&mut app, alt(KeyCode::Right));
    type_text(&mut app, "hi");
    let action = press(&mut app, key(KeyCode::Enter));
    assert_eq!(support::sends_of(&action), [("beta/bryn", "hi")]);
    assert_eq!(app.input(), "");
}

#[test]
fn an_empty_line() {
    let mut app = two_worlds();
    let action = press(&mut app, key(KeyCode::Enter));
    assert_eq!(support::sends_of(&action), [("alpha/aria", "")]);
}

#[test]
fn enter_with_no_world() {
    let mut app = app(&[]);
    type_text(&mut app, "hi");
    assert_eq!(press(&mut app, key(KeyCode::Enter)), []);
    let rows = rows(&mut app);
    assert!(
        rows.iter()
            .any(|row| support::is_warning(row) && row.contains("no current world")),
        "{rows:?}"
    );
    assert_eq!(app.input(), "hi");
}

#[test]
fn a_refused_line() {
    let mut app = two_worlds();
    type_text(&mut app, "hi");
    assert_ne!(press(&mut app, key(KeyCode::Enter)), [] as [Effect; 0]);
    not_connected(&mut app, "alpha/aria", "hi");
    assert_eq!(
        rows(&mut app).last().unwrap(),
        "🔶 alpha/aria is not connected"
    );
    assert_eq!(app.input(), "hi");
    assert_eq!(screen(&mut app)[21], "hi");
}

#[test]
fn a_refused_line_after_more_text() {
    let mut app = two_worlds();
    type_text(&mut app, "hi");
    assert_eq!(
        support::sends_of(&press(&mut app, key(KeyCode::Enter))),
        [("alpha/aria", "hi")]
    );
    type_text(&mut app, "next");
    not_connected(&mut app, "alpha/aria", "hi");
    assert_eq!(app.input(), "hi");
    up(&mut app);
    assert_eq!(app.input(), "next");
}

#[test]
fn alt_right_moves_focus() {
    let mut app = two_worlds();
    press(&mut app, alt(KeyCode::Right));
    assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");
    assert_eq!(rows(&mut app), ["Welcome, bryn."]);
}

#[test]
fn alt_left_wraps_around() {
    let mut app = two_worlds();
    press(&mut app, alt(KeyCode::Left));
    assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");
}

#[test]
fn alt_right_wraps_at_the_end() {
    let mut app = two_worlds();
    press(&mut app, alt(KeyCode::Right));
    press(&mut app, alt(KeyCode::Right));
    assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");
}

#[test]
fn keys_with_no_world() {
    let mut app = app(&[]);
    assert_eq!(press(&mut app, alt(KeyCode::Right)), []);
    assert_eq!(press(&mut app, alt(KeyCode::Left)), []);
    assert_eq!(top(&mut app), "no worlds");
}

#[test]
fn one_world_keeps_focus() {
    let mut app = app(&["alpha/aria"]);
    press(&mut app, alt(KeyCode::Right));
    press(&mut app, alt(KeyCode::Left));
    assert_eq!(top(&mut app), "[alpha/aria]");
}

#[test]
fn the_second_pair_moves_the_focus() {
    let mut app = two_worlds();
    press(&mut app, alt(KeyCode::Down));
    let next = top(&mut app);
    press(&mut app, alt(KeyCode::Up));
    assert_eq!(
        (next.as_str(), top(&mut app).as_str()),
        ("alpha/aria [beta/bryn]", "[alpha/aria] beta/bryn")
    );
}

#[test]
fn ctrl_n_and_ctrl_p_keep_the_focus() {
    let mut app = two_worlds();
    press(&mut app, ctrl('n'));
    let after_n = top(&mut app);
    press(&mut app, ctrl('p'));
    assert_eq!(
        (after_n.as_str(), top(&mut app).as_str()),
        ("[alpha/aria] beta/bryn*", "[alpha/aria] beta/bryn*")
    );
}

#[test]
fn ctrl_alt_arrows_keep_the_focus() {
    let mut app = two_worlds();
    let ctrl_alt = Modifiers::CONTROL.union(Modifiers::ALT);
    press(&mut app, KeyEvent::new(KeyCode::Left, ctrl_alt));
    press(&mut app, KeyEvent::new(KeyCode::Right, ctrl_alt));
    assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");
}

#[test]
fn activity_mark() {
    let mut app = app(&["alpha/aria", "beta/bryn"]);
    on_event(&mut app, game("beta/bryn", "You say, \"ping\""));
    assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");
    press(&mut app, alt(KeyCode::Right));
    assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");
}

#[test]
fn lost_stream_resumes() {
    let mut app = two_worlds();
    on_event(&mut app, ClientEvent::Lost(mu_client::LostCause::Ended));
    assert!(top(&mut app).contains("disconnected"));
    on_event(&mut app, ClientEvent::Resumed { last_seq: 0 });
    on_event(&mut app, game("alpha/aria", "You say, \"after the cut\""));
    let rows = rows(&mut app);
    assert_eq!(
        rows.iter()
            .filter(|row| *row == "You say, \"after the cut\"")
            .count(),
        1
    );
    assert!(!top(&mut app).contains("disconnected"));
}

#[test]
fn resumed_clears_disconnected() {
    let mut app = two_worlds();
    on_event(&mut app, ClientEvent::Lost(mu_client::LostCause::Ended));
    assert!(top(&mut app).contains("disconnected"));
    on_event(&mut app, ClientEvent::Resumed { last_seq: 0 });
    assert!(!top(&mut app).contains("disconnected"));
}

/// A prompt event of the game: text with no line end.
fn prompt(world: &str, text: &str) -> ClientEvent {
    ClientEvent::Event(Event {
        world: world.to_owned(),
        kind: EventKind::EVENT_KIND_PROMPT.into(),
        source: Source::SOURCE_GAME.into(),
        text: text.to_owned(),
        ..Default::default()
    })
}

#[test]
fn press_on_the_unfinished_line() {
    let mut app = app(&["alpha/aria"]);
    on_event(&mut app, game("alpha/aria", "Welcome, aria."));
    on_event(&mut app, prompt("alpha/aria", "Name: "));
    // The last row of the output is row 19, above the rule over the editor.
    assert_eq!(screen(&mut app)[19], "Name:");
    let press = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: 1,
        row: 19,
        modifiers: Modifiers::NONE,
    };
    assert_eq!(update(&mut app, Msg::Terminal(TermEvent::Mouse(press))), []);
    assert_eq!(app.pane(app.focused_pane()).unwrap().selection(), None);
}

#[test]
fn ctrl_c_quits() {
    let mut app = app(&["alpha/aria"]);
    let first = quits(&mut app, ctrl('c'));
    assert_eq!(
        (first, press(&mut app, ctrl('c'))),
        (false, vec![Effect::Quit])
    );
}

/// The view of `text` on the screen: a tab as a space and each other control character as
/// U+FFFD.
fn shown(text: &str) -> String {
    text.chars()
        .map(|c| match c {
            '\t' => ' ',
            c if c.is_control() => '\u{fffd}',
            c => c,
        })
        .collect()
}

proptest! {
    #[test]
    fn no_control_character_is_drawn(
        character in "[a\\x00-\\x1f\\x7f\\u{80}-\\u{9f}]{1,10}",
        line in "[a \\x00-\\x1f\\x7f\\u{80}-\\u{9f}]{0,40}",
        source in prop::sample::select(vec![
            Source::SOURCE_PLAYER,
            Source::SOURCE_SYSTEM,
            Source::SOURCE_CREDENTIAL,
        ]),
    ) {
        let world = format!("alpha/{character}");
        let mut app = app(&[&world]);
        with_echo_layout(&mut app, SENT_WITH_TABS, "dim");
        on_event(&mut app, event(&world, source, &line));
        let (prefix, pane) = if source == Source::SOURCE_PLAYER {
            ("> ", sent_rows(&mut app))
        } else {
            (support::SYSTEM, pane_lines(&mut app, "main"))
        };
        let want = format!("{prefix}{}", shown(&line));
        let drawn = pane.first().cloned().unwrap_or_default();
        prop_assert_eq!(drawn, want.trim_end());
        let top_want = format!("[alpha/{}]", shown(&character));
        prop_assert_eq!(top(&mut app), top_want.trim_end());
    }
}

proptest! {
    #[test]
    fn game_line_draws_no_control_character(
        line in "[a; \x1b\x07\x00-\x1f\x7f\u{80}-\u{9f}\\[\\]0-9m]{0,40}",
    ) {
        let mut app = app(&["alpha/aria"]);
        on_event(&mut app, game("alpha/aria", &line));
        let drawn = rows(&mut app).first().cloned().unwrap_or_default();
        prop_assert!(!drawn.chars().any(char::is_control), "{:?}", drawn);
    }
}

#[test]
fn game_line_drops_escape_sequences() {
    let drawn: Vec<String> = [
        "a\x1b[31mb\x1b[0mc",
        "a\x1b[2Jb",
        "x\x1b]0;title\x07y",
        "a\x07b",
        "a\tb",
    ]
    .into_iter()
    .map(|line| {
        let mut app = app(&["alpha/aria"]);
        on_event(&mut app, game("alpha/aria", line));
        rows(&mut app).first().cloned().unwrap_or_default()
    })
    .collect();
    assert_eq!(drawn, ["abc", "ab", "xy", "a\u{FFFD}b", "a b"]);
}

#[test]
fn colors() {
    let mut app = app(&["alpha/aria"]);
    on_event(
        &mut app,
        game("alpha/aria", "\u{1b}[1;31mred\u{1b}[0m plain"),
    );
    assert_eq!(rows(&mut app), ["red plain"]);
    let cells = cells_of(&mut app, "red plain");
    assert_eq!(
        (looks(&cells[..3]), looks(&cells[3..])),
        (vec![(Color::Red, Modifier::BOLD); 3], plain(6))
    );
}

#[test]
fn other_escape_sequences() {
    let mut app = app(&["alpha/aria"]);
    on_event(&mut app, game("alpha/aria", "before"));
    on_event(
        &mut app,
        game("alpha/aria", "a\u{1b}]0;title\u{7}b\u{1b}[2Jc"),
    );
    assert_eq!(rows(&mut app), ["before", "abc"]);
}

#[test]
fn color_across_two_lines() {
    let mut app = app(&["alpha/aria"]);
    on_event(&mut app, game("alpha/aria", "\u{1b}[32mgreen"));
    on_event(&mut app, game("alpha/aria", "still\u{1b}[0m done"));
    let green = vec![(Color::Green, Modifier::empty()); 5];
    let still = cells_of(&mut app, "still done");
    assert_eq!(
        (
            looks(&cells_of(&mut app, "green")),
            looks(&still[..5]),
            looks(&still[5..])
        ),
        (green.clone(), green, plain(5))
    );
}

#[test]
fn indexed_and_24_bit_colors() {
    let mut app = app(&["alpha/aria"]);
    on_event(
        &mut app,
        game("alpha/aria", "\u{1b}[38;5;208mA\u{1b}[38;2;10;20;30mB"),
    );
    let cells = cells_of(&mut app, "AB");
    assert_eq!(
        (cells[0].fg, cells[1].fg),
        (Color::Indexed(208), Color::Rgb(10, 20, 30))
    );
}

#[test]
fn prompt_with_no_line_end() {
    let mut app = app(&["alpha/aria"]);
    on_event(&mut app, prompt("alpha/aria", "Name: "));
    assert_eq!(screen(&mut app)[19], "Name:");
}

#[test]
fn read_ends_inside_an_escape() {
    let mut app = app(&["alpha/aria"]);
    on_event(&mut app, prompt("alpha/aria", "ab\u{1b}[3"));
    on_event(&mut app, game("alpha/aria", "ab\u{1b}[31mred"));
    assert_eq!(rows(&mut app), ["abred"]);
    let cells = cells_of(&mut app, "abred");
    assert_eq!(
        (looks(&cells[..2]), looks(&cells[2..])),
        (plain(2), vec![(Color::Red, Modifier::empty()); 3])
    );
}

#[test]
fn prompt_does_not_carry_its_style() {
    let mut app = app(&["alpha/aria"]);
    on_event(&mut app, prompt("alpha/aria", "\u{1b}[31mName: "));
    on_event(&mut app, game("alpha/aria", "plain"));
    assert_eq!(looks(&cells_of(&mut app, "plain")), plain(5));
}

/// A client whose pane of `main` shows the prompt `HP: 10>` on its last row.
fn with_a_prompt() -> Client {
    let mut app = app(&["alpha/aria"]);
    on_event(&mut app, prompt("alpha/aria", "HP: 10>"));
    assert_eq!(rows(&mut app), ["HP: 10>"]);
    app
}

#[test]
fn a_login_while_a_prompt_shows() {
    let mut app = with_a_prompt();
    let login = event("alpha/aria", Source::SOURCE_CREDENTIAL, "connect aria ****");
    on_event(&mut app, login);
    let rows = rows(&mut app);
    assert!(rows[0].ends_with("connect aria ****"), "{rows:?}");
    assert_eq!(rows[1..], ["HP: 10>"]);
}

#[test]
fn an_anti_idle_line_while_a_prompt_shows() {
    let mut app = app(&["alpha/aria"]);
    let mut config = config_with(REWRITE, &[], "{world}", &["world"], &[]);
    let main = mu_proto::OutputTable {
        show: lines_of(&["main", "sent"]),
        ..Default::default()
    };
    let layout = config.layout.get_or_insert_default();
    layout.outputs.insert("main".to_owned(), main);
    app.apply_config(config);
    on_event(&mut app, prompt("alpha/aria", "HP: 10>"));
    assert_eq!(rows(&mut app).last().unwrap(), "HP: 10>");
    let anti_idle = ClientEvent::Event(Event {
        world: "alpha/aria".to_owned(),
        kind: EventKind::EVENT_KIND_INPUT.into(),
        source: Source::SOURCE_SYSTEM.into(),
        text: "@@".to_owned(),
        ..Default::default()
    });
    on_event(&mut app, anti_idle);
    let rows = rows(&mut app);
    assert_eq!(rows[rows.len() - 2..], ["> @@", "HP: 10>"]);
}

#[test]
fn a_notice_while_a_prompt_shows() {
    let mut app = with_a_prompt();
    run_command(&mut app, "/nosuch");
    // The alert bar shows the same text, so the check reads the line after a dismiss.
    support::dismiss(&mut app);
    let rows = rows(&mut app);
    let notice = support::warning("unknown command /nosuch");
    assert_eq!(rows[rows.len() - 2..], [notice.as_str(), "HP: 10>"]);
}

#[test]
fn a_disconnect_while_a_prompt_shows() {
    let mut app = with_a_prompt();
    let disconnect = ClientEvent::Event(Event {
        world: "alpha/aria".to_owned(),
        kind: EventKind::EVENT_KIND_DISCONNECTED.into(),
        source: Source::SOURCE_SYSTEM.into(),
        text: "disconnected".to_owned(),
        ..Default::default()
    });
    on_event(&mut app, disconnect);
    let rows = rows(&mut app);
    assert!(rows.last().unwrap().ends_with("disconnected"), "{rows:?}");
    assert!(!rows.iter().any(|row| row == "HP: 10>"), "{rows:?}");
}

#[test]
fn open_osc() {
    let mut app = app(&["alpha/aria"]);
    on_event(&mut app, game("alpha/aria", "a\u{1b}]0;title"));
    on_event(&mut app, game("alpha/aria", "next"));
    assert_eq!(rows(&mut app), ["a", "next"]);
}

#[test]
fn reset_clears_each_pane() {
    let mut app = app(&["alpha/aria"]);
    on_event(&mut app, game("alpha/aria", "\u{1b}[31mred"));
    on_event(&mut app, prompt("alpha/aria", "Name: "));
    draw(&mut app);
    // Row 2 is the first row of the output, below the tabs and their rule.
    let press = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: 0,
        row: 2,
        modifiers: Modifiers::NONE,
    };
    assert_eq!(update(&mut app, Msg::Terminal(TermEvent::Mouse(press))), []);
    assert!(app.pane(app.focused_pane()).unwrap().selection().is_some());
    on_event(
        &mut app,
        ClientEvent::Reset {
            journal_id: "i".to_owned().into(),
            first_seq: 0,
            last_seq: 0,
        },
    );
    on_event(&mut app, game("alpha/aria", "after"));
    assert_eq!(rows(&mut app), ["after"]);
    let pane = app.pane(app.focused_pane()).unwrap();
    assert_eq!(
        (
            pane.selection(),
            pane.anchor(),
            looks(&cells_of(&mut app, "after"))
        ),
        (None, None, plain(5))
    );
}

/// `alpha/aria` with the game lines `1` to `count`, drawn once.
fn numbered(count: u32) -> Client {
    let mut app = app(&["alpha/aria"]);
    for n in 1..=count {
        on_event(&mut app, game("alpha/aria", &n.to_string()));
    }
    draw(&mut app);
    app
}

/// The rows of the pane on an 80 by 24 screen, with no status column and no scroll bar column. The
/// pane takes rows 2 to 19.
fn pane_rows(app: &mut Client) -> Vec<String> {
    let screen = screen(app);
    screen[2..20]
        .iter()
        .map(|row| {
            row.chars()
                .take(78)
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect()
}

fn wheel(app: &mut Client, kind: MouseEventKind) -> Vec<Effect> {
    let mouse = MouseEvent {
        kind,
        column: 10,
        row: 10,
        modifiers: Modifiers::NONE,
    };
    update(app, Msg::Terminal(TermEvent::Mouse(mouse)))
}

#[test]
fn back_and_forward() {
    // The pane of 18 rows shows the lines 18 to 35, and one page back shows 1 to 18.
    let mut app = numbered(35);
    assert_eq!(press(&mut app, key(KeyCode::PageUp)), []);
    let back = pane_rows(&mut app);
    assert_eq!(
        (back[0].as_str(), back.contains(&"35".to_owned())),
        ("1", false)
    );
    assert_eq!(press(&mut app, key(KeyCode::PageDown)), []);
    assert_eq!(pane_rows(&mut app).last().unwrap(), "35");
}

#[test]
fn new_line_while_scrolled_back() {
    let mut app = numbered(40);
    press(&mut app, key(KeyCode::PageUp));
    let before = pane_rows(&mut app);
    on_event(&mut app, game("alpha/aria", "ping"));
    assert_eq!(pane_rows(&mut app), before);
}

#[test]
fn new_styles_reload_the_window() {
    let mut app = numbered(40);
    press(&mut app, key(KeyCode::PageUp));
    let before = pane_rows(&mut app);
    let top = before[0].clone();
    let mut listed = world_of("alpha/aria");
    listed.line_styles = mu_proto::LineStyles {
        match_kib: 8,
        rules: vec![mu_proto::StyleRule {
            name: "all".to_owned(),
            pattern: r"\d+".to_owned(),
            style: std::iter::once(("bold".to_owned(), "true".to_owned())).collect(),
            ..Default::default()
        }],
        ..Default::default()
    }
    .into();
    update(&mut app, Msg::Listed(Ok(vec![listed])));
    let styled = cells_of(&mut app, &top);
    assert_eq!(pane_rows(&mut app), before);
    assert!(
        styled
            .iter()
            .all(|cell| cell.modifier.contains(Modifier::BOLD)),
        "{styled:?}"
    );
}

#[test]
fn enter_returns_to_the_bottom() {
    let mut app = numbered(40);
    press(&mut app, key(KeyCode::PageUp));
    type_text(&mut app, "hi");
    assert_eq!(
        support::sends_of(&press(&mut app, key(KeyCode::Enter))),
        [("alpha/aria", "hi")]
    );
    on_event(&mut app, event("alpha/aria", Source::SOURCE_PLAYER, "hi"));
    on_event(&mut app, game("alpha/aria", "You say, \"hi\""));
    assert_eq!(pane_rows(&mut app).last().unwrap(), "You say, \"hi\"");
}

#[test]
fn mouse_wheel_scrolls_three_rows() {
    let mut app = numbered(40);
    assert_eq!(
        (
            pane_rows(&mut app)[0].as_str(),
            wheel(&mut app, MouseEventKind::ScrollUp)
        ),
        ("23", vec![])
    );
    let rows = pane_rows(&mut app);
    assert_eq!((rows[0].as_str(), rows[17].as_str()), ("20", "37"));
}

#[test]
fn back_to_a_scrolled_world() {
    let mut app = two_worlds();
    for n in 1..=40 {
        on_event(&mut app, game("alpha/aria", &n.to_string()));
    }
    draw(&mut app);
    press(&mut app, key(KeyCode::PageUp));
    let before = pane_rows(&mut app);
    press(&mut app, alt(KeyCode::Right));
    let moved = top(&mut app);
    press(&mut app, alt(KeyCode::Left));
    assert_eq!(
        (moved.as_str(), pane_rows(&mut app)),
        ("alpha/aria [beta/bryn]", before)
    );
}

#[test]
fn page_up_does_nothing_below_the_minimum() {
    let mut app = app(&["alpha/aria"]);
    for n in 1..=30 {
        on_event(&mut app, game("alpha/aria", &n.to_string()));
    }
    // At 3 rows the screen is under the minimum, so PageUp does nothing. At 24 rows the output
    // ends on row 19.
    draw_sized(&mut app, 3);
    assert_eq!(press(&mut app, key(KeyCode::PageUp)), []);
    let rows = screen(&mut app);
    assert!(rows[19].starts_with("30 "), "{rows:#?}");
}

#[test]
fn page_keys_do_nothing_below_the_minimum() {
    let mut app = numbered(5);
    draw_sized(&mut app, 2);
    assert_eq!(
        (
            press(&mut app, key(KeyCode::PageUp)),
            press(&mut app, key(KeyCode::PageDown))
        ),
        (vec![], vec![])
    );
    let rows = text_rows(&draw_sized(&mut app, 2));
    assert_eq!(rows, ["need 40x8, have 80x2", ""]);
}

/// A mouse report of the left button at the cell `column`, `row`.
fn left(app: &mut Client, kind: MouseEventKind, column: u16, row: u16) -> Vec<Effect> {
    let mouse = MouseEvent {
        kind,
        column,
        row,
        modifiers: Modifiers::NONE,
    };
    update(app, Msg::Terminal(TermEvent::Mouse(mouse)))
}

/// The number of reversed cells of the pane, with no cell of the top row or the input line.
fn reversed_cells(app: &mut Client) -> usize {
    let buffer = draw(app);
    (1..23)
        .flat_map(|y| (0..80).map(move |x| (x, y)))
        .filter(|&at| buffer[at].modifier.contains(Modifier::REVERSED))
        .count()
}

#[test]
fn click_clears_selection() {
    let mut app = app(&["alpha/aria"]);
    on_event(&mut app, game("alpha/aria", "You say, \"hello\""));
    draw(&mut app);
    // Row 2 is the first row of the output.
    left(&mut app, MouseEventKind::Down(MouseButton::Left), 11, 2);
    left(&mut app, MouseEventKind::Drag(MouseButton::Left), 15, 2);
    let copied = left(&mut app, MouseEventKind::Up(MouseButton::Left), 15, 2);
    assert_eq!(
        (copied, reversed_cells(&mut app)),
        (vec![Effect::ClipboardWrite("hello".to_owned())], 5)
    );
    left(&mut app, MouseEventKind::Down(MouseButton::Left), 3, 2);
    let clicked = left(&mut app, MouseEventKind::Up(MouseButton::Left), 3, 2);
    assert_eq!((clicked, reversed_cells(&mut app)), (vec![], 0));
}

#[derive(Clone, Debug)]
enum Step {
    Next,
    Previous,
    Down,
    Up,
    Enter,
    Line(usize),
    Reset,
    Lost,
}

const WORLD_NAMES: [&str; 4] = ["alpha/aria", "beta/bryn", "alpha-2/cy", "alpha/bea"];

fn step() -> impl Strategy<Value = Step> {
    prop_oneof![
        Just(Step::Next),
        Just(Step::Previous),
        Just(Step::Down),
        Just(Step::Up),
        Just(Step::Enter),
        (0..WORLD_NAMES.len()).prop_map(Step::Line),
        Just(Step::Reset),
        Just(Step::Lost),
    ]
}

proptest! {
    #[test]
    fn focus_is_always_valid(start in 0..=WORLD_NAMES.len(), steps in proptest::collection::vec(step(), 0..40)) {
        let mut app = app(&WORLD_NAMES[..start]);
        for step in steps {
            match step {
                Step::Next => { press(&mut app, alt(KeyCode::Right)); }
                Step::Previous => { press(&mut app, alt(KeyCode::Left)); }
                Step::Down => { press(&mut app, alt(KeyCode::Down)); }
                Step::Up => { press(&mut app, alt(KeyCode::Up)); }
                Step::Enter => { press(&mut app, key(KeyCode::Enter)); }
                Step::Line(n) => on_event(&mut app, game(WORLD_NAMES[n], "line")),
                Step::Reset => on_event(&mut app, ClientEvent::Reset { journal_id: "i".to_owned().into(), first_seq: 0, last_seq: 0 }),
                Step::Lost => on_event(&mut app, ClientEvent::Lost(mu_client::LostCause::Ended)),
            }
            let names = app.world_names();
            match app.focused() {
                Some(focus) => prop_assert!(names.contains(&focus)),
                None => prop_assert!(names.is_empty()),
            }
        }
    }
}

// Ctrl+M, a send of each line, and a join in place.

/// The server refuses the released send of `world`, which holds `text`, because the world is
/// not connected.
fn not_connected(app: &mut Client, world: &str, text: &str) {
    let reason = format!("{world} is not connected");
    let reply = refused(&released(app, world, text), &reason);
    on_reply(app, reply);
}

/// The released send of `world`, which holds `text`.
fn released(app: &Client, world: &str, text: &str) -> Send {
    let send = app
        .sends()
        .released(world)
        .expect("a released send")
        .clone();
    assert_eq!(send.text(), text);
    send
}

#[test]
fn ctrl_m_sends() {
    let mut app = two_worlds();
    press(&mut app, alt(KeyCode::Right));
    type_text(&mut app, "hi");
    assert_eq!(
        support::sends_of(&press(&mut app, ctrl('m'))),
        [("beta/bryn", "hi")]
    );
    assert_eq!(app.input(), "");
}

/// The answer that the server took the released send of `world`, which holds `text`, and the
/// effects of it.
fn sent(app: &mut Client, world: &str, text: &str) -> Vec<Effect> {
    let reply = taken(&released(app, world, text));
    update(app, Msg::Reply(reply))
}

fn alt_enter() -> KeyEvent {
    KeyEvent::new(KeyCode::Enter, Modifiers::ALT)
}

fn alt_r() -> KeyEvent {
    KeyEvent::new(KeyCode::Char('r'), Modifiers::ALT)
}

/// True if the screen shows `text`, also across a wrap. The rows join with a space.
fn shows(app: &mut Client, text: &str) -> bool {
    screen(app)
        .iter()
        .map(|row| row.trim_end())
        .collect::<Vec<_>>()
        .join(" ")
        .contains(text)
}

/// Whether a line of a pane is a warning line that holds `text`, after a dismiss of the alert
/// bar.
fn has_notice(app: &mut Client, text: &str) -> bool {
    has_line(app, support::WARNING, text)
}

/// Whether a line of a pane starts with `leader` and holds `text`. The alert bar shows the
/// same text over the top row of `main`, so this dismisses it first.
fn has_line(app: &mut Client, leader: &str, text: &str) -> bool {
    support::dismiss(app);
    screen(app)
        .iter()
        .any(|row| row.starts_with(leader) && row.contains(text))
}

#[test]
fn each_line_is_a_command() {
    for modifiers in [Modifiers::ALT, Modifiers::CONTROL] {
        let mut app = two_worlds();
        type_lines(&mut app, &["one", "", "two"]);
        let enter = KeyEvent::new(KeyCode::Enter, modifiers);
        assert_eq!(
            support::sends_of(&press(&mut app, enter)),
            [("alpha/aria", "one")]
        );
        assert_eq!(app.input(), "");
        assert_eq!(
            support::sends_of(&sent(&mut app, "alpha/aria", "one")),
            [("alpha/aria", "")]
        );
        assert_eq!(
            support::sends_of(&sent(&mut app, "alpha/aria", "")),
            [("alpha/aria", "two")]
        );
        assert_eq!(sent(&mut app, "alpha/aria", "two"), []);
    }
}

#[test]
fn focus_moves_between_two_lines() {
    let mut app = two_worlds();
    type_lines(&mut app, &["one", "two"]);
    assert_eq!(
        support::sends_of(&press(&mut app, alt_enter())),
        [("alpha/aria", "one")]
    );
    press(&mut app, alt(KeyCode::Right));
    assert_eq!(app.focused(), Some("beta/bryn"));
    assert_eq!(
        support::sends_of(&sent(&mut app, "alpha/aria", "one")),
        [("alpha/aria", "two")]
    );
}

#[test]
fn a_line_that_the_server_refuses() {
    let mut app = two_worlds();
    type_lines(&mut app, &["one", "two", "three"]);
    assert_eq!(
        support::sends_of(&press(&mut app, alt_enter())),
        [("alpha/aria", "one")]
    );
    assert_eq!(
        support::sends_of(&sent(&mut app, "alpha/aria", "one")),
        [("alpha/aria", "two")]
    );
    let two = released(&app, "alpha/aria", "two");
    not_connected(&mut app, "alpha/aria", "two");
    assert_eq!(app.input(), "two");
    assert_eq!(update(&mut app, Msg::Reply(taken(&two))), []);
    assert!(has_notice(&mut app, "not connected (1 in history)"));
    up(&mut app);
    assert_eq!(app.input(), "three");
    up(&mut app);
    assert_eq!(app.input(), "one\ntwo\nthree");
}

#[test]
fn the_last_line_is_refused() {
    let mut app = two_worlds();
    type_lines(&mut app, &["one", "two"]);
    assert_eq!(
        support::sends_of(&press(&mut app, alt_enter())),
        [("alpha/aria", "one")]
    );
    assert_eq!(
        support::sends_of(&sent(&mut app, "alpha/aria", "one")),
        [("alpha/aria", "two")]
    );
    type_text(&mut app, "later");
    not_connected(&mut app, "alpha/aria", "two");
    assert_eq!(app.input(), "two");
    up(&mut app);
    assert_eq!(app.input(), "later");
}

#[test]
fn sends_to_a_world_go_one_at_a_time() {
    let mut app = two_worlds();
    type_text(&mut app, "one");
    assert_eq!(
        support::sends_of(&press(&mut app, key(KeyCode::Enter))),
        [("alpha/aria", "one")]
    );
    // The second send waits for the reply of the first one, and the editor is empty.
    type_text(&mut app, "two");
    assert_eq!(press(&mut app, key(KeyCode::Enter)), []);
    assert_eq!(app.input(), "");
    assert_eq!(
        support::sends_of(&sent(&mut app, "alpha/aria", "one")),
        [("alpha/aria", "two")]
    );
    assert_eq!(sent(&mut app, "alpha/aria", "two"), []);
}

#[test]
fn send_goes_after_the_lines_that_wait() {
    for second in [key(KeyCode::Enter), alt_enter()] {
        let mut app = two_worlds();
        type_lines(&mut app, &["one", "two"]);
        assert_eq!(
            support::sends_of(&press(&mut app, alt_enter())),
            [("alpha/aria", "one")]
        );
        type_text(&mut app, "next");
        assert_eq!(press(&mut app, second), []);
        assert_eq!(app.input(), "");
        assert_eq!(
            support::sends_of(&sent(&mut app, "alpha/aria", "one")),
            [("alpha/aria", "two")]
        );
        assert_eq!(
            support::sends_of(&sent(&mut app, "alpha/aria", "two")),
            [("alpha/aria", "next")]
        );
        assert_eq!(sent(&mut app, "alpha/aria", "next"), []);
    }
}

#[test]
fn lines_go_after_a_send_with_the_same_text() {
    let mut app = two_worlds();
    type_text(&mut app, "one");
    assert_eq!(
        support::sends_of(&press(&mut app, key(KeyCode::Enter))),
        [("alpha/aria", "one")]
    );
    type_lines(&mut app, &["one", "two"]);
    assert_eq!(press(&mut app, alt_enter()), []);
    // Each reply moves the sends on by one, also if two sends hold the same text.
    assert_eq!(
        support::sends_of(&sent(&mut app, "alpha/aria", "one")),
        [("alpha/aria", "one")]
    );
    assert_eq!(
        support::sends_of(&sent(&mut app, "alpha/aria", "one")),
        [("alpha/aria", "two")]
    );
    assert_eq!(sent(&mut app, "alpha/aria", "two"), []);
}

#[test]
fn an_answer_names_its_send() {
    let mut app = two_worlds();
    type_text(&mut app, "one");
    let first = support::send_of(&press(&mut app, key(KeyCode::Enter)));
    type_text(&mut app, "one");
    assert_eq!(press(&mut app, key(KeyCode::Enter)), []);
    let second = support::send_of(&update(&mut app, Msg::Reply(taken(&first))));
    assert_eq!((second.text(), second.id() == first.id()), ("one", false));
    assert_eq!(update(&mut app, Msg::Reply(taken(&first))), []);
    assert_eq!(app.sends().released("alpha/aria"), Some(&second));
}

#[test]
fn send_to_another_world_does_not_wait() {
    let mut app = two_worlds();
    type_text(&mut app, "before");
    assert_eq!(
        support::sends_of(&press(&mut app, key(KeyCode::Enter))),
        [("alpha/aria", "before")]
    );
    press(&mut app, alt(KeyCode::Right));
    type_lines(&mut app, &["one", "two"]);
    assert_eq!(
        support::sends_of(&press(&mut app, alt_enter())),
        [("beta/bryn", "one")]
    );
    // The reply of one world does not move the sends of the other.
    assert_eq!(sent(&mut app, "alpha/aria", "before"), []);
    assert_eq!(
        support::sends_of(&sent(&mut app, "beta/bryn", "one")),
        [("beta/bryn", "two")]
    );
}

#[test]
fn a_refused_send_of_enter_with_a_send_after_it() {
    let mut app = two_worlds();
    type_text(&mut app, "one");
    assert_eq!(
        support::sends_of(&press(&mut app, key(KeyCode::Enter))),
        [("alpha/aria", "one")]
    );
    type_text(&mut app, "two");
    assert_eq!(press(&mut app, key(KeyCode::Enter)), []);
    type_text(&mut app, "later");
    not_connected(&mut app, "alpha/aria", "one");
    assert_eq!(app.input(), "one");
    assert!(has_notice(&mut app, "not connected (2 in history)"));
    up(&mut app);
    assert_eq!(app.input(), "two");
    up(&mut app);
    assert_eq!(app.input(), "later");
    // No send of the world waits now, so a new send goes at once.
    assert_eq!(
        support::sends_of(&press(&mut app, key(KeyCode::Enter))),
        [("alpha/aria", "later")]
    );
}

#[test]
fn the_sends_stay_apart() {
    let mut app = two_worlds();
    type_lines(&mut app, &["a", "b"]);
    assert_eq!(
        support::sends_of(&press(&mut app, key(KeyCode::Enter))),
        [("alpha/aria", "a\nb")]
    );
    type_text(&mut app, "c");
    assert_eq!(press(&mut app, key(KeyCode::Enter)), []);
    not_connected(&mut app, "alpha/aria", "a\nb");
    assert_eq!(app.input(), "a\nb");
    // The returned `c` equals the newest entry, so the history keeps no new entry.
    assert!(has_notice(&mut app, "not connected"));
    assert!(!shows(&mut app, "in history"));
    up(&mut app);
    assert_eq!(app.input(), "c");
}

#[test]
fn hint_does_not_come_back_after_a_reset() {
    let mut app = listed();
    let reset = ClientEvent::Reset {
        journal_id: "i".to_owned().into(),
        first_seq: 0,
        last_seq: 0,
    };
    // The client starts with a Reset.
    on_event(&mut app, reset.clone());
    press(&mut app, alt(KeyCode::Right));
    type_lines(&mut app, &["one", "two"]);
    press(&mut app, alt_r());
    support::dismiss(&mut app);
    assert!(has_notice(&mut app, "sets no line break"));
    on_event(&mut app, reset);
    assert!(!shows(&mut app, "sets no line break"));
}

#[test]
fn line_break_that_the_editor_cannot_hold_is_no_line_break() {
    for line_break in ["", "\u{1b}[2J", "a\nb"] {
        let world = World {
            name: "alpha/aria".to_owned(),
            line_break: Some(line_break.to_owned()),
            ..Default::default()
        };
        let mut app = after_list(Ok(vec![world]));
        type_lines(&mut app, &["one", "two"]);
        press(&mut app, alt_r());
        assert_eq!(app.input(), "one\ntwo", "{line_break:?}");
    }
}

/// A model from a list of worlds: `alpha/aria` with the line break `%r`, and `beta/bryn` with
/// none.
fn listed() -> Client {
    let world = |name: &str, line_break: Option<&str>| World {
        name: name.to_owned(),
        line_break: line_break.map(str::to_owned),
        ..Default::default()
    };
    after_list(Ok(vec![
        world("alpha/aria", Some("%r")),
        world("beta/bryn", None),
    ]))
}

#[test]
fn lines_become_one_line() {
    let mut app = listed();
    type_lines(&mut app, &["one", "two"]);
    assert_eq!(press(&mut app, alt_r()), []);
    assert_eq!(app.input(), "one%rtwo");
    assert_eq!(press(&mut app, ctrl('z')), []);
    assert_eq!(press(&mut app, ctrl('z')), []);
    assert_eq!(app.input(), "one\ntwo");
}

#[test]
fn join_with_no_line_break() {
    let mut app = listed();
    press(&mut app, alt(KeyCode::Right));
    type_lines(&mut app, &["one", "two"]);
    assert_eq!(press(&mut app, alt_r()), []);
    assert_eq!(app.input(), "one\ntwo");
    let screen = screen(&mut app);
    assert!(
        screen
            .iter()
            .any(|row| support::is_warning(row) && row.contains("line break")),
        "{screen:?}"
    );
    assert_eq!(screen[20..22], ["one", "two"]);
}

// Sends that wait: the count, a lost server, and a quit.

/// Alpha with the lines `one`, `two` and `three` sent by Alt+Enter: `one` is with the server,
/// and `two` and `three` wait.
fn three_lines_sent() -> Client {
    let mut app = two_worlds();
    type_lines(&mut app, &["one", "two", "three"]);
    assert_eq!(
        support::sends_of(&press(&mut app, alt_enter())),
        [("alpha/aria", "one")]
    );
    app
}

#[test]
fn top_row_counts_the_sends_that_wait() {
    let mut app = three_lines_sent();
    assert_eq!(top(&mut app), "[alpha/aria] (2 waiting) beta/bryn*");
    sent(&mut app, "alpha/aria", "one");
    assert_eq!(top(&mut app), "[alpha/aria] (1 waiting) beta/bryn*");
    sent(&mut app, "alpha/aria", "two");
    assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");
}

#[test]
fn the_stream_ends_while_lines_wait() {
    let mut app = three_lines_sent();
    type_text(&mut app, "later");
    on_event(&mut app, ClientEvent::Lost(mu_client::LostCause::Ended));
    assert_eq!(app.input(), "two");
    assert!(has_line(
        &mut app,
        support::ERROR,
        "2 lines that waited went back"
    ));
    assert!(screen(&mut app).join(" ").contains("(2 in history)"));
    up(&mut app);
    assert_eq!(app.input(), "three");
    up(&mut app);
    assert_eq!(app.input(), "later");
    // The send with the server stays: its reply sends nothing more.
    assert_eq!(sent(&mut app, "alpha/aria", "one"), []);
}

#[test]
fn the_server_resets_while_lines_wait() {
    let mut app = three_lines_sent();
    on_event(
        &mut app,
        ClientEvent::Reset {
            journal_id: "i".to_owned().into(),
            first_seq: 0,
            last_seq: 0,
        },
    );
    assert_eq!(app.input(), "two");
    assert!(has_line(
        &mut app,
        support::ERROR,
        "the server started again"
    ));
    up(&mut app);
    assert_eq!(app.input(), "three");
}

#[test]
fn a_refusal_after_the_stream_ended() {
    let mut app = three_lines_sent();
    on_event(&mut app, ClientEvent::Lost(mu_client::LostCause::Ended));
    not_connected(&mut app, "alpha/aria", "one");
    assert_eq!(app.input(), "one");
    up(&mut app);
    assert_eq!(app.input(), "two");
    up(&mut app);
    assert_eq!(app.input(), "three");
}

#[test]
fn quit_with_waiting_sends_asks_again() {
    let mut app = three_lines_sent();
    assert_eq!(press(&mut app, ctrl('c')), []);
    // Esc would end the wait for the second Ctrl+C, so the check reads the alert bar.
    let alert = alert_row(&mut app).unwrap_or_default();
    assert!(
        support::is_warning(&alert) && alert.contains("3 lines not sent yet"),
        "{alert}"
    );
    assert_eq!(press(&mut app, ctrl('c')), [Effect::Quit]);
}

#[test]
fn another_key_cancels_the_second_quit() {
    let mut app = three_lines_sent();
    press(&mut app, ctrl('c'));
    type_text(&mut app, "x");
    assert_eq!(press(&mut app, ctrl('c')), []);
}

#[test]
fn ctrl_c_with_a_text_that_waits_closes_the_modal() {
    let mut app = three_lines_sent();
    help_on(&mut app, 80, 24);
    assert_eq!(press(&mut app, ctrl('c')), []);
    let alert = alert_row(&mut app).unwrap_or_default();
    assert!(
        app.modal().is_none() && support::is_warning(&alert) && alert.contains("not sent yet"),
        "{alert}"
    );
}

#[test]
fn quit_with_no_waiting_send_leaves_at_once() {
    let mut app = three_lines_sent();
    sent(&mut app, "alpha/aria", "one");
    sent(&mut app, "alpha/aria", "two");
    sent(&mut app, "alpha/aria", "three");
    let first = quits(&mut app, ctrl('c'));
    let alert = alert_row(&mut app).unwrap_or_default();
    assert!(
        !first && alert.contains("press ctrl+c again to quit") && !alert.contains("not sent"),
        "{alert}"
    );
    assert_eq!(press(&mut app, ctrl('c')), [Effect::Quit]);
}

// Two presses of a key of `client-quit` within 2 seconds quit.

/// Presses `key` and gives true if the client quits.
fn quits(app: &mut Client, key: KeyEvent) -> bool {
    press(app, key).contains(&Effect::Quit)
}

/// Presses `key` at the clock time `now_ms` and gives true if the client quits.
fn quits_at(app: &mut Client, now_ms: i64, key: KeyEvent) -> bool {
    update_at(app, now_ms, Msg::Terminal(TermEvent::Key(key))).contains(&Effect::Quit)
}

/// The text of the alert bar, or an empty text with no alert bar.
fn alert_text(app: &mut Client) -> String {
    alert_row(app).unwrap_or_default()
}

/// `two_worlds` with the line `one` sent to `alpha/aria` and no answer of the server.
fn one_line_waits() -> Client {
    let mut app = two_worlds();
    type_text(&mut app, "one");
    assert_eq!(
        support::sends_of(&press(&mut app, key(KeyCode::Enter))),
        [("alpha/aria", "one")]
    );
    app
}

/// `two_worlds` with `"leader q" = "client-quit"` in `[keys]`.
fn leader_q_quits() -> Client {
    let mut app = two_worlds();
    support::bind_keys(
        &mut app,
        &[(mu_config::KeyContext::Panes, &[("leader q", "client-quit")])],
    );
    app
}

#[test]
fn one_press_does_not_quit() {
    let mut app = app(&["alpha/aria"]);
    assert!(!quits_at(&mut app, 0, ctrl('c')));
}

#[test]
fn the_second_press_just_in_time() {
    let mut app = two_worlds();
    let first = quits_at(&mut app, 0, ctrl('c'));
    assert_eq!((first, quits_at(&mut app, 1999, ctrl('c'))), (false, true));
}

#[test]
fn the_second_press_too_late() {
    let mut app = two_worlds();
    let first = quits_at(&mut app, 0, ctrl('c'));
    let late = quits_at(&mut app, 2000, ctrl('c'));
    let alert = alert_text(&mut app);
    assert!(
        !first && !late && alert.contains("press ctrl+c again to quit"),
        "{alert}"
    );
    assert!(quits_at(&mut app, 3000, ctrl('c')));
}

#[test]
fn a_key_sequence_quits_on_its_second_press() {
    let mut app = leader_q_quits();
    let first = [ctrl_g(), letter('q')].map(|each| quits_at(&mut app, 0, each));
    let second = [ctrl_g(), letter('q')].map(|each| quits_at(&mut app, 500, each));
    assert_eq!((first, second), ([false, false], [false, true]));
}

#[test]
fn the_hint_names_a_key_sequence() {
    let mut app = leader_q_quits();
    press_all(&mut app, &[ctrl_g(), letter('q')]);
    let alert = alert_text(&mut app);
    assert!(alert.contains("press leader q again to quit"), "{alert}");
}

#[test]
fn the_hint_names_the_sequence_that_ran() {
    let mut app = two_worlds();
    support::bind_keys(
        &mut app,
        &[(
            mu_config::KeyContext::Panes,
            &[("leader q", "client-quit"), ("leader x", "client-quit")],
        )],
    );
    press_all(&mut app, &[ctrl_g(), letter('x')]);
    let alert = alert_text(&mut app);
    assert!(alert.contains("press leader x again to quit"), "{alert}");
}

#[test]
fn the_hint_with_a_text_that_waits() {
    let mut app = one_line_waits();
    press(&mut app, ctrl('c'));
    let alert = alert_text(&mut app);
    assert!(
        support::is_warning(&alert)
            && alert.contains("1 line not sent yet; press ctrl+c again to quit and drop them"),
        "{alert}"
    );
}

#[test]
fn the_hint_goes_after_2_seconds() {
    let mut app = two_worlds();
    quits_at(&mut app, 0, ctrl('c'));
    tick(&mut app, 1999);
    let before = alert_text(&mut app);
    tick(&mut app, 2000);
    assert!(
        before.contains("press ctrl+c again to quit") && !app.shows_an_alert(),
        "{before}"
    );
}

#[test]
fn another_key_removes_the_hint() {
    let mut app = two_worlds();
    press(&mut app, ctrl('c'));
    type_text(&mut app, "x");
    assert_eq!((app.shows_an_alert(), app.input()), (false, "x".to_owned()));
}

/// True if a row of the screen holds `text`, after Esc ends the quit and its hint.
fn a_row_holds_after_esc(app: &mut Client, text: &str) -> bool {
    assert_eq!(press(app, key(KeyCode::Escape)), []);
    screen(app).iter().any(|row| row.contains(text))
}

#[test]
fn the_hint_adds_no_line() {
    let mut app = laptop_with(sidebar_lines());
    press(&mut app, ctrl('c'));
    let shown = alert_text(&mut app).contains("press ctrl+c");
    assert_eq!(
        (shown, a_row_holds_after_esc(&mut app, "press ctrl+c")),
        (true, false)
    );
}

#[test]
fn the_hint_with_a_text_that_waits_adds_no_line() {
    let mut app = three_lines_sent();
    press(&mut app, ctrl('c'));
    let shown = alert_text(&mut app).contains("not sent yet");
    assert_eq!(
        (shown, a_row_holds_after_esc(&mut app, "not sent yet")),
        (true, false)
    );
}

#[test]
fn the_hint_keeps_an_error_of_the_world() {
    let mut app = two_worlds();
    an_error(&mut app);
    quits_at(&mut app, 100, ctrl('c'));
    let hint = alert_text(&mut app);
    type_text(&mut app, "x");
    let after = alert_text(&mut app);
    assert!(
        hint.contains("press ctrl+c again to quit") && after.contains("boom"),
        "{hint} / {after}"
    );
}

#[test]
fn the_count_follows_the_lines_that_wait() {
    let mut app = one_line_waits();
    press(&mut app, ctrl('c'));
    sent(&mut app, "alpha/aria", "one");
    let alert = alert_text(&mut app);
    assert!(
        alert.contains("press ctrl+c again to quit") && !alert.contains("not sent"),
        "{alert}"
    );
}

#[test]
fn another_key_removes_the_hint_after_the_line_is_sent() {
    let mut app = one_line_waits();
    press(&mut app, ctrl('c'));
    sent(&mut app, "alpha/aria", "one");
    type_text(&mut app, "x");
    assert!(!app.shows_an_alert());
}

#[test]
fn esc_on_the_hint_shows_the_older_notice() {
    let mut app = failed_listing();
    press(&mut app, ctrl('c'));
    assert_eq!(press(&mut app, key(KeyCode::Escape)), []);
    let error = alert_text(&mut app);
    let again = quits(&mut app, ctrl('c'));
    let hint = alert_text(&mut app);
    assert!(
        error.contains("could not list the worlds")
            && !again
            && hint.contains("press ctrl+c again to quit"),
        "{error} / {hint}"
    );
}

#[test]
fn the_hint_names_the_key() {
    let mut app = two_worlds();
    press(&mut app, ctrl('d'));
    let alert = alert_text(&mut app);
    assert!(alert.contains("press ctrl+d again to quit"), "{alert}");
}

#[test]
fn ctrl_c_then_ctrl_d_quits() {
    let mut app = two_worlds();
    let first = quits(&mut app, ctrl('c'));
    assert_eq!((first, quits(&mut app, ctrl('d'))), (false, true));
}

#[test]
fn ctrl_d_quits_from_a_modal() {
    let mut app = two_worlds();
    help_on(&mut app, 80, 24);
    let first = quits(&mut app, ctrl('d'));
    let (closed, alert) = (app.modal().is_none(), alert_text(&mut app));
    assert!(
        !first && closed && alert.contains("press ctrl+d again to quit"),
        "{alert}"
    );
    assert!(quits(&mut app, ctrl('d')));
}

#[test]
fn ctrl_d_quits_from_the_menu() {
    let mut app = two_worlds();
    draw(&mut app);
    type_text(&mut app, "/la");
    ctrl_space(&mut app);
    assert!(menu_rows(&app).is_some());
    let first = quits(&mut app, ctrl('d'));
    assert_eq!((first, quits(&mut app, ctrl('d'))), (false, true));
}

#[test]
fn ctrl_d_ends_the_sequence() {
    let mut app = two_worlds();
    press_all(&mut app, &[ctrl_g(), letter('w')]);
    let effects = press(&mut app, ctrl('d'));
    assert_eq!(
        (effects, app.waiting().is_empty(), app.shows_an_alert()),
        (vec![], true, false)
    );
}

#[test]
fn a_key_quits_after_a_quit_command() {
    let mut app = one_line_waits();
    update(&mut app, Msg::Clock(0));
    assert_eq!(run_command(&mut app, "/client-quit"), []);
    assert!(quits_at(&mut app, 5000, ctrl('c')));
}

// Lists of the worlds and the line break, then more cases of the sends that wait, the quit
// and a paste during the probe.

/// A client whose first list failed, with `alpha/aria` from its first event.
fn unlisted_world() -> Client {
    let mut app = failed_listing();
    let effects = update(&mut app, Msg::Client(game("alpha/aria", "Welcome, aria.")));
    assert_eq!(effects, [Effect::ListWorlds]);
    app
}

fn alpha_with_line_break() -> Vec<World> {
    vec![World {
        name: "alpha/aria".to_owned(),
        line_break: Some("%r".to_owned()),
        ..Default::default()
    }]
}

#[test]
fn list_takes_the_line_break_of_a_new_world() {
    let mut app = unlisted_world();
    let effects = update(&mut app, Msg::Listed(Ok(alpha_with_line_break())));
    // The world has a line, so its history starts to load.
    assert!(
        matches!(effects[..], [Effect::FillStep { .. }]),
        "{effects:?}"
    );
    type_lines(&mut app, &["one", "two"]);
    press(&mut app, alt_r());
    assert_eq!(app.input(), "one%rtwo");
}

#[test]
fn unknown_line_break_asks_the_server() {
    let mut app = unlisted_world();
    update(&mut app, Msg::Listed(Err("no server".to_owned())));
    type_lines(&mut app, &["one", "two"]);
    assert_eq!(press(&mut app, alt_r()), [Effect::ListWorlds]);
    assert!(has_notice(&mut app, "does not know the line break"));
    assert!(!shows(&mut app, "sets no line break"));
    assert_eq!(app.input(), "one\ntwo");
}

#[test]
fn one_list_at_a_time() {
    let mut app = unlisted_world();
    // The list of the first event is still with the server.
    assert_eq!(press(&mut app, alt_r()), []);
    on_event(&mut app, game("beta/bryn", "Welcome, bryn."));
    assert_eq!(update(&mut app, Msg::Client(game("gamma/cora", "hi"))), []);
}

#[test]
fn reset_asks_for_the_list() {
    let mut app = listed();
    let reset = ClientEvent::Reset {
        journal_id: "i".to_owned().into(),
        first_seq: 0,
        last_seq: 0,
    };
    assert_eq!(update(&mut app, Msg::Client(reset)), [Effect::ListWorlds]);
}

#[test]
fn paste_during_the_probe_fills_the_editor() {
    let mut app = two_worlds();
    let mut pending = Vec::new();
    let mut skip = mu_tui::probe::Skip::Nothing;
    let framed = mu_tui::probe::frame(&mut pending, &mut skip, b"\x1b[200~one\rtwo\x1b[201~");
    for event in framed.events {
        assert_eq!(update(&mut app, Msg::Terminal(event)), []);
    }
    assert_eq!(app.input(), "one\ntwo");
}

#[test]
fn alt_r_with_no_world_names_the_line_break() {
    let mut app = failed_listing();
    type_lines(&mut app, &["one", "two"]);
    assert_eq!(press(&mut app, alt_r()), []);
    assert!(has_notice(&mut app, "line break"));
    assert_eq!(app.input(), "one\ntwo");
}

#[test]
fn quit_with_only_the_line_with_the_server_asks_again() {
    let mut app = two_worlds();
    type_text(&mut app, "one");
    assert_eq!(
        support::sends_of(&press(&mut app, key(KeyCode::Enter))),
        [("alpha/aria", "one")]
    );
    assert_eq!(press(&mut app, ctrl('c')), []);
    // Esc would end the wait for the second Ctrl+C, so the check reads the alert bar.
    let alert = alert_row(&mut app).unwrap_or_default();
    assert!(
        support::is_warning(&alert) && alert.contains("1 line not sent yet"),
        "{alert}"
    );
    assert_eq!(press(&mut app, ctrl('c')), [Effect::Quit]);
}

#[test]
fn lines_of_two_worlds_wait() {
    // Each model has its own map of sends, so the 32 runs very likely see both orders of a hash
    // map.
    for _ in 0..32 {
        let mut app = two_worlds();
        press(&mut app, alt(KeyCode::Right));
        type_lines(&mut app, &["b1", "b2"]);
        assert_eq!(
            support::sends_of(&press(&mut app, alt_enter())),
            [("beta/bryn", "b1")]
        );
        press(&mut app, alt(KeyCode::Left));
        type_lines(&mut app, &["a1", "a2"]);
        assert_eq!(
            support::sends_of(&press(&mut app, alt_enter())),
            [("alpha/aria", "a1")]
        );
        on_event(&mut app, ClientEvent::Lost(mu_client::LostCause::Ended));
        assert_eq!(app.input(), "a2");
        assert!(shows(&mut app, "1 line of alpha/aria, 1 line of beta/bryn"));
        // Each editor was empty, and nothing went into history, so the hint has no count.
        assert!(!shows(&mut app, "in history"), "{:?}", screen(&mut app));
        press(&mut app, alt(KeyCode::Right));
        assert_eq!(app.input(), "b2");
    }
}

#[test]
fn notice_of_the_returned_lines_does_not_come_back_after_a_reset() {
    let mut app = three_lines_sent();
    on_event(&mut app, ClientEvent::Lost(mu_client::LostCause::Ended));
    support::dismiss(&mut app);
    assert!(has_line(&mut app, support::ERROR, "lines that waited"));
    let reset = ClientEvent::Reset {
        journal_id: "i".to_owned().into(),
        first_seq: 0,
        last_seq: 0,
    };
    on_event(&mut app, reset);
    // The reset clears the pane and does not bring hints back, and nothing waits any more, so no
    // line about returned lines is on the screen.
    assert!(!shows(&mut app, "lines that waited"));
}

#[test]
fn reset_during_a_list_asks_again_after_its_reply() {
    // The new world asked for a list, and its reply did not come yet.
    let mut app = unlisted_world();
    let reset = ClientEvent::Reset {
        journal_id: "i".to_owned().into(),
        first_seq: 0,
        last_seq: 0,
    };
    on_event(&mut app, reset);
    let after = update(&mut app, Msg::Listed(Err("old server".to_owned())));
    assert_eq!(after, [Effect::ListWorlds]);
}

#[test]
fn failed_list_names_its_reason_at_alt_r() {
    let mut app = unlisted_world();
    assert_eq!(
        update(
            &mut app,
            Msg::Listed(Err("unavailable: no server".to_owned()))
        ),
        []
    );
    type_lines(&mut app, &["one", "two"]);
    assert_eq!(press(&mut app, alt_r()), [Effect::ListWorlds]);
    assert!(shows(
        &mut app,
        "the last list of the worlds failed (unavailable: no server)"
    ));
}

#[test]
fn list_adds_a_world_that_the_client_did_not_hold() {
    let mut app = failed_listing();
    let beta = World {
        name: "beta/bryn".to_owned(),
        ..Default::default()
    };
    assert_eq!(update(&mut app, Msg::Listed(Ok(vec![beta]))), []);
    assert!(top(&mut app).contains("beta/bryn"));
}

// The leader, W and a digit switch to a world by its place, and Alt+Home and Alt+End scroll to the
// ends.

fn alt(code: KeyCode) -> KeyEvent {
    KeyEvent::new(code, Modifiers::ALT)
}

#[test]
fn the_second_world() {
    let mut app = two_worlds();
    press_all(&mut app, &[ctrl_g(), letter('w'), letter('2')]);
    assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");
}

#[test]
fn no_world_at_that_place() {
    let mut app = two_worlds();
    press_all(&mut app, &[ctrl_g(), letter('w'), letter('3')]);
    assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");
}

#[test]
fn back_to_the_first_world() {
    let mut app = two_worlds();
    press(&mut app, alt(KeyCode::Right));
    let moved = top(&mut app);
    press_all(&mut app, &[ctrl_g(), letter('w'), letter('1')]);
    assert_eq!(
        (moved.as_str(), top(&mut app).as_str()),
        ("alpha/aria [beta/bryn]", "[alpha/aria] beta/bryn")
    );
}

#[test]
fn alt_and_a_digit_run_nothing() {
    let mut app = two_worlds();
    assert_eq!(press(&mut app, alt(KeyCode::Char('2'))), []);
    assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");
}

#[test]
fn a_layer_binds_alt_and_a_digit_again() {
    let mut app = two_worlds();
    support::bind_keys(
        &mut app,
        &[(mu_config::KeyContext::Panes, &[("alt+2", "world-switch 2")])],
    );
    press(&mut app, alt(KeyCode::Char('2')));
    assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");
}

#[test]
fn the_leader_switches_to_a_place() {
    let mut app = app(&["alpha/aria", "beta/bryn", "gamma/gil"]);
    press_all(&mut app, &[ctrl_g(), letter('w'), letter('3')]);
    assert_eq!(top(&mut app), "alpha/aria beta/bryn [gamma/gil]");
}

#[test]
fn top_and_bottom() {
    let mut app = numbered(40);
    press(&mut app, alt(KeyCode::Home));
    let first = pane_rows(&mut app)[0].clone();
    press(&mut app, alt(KeyCode::End));
    assert_eq!(
        (first.as_str(), pane_rows(&mut app).last().unwrap().as_str()),
        ("1", "40")
    );
}

// Client commands: a text of one line that starts with `/`.

/// Types `text` and presses Enter.
#[test]
fn a_command_does_not_reach_the_game() {
    let mut app = two_worlds();
    assert_eq!(run_command(&mut app, "/world-next"), []);
    assert_eq!(app.input(), "");
}

#[test]
fn several_lines_are_not_a_command() {
    let mut app = two_worlds();
    type_lines(&mut app, &["/client-quit", "two"]);
    assert_eq!(
        support::sends_of(&press(&mut app, alt_enter())),
        [("alpha/aria", "/client-quit")]
    );
    assert_eq!(
        support::sends_of(&sent(&mut app, "alpha/aria", "/client-quit")),
        [("alpha/aria", "two")]
    );
}

#[test]
fn an_escaped_slash() {
    let mut app = two_worlds();
    assert_eq!(
        support::sends_of(&run_command(&mut app, "//me waves")),
        [("alpha/aria", "/me waves")]
    );
}

/// The editor text and whether a notice holds `text`, after `command` and Enter.
fn bad_command(app: &mut Client, command: &str, text: &str) -> (String, bool) {
    let effects = run_command(app, command);
    assert_eq!(effects, []);
    (app.input(), has_notice(app, text))
}

#[test]
fn an_unknown_command() {
    let mut app = two_worlds();
    assert_eq!(
        bad_command(&mut app, "/fly", "unknown command"),
        ("/fly".to_owned(), true)
    );
}

#[test]
fn a_typed_old_name() {
    let mut app = two_worlds();
    let held = bad_command(&mut app, "/focus-2", "focus-2");
    assert_eq!(
        (held, top(&mut app).replace('*', "")),
        (
            ("/focus-2".to_owned(), true),
            "[alpha/aria] beta/bryn".to_owned()
        )
    );
}

#[test]
fn a_typed_entry_of_a_place() {
    let mut app = two_worlds();
    let held = bad_command(
        &mut app,
        "/world-switch-2",
        "unknown command /world-switch-2",
    );
    assert_eq!(
        (held, top(&mut app).replace('*', "")),
        (
            ("/world-switch-2".to_owned(), true),
            "[alpha/aria] beta/bryn".to_owned()
        )
    );
}

#[test]
fn the_typed_old_name_of_the_tab_step() {
    let mut app = two_worlds();
    assert_eq!(
        bad_command(&mut app, "/tab-next", "unknown command /tab-next"),
        ("/tab-next".to_owned(), true)
    );
}

#[test]
fn an_entry_of_a_place_in_the_palette() {
    let mut app = two_worlds();
    let buffer = palette_on(&mut app, 80, 24, "world-switch-2");
    let area = modal_area(&app, &buffer);
    let rows: Vec<String> = (area.y + 2..area.bottom() - 1)
        .map(|y| support::row_of(&buffer, y, area.x + 2..area.right() - 2))
        .collect();
    assert!(
        !rows.iter().any(|row| row.contains("world-switch-2")),
        "{rows:?}"
    );
}

#[test]
fn an_old_name_in_the_palette() {
    let mut app = two_worlds();
    let buffer = palette_on(&mut app, 80, 24, "refresh-player-names");
    let area = modal_area(&app, &buffer);
    let rows: Vec<String> = (area.y + 2..area.bottom() - 1)
        .map(|y| support::row_of(&buffer, y, area.x + 2..area.right() - 2))
        .collect();
    assert!(
        !rows
            .iter()
            .any(|row| row.starts_with("refresh-player-names")),
        "{rows:?}"
    );
}

#[test]
fn a_missing_world() {
    let mut app = two_worlds();
    assert_eq!(
        bad_command(&mut app, "/world-switch", "needs a world"),
        ("/world-switch".to_owned(), true)
    );
}

#[test]
fn an_unknown_world() {
    let mut app = two_worlds();
    assert_eq!(
        bad_command(&mut app, "/world-switch gamma/gil", "gamma/gil"),
        ("/world-switch gamma/gil".to_owned(), true)
    );
}

#[test]
fn an_argument_to_an_entry_that_takes_none() {
    let mut app = two_worlds();
    assert_eq!(
        bad_command(&mut app, "/client-quit now", "takes no argument"),
        ("/client-quit now".to_owned(), true)
    );
}

#[test]
fn an_editing_entry_is_not_a_command() {
    let mut app = two_worlds();
    assert_eq!(
        bad_command(&mut app, "/editor-undo", "not a command"),
        ("/editor-undo".to_owned(), true)
    );
}

#[test]
fn connect_with_no_world_in_focus() {
    let mut app = app(&[]);
    assert_eq!(
        bad_command(&mut app, "/world-connect", "no current world"),
        ("/world-connect".to_owned(), true)
    );
}

#[test]
fn a_command_with_no_world_in_focus() {
    let mut app = app(&[]);
    assert_eq!(run_command(&mut app, "/help-toggle"), []);
    assert!(help_has(&app, "world-connect"));
}

/// Whether the open help modal has a line that holds `text`.
fn help_has(app: &Client, text: &str) -> bool {
    app.modal().is_some_and(|modal| {
        modal.view().expect("the entry view").layout() == mu_tui::entry_view::Layout::Help
            && modal
                .view()
                .expect("the entry view")
                .texts()
                .iter()
                .any(|row| row.contains(text))
    })
}

#[test]
fn focus_by_name() {
    let mut app = two_worlds();
    run_command(&mut app, "/world-switch beta/bryn");
    assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");
}

#[test]
fn a_world_with_a_trailing_space() {
    let mut app = two_worlds();
    run_command(&mut app, "/world-switch beta/bryn ");
    assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");
}

#[test]
fn a_place() {
    let mut app = two_worlds();
    run_command(&mut app, "/world-switch 2");
    assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");
}

#[test]
fn no_world_at_the_place() {
    let mut app = two_worlds();
    assert_eq!(run_command(&mut app, "/world-switch 3"), []);
    let warning = has_notice(&mut app, "");
    assert_eq!(
        (top(&mut app).as_str(), warning, app.input().as_str()),
        ("[alpha/aria] beta/bryn*", false, "")
    );
}

#[test]
fn the_last_place() {
    // Short names, so that the top row of 80 columns holds each of the nine worlds.
    let mut app = app(&[
        "a/ann", "b/bea", "c/cal", "d/dee", "e/eve", "f/fay", "g/gil", "h/hal", "iota/ivy",
    ]);
    run_command(&mut app, "/world-switch 9");
    let top = top(&mut app);
    assert!(top.ends_with("[iota/ivy]"), "{top}");
}

#[test]
fn a_number_that_is_no_place() {
    let mut app = two_worlds();
    let held = bad_command(&mut app, "/world-switch 12", "no world is named 12");
    assert_eq!(
        (held, top(&mut app).replace('*', "")),
        (
            ("/world-switch 12".to_owned(), true),
            "[alpha/aria] beta/bryn".to_owned()
        )
    );
}

#[test]
fn the_digit_zero() {
    let mut app = two_worlds();
    let held = bad_command(&mut app, "/world-switch 0", "no world is named 0");
    assert_eq!(
        (held, top(&mut app).replace('*', "")),
        (
            ("/world-switch 0".to_owned(), true),
            "[alpha/aria] beta/bryn".to_owned()
        )
    );
}

#[test]
fn a_digit_for_another_command() {
    let mut app = two_worlds();
    assert_eq!(
        bad_command(&mut app, "/world-connect 2", "no world is named 2"),
        ("/world-connect 2".to_owned(), true)
    );
}

#[test]
fn help_lists_the_entries() {
    let mut app = two_worlds();
    assert_eq!(run_command(&mut app, "/help-toggle"), []);
    assert_eq!(
        (
            help_has(&app, "world-connect"),
            help_has(&app, "world-next")
        ),
        (true, true)
    );
}

#[test]
fn the_help_lists_the_completion_entries() {
    use mu_tui::entry_view::Row;
    let mut app = two_worlds();
    let mut terminal = Terminal::new(TestBackend::new(120, 200)).unwrap();
    terminal.draw(|frame| view(&mut app, frame)).unwrap();
    update(
        &mut app,
        Msg::Terminal(TermEvent::Key(KeyEvent::new(
            KeyCode::Function(1),
            Modifiers::NONE,
        ))),
    );
    let mut group = None;
    let mut found = Vec::new();
    for row in app
        .modal()
        .expect("the help")
        .view()
        .expect("the entry view")
        .rows()
    {
        match row {
            Row::Heading(heading) => group = Some(*heading),
            Row::Entry { id, .. } if id.entry().name.starts_with("completion-") => {
                found.push((id.entry().name, group));
            }
            _ => {}
        }
    }
    let completion = Some(mu_tui::Group::Completion);
    assert_eq!(
        found,
        [
            ("completion-accept", completion),
            ("completion-next", completion),
            ("completion-menu", completion)
        ]
    );
}

#[test]
fn tab_in_the_help_does_nothing() {
    let mut app = two_worlds();
    draw(&mut app);
    press(&mut app, key(KeyCode::Function(1)));
    let before = app
        .modal()
        .expect("the help")
        .view()
        .expect("the entry view")
        .selected();
    press(&mut app, key(KeyCode::Tab));
    assert!(before.is_some());
    assert_eq!(
        app.modal().map(|modal| modal
            .view()
            .and_then(mu_tui::entry_view::EntryView::selected)),
        Some(before)
    );
}

#[test]
fn each_group_holds_an_entry() {
    use mu_tui::Group;
    use mu_tui::entry_view::Row;
    let mut app = two_worlds();
    let mut terminal = Terminal::new(TestBackend::new(120, 200)).unwrap();
    terminal.draw(|frame| view(&mut app, frame)).unwrap();
    press(&mut app, key(KeyCode::Function(1)));
    let mut under: Vec<(Group, Vec<&str>)> = Vec::new();
    for row in app
        .modal()
        .expect("the help")
        .view()
        .expect("the entry view")
        .rows()
    {
        match row {
            Row::Heading(group) => under.push((*group, Vec::new())),
            Row::Entry { id, .. } => {
                if let Some((_, names)) = under.last_mut() {
                    names.push(id.entry().name);
                }
            }
            _ => {}
        }
    }
    let headings: Vec<Group> = under.iter().map(|(group, _)| *group).collect();
    let group_of = |name: &str| {
        under
            .iter()
            .find(|(_, names)| names.contains(&name))
            .map(|(group, _)| *group)
    };
    assert!(
        headings == Group::ALL && under.iter().all(|(_, names)| !names.is_empty()),
        "{under:?}"
    );
    assert_eq!(
        [
            group_of("editor-send"),
            group_of("world-connect"),
            group_of("layout-use"),
            group_of("modal-run"),
            group_of("client-quit"),
        ],
        [
            Some(Group::Editor),
            Some(Group::Worlds),
            Some(Group::Layouts),
            Some(Group::Modal),
            Some(Group::Client),
        ]
    );
}

#[test]
fn a_key_runs_connect_on_the_world_in_focus() {
    let app = two_worlds();
    let mut keymap = mu_tui::Keymap::default();
    keymap.bind(
        mu_tui::Chord::with(KeyCode::Char('c'), Modifiers::ALT),
        mu_tui::EntryId::named("world-connect").unwrap(),
    );
    let mut app = app.with_keymap(keymap);
    assert_eq!(
        press(&mut app, alt(KeyCode::Char('c'))),
        [Effect::Connect {
            world: "alpha/aria".to_owned()
        }]
    );
}

// The input history of each world, and its editor.

/// Types `text` in the current world and presses Enter, and the server takes the send.
fn send_and_take(app: &mut Client, world: &str, text: &str) {
    type_text(app, text);
    let effects = press(app, key(KeyCode::Enter));
    let text = text.replace("//", "/");
    assert_eq!(support::sends_of(&effects), [(world, text.as_str())]);
    assert_eq!(sent(app, world, &text), []);
}

#[test]
fn a_send_enters_the_history() {
    let mut app = two_worlds();
    send_and_take(&mut app, "alpha/aria", "one");
    up(&mut app);
    assert_eq!(app.input(), "one");
}

#[test]
fn a_pose_is_one_entry() {
    let mut app = two_worlds();
    type_lines(&mut app, &["a", "b"]);
    assert_eq!(
        support::sends_of(&press(&mut app, alt_enter())),
        [("alpha/aria", "a")]
    );
    up(&mut app);
    assert_eq!(app.input(), "a\nb");
}

#[test]
fn no_empty_entry() {
    let mut app = two_worlds();
    send_and_take(&mut app, "alpha/aria", "one");
    press(&mut app, key(KeyCode::Enter));
    up(&mut app);
    assert_eq!(app.input(), "one");
}

#[test]
fn each_world_has_its_own_history() {
    let mut app = two_worlds();
    send_and_take(&mut app, "alpha/aria", "one");
    press(&mut app, alt(KeyCode::Right));
    up(&mut app);
    assert_eq!(app.input(), "");
}

#[test]
fn no_repeat() {
    let mut app = two_worlds();
    for text in ["one", "one", "two"] {
        send_and_take(&mut app, "alpha/aria", text);
    }
    assert_eq!(app.history("alpha/aria"), Some(vec!["one", "two"]));
    up(&mut app);
    up(&mut app);
    assert_eq!(app.input(), "one");
    up(&mut app);
    assert_eq!(app.input(), "one");
}

#[test]
fn an_escaped_slash_in_the_history() {
    let mut app = two_worlds();
    send_and_take(&mut app, "alpha/aria", "//me waves");
    up(&mut app);
    assert_eq!(
        support::sends_of(&press(&mut app, key(KeyCode::Enter))),
        [("alpha/aria", "/me waves")]
    );
}

#[test]
fn down_with_no_walk() {
    let mut app = two_worlds();
    send_and_take(&mut app, "alpha/aria", "one");
    type_text(&mut app, "draft");
    down(&mut app);
    assert_eq!(app.input(), "draft");
    up(&mut app);
    down(&mut app);
    down(&mut app);
    assert_eq!(app.input(), "draft");
}

#[test]
fn up_on_an_empty_history() {
    let mut app = two_worlds();
    type_text(&mut app, "draft");
    up(&mut app);
    assert_eq!(app.input(), "draft");
}

#[test]
fn back_to_the_draft() {
    let mut app = two_worlds();
    send_and_take(&mut app, "alpha/aria", "one");
    type_text(&mut app, "draft");
    up(&mut app);
    assert_eq!(app.input(), "one");
    down(&mut app);
    assert_eq!(app.input(), "draft");
}

#[test]
fn up_inside_a_pose_moves_the_cursor() {
    let mut app = two_worlds();
    send_and_take(&mut app, "alpha/aria", "one");
    type_lines(&mut app, &["a", "b"]);
    up(&mut app);
    assert_eq!(app.input(), "a\nb");
    // The cursor is after `a` now, so the next char goes there.
    type_text(&mut app, "x");
    assert_eq!(app.input(), "ax\nb");
}

#[test]
fn ctrl_p_and_ctrl_n_walk_the_history() {
    let mut app = two_worlds();
    send_and_take(&mut app, "alpha/aria", "one");
    type_text(&mut app, "draft");
    assert_eq!(press(&mut app, ctrl('p')), []);
    let older = app.input();
    assert_eq!(press(&mut app, ctrl('n')), []);
    assert_eq!((older.as_str(), app.input().as_str()), ("one", "draft"));
}

#[test]
fn ctrl_p_inside_a_pose_moves_the_cursor() {
    let mut app = two_worlds();
    send_and_take(&mut app, "alpha/aria", "one");
    type_lines(&mut app, &["a", "b"]);
    press(&mut app, ctrl('p'));
    type_text(&mut app, "x");
    assert_eq!(app.input(), "ax\nb");
}

#[test]
fn shift_up_is_not_a_history_key() {
    let mut app = two_worlds();
    send_and_take(&mut app, "alpha/aria", "one");
    type_text(&mut app, "draft");
    for (code, modifiers) in [
        (KeyCode::Up, Modifiers::SHIFT),
        (KeyCode::Up, Modifiers::CONTROL),
        (KeyCode::Down, Modifiers::SHIFT),
    ] {
        press(&mut app, KeyEvent::new(code, modifiers));
        assert_eq!(app.input(), "draft", "{code:?} {modifiers:?}");
    }
}

#[test]
fn a_focus_change_keeps_each_editor() {
    let mut app = two_worlds();
    type_text(&mut app, "draft");
    press(&mut app, alt(KeyCode::Right));
    assert_eq!(app.input(), "");
    type_text(&mut app, "other");
    press(&mut app, alt(KeyCode::Left));
    assert_eq!(app.input(), "draft");
    press(&mut app, alt(KeyCode::Right));
    assert_eq!(app.input(), "other");
}

#[test]
fn a_walk_stays_with_its_world() {
    let mut app = two_worlds();
    send_and_take(&mut app, "alpha/aria", "one");
    type_text(&mut app, "draft");
    up(&mut app);
    press(&mut app, alt(KeyCode::Right));
    assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");
    press(&mut app, alt(KeyCode::Left));
    assert_eq!(app.input(), "one");
    down(&mut app);
    assert_eq!(app.input(), "draft");
}

#[test]
fn a_send_during_a_walk() {
    let mut app = two_worlds();
    send_and_take(&mut app, "alpha/aria", "one");
    type_text(&mut app, "draft");
    up(&mut app);
    assert_eq!(
        support::sends_of(&press(&mut app, key(KeyCode::Enter))),
        [("alpha/aria", "one")]
    );
    up(&mut app);
    up(&mut app);
    assert_eq!(app.input(), "draft");
}

#[test]
fn a_world_added_during_a_walk() {
    let mut app = app(&["beta/bryn"]);
    send_and_take(&mut app, "beta/bryn", "one");
    type_text(&mut app, "draft");
    up(&mut app);
    on_event(&mut app, game("alpha/aria", "Welcome, aria."));
    assert_eq!(
        support::sends_of(&press(&mut app, key(KeyCode::Enter))),
        [("beta/bryn", "one")]
    );
    assert_eq!(app.history("beta/bryn").unwrap(), ["one", "draft", "one"]);
    assert_eq!(app.history("alpha/aria").unwrap(), [] as [&str; 0]);
}

#[test]
fn a_refusal_during_a_walk_of_the_history() {
    let mut app = two_worlds();
    send_and_take(&mut app, "alpha/aria", "old");
    type_text(&mut app, "one");
    press(&mut app, key(KeyCode::Enter));
    type_text(&mut app, "draft");
    up(&mut app);
    not_connected(&mut app, "alpha/aria", "one");
    assert_eq!(app.input(), "one");
    assert!(has_notice(&mut app, "(1 in history)"));
    let history = app.history("alpha/aria").unwrap();
    assert_eq!(history.iter().filter(|entry| **entry == "draft").count(), 1);
    up(&mut app);
    assert_eq!(app.input(), "draft");
}

#[test]
fn a_refusal_out_of_focus() {
    let mut app = two_worlds();
    press(&mut app, alt(KeyCode::Right));
    type_lines(&mut app, &["b1", "b2"]);
    assert_eq!(
        support::sends_of(&press(&mut app, alt_enter())),
        [("beta/bryn", "b1")]
    );
    press(&mut app, alt(KeyCode::Left));
    type_text(&mut app, "typed");
    not_connected(&mut app, "beta/bryn", "b1");
    assert_eq!(app.input(), "typed");
    assert_eq!(app.history("alpha/aria").unwrap(), [] as [&str; 0]);
    assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");
    press(&mut app, alt(KeyCode::Right));
    assert!(has_notice(&mut app, "(1 in history)"));
    assert_eq!(app.input(), "b1");
    up(&mut app);
    assert_eq!(app.input(), "b2");
}

#[test]
fn a_refusal_out_of_focus_during_a_walk() {
    let mut app = two_worlds();
    send_and_take(&mut app, "alpha/aria", "old");
    type_text(&mut app, "one");
    press(&mut app, key(KeyCode::Enter));
    type_text(&mut app, "draft");
    up(&mut app);
    press(&mut app, alt(KeyCode::Right));
    not_connected(&mut app, "alpha/aria", "one");
    assert_eq!(app.input(), "");
    press(&mut app, alt(KeyCode::Left));
    assert_eq!(app.input(), "one");
    assert!(has_notice(&mut app, "(1 in history)"));
    up(&mut app);
    assert_eq!(app.input(), "draft");
}

proptest! {
    #[test]
    fn history_walk_returns_the_draft(
        entries in proptest::collection::vec("[a-z]{1,6}", 0..6),
        draft in "[a-z]{0,6}",
        steps in 0usize..10,
    ) {
        let mut app = app(&["alpha/aria"]);
        for entry in &entries {
            send_and_take(&mut app, "alpha/aria", entry);
        }
        type_text(&mut app, &draft);
        for _ in 0..steps {
            up(&mut app);
        }
        for _ in 0..steps {
            down(&mut app);
        }
        prop_assert_eq!(app.input(), draft);
    }

    #[test]
    fn returned_texts_come_back_in_order(
        texts in proptest::collection::hash_set("[a-z]{1,5}", 2..6),
        held in "[A-Z]{1,5}",
    ) {
        let texts: Vec<String> = texts.into_iter().collect();
        let mut app = two_worlds();
        let lines: Vec<&str> = texts.iter().map(String::as_str).collect();
        type_lines(&mut app, &lines);
        assert_eq!(support::sends_of(&press(&mut app, alt_enter())), [("alpha/aria", texts[0].as_str())]);
        type_text(&mut app, &held);
        not_connected(&mut app, "alpha/aria", &texts[0]);
        prop_assert_eq!(app.input(), texts[0].clone());
        let in_history = format!("({} in history)", texts.len());
        prop_assert!(has_notice(&mut app, &in_history));
        for text in texts[1..].iter().chain([&held]) {
            up(&mut app);
            prop_assert_eq!(&app.input(), text);
        }
    }
}

#[test]
fn returned_texts_past_the_limit_keep_the_draft() {
    let texts: Vec<String> = (0..=HISTORY_LIMIT + 100).map(|n| format!("t{n}")).collect();
    let mut app = two_worlds();
    let lines: Vec<&str> = texts.iter().map(String::as_str).collect();
    type_lines(&mut app, &lines);
    assert_eq!(
        support::sends_of(&press(&mut app, alt_enter())),
        [("alpha/aria", texts[0].as_str())]
    );
    type_text(&mut app, "DRAFT");
    not_connected(&mut app, "alpha/aria", &texts[0]);
    assert_eq!(app.input(), texts[0]);
    assert!(has_notice(
        &mut app,
        &format!("({HISTORY_LIMIT} in history)")
    ));
    let history = app.history("alpha/aria").unwrap();
    assert_eq!(history.len(), HISTORY_LIMIT);
    assert_eq!(history[0], "DRAFT");
    assert_eq!(history[HISTORY_LIMIT - 1], texts[1]);
}

#[derive(Clone, Debug)]
enum HistoryStep {
    Type(String),
    Newline,
    Enter,
    Up,
    Down,
    Next,
    Previous,
    Accept(usize),
    Refuse(usize),
    /// Opens the history search, moves up by this many rows and presses Enter.
    Search(usize),
}

impl HistoryStep {
    /// True for a key that can change the editor of the current world.
    const fn edits(&self) -> bool {
        matches!(
            self,
            Self::Type(_) | Self::Newline | Self::Enter | Self::Up | Self::Down | Self::Search(_)
        )
    }
}

fn history_step() -> impl Strategy<Value = HistoryStep> {
    prop_oneof![
        "[a-c]{1,2}".prop_map(HistoryStep::Type),
        Just(HistoryStep::Newline),
        Just(HistoryStep::Enter),
        Just(HistoryStep::Up),
        Just(HistoryStep::Down),
        Just(HistoryStep::Next),
        Just(HistoryStep::Previous),
        any::<usize>().prop_map(HistoryStep::Accept),
        any::<usize>().prop_map(HistoryStep::Refuse),
        (0usize..5).prop_map(HistoryStep::Search),
    ]
}

/// Opens the history search of the current world, erases the search text, moves up by `moves`
/// rows and presses Enter. With an empty history it presses Esc. Gives the place of the walk after
/// Enter.
fn search_history(app: &mut Client, moves: usize) -> Option<usize> {
    let world = app.focused().expect("a world").to_owned();
    assert_eq!(press(app, ctrl('r')), []);
    let filter = app
        .modal()
        .and_then(mu_tui::modal::Modal::search)
        .expect("the search opens")
        .filter()
        .chars()
        .count();
    for _ in 0..filter {
        press(app, key(KeyCode::Backspace));
    }
    for _ in 0..moves {
        press(app, key(KeyCode::Up));
    }
    if app.history(&world).is_some_and(|texts| texts.is_empty()) {
        press(app, key(KeyCode::Escape));
        return None;
    }
    assert_eq!(sends_of(press(app, key(KeyCode::Enter))), []);
    let (place, _) = app.walk(&world).expect("a walk after Enter");
    Some(place)
}

/// The sends of `effects`, as world and text.
fn sends_of(effects: Vec<Effect>) -> Vec<(String, String)> {
    effects
        .into_iter()
        .filter_map(|effect| match effect {
            Effect::Send(send) => Some((send.world().name().to_owned(), send.into_text())),
            _ => None,
        })
        .collect()
}

proptest! {
    #[test]
    fn history_keeps_its_invariants(steps in proptest::collection::vec(history_step(), 0..60)) {
        let mut app = two_worlds();
        // The search opens only on a screen with a size.
        draw(&mut app);
        let names = ["alpha/aria", "beta/bryn"];
        // The sends with the server, as world and text.
        let mut with_server: Vec<(String, String)> = Vec::new();
        for step in steps {
            let before: Vec<Option<String>> = names.iter().map(|name| app.input_of(name)).collect();
            let focused = app.focused().map(str::to_owned);
            let mut put_back = None;
            match &step {
                HistoryStep::Type(text) => type_text(&mut app, text),
                HistoryStep::Newline => { press(&mut app, ctrl('j')); }
                HistoryStep::Enter => {
                    with_server.extend(sends_of(press(&mut app, key(KeyCode::Enter))));
                }
                HistoryStep::Up => { press(&mut app, key(KeyCode::Up)); }
                HistoryStep::Down => { press(&mut app, key(KeyCode::Down)); }
                HistoryStep::Next => { press(&mut app, alt(KeyCode::Right)); }
                HistoryStep::Previous => { press(&mut app, alt(KeyCode::Left)); }
                HistoryStep::Accept(pick) if !with_server.is_empty() => {
                    let (world, text) = with_server.remove(pick % with_server.len());
                    with_server.extend(sends_of(sent(&mut app, &world, &text)));
                }
                HistoryStep::Refuse(pick) if !with_server.is_empty() => {
                    let (world, text) = with_server.remove(pick % with_server.len());
                    not_connected(&mut app, &world, &text);
                    put_back = Some(world);
                }
                HistoryStep::Search(moves) => {
                    if let Some(place) = search_history(&mut app, *moves) {
                        let history = app.history(focused.as_deref().unwrap()).unwrap();
                        let text = app.input();
                        prop_assert_eq!(history[place], &text);
                        prop_assert!(!history[place + 1..].contains(&text.as_str()));
                    }
                }
                HistoryStep::Accept(_) | HistoryStep::Refuse(_) => {}
            }
            for (name, before) in names.iter().zip(before) {
                let history = app.history(name).unwrap();
                prop_assert!(history.iter().all(|entry| !entry.is_empty()));
                prop_assert!(history.windows(2).all(|pair| pair[0] != pair[1]), "{history:?}");
                if let Some((place, len)) = app.walk(name) {
                    prop_assert!(place < len);
                }
                let typed_here = step.edits() && focused.as_deref() == Some(*name);
                if !typed_here && put_back.as_deref() != Some(*name) {
                    prop_assert_eq!(app.input_of(name), before, "{:?} changed {}", step, name);
                }
            }
        }
    }
}

#[test]
fn a_command_enters_the_history_of_the_world_before_it() {
    let mut app = two_worlds();
    type_text(&mut app, "/world-switch beta/bryn");
    assert_eq!(press(&mut app, key(KeyCode::Enter)), []);
    assert_eq!(app.focused(), Some("beta/bryn"));
    assert_eq!(
        (
            app.history("alpha/aria").unwrap(),
            app.history("beta/bryn").unwrap()
        ),
        (vec!["/world-switch beta/bryn"], vec![])
    );
}

// The echo line.

fn player(world: &str, text: &str) -> ClientEvent {
    event(world, Source::SOURCE_PLAYER, text)
}

#[test]
fn the_default_dims() {
    let mut app = two_worlds();
    with_sent(&mut app, "dim");
    on_event(&mut app, player("alpha/aria", "hello"));
    let cells = sent_cells(&mut app, "> hello");
    assert!(
        cells
            .iter()
            .all(|cell| cell.modifier.contains(Modifier::DIM)),
        "{cells:?}"
    );
}

#[test]
fn show() {
    let mut app = two_worlds();
    with_sent(&mut app, "show");
    on_event(&mut app, player("alpha/aria", "hello"));
    let cells = sent_cells(&mut app, "> hello");
    assert!(
        cells
            .iter()
            .all(|cell| !cell.modifier.contains(Modifier::DIM)),
        "{cells:?}"
    );
}

#[test]
fn hide() {
    let mut app = two_worlds();
    with_sent(&mut app, "hide");
    on_event(&mut app, player("alpha/aria", "hello"));
    on_event(&mut app, game("alpha/aria", "You say, \"hello\""));
    assert!(shows(&mut app, "You say, \"hello\""));
    assert_eq!(sent_rows(&mut app), Vec::<String>::new());
}

#[test]
fn a_hidden_echo_gives_no_mark() {
    // An output shows `sent` and no stream is quiet, so only the kind of the event stops the mark:
    // a send of the player is no news, whatever the style of the echo.
    let mut app = two_worlds();
    with_echo_layout(&mut app, SENT_WITH_TABS, "hide");
    press(&mut app, alt(KeyCode::Right));
    press(&mut app, alt(KeyCode::Left));
    assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");
    on_event(&mut app, player("beta/bryn", "hello"));
    assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");
}

#[test]
fn the_echo_of_a_pose_of_two_lines() {
    let mut app = listed();
    with_sent(&mut app, "dim");
    on_event(&mut app, player("alpha/aria", "one%rtwo"));
    let sent = sent_rows(&mut app);
    let at = sent
        .iter()
        .position(|row| row == "> one")
        .unwrap_or_else(|| panic!("{sent:?}"));
    assert_eq!(sent[at + 1], "  two");
    assert!(
        !screen(&mut app)
            .iter()
            .any(|row| row.starts_with("> ") && row.contains("one%rtwo"))
    );
}

#[test]
fn an_echo_with_no_line_break() {
    // `alpha/aria` of `app` is in no list, and `beta/bryn` of `listed` has no line break.
    for (mut app, world) in [
        (app(&["alpha/aria"]), "alpha/aria"),
        (listed(), "beta/bryn"),
    ] {
        with_sent(&mut app, "dim");
        if world == "beta/bryn" {
            press(&mut app, alt(KeyCode::Right));
        }
        on_event(&mut app, player(world, "one%rtwo"));
        let rows: Vec<String> = sent_rows(&mut app)
            .into_iter()
            .filter(|row| row.starts_with("> ") || row.starts_with("  "))
            .collect();
        assert_eq!(rows, ["> one%rtwo"], "{world}");
    }
}

#[test]
fn the_default_layout_shows_no_echo() {
    let mut app = two_worlds();
    on_event(&mut app, player("alpha/aria", "hello"));
    on_event(&mut app, game("alpha/aria", "You say, \"hello\""));
    assert!(rows(&mut app).contains(&"You say, \"hello\"".to_owned()));
    support::dismiss(&mut app);
    let screen = screen(&mut app);
    assert!(
        !screen
            .iter()
            .any(|row| row.starts_with("> ") || row.contains("sent")),
        "{screen:?}"
    );
}

/// The anti-idle line `text` of `world`: an input event of the source `system`.
fn anti_idle(world: &str, text: &str) -> ClientEvent {
    ClientEvent::Event(Event {
        world: world.to_owned(),
        kind: EventKind::EVENT_KIND_INPUT.into(),
        source: Source::SOURCE_SYSTEM.into(),
        text: text.to_owned(),
        ..Default::default()
    })
}

#[test]
fn an_anti_idle_line_in_a_pane_of_sent() {
    let mut app = app(&["alpha/aria"]);
    with_sent(&mut app, "hide");
    on_event(&mut app, event("alpha/aria", Source::SOURCE_SYSTEM, "up"));
    on_event(&mut app, anti_idle("alpha/aria", "@@"));
    assert_eq!(sent_rows(&mut app), ["> @@"]);
    let main = pane_lines(&mut app, "main");
    assert!(!main.iter().any(|row| row.contains("@@")), "{main:?}");
    let system = looks(&cells_of(&mut app, &main[0]))[0];
    assert_eq!(looks(&sent_cells(&mut app, "> @@")), vec![system; 4]);
}

#[test]
fn an_anti_idle_line_in_the_default_layout() {
    let mut app = two_worlds();
    on_event(&mut app, anti_idle("alpha/aria", "@@"));
    let screen = screen(&mut app);
    assert!(
        !screen
            .iter()
            .any(|row| row.contains("@@") || row.contains("no output of the layout")),
        "{screen:?}"
    );
}

/// The worlds of [`two_worlds`] with `alpha/aria` as the current world and no mark.
fn two_seen_worlds() -> Client {
    let mut app = two_worlds();
    press(&mut app, alt(KeyCode::Right));
    press(&mut app, alt(KeyCode::Left));
    assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");
    app
}

#[test]
fn an_anti_idle_line_gives_no_mark() {
    let mut app = two_seen_worlds();
    on_event(&mut app, anti_idle("beta/bryn", "@@"));
    assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");
}

#[test]
fn an_anti_idle_line_in_a_pane_of_all_the_worlds_gives_no_mark() {
    let mut app = two_seen_worlds();
    with_layout(
        &mut app,
        &[
            "output",
            "tabs above main",
            "editor below main",
            "output as sent right of main",
            "[outputs.sent]",
            "worlds = [\"*\"]",
        ],
    );
    on_event(&mut app, anti_idle("beta/bryn", "@@"));
    assert_eq!(sent_rows(&mut app), ["beta/bryn: > @@"]);
    assert_eq!(top(&mut app), "[alpha/aria] beta/bryn");
}

#[test]
fn the_reply_to_an_anti_idle_line_gives_a_mark() {
    let mut app = two_seen_worlds();
    on_event(&mut app, anti_idle("beta/bryn", "IDLE"));
    on_event(&mut app, game("beta/bryn", "Huh?"));
    assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");
}

#[test]
fn an_anti_idle_line_keeps_a_mark() {
    let mut app = two_seen_worlds();
    on_event(&mut app, game("beta/bryn", "A bell rings."));
    on_event(&mut app, anti_idle("beta/bryn", "@@"));
    assert_eq!(top(&mut app), "[alpha/aria] beta/bryn*");
}

#[test]
fn an_output_for_the_echo() {
    let mut app = two_worlds();
    with_sent(&mut app, "dim");
    on_event(&mut app, player("alpha/aria", "hello"));
    on_event(&mut app, game("alpha/aria", "You say, \"hello\""));
    assert_eq!(sent_rows(&mut app), ["> hello"]);
    assert!(pane_lines(&mut app, "main").contains(&"You say, \"hello\"".to_owned()));
}

#[test]
fn the_main_output_shows_no_echo() {
    let mut app = two_worlds();
    with_sent(&mut app, "dim");
    on_event(&mut app, player("alpha/aria", "hello"));
    let main = rows(&mut app);
    assert!(!main.iter().any(|row| row.starts_with("> ")), "{main:?}");
}

#[test]
fn an_output_for_the_echo_of_all_the_worlds() {
    let mut app = two_worlds();
    app.apply_config(config_with(
        &[
            "output",
            "editor below main",
            "output as sent right of main",
            "[outputs.sent]",
            "worlds = [\"*\"]",
        ],
        &[],
        "{world}",
        &["world", "state"],
        &["idle"],
    ));
    on_event(&mut app, player("alpha/aria", "one"));
    on_event(&mut app, player("beta/bryn", "two"));
    assert_eq!(
        sent_rows(&mut app),
        ["alpha/aria: > one", "beta/bryn: > two"]
    );
}

proptest! {
    #[test]
    fn echo_rows_join_back(
        text in prop_oneof![any::<String>(), "[a-z \\t\\x01\\x1b\\x7f\\u{10EEEE}é]{0,40}"],
        line_break in "[^\\p{Cc}]{1,16}",
    ) {
        let rows = mu_model::echo_rows(&text, Some(&line_break));
        prop_assert!(rows[0].starts_with("> "));
        let parts: Vec<&str> = rows
            .iter()
            .enumerate()
            .map(|(index, row)| row.strip_prefix(if index == 0 { "> " } else { "  " }).unwrap())
            .collect();
        // The screen shows a tab as a space, and each other control character as U+FFFD.
        let cleaned: String = text
            .chars()
            .map(|c| match c {
                '\t' => ' ',
                '\u{10EEEE}' => '\u{FFFD}',
                c if c.is_control() => '\u{FFFD}',
                c => c,
            })
            .collect();
        prop_assert_eq!(parts.join(&line_break), cleaned);
    }
}

// The first list of the worlds.

fn list_ends(app: &mut Client, listed: Result<Vec<World>, String>) {
    assert_eq!(update(app, Msg::Listed(listed)), []);
}

#[test]
fn before_the_first_list() {
    let mut app = starting();
    assert_eq!(top(&mut app), "listing worlds");
    list_ends(&mut app, Ok(vec![world_of("alpha/aria")]));
    assert_eq!(top(&mut app), "[alpha/aria]");
}

#[test]
fn a_send_before_the_first_list() {
    let mut app = starting();
    type_text(&mut app, "hi");
    assert_eq!(press(&mut app, key(KeyCode::Enter)), []);
    assert!(
        has_notice(&mut app, "no current world"),
        "{:?}",
        rows(&mut app)
    );
    assert_eq!(app.input(), "hi");
}

#[test]
fn text_typed_before_the_first_list() {
    let mut app = starting();
    type_text(&mut app, "hi");
    list_ends(&mut app, Ok(vec![world_of("alpha/aria")]));
    assert_eq!(app.input(), "hi");
    assert_eq!(
        support::sends_of(&press(&mut app, key(KeyCode::Enter))),
        [("alpha/aria", "hi")]
    );
}

#[test]
fn up_before_the_first_list() {
    let mut app = starting();
    type_text(&mut app, "hi");
    press(&mut app, key(KeyCode::Up));
    press(&mut app, key(KeyCode::Down));
    assert_eq!(app.input(), "hi");
}

#[test]
fn an_event_before_the_first_list() {
    let mut app = starting();
    on_event(&mut app, game("alpha/aria", "Welcome, aria."));
    assert_eq!(top(&mut app), "listing worlds");
    type_text(&mut app, "hi");
    assert_eq!(press(&mut app, key(KeyCode::Enter)), []);
    assert!(
        has_notice(&mut app, "no current world"),
        "{:?}",
        rows(&mut app)
    );
}

#[test]
fn a_focus_key_before_the_first_list() {
    let mut app = starting();
    on_event(&mut app, game("alpha/aria", "Welcome, aria."));
    press_all(&mut app, &[ctrl_g(), letter('w'), letter('1')]);
    type_text(&mut app, "hi");
    assert_eq!(press(&mut app, key(KeyCode::Enter)), []);
    assert!(
        has_notice(&mut app, "no current world"),
        "{:?}",
        rows(&mut app)
    );
}

#[test]
fn a_failed_first_list_after_an_event() {
    let mut app = starting();
    on_event(&mut app, game("alpha/aria", "Welcome, aria."));
    list_ends(&mut app, Err("boom".to_owned()));
    assert_eq!(top(&mut app), "[alpha/aria]");
}

#[test]
fn a_notice_before_the_first_list() {
    let mut app = starting();
    let outcome = mu_tui::probe::Outcome {
        complete: true,
        ..Default::default()
    };
    assert_eq!(update(&mut app, Msg::Probe(outcome)), []);
    list_ends(&mut app, Ok(vec![world_of("alpha/aria")]));
    assert_eq!(top(&mut app), "[alpha/aria]");
    assert!(
        has_notice(&mut app, "the terminal gave no character widths"),
        "{:?}",
        rows(&mut app)
    );
}

#[test]
fn the_first_list_fails() {
    let mut app = starting();
    list_ends(&mut app, Err("boom".to_owned()));
    assert_eq!(top(&mut app), "no worlds");
    assert!(
        has_line(&mut app, support::ERROR, "boom"),
        "{:?}",
        rows(&mut app)
    );
}

#[test]
fn a_reset_during_the_first_list() {
    let mut app = starting();
    let reset = ClientEvent::Reset {
        journal_id: "i".to_owned().into(),
        first_seq: 0,
        last_seq: 0,
    };
    assert_eq!(update(&mut app, Msg::Client(reset)), []);
    let alpha = || Ok(vec![world_of("alpha/aria")]);
    assert_eq!(update(&mut app, Msg::Listed(alpha())), [Effect::ListWorlds]);
    assert_eq!(top(&mut app), "listing worlds");
    list_ends(&mut app, alpha());
    assert_eq!(top(&mut app), "[alpha/aria]");
}

#[test]
fn an_entry_that_needs_a_world_runs_with_none() {
    let mut app = two_worlds();
    let focus = mu_tui::EntryId::named("world-switch").unwrap();
    assert_eq!(
        update(
            &mut app,
            Msg::Run {
                entry: focus,
                arg: None
            }
        ),
        []
    );
    assert!(
        has_notice(&mut app, "world-switch needs a world"),
        "{:?}",
        screen(&mut app)
    );
    let next = mu_tui::EntryId::named("world-next").unwrap();
    let arg = Some("beta/bryn".to_owned());
    assert_eq!(update(&mut app, Msg::Run { entry: next, arg }), []);
    assert!(
        has_notice(&mut app, "world-next takes no argument"),
        "{:?}",
        screen(&mut app)
    );
}

#[test]
fn the_hint_of_returned_lines_counts_what_history_kept() {
    let mut app = two_worlds();
    type_lines(&mut app, &["x", "y", "y"]);
    assert_eq!(
        support::sends_of(&press(&mut app, alt_enter())),
        [("alpha/aria", "x")]
    );
    type_text(&mut app, "y");
    on_event(&mut app, ClientEvent::Lost(mu_client::LostCause::Ended));
    // The held `y` goes into history, and the second returned `y` equals it, so Up has one.
    assert!(has_line(&mut app, support::ERROR, "2 lines that waited"));
    let joined = screen(&mut app).join(" ");
    assert!(joined.contains("(1 in history)"), "{joined}");
}

#[test]
fn a_focus_command_before_the_first_list() {
    let mut app = starting();
    on_event(&mut app, game("alpha/aria", "Welcome, aria."));
    type_text(&mut app, "/world-switch alpha/aria");
    assert_eq!(press(&mut app, key(KeyCode::Enter)), []);
    assert!(
        has_notice(&mut app, "the worlds are not listed yet"),
        "{:?}",
        rows(&mut app)
    );
}

// The layout of the screen.

use mu_config::layout::{BUILT_IN, Layout, preview};
use mu_proto::{GetClientConfigResponse, NamedLayout};

fn lines_of(lines: &[&str]) -> Vec<String> {
    lines.iter().map(ToString::to_string).collect()
}

/// A client configuration with the layout `lines`, the layout of each key of `worlds`, and the
/// two lists of segments.
fn config_with(
    lines: &[&str],
    worlds: &[(&str, &[&str])],
    label: &str,
    left: &[&str],
    right: &[&str],
) -> GetClientConfigResponse {
    GetClientConfigResponse {
        revision: format!("{lines:?}{worlds:?}{label}{left:?}{right:?}"),
        echo: "dim".to_owned(),
        layout_name: "test".to_owned(),
        layout: support::plan(lines).into(),
        tab_label: label.to_owned(),
        // The server always sends the whole theme.
        theme: mu_config::theme::Theme::builtin()
            .to_reply()
            .into_iter()
            .collect(),
        statusline_left: lines_of(left),
        statusline_right: lines_of(right),
        world_layouts: worlds
            .iter()
            .map(|(key, lines)| NamedLayout {
                key: (*key).to_owned(),
                name: format!("layout-of-{}", key.replace('/', "-")),
                plan: support::plan(lines).into(),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

/// Gives `app` the layout `lines`.
fn with_layout(app: &mut Client, lines: &[&str]) {
    app.apply_config(config_with(
        lines,
        &[],
        "{world}",
        &["world", "state"],
        &["idle"],
    ));
}

const TWO_EDITORS: &[&str] = &[
    "output",
    "editor below main",
    "editor as scratch right of editor",
];

const SIDE_NOTICES: &[&str] = &[
    "output",
    "editor below main",
    "output as notices right of main",
    "[outputs.main]",
    r#"show = ["main"]"#,
];

const STATUS: &[&str] = &[
    "output",
    "tabs above main",
    "editor below main",
    "statusline below editor",
];

#[test]
fn each_block_has_a_draw() {
    assert_eq!(mu_tui::drawn_blocks(), mu_tui::catalog_blocks());
}

#[test]
fn the_picture_of_each_built_in_layout() {
    let pictures: Vec<String> = BUILT_IN
        .iter()
        .map(|each| {
            let layout = each.layout().expect("valid");
            format!("{}\n{}", each.name, preview(&layout, 40, 12).join("\n"))
        })
        .collect();
    insta::assert_snapshot!(pictures.join("\n\n"));
}

#[test]
fn a_percent_and_a_count_of_cells() {
    let layout = Layout::parse(&[
        "output",
        "editor below main",
        "output as notices right of main, 25%",
        "output as log below main, 5",
    ])
    .expect("valid");
    insta::assert_snapshot!(preview(&layout, 40, 16).join("\n"));
}

#[test]
fn one_text_pane_has_no_title_row() {
    let mut app = two_worlds();
    assert_eq!(block_rows(&mut app, "main"), ["Welcome, aria."]);
}

#[test]
fn two_text_panes() {
    let mut app = two_worlds();
    with_layout(&mut app, SIDE_NOTICES);
    assert_eq!(block_rows(&mut app, "main")[0], "[main]");
    assert_eq!(block_rows(&mut app, "notices"), ["[notices]"]);
}

#[test]
fn a_percent_in_a_narrow_terminal() {
    let mut app = app(&["alpha/aria"]);
    with_layout(
        &mut app,
        &[
            "output",
            "editor below main",
            "output as notices right of main, 10%",
        ],
    );
    let solved = mu_tui::solved(&app, 40, 24);
    assert_eq!(
        solved
            .pane_of(&block("notices"))
            .expect("a pane")
            .area
            .width,
        10
    );
}

#[test]
fn a_block_beside_two_rows_gets_its_columns() {
    let mut app = app(&["alpha/aria"]);
    with_layout(
        &mut app,
        &[
            "output",
            "tabs above main",
            "editor below main",
            "statusline below editor",
            "output as notices right of main and editor, 33%",
        ],
    );
    // A rule is on row 2 below the tabs, on row 21 above the editor, and on row 23 above the
    // statusline.
    assert_eq!(rect_of(&app, "notices"), (55, 80, 3, 22));
    assert_eq!(rect_of(&app, "editor"), (1, 53, 22, 22));
    assert_eq!(rect_of(&app, "tabs"), (1, 80, 1, 1));
    assert_eq!(rect_of(&app, "statusline"), (1, 80, 24, 24));
}

#[test]
fn the_editor_after_the_notices_gets_its_rows() {
    let mut app = app(&["alpha/aria"]);
    with_layout(
        &mut app,
        &[
            "output",
            "output as notices right of main",
            "editor below main",
        ],
    );
    assert_eq!(rect_of(&app, "notices"), (42, 80, 1, 24));
    assert_eq!(rect_of(&app, "editor"), (1, 40, 24, 24));
}

#[test]
fn the_editor_before_the_notices_gets_its_columns() {
    let mut app = app(&["alpha/aria"]);
    with_layout(&mut app, SIDE_NOTICES);
    assert_eq!(rect_of(&app, "editor"), (1, 80, 24, 24));
    assert_eq!(rect_of(&app, "notices"), (42, 80, 1, 22));
}

// The streams.

fn notice_lines(rows: &[String]) -> Vec<&String> {
    rows.iter().filter(|row| support::is_warning(row)).collect()
}

#[test]
fn one_output_shows_the_notices_too() {
    let mut app = two_worlds();
    run_command(&mut app, "/world-switch nowhere/nobody");
    support::dismiss(&mut app);
    let rows = block_rows(&mut app, "main");
    assert!(rows.contains(&"Welcome, aria.".to_owned()), "{rows:?}");
    assert_eq!(notice_lines(&rows).len(), 1, "{rows:?}");
}

#[test]
fn an_output_for_the_notices() {
    let mut app = two_worlds();
    with_layout(&mut app, SIDE_NOTICES);
    run_command(&mut app, "/world-switch nowhere/nobody");
    let side = block_rows(&mut app, "notices");
    support::dismiss(&mut app);
    assert_eq!(notice_lines(&side).len(), 1, "{side:?}");
    let main = block_rows(&mut app, "main");
    assert!(main.contains(&"Welcome, aria.".to_owned()), "{main:?}");
    assert!(notice_lines(&main).is_empty(), "{main:?}");
}

#[test]
fn an_output_with_no_stream_yet() {
    let mut app = two_worlds();
    with_layout(
        &mut app,
        &[
            "output",
            "editor below main",
            "output as channels right of main",
        ],
    );
    assert_eq!(block_rows(&mut app, "channels"), ["[channels]"]);
}

#[test]
fn the_first_output_merges_in_the_order_of_arrival() {
    let mut app = two_worlds();
    run_command(&mut app, "/world-switch nowhere/nobody");
    on_event(&mut app, game("alpha/aria", "A bell rings."));
    support::dismiss(&mut app);
    let rows = block_rows(&mut app, "main");
    assert_eq!(rows.len(), 3, "{rows:?}");
    assert_eq!(rows[0], "Welcome, aria.");
    assert!(support::is_warning(&rows[1]), "{rows:?}");
    assert_eq!(rows[2], "A bell rings.");
}

#[test]
fn an_output_that_comes_later_starts_with_new_lines() {
    let mut app = two_worlds().with_device("laptop");
    // The bad command stays in the editor, so Ctrl+U removes it before the next command.
    run_command(&mut app, "/world-switch nowhere/nobody");
    press(&mut app, ctrl('u'));
    run_command(&mut app, "/block-place output as notices right of main");
    assert_eq!(block_rows(&mut app, "notices"), ["[notices]"]);
    support::dismiss(&mut app);
    let main = block_rows(&mut app, "main");
    assert!(
        main.iter()
            .any(|row| support::is_warning(row) && row.contains("nowhere/nobody")),
        "{main:?}"
    );
}

#[test]
fn a_notice_shows_under_the_world_in_focus_only() {
    let mut app = two_worlds();
    run_command(&mut app, "/world-switch nowhere/nobody");
    support::dismiss(&mut app);
    assert_eq!(press(&mut app, alt(KeyCode::Right)), []);
    let rows = block_rows(&mut app, "main");
    assert!(rows.contains(&"Welcome, bryn.".to_owned()), "{rows:?}");
    assert!(
        rows.iter().all(|row| !row.contains("nowhere/nobody")),
        "{rows:?}"
    );
}

#[test]
fn a_layout_with_no_editor_from_the_server() {
    let mut app = two_worlds();
    with_layout(&mut app, &["output"]);
    assert!(
        top(&mut app).starts_with("[alpha/aria]"),
        "{}",
        top(&mut app)
    );
    let rows = rows(&mut app);
    assert!(
        rows.iter()
            .any(|row| support::is_error(row) && row.contains("layout")),
        "{rows:?}"
    );
}

#[test]
fn a_new_layout_keeps_the_scroll_and_the_text() {
    let mut app = numbered(60);
    press(&mut app, key(KeyCode::PageUp));
    type_text(&mut app, "draft");
    let before = rows(&mut app)[0].clone();
    with_layout(&mut app, STATUS);
    assert_eq!(app.input(), "draft");
    assert_eq!(rows(&mut app)[0], before);
}

// Several editors.

fn two_editors() -> Client {
    let mut app = two_worlds();
    with_layout(&mut app, TWO_EDITORS);
    app
}

fn text_of(app: &Client, world: &str, editor: &str) -> String {
    app.text_of(Some(id(world)), &block(editor))
        .unwrap_or_default()
}

#[test]
fn two_editors_keep_two_texts() {
    let mut app = two_editors();
    type_text(&mut app, "one");
    assert_eq!(press(&mut app, alt(KeyCode::Char('e'))), []);
    type_text(&mut app, "two");
    assert_eq!(text_of(&app, "alpha/aria", "editor"), "one");
    assert_eq!(text_of(&app, "alpha/aria", "scratch"), "two");
    assert_eq!(block_rows(&mut app, "editor"), ["one"]);
    assert_eq!(block_rows(&mut app, "scratch"), ["two"]);
}

#[test]
fn enter_sends_the_editor_with_the_input_focus() {
    let mut app = two_editors();
    type_text(&mut app, "one");
    press(&mut app, alt(KeyCode::Char('e')));
    type_text(&mut app, "two");
    assert_eq!(
        support::sends_of(&press(&mut app, key(KeyCode::Enter))),
        [("alpha/aria", "two")]
    );
    assert_eq!(text_of(&app, "alpha/aria", "editor"), "one");
    assert_eq!(text_of(&app, "alpha/aria", "scratch"), "");
}

#[test]
fn one_text_for_each_world() {
    let mut app = two_editors();
    press(&mut app, alt(KeyCode::Char('e')));
    type_text(&mut app, "two");
    press(&mut app, alt(KeyCode::Right));
    assert_eq!(app.input(), "");
    press(&mut app, alt(KeyCode::Left));
    assert_eq!(app.input(), "two");
    assert_eq!(text_of(&app, "beta/bryn", "scratch"), "");
}

/// The 0-based column and row of the terminal cursor after a draw of `app` on an 80 by 24 screen.
fn cursor_of(app: &mut Client) -> (u16, u16) {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| view(app, frame)).unwrap();
    let position = terminal.backend_mut().get_cursor_position().unwrap();
    (position.x, position.y)
}

/// Whether the 0-based `column` and `row` are inside the pane of `name`.
fn inside(app: &Client, name: &str, (column, row): (u16, u16)) -> bool {
    let (left, right, top, bottom) = rect_of(app, name);
    (left - 1..right).contains(&column) && (top - 1..bottom).contains(&row)
}

#[test]
fn the_key_moves_the_input_focus() {
    let mut app = two_editors();
    assert_eq!(app.input_block(), block("editor"));
    press(&mut app, alt(KeyCode::Char('e')));
    assert_eq!(app.input_block(), block("scratch"));
    type_text(&mut app, "x");
    assert_eq!(text_of(&app, "alpha/aria", "scratch"), "x");
    assert_eq!(text_of(&app, "alpha/aria", "editor"), "");
    let cursor = cursor_of(&mut app);
    assert!(inside(&app, "scratch", cursor), "{cursor:?}");
    press(&mut app, alt(KeyCode::Char('e')));
    assert_eq!(app.input_block(), block("editor"));
    let cursor = cursor_of(&mut app);
    assert!(inside(&app, "editor", cursor), "{cursor:?}");
}

#[test]
fn a_click_moves_the_input_focus() {
    let mut app = two_editors();
    draw(&mut app);
    let (left, _, top, _) = rect_of(&app, "scratch");
    let click = MouseEvent {
        kind: MouseEventKind::Down(MouseButton::Left),
        column: left,
        row: top - 1,
        modifiers: Modifiers::NONE,
    };
    assert_eq!(update(&mut app, Msg::Terminal(TermEvent::Mouse(click))), []);
    assert_eq!(app.input_block(), block("scratch"));
    type_text(&mut app, "x");
    assert_eq!(text_of(&app, "alpha/aria", "scratch"), "x");
    assert_eq!(text_of(&app, "alpha/aria", "editor"), "");
}

#[test]
fn one_editor() {
    let mut app = two_worlds();
    assert_eq!(press(&mut app, alt(KeyCode::Char('e'))), []);
    assert_eq!(app.input_block(), block("editor"));
    type_text(&mut app, "x");
    assert_eq!(app.input(), "x");
}

#[test]
fn a_hidden_editor_keeps_its_text() {
    let mut app = two_editors();
    press(&mut app, alt(KeyCode::Char('e')));
    type_text(&mut app, "two");
    with_layout(&mut app, &["output", "editor below main"]);
    assert_eq!(app.input_block(), block("editor"));
    with_layout(&mut app, TWO_EDITORS);
    assert_eq!(text_of(&app, "alpha/aria", "scratch"), "two");
}

#[test]
fn the_editors_share_the_history() {
    let mut app = two_editors();
    type_text(&mut app, "one");
    press(&mut app, key(KeyCode::Enter));
    press(&mut app, alt(KeyCode::Char('e')));
    up(&mut app);
    assert_eq!(text_of(&app, "alpha/aria", "scratch"), "one");
}

#[test]
fn two_editors_side_by_side() {
    let mut app = two_editors();
    type_lines(&mut app, &["one", "two", "three"]);
    assert_eq!(rect_of(&app, "editor"), (1, 40, 22, 24));
    assert_eq!(rect_of(&app, "scratch"), (42, 80, 22, 24));
}

#[test]
fn the_shorter_max_does_not_stop_the_taller_editor() {
    let mut app = two_worlds();
    with_layout(
        &mut app,
        &[
            "output",
            "editor below main",
            "editor as scratch right of editor, max 2",
        ],
    );
    type_lines(&mut app, &["one", "two", "three"]);
    assert_eq!(rect_of(&app, "editor"), (1, 40, 22, 24));
    assert_eq!(rect_of(&app, "scratch"), (42, 80, 22, 24));
}

/// A layout with the editor `scratch` right of `editor`. `sizes` is the text of its sizes, with
/// each comma.
fn scratch_with(sizes: &str) -> Client {
    let scratch = format!("editor as scratch right of editor{sizes}");
    laptop_with(&["output", "editor below main", &scratch])
}

/// Gives `scratch` the input focus.
fn focus_scratch(app: &mut Client) {
    press(app, KeyEvent::new(KeyCode::Char('e'), Modifiers::ALT));
    assert_eq!(app.input_block(), block("scratch"));
}

#[test]
fn a_width_and_a_max_together() {
    let mut app = scratch_with(", 37%, max 3");
    focus_scratch(&mut app);
    type_lines(&mut app, &["1", "2", "3", "4", "5"]);
    assert_eq!(rect_of(&app, "scratch"), (52, 80, 22, 24));
}

#[test]
fn an_editor_counts_its_rows_at_its_width() {
    let mut app = scratch_with(", 37%");
    focus_scratch(&mut app);
    // 60 letters take 3 rows of 29 columns. They take 2 rows of the 39 columns of a half.
    type_text(&mut app, &"x".repeat(60));
    assert_eq!(rect_of(&app, "editor"), (1, 50, 22, 24));
    assert_eq!(rect_of(&app, "scratch"), (52, 80, 22, 24));
}

const EIGHT_LINES: &[&str] = &["1", "2", "3", "4", "5", "6", "7", "8"];

#[test]
fn a_column_beside_the_editor_keeps_its_rows() {
    let mut app = laptop_with(&[
        "output",
        "editor below main",
        "output as chat right of main and editor, 37%",
    ]);
    let chat = rect_of(&app, "chat");
    type_lines(&mut app, EIGHT_LINES);
    assert_eq!(rect_of(&app, "main"), (1, 50, 1, 15));
    assert_eq!(rect_of(&app, "editor"), (1, 50, 17, 24));
    assert_eq!(rect_of(&app, "chat"), (52, 80, 1, 24));
    assert_eq!(rect_of(&app, "chat"), chat);
}

#[test]
fn two_columns_above_the_editor() {
    let mut app = laptop_with(&[
        "output",
        "editor below main",
        "output as chat right of main, 37%",
    ]);
    type_lines(&mut app, EIGHT_LINES);
    assert_eq!(rect_of(&app, "main"), (1, 50, 1, 15));
    assert_eq!(rect_of(&app, "chat"), (52, 80, 1, 15));
}

#[test]
fn a_part_with_a_size_above_the_editor() {
    let mut app = laptop_with(&[
        "output",
        "editor below main",
        "output as log above main, 25%",
    ]);
    let log = rect_of(&app, "log");
    type_lines(&mut app, EIGHT_LINES);
    assert_eq!(rect_of(&app, "log"), (1, 80, 1, 6));
    assert_eq!(rect_of(&app, "log"), log);
    assert_eq!(rect_of(&app, "main"), (1, 80, 8, 15));
}

#[test]
fn a_large_part_with_a_size_above_the_editor() {
    let mut app = laptop_with(&[
        "output",
        "editor below main",
        "output as log above main, 60%",
    ]);
    let log = rect_of(&app, "log");
    type_lines(&mut app, EIGHT_LINES);
    assert_eq!(rect_of(&app, "log"), (1, 80, 1, 14));
    assert_eq!(rect_of(&app, "log"), log);
    assert_eq!(rect_of(&app, "main"), (1, 80, 16, 17));
    assert_eq!(rect_of(&app, "editor"), (1, 80, 19, 24));
}

#[test]
fn editors_one_above_the_other() {
    let mut app = laptop_with(&[
        "output",
        "editor below main",
        "editor as notes below editor",
        "editor as scratch below notes",
    ]);
    for name in ["editor", "notes", "scratch"] {
        assert_eq!(app.input_block(), block(name));
        type_lines(&mut app, EIGHT_LINES);
        press(&mut app, KeyEvent::new(KeyCode::Char('e'), Modifiers::ALT));
    }
    assert_eq!(rect_of(&app, "main"), (1, 80, 1, 2));
    assert_eq!(rect_of(&app, "editor"), (1, 80, 4, 11));
    assert_eq!(rect_of(&app, "notes"), (1, 80, 13, 20));
    assert_eq!(rect_of(&app, "scratch"), (1, 80, 22, 24));
}

#[test]
fn an_editor_takes_the_rows_left_over() {
    let app = laptop_with(&["tabs", "output below tabs, 50%", "editor below main"]);
    assert_eq!(rect_of(&app, "main"), (1, 80, 3, 14));
    assert_eq!(rect_of(&app, "editor"), (1, 80, 16, 24));
}

#[test]
fn a_drag_of_the_rule_between_two_editors() {
    let mut app = scratch_with("");
    drag_from_to(&mut app, (40, 23), (50, 23));
    assert_eq!(rect_of(&app, "scratch"), (52, 80, 24, 24));
    assert_eq!(
        app.layout().lines()[2],
        "editor as scratch right of editor, 37%"
    );
}

#[test]
fn a_drag_past_the_smallest_editor() {
    let mut app = scratch_with("");
    drag_from_to(&mut app, (40, 23), (77, 23));
    assert_eq!(rect_of(&app, "scratch"), (71, 80, 24, 24));
}

#[test]
fn the_rule_above_an_editor_does_not_move() {
    let mut app = laptop();
    let before = app.layout().lines();
    assert!(screen(&mut app)[20].starts_with("──"));
    drag_from_to(&mut app, (10, 20), (10, 17));
    assert_eq!(app.layout().lines(), before);
    assert!(screen(&mut app)[20].starts_with("──"));
}

#[test]
fn a_width_by_a_command_keeps_the_max() {
    let mut app = scratch_with(", max 3");
    run_command(&mut app, "/block-size scratch 37%");
    assert_eq!(
        app.layout().lines()[2],
        "editor as scratch right of editor, 37%, max 3"
    );
}

#[test]
fn a_max_by_a_command_keeps_the_width() {
    let mut app = scratch_with(", 37%");
    run_command(&mut app, "/block-size scratch max 5");
    assert_eq!(
        app.layout().lines()[2],
        "editor as scratch right of editor, 37%, max 5"
    );
}

#[test]
fn a_fill_clears_both_sizes() {
    let mut app = scratch_with(", 37%, max 3");
    run_command(&mut app, "/block-size scratch fill");
    assert_eq!(app.layout().lines()[2], "editor as scratch right of editor");
}

#[test]
fn a_width_on_an_editor_below_its_anchor() {
    let mut app = laptop();
    let before = app.layout().lines();
    assert_eq!(run_command(&mut app, "/block-size editor 40%"), []);
    assert_eq!(app.layout().lines(), before);
    assert!(notice_with(&mut app, &["40%", "max"]));
}

#[test]
fn a_plan_that_mu_writes_again_keeps_the_width() {
    let mut app = laptop_with(&[
        "output",
        "editor below main",
        "output as log right of editor",
        "editor as scratch right of log, 30%, max 3",
    ]);
    run_command(&mut app, "/block-hide log");
    let lines = app.layout().lines();
    assert_eq!(lines.len(), 3, "{lines:?}");
    assert!(
        lines.iter().any(|line| line.ends_with(", 30%, max 3")),
        "{lines:?}"
    );
}

// The tab label.

#[test]
fn a_label_keeps_the_unseen_mark() {
    let mut app = two_worlds();
    app.apply_config(config_with(
        BUILT_IN[0].lines,
        &[],
        "{character}",
        &["world"],
        &[],
    ));
    on_event(&mut app, game("beta/bryn", "A bell rings."));
    assert_eq!(top(&mut app), "[aria] bryn*");
}

#[test]
fn a_label_drops_a_control_character_of_the_name() {
    let mut app = app(&["alpha/ar\u{7}ia"]);
    let top = top(&mut app);
    assert!(
        top.starts_with("[alpha/ar") && !top.chars().any(char::is_control),
        "{top:?}"
    );
}

// The statusline.

/// A model of two worlds with the lines of the layout `default` and these two lists of segments.
fn status_app(left: &[&str], right: &[&str]) -> Client {
    let mut app = two_worlds();
    app.apply_config(config_with(STATUS, &[], "{world}", left, right));
    app
}

fn kind_event(world: &str, kind: EventKind, time_ms: i64) -> ClientEvent {
    ClientEvent::Event(Event {
        world: world.to_owned(),
        kind: kind.into(),
        source: Source::SOURCE_SYSTEM.into(),
        time_ms,
        ..Default::default()
    })
}

fn bottom_row(app: &mut Client) -> String {
    screen(app).remove(23)
}

#[test]
fn the_typed_count() {
    let mut app = status_app(&["typed"], &[]);
    type_text(&mut app, "héllo");
    assert_eq!(bottom_row(&mut app), "5");
}

#[test]
fn a_narrow_statusline() {
    let world = format!("alpha/{}", "x".repeat(34));
    let mut app = app(&[world.as_str()]);
    app.apply_config(config_with(STATUS, &[], "{world}", &["world"], &["state"]));
    on_event(
        &mut app,
        kind_event(&world, EventKind::EVENT_KIND_CONNECTED, 0),
    );
    // The left side is cut to leave a space before `connected` in 40 columns.
    let row = mu_tui::statusline::row(&app, 40);
    assert_eq!(row, format!("alpha/{} connected", "x".repeat(24)));
}

#[test]
fn no_connected_time_while_disconnected() {
    let mut app = status_app(&["world", "connected"], &[]);
    // The effects are the list of the worlds and the tick of the clock.
    update(
        &mut app,
        Msg::Client(kind_event(
            "alpha/aria",
            EventKind::EVENT_KIND_DISCONNECTED,
            0,
        )),
    );
    assert_eq!(bottom_row(&mut app), "alpha/aria");
}

#[test]
fn no_world_in_the_statusline() {
    let mut app = app(&[]);
    with_layout(&mut app, STATUS);
    assert_eq!(bottom_row(&mut app), "no world");
}

#[test]
fn a_time_under_an_hour() {
    assert_eq!(mu_tui::statusline::time(75_000), "1:15");
}

#[test]
fn a_time_over_an_hour() {
    assert_eq!(mu_tui::statusline::time(3_725_000), "1:02:05");
}

#[test]
fn a_time_one_second_under_an_hour() {
    assert_eq!(mu_tui::statusline::time(3_599_000), "59:59");
}

#[test]
fn a_time_of_one_hour() {
    assert_eq!(mu_tui::statusline::time(3_600_000), "1:00:00");
}

#[test]
fn a_time_before_the_clock_is_zero() {
    assert_eq!(mu_tui::statusline::time(-5_000), "0:00");
}

#[test]
fn a_wide_character_is_not_split() {
    let mut app = app(&["alpha/日本"]);
    app.apply_config(config_with(STATUS, &[], "{world}", &["world"], &[]));
    // The name takes 10 columns. With 9 columns, the last wide character does not fit.
    assert_eq!(mu_tui::statusline::row(&app, 10), "alpha/日本");
    assert_eq!(mu_tui::statusline::row(&app, 9), "alpha/日");
}

#[test]
fn the_default_max() {
    let mut app = two_worlds();
    let lines: Vec<String> = (1..=12).map(|number| format!("line{number}")).collect();
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    type_lines(&mut app, &lines);
    assert_eq!(rect_of(&app, "editor"), (1, 80, 15, 22));
}

// The commands of the layout.

/// Two worlds on the device `laptop`.
fn laptop() -> Client {
    let mut app = two_worlds().with_device("laptop");
    assert_eq!(app.layout_name(), "default");
    draw(&mut app);
    app
}

/// Two worlds on the device `laptop`, with the player layout `mine` of `lines`.
fn laptop_with(lines: &[&str]) -> Client {
    let mut app = laptop();
    let mut config = config_with(lines, &[], "{world}", &["world", "state"], &["idle"]);
    "mine".clone_into(&mut config.layout_name);
    app.apply_config(config);
    // A layout with a time segment starts the tick of the clock at the next message.
    update(&mut app, Msg::Tick(0));
    draw(&mut app);
    app
}

/// The save of the layout `name` that an effect asks for, with its lines.
fn saved(effects: &[Effect], name: &str) -> Vec<String> {
    effects
        .iter()
        .find_map(|effect| match effect {
            Effect::SaveLayout {
                name: found, plan, ..
            } if found == name => Some(plan.place.clone()),
            _ => None,
        })
        .unwrap_or_else(|| panic!("no save of {name}: {effects:?}"))
}

/// The column of the divider on row 3 of an 80 by 24 screen, from 1.
fn divider_column(app: &mut Client) -> Option<usize> {
    let rows = screen(app);
    rows[2].chars().position(|c| c == '│').map(|at| at + 1)
}

fn mouse(app: &mut Client, kind: MouseEventKind, column: u16, row: u16) -> Vec<Effect> {
    let event = MouseEvent {
        kind,
        column,
        row,
        modifiers: Modifiers::NONE,
    };
    update(app, Msg::Terminal(TermEvent::Mouse(event)))
}

/// Presses the left button at one cell, drags to another, and releases there. The cells are
/// from 0.
fn drag_from_to(app: &mut Client, from: (u16, u16), to: (u16, u16)) -> Vec<Effect> {
    draw(app);
    mouse(app, MouseEventKind::Down(MouseButton::Left), from.0, from.1);
    mouse(app, MouseEventKind::Drag(MouseButton::Left), to.0, to.1);
    draw(app);
    mouse(app, MouseEventKind::Up(MouseButton::Left), to.0, to.1)
}

/// Whether a notice of the client holds each of `texts`. A narrow pane wraps a notice over
/// several rows, so the check reads the notices and not the rows.
fn notice_with(app: &mut Client, texts: &[&str]) -> bool {
    app.notices_of(Level::Warning)
        .iter()
        .any(|line| texts.iter().all(|text| line.contains(text)))
}

#[test]
fn add_the_notices() {
    let mut app = laptop();
    let effects = run_command(
        &mut app,
        "/block-place output as notices right of main, 30%",
    );
    assert_eq!(divider_column(&mut app), Some(56));
    assert_eq!(block_rows(&mut app, "notices"), ["[notices]"]);
    let lines = saved(&effects, "laptop");
    assert_eq!(lines[4..], ["output as notices right of main, 30%"]);
}

#[test]
fn a_quiet_line_is_no_placement_sentence() {
    let mut app = laptop();
    let before = app.layout().lines();
    assert_eq!(run_command(&mut app, "/block-place quiet chan-*"), []);
    assert!(notice_with(&mut app, &["quiet"]));
    assert_eq!(app.layout().lines(), before);
}

#[test]
fn move_the_tabs() {
    let mut app = laptop();
    run_command(&mut app, "/block-place tabs below main");
    let rows = screen(&mut app);
    // The tabs are on row 19, between the rules over and under them.
    assert!(rows[19].starts_with("[alpha/aria]"), "{rows:?}");
    let rule = "─".repeat(80);
    assert_eq!((&rows[18], &rows[20]), (&rule, &rule), "{rows:?}");
    // The output ends on the row above the upper rule, and the editor starts on the row under
    // the lower rule. The rows count from 1.
    let (_, _, main_top, main_bottom) = support::rect_of(&app, "main");
    let (_, _, editor_top, _) = support::rect_of(&app, "editor");
    assert_eq!((main_top, main_bottom, editor_top), (1, 18, 22));
}

#[test]
fn a_bad_sentence() {
    let mut app = laptop();
    let before = app.layout().lines();
    assert_eq!(
        run_command(&mut app, "/block-place spawns right of main"),
        []
    );
    assert!(notice_with(&mut app, &["spawns"]));
    assert_eq!(app.layout().lines(), before);
}

#[test]
fn hide_the_tabs() {
    let mut app = laptop();
    run_command(&mut app, "/block-hide tabs");
    assert_eq!(screen(&mut app)[0], "Welcome, aria.");
}

#[test]
fn the_editor_stays() {
    let mut app = laptop();
    assert_eq!(run_command(&mut app, "/block-hide editor"), []);
    assert!(notice_with(&mut app, &["editor"]));
    assert_eq!(app.layout().lines().len(), 4);
}

#[test]
fn hide_a_second_editor() {
    let mut app = laptop_with(TWO_EDITORS);
    press(&mut app, alt(KeyCode::Char('e')));
    assert_eq!(app.input_block(), block("scratch"));
    run_command(&mut app, "/block-hide scratch");
    type_text(&mut app, "x");
    assert_eq!(app.input_block(), block("editor"));
    assert_eq!(text_of(&app, "alpha/aria", "editor"), "x");
    assert_eq!(app.layout().lines(), ["output", "editor below main"]);
}

#[test]
fn resize_the_notices() {
    let mut app = laptop_with(sidebar_lines());
    run_command(&mut app, "/block-size notices 50%");
    assert_eq!(divider_column(&mut app), Some(40));
}

#[test]
fn a_size_of_fill_removes_the_size() {
    let mut app = laptop_with(sidebar_lines());
    run_command(&mut app, "/block-size notices fill");
    assert_eq!(app.layout().lines()[4], "output as notices right of main");
}

#[test]
fn a_size_of_the_first_block() {
    let mut app = laptop_with(sidebar_lines());
    assert_eq!(run_command(&mut app, "/block-size main 60%"), []);
    assert_eq!(app.layout().lines(), support::sidebar_place());
    assert!(notice_with(&mut app, &["notices"]));
}

#[test]
fn a_fill_of_the_first_block() {
    let mut app = laptop_with(sidebar_lines());
    assert_eq!(run_command(&mut app, "/block-size main fill"), []);
    assert_eq!(app.layout().lines(), support::sidebar_place());
    assert!(notice_with(&mut app, &["main", "notices"]));
}

#[test]
fn a_first_block_with_no_block_beside_it_that_takes_a_size() {
    let mut app = laptop();
    let before = app.layout().lines();
    assert_eq!(run_command(&mut app, "/block-size main fill"), []);
    assert_eq!(app.layout().lines(), before);
    assert!(notice_with(&mut app, &["main", "has no size"]));
    assert!(!notice_with(&mut app, &["tabs"]));
}

#[test]
fn a_first_block_beside_a_block_with_no_size() {
    let mut app = laptop_with(&[
        "output",
        "editor below main",
        "output as notices right of main",
    ]);
    run_command(&mut app, "/block-size main fill");
    assert!(notice_with(&mut app, &["main", "notices"]));
}

#[test]
fn a_first_block_between_a_block_with_a_size_and_one_with_none() {
    let mut app = laptop_with(&[
        "output",
        "editor below main",
        "output as log right of main, 30%",
        "output as notices left of main",
    ]);
    run_command(&mut app, "/block-size main fill");
    assert!(notice_with(&mut app, &["main", "log"]));
    assert!(!notice_with(&mut app, &["notices"]));
}

#[test]
fn a_fill_of_a_first_editor_with_a_max() {
    let mut app = laptop_with(&["editor, max 3", "output above editor"]);
    run_command(&mut app, "/block-size editor fill");
    assert_eq!(app.layout().lines(), ["editor", "output above editor"]);
}

#[test]
fn a_resize_changes_one_line() {
    let mut app = laptop_with(sidebar_lines());
    run_command(&mut app, "/block-size notices 40%");
    let lines = app.layout().lines();
    assert_eq!(lines[4], "output as notices right of main, 40%");
    assert_eq!(lines[..4], sidebar_lines()[..4]);
}

#[test]
fn a_hide_of_an_anchor_shows_a_notice() {
    let mut app = laptop_with(&[
        "output",
        "output as notices right of main",
        "tabs above notices",
        "editor at bottom",
    ]);
    run_command(&mut app, "/block-hide notices");
    let names: Vec<String> = app
        .layout()
        .steps()
        .iter()
        .map(|step| step.name.to_string())
        .collect();
    assert_eq!(names.len(), 3);
    assert!(!names.contains(&"notices".to_owned()), "{names:?}");
    assert!(
        app.notices_of(Level::Info)
            .iter()
            .any(|text| text.contains("plan"))
    );
}

#[test]
fn the_next_block_of_a_stack() {
    let mut app = laptop_with(&["output", "editor below main", "output as notices with main"]);
    assert_eq!(screen(&mut app)[0], "[main] notices");
    let next = mu_tui::EntryId::named("pane-next").expect("the entry");
    update(
        &mut app,
        Msg::Run {
            entry: next,
            arg: None,
        },
    );
    assert_eq!(screen(&mut app)[0], "main [notices]");
    update(
        &mut app,
        Msg::Run {
            entry: next,
            arg: None,
        },
    );
    assert_eq!(screen(&mut app)[0], "[main] notices");
}

#[test]
fn list_the_plan() {
    let mut app = laptop();
    assert_eq!(run_command(&mut app, "/plan-show"), []);
    let rows = screen(&mut app);
    let places = [
        "💬 1. output",
        "💬 2. tabs above main",
        "💬 3. editor below main",
        "💬 4. statusline below editor",
        r#"💬 quiet = ["sent"]"#,
    ]
    .map(|line| rows.iter().position(|row| row == line));
    assert!(
        places.iter().all(Option::is_some) && places.is_sorted(),
        "{rows:?}"
    );
}

#[test]
fn insert_in_the_middle() {
    let mut app = laptop_with(&["output", "editor below main", "statusline below editor"]);
    run_command(&mut app, "/plan-insert 3 output as notices right of main");
    assert_eq!(app.layout().lines()[2], "output as notices right of main");
    assert_eq!(app.layout().lines()[3], "statusline below editor");
    // The notices are beside the output only, and the editor takes the whole width.
    assert_eq!(rect_of(&app, "editor"), (1, 80, 22, 22));
    assert_eq!(rect_of(&app, "notices"), (42, 80, 1, 20));
}

#[test]
fn edit_a_line_by_its_id() {
    let mut app = laptop_with(sidebar_lines());
    run_command(
        &mut app,
        "/plan-edit notices output as notices left of main, 20%",
    );
    let lines = app.layout().lines();
    assert_eq!(lines[4], "output as notices left of main, 20%");
    assert_eq!(lines[..4], sidebar_lines()[..4]);
    assert!(rect_of(&app, "notices").1 < rect_of(&app, "main").0);
}

#[test]
fn delete_a_line_that_others_need() {
    let mut app = laptop();
    assert_eq!(run_command(&mut app, "/plan-delete 1"), []);
    assert_eq!(app.layout().lines().len(), 4);
    assert!(notice_with(&mut app, &["line 2", "main"]));
}

// The mouse.

#[test]
fn a_drag_to_the_left() {
    let mut app = laptop_with(sidebar_lines());
    assert_eq!(divider_column(&mut app), Some(56));
    let effects = drag_from_to(&mut app, (55, 5), (39, 5));
    assert_eq!(divider_column(&mut app), Some(40));
    assert_eq!(
        saved(&effects, "mine")[4],
        "output as notices right of main, 50%"
    );
}

#[test]
fn a_drag_past_the_smallest_pane() {
    let mut app = laptop_with(sidebar_lines());
    drag_from_to(&mut app, (55, 5), (77, 5));
    let (left, right, _, _) = rect_of(&app, "notices");
    assert_eq!(right - left + 1, 10);
}

/// The lines of the scenario "A drag of the rule up".
const RULE_UP: &[&str] = &[
    "output",
    "output as notices below main, 30%",
    "editor below notices",
    "tabs above main",
];

/// The rows of the screen, from 0, that start with a rule of rows.
fn rule_rows(app: &mut Client) -> Vec<u16> {
    screen(app)
        .iter()
        .enumerate()
        .filter(|(_, row)| row.starts_with('─'))
        .map(|(index, _)| u16::try_from(index).unwrap())
        .collect()
}

#[test]
fn a_drag_of_the_rule_up() {
    let mut app = laptop_with(RULE_UP);
    let rules = rule_rows(&mut app);
    let effects = drag_from_to(&mut app, (20, rules[1]), (20, rules[1] - 4));
    let line = saved(&effects, "mine")[1].clone();
    let percent: u8 = line
        .strip_prefix("output as notices below main, ")
        .and_then(|rest| rest.strip_suffix('%'))
        .and_then(|digits| digits.parse().ok())
        .unwrap_or_else(|| panic!("{line}"));
    assert_eq!(
        (rule_rows(&mut app)[1], percent > 30),
        (rules[1] - 4, true),
        "{line}"
    );
}

/// The columns of the screen, from 0, that hold a rule of columns on `row`.
fn rule_columns(app: &mut Client, row: u16) -> Vec<u16> {
    text_rows(&draw(app))[usize::from(row)]
        .chars()
        .enumerate()
        .filter(|(_, cell)| *cell == '│')
        .map(|(at, _)| u16::try_from(at).unwrap())
        .collect()
}

#[test]
fn the_drag_of_the_second_rule_of_one_owner() {
    let mut app = laptop_with(&[
        "output",
        "output as channels right of main, 30%",
        "output as notices right of channels",
        "editor below main",
        "tabs above main",
    ]);
    let row = 5;
    let rules = rule_columns(&mut app, row);
    draw(&mut app);
    mouse(
        &mut app,
        MouseEventKind::Down(MouseButton::Left),
        rules[1],
        row,
    );
    mouse(
        &mut app,
        MouseEventKind::Drag(MouseButton::Left),
        rules[1] - 2,
        row,
    );
    let buffer = draw(&mut app);
    let bold = |column: u16| buffer[(column, row)].modifier.contains(Modifier::BOLD);
    let moved = rule_columns(&mut app, row).get(1).copied();
    assert_eq!(
        (bold(rules[0]), moved.map(bold), moved < Some(rules[1])),
        (false, Some(true), true)
    );
}

#[test]
fn a_press_on_a_rule_with_no_move() {
    let mut app = laptop_with(RULE_UP);
    let before = app.layout().lines();
    let rule = rule_rows(&mut app)[1];
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), 20, rule);
    let effects = mouse(&mut app, MouseEventKind::Up(MouseButton::Left), 20, rule);
    assert_eq!((effects, app.layout().lines()), (vec![], before));
}

#[test]
fn a_rule_that_no_drag_can_move() {
    let mut app = laptop();
    let before = app.layout().lines();
    drag_from_to(&mut app, (10, 1), (10, 4));
    assert_eq!(
        (app.layout().lines(), screen(&mut app)[1].starts_with('─')),
        (before, true)
    );
}

#[test]
fn a_reload_moves_the_hovered_rule() {
    let mut app = laptop_with(sidebar_lines());
    mouse(&mut app, MouseEventKind::Moved, 55, 5);
    let lit = draw(&mut app)[(55, 5)].modifier.contains(Modifier::BOLD);
    // The new layout has no rule of columns, so no rule is under the mouse at (55, 5).
    let mut config = config_with(STATUS, &[], "{world}", &["world", "state"], &[]);
    "other".clone_into(&mut config.layout_name);
    app.apply_config(config);
    let buffer = draw(&mut app);
    let bold_rules = buffer
        .content
        .iter()
        .filter(|cell| "─│┬┴├┤┼".contains(cell.symbol()) && cell.modifier.contains(Modifier::BOLD))
        .count();
    assert_eq!((lit, bold_rules), (true, 0));
}

const NOTICES_BELOW: &[&str] = &[
    "output",
    "editor below main",
    "output as notices below main, 50%",
];

fn rows_of(app: &Client, name: &str) -> u16 {
    let (_, _, top, bottom) = rect_of(app, name);
    bottom - top + 1
}

#[test]
fn a_drag_down() {
    let mut app = laptop_with(NOTICES_BELOW);
    let before = rows_of(&app, "notices");
    let title = rect_of(&app, "notices").2 - 1;
    drag_from_to(&mut app, (20, title), (20, title + 4));
    assert_eq!(rows_of(&app, "notices"), before - 4);
}

#[test]
fn a_drag_down_past_the_smallest_pane() {
    let mut app = laptop_with(NOTICES_BELOW);
    let title = rect_of(&app, "notices").2 - 1;
    let all = rows_of(&app, "notices") + rows_of(&app, "main");
    drag_from_to(&mut app, (20, title), (20, 22));
    assert_eq!(rows_of(&app, "notices"), 2);
    assert_eq!(rows_of(&app, "main"), all - 2);
}

#[test]
fn a_click_on_a_title() {
    let mut app = laptop_with(&["output", "editor below main", "output as notices with main"]);
    assert_eq!(screen(&mut app)[0], "[main] notices");
    // The name `notices` takes columns 8 to 14 of the title row `[main] notices`.
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), 10, 0);
    let effects = mouse(&mut app, MouseEventKind::Up(MouseButton::Left), 10, 0);
    assert_eq!(effects, []);
    assert_eq!(screen(&mut app)[0], "main [notices]");
}

#[test]
fn a_selection_beside_a_divider() {
    let mut app = laptop_with(sidebar_lines());
    let row = u16::try_from(
        screen(&mut app)
            .iter()
            .position(|row| row.starts_with("Welcome, aria."))
            .expect("the greeting shows"),
    )
    .unwrap();
    let effects = drag_from_to(&mut app, (1, row), (7, row));
    assert_eq!(effects, [Effect::ClipboardWrite("Welcome".to_owned())]);
    assert_eq!(divider_column(&mut app), Some(56));
}

#[test]
fn a_drag_from_a_divider_selects_no_text() {
    let mut app = laptop_with(sidebar_lines());
    let effects = drag_from_to(&mut app, (55, 5), (50, 5));
    assert!(
        effects
            .iter()
            .all(|effect| !matches!(effect, Effect::ClipboardWrite(_))),
        "{effects:?}"
    );
    assert_eq!(app.pane(app.focused_pane()).unwrap().selection(), None);
}

#[test]
fn a_drag_does_not_drift() {
    let mut app = laptop_with(sidebar_lines());
    draw(&mut app);
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), 55, 5);
    for column in [40, 30, 45, 60, 50, 39] {
        mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), column, 5);
        draw(&mut app);
    }
    mouse(&mut app, MouseEventKind::Up(MouseButton::Left), 39, 5);
    assert_eq!(divider_column(&mut app), Some(40));
    assert_eq!(
        app.layout().lines()[4],
        "output as notices right of main, 50%"
    );
}

/// Whether a row of the block `name` starts a notice.
fn has_a_notice_row(app: &mut Client, name: &str) -> bool {
    block_rows(app, name)
        .iter()
        .any(|row| support::is_notice(row))
}

#[test]
fn a_refused_line_goes_to_the_notices_block() {
    let mut app = laptop_with(sidebar_lines());
    type_text(&mut app, "hi");
    assert_ne!(press(&mut app, key(KeyCode::Enter)), [] as [Effect; 0]);
    let reply = refused(&released(&app, "alpha/aria", "hi"), "down");
    on_reply(&mut app, reply);
    support::dismiss(&mut app);
    assert_eq!(block_rows(&mut app, "notices").last().unwrap(), "🔶 down");
    assert!(!has_a_notice_row(&mut app, "main"));
}

#[test]
fn a_refused_line_of_another_world_waits_in_its_notices() {
    let mut app = laptop_with(sidebar_lines());
    type_text(&mut app, "hi");
    assert_ne!(press(&mut app, key(KeyCode::Enter)), [] as [Effect; 0]);
    run_command(&mut app, "/world-switch beta/bryn");
    let reply = refused(&released(&app, "alpha/aria", "hi"), "down");
    on_reply(&mut app, reply);
    support::dismiss(&mut app);
    // The current world shows nothing of it.
    assert!(!has_a_notice_row(&mut app, "notices"));
    assert!(!has_a_notice_row(&mut app, "main"));
    run_command(&mut app, "/world-switch alpha/aria");
    support::dismiss(&mut app);
    assert_eq!(block_rows(&mut app, "notices").last().unwrap(), "🔶 down");
    assert!(!has_a_notice_row(&mut app, "main"));
}

#[test]
fn enter_with_no_world_goes_to_the_notices_block() {
    let mut app = app(&[]).with_device("laptop");
    app.apply_config(config_with(
        sidebar_lines(),
        &[],
        "{world}",
        &["world"],
        &[],
    ));
    draw(&mut app);
    type_text(&mut app, "hi");
    assert_eq!(press(&mut app, key(KeyCode::Enter)), []);
    support::dismiss(&mut app);
    assert!(
        block_rows(&mut app, "notices")
            .iter()
            .any(|row| row.starts_with(support::WARNING))
    );
    assert!(!has_a_notice_row(&mut app, "main"));
}

// The main output, and a save that changes nothing.

#[test]
fn a_command_that_changes_nothing() {
    let mut app = laptop();
    assert_eq!(run_command(&mut app, "/block-place tabs above main"), []);
    assert_eq!(app.layout_name(), "default");
    assert_eq!(app.input(), "");
}

#[test]
fn a_drag_back_to_its_start() {
    let mut app = laptop_with(sidebar_lines());
    let name = app.layout_name().to_owned();
    draw(&mut app);
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), 55, 5);
    mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), 45, 5);
    draw(&mut app);
    assert_ne!(app.layout().lines(), support::sidebar_place());
    mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), 55, 5);
    draw(&mut app);
    assert_eq!(
        mouse(&mut app, MouseEventKind::Up(MouseButton::Left), 55, 5),
        []
    );
    assert_eq!(app.layout().lines(), support::sidebar_place());
    assert_eq!(app.layout_name(), name);
}

// Helpers of the configuration and the editor.

/// A configuration with the player layout `name` of `lines`.
fn named_config(name: &str, lines: &[&str]) -> GetClientConfigResponse {
    let mut config = config_with(lines, &[], "{world}", &["world"], &[]);
    name.clone_into(&mut config.layout_name);
    config
}

/// Clears the editor, types `text` and presses Enter.
fn enter_cleared(app: &mut Client, text: &str) -> Vec<Effect> {
    let typed = app.input().chars().count();
    for _ in 0..typed {
        press(app, key(KeyCode::Backspace));
    }
    run_command(app, text)
}

// An edit of the layout and the focus.

#[test]
fn a_focus_move_during_a_drag_ends_the_drag_and_puts_the_layout_back() {
    let mut app = laptop_with(sidebar_lines());
    draw(&mut app);
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), 55, 5);
    mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), 45, 5);
    draw(&mut app);
    assert_ne!(app.layout().lines(), support::sidebar_place());
    // The key of the next world moves the focus while the button is down.
    enter_cleared(&mut app, "/world-switch beta/bryn");
    assert_eq!(app.layout().lines(), support::sidebar_place());
    mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), 40, 5);
    let effects = mouse(&mut app, MouseEventKind::Up(MouseButton::Left), 40, 5);
    assert_eq!(effects, []);
    assert_eq!(app.layout().lines(), support::sidebar_place());
    let rows = block_rows(&mut app, "notices");
    assert!(rows.join(" ").contains("the drag ended"), "{rows:?}");
}

#[test]
fn a_new_configuration_ends_a_drag_and_says_so() {
    let mut app = laptop_with(sidebar_lines());
    draw(&mut app);
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), 55, 5);
    mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), 45, 5);
    // The configuration of the server changes while the button is down.
    app.apply_config(named_config("other", sidebar_lines()));
    assert_eq!(app.layout().lines(), support::sidebar_place());
    let effects = mouse(&mut app, MouseEventKind::Up(MouseButton::Left), 45, 5);
    assert_eq!(effects, []);
    let rows = block_rows(&mut app, "notices").join(" ");
    assert!(rows.contains("the drag ended"), "{rows}");
}

// The theme of the chrome.

#[test]
fn a_plain_theme_draws_plain_chrome() {
    let mut app = app(&["alpha/aria", "beta/bryn"]);
    let mut config = config_with(
        &[
            "output",
            "output as notices with main",
            "tabs above main",
            "editor below main",
            "statusline below editor",
        ],
        &[],
        "{world}",
        &["world", "state"],
        &[],
    );
    make_plain(&mut config);
    app.apply_config(config);
    // A line of a world out of focus marks its tab, and draws no game text on the screen.
    update(&mut app, support::game_line("beta/bryn", "hi", &[]));
    let buffer = draw(&mut app);
    let styled = styled_cells(&buffer);
    let rows = text_rows(&buffer);
    assert!(
        styled.is_empty() && rows[0].contains('*') && rows.iter().any(|row| row.contains("[main]")),
        "{styled:?}\n{rows:#?}"
    );
}

#[test]
fn a_plain_theme_draws_a_plain_hover_and_hint() {
    let mut app = after_list(Ok(Vec::new()));
    let mut config = config_with(
        support::sidebar_lines(),
        &[],
        "{world}",
        &["world", "state"],
        &[],
    );
    make_plain(&mut config);
    app.apply_config(config);
    draw(&mut app);
    // The rule of columns between main and the notices is at column 55.
    mouse(&mut app, MouseEventKind::Moved, 55, 5);
    let buffer = draw(&mut app);
    let styled = styled_cells(&buffer);
    let rows = text_rows(&buffer);
    assert!(
        styled.is_empty()
            && buffer[(55, 5)].symbol() == "│"
            && rows.iter().any(|row| row.contains("No worlds yet")),
        "{styled:?}\n{rows:#?}"
    );
}

/// Gives `app` the built-in theme with the entries `entries`.
fn with_theme(app: &mut Client, entries: &[(&str, &str)]) {
    let mut config = config_with(&["output", "editor below main"], &[], "{world}", &[], &[]);
    config.revision = format!("{entries:?}");
    for (key, value) in entries {
        config.theme.insert((*key).to_owned(), (*value).to_owned());
    }
    app.apply_config(config);
}

#[test]
fn a_change_of_the_theme_changes_an_older_notice() {
    let mut app = app(&["alpha/aria"]);
    run_command(&mut app, "/nosuch");
    support::dismiss(&mut app);
    let before = rows(&mut app);
    with_theme(
        &mut app,
        &[
            ("notice-warning.leader", "\"!!\""),
            ("notice-warning.fg", "\"magenta\""),
        ],
    );
    let after = rows(&mut app);
    let colors: Vec<Color> = cells_of(&mut app, "!! unknown command /nosuch")
        .iter()
        .map(|cell| cell.fg)
        .collect();
    assert_eq!(
        (before, after, colors),
        (
            vec![support::warning("unknown command /nosuch")],
            vec!["!! unknown command /nosuch".to_owned()],
            vec![Color::Magenta; 26]
        )
    );
}

#[test]
fn a_change_of_the_theme_leaves_a_game_line() {
    let mut app = app(&["alpha/aria"]);
    on_event(&mut app, game("alpha/aria", "\u{1b}[31mred"));
    let before = looks(&cells_of(&mut app, "red"));
    with_theme(&mut app, &[("system.fg", "\"magenta\"")]);
    let after = looks(&cells_of(&mut app, "red"));
    let red = vec![(Color::Red, Modifier::empty()); 3];
    assert_eq!((before, after), (red.clone(), red));
}

#[test]
fn a_longer_leader_wraps_again() {
    let mut app = app(&["alpha/aria"]);
    // The leader with its space takes 3 cells and the text takes 76, so the line fills its row.
    let command = format!("/{}", "x".repeat(59));
    run_command(&mut app, &command);
    support::dismiss(&mut app);
    let before = rows(&mut app);
    with_theme(&mut app, &[("notice-warning.leader", "\"!!!!\"")]);
    assert_eq!(
        (before, rows(&mut app)),
        (
            vec![support::warning(&format!("unknown command {command}"))],
            vec!["!!!! unknown command".to_owned(), command]
        )
    );
}

/// Sets the theme of `config` to `default` colors and no attribute for each part.
fn make_plain(config: &mut GetClientConfigResponse) {
    config.theme = mu_config::theme::Part::ALL
        .iter()
        .flat_map(|part| {
            let colors = ["fg", "bg", "underline-color"].map(|field| (field, "\"default\""));
            let attributes =
                ["bold", "dim", "italic", "underline", "reverse"].map(|field| (field, "false"));
            colors
                .into_iter()
                .chain(attributes)
                .map(|(field, value)| (format!("{}.{field}", part.name()), value.to_owned()))
        })
        .collect();
}

/// Each cell of `buffer` with a color or an attribute, with its column and row.
fn styled_cells(buffer: &Buffer) -> Vec<(u16, u16, Style)> {
    buffer
        .content
        .iter()
        .enumerate()
        .filter(|(_, cell)| {
            [cell.fg, cell.bg, cell.underline_color] != [Color::Reset; 3]
                || cell.modifier != Modifier::empty()
        })
        .map(|(index, cell)| {
            let (x, y) = buffer.pos_of(index);
            (x, y, cell.style())
        })
        .collect()
}

#[test]
fn the_hint_goes() {
    let mut app = after_list(Ok(Vec::new()));
    // The hint is no line, so it starts in the first column.
    let hints = |app: &mut Client| {
        let rows = text_rows(&draw(app));
        rows.iter()
            .filter(|row| row.starts_with("No worlds yet"))
            .count()
    };
    let before = hints(&mut app);
    // The hint names the command that adds a world.
    assert!(holds(&text_rows(&draw(&mut app)), "mu world add"));
    update(&mut app, Msg::Listed(Ok(vec![world_of("alpha/aria")])));
    assert_eq!((before, hints(&mut app)), (1, 0));
}

/// The Reset that starts the client can come after a key of the user, and no line before it is
/// of the journal.
#[test]
fn the_first_reset_keeps_a_warning_of_no_world() {
    let mut app = app(&[]);
    app.apply_config(config_with(
        &[
            "output",
            "editor below main",
            "output as notices right of main",
            "[outputs.main]",
            r#"show = ["main"]"#,
            "[outputs.notices]",
            "worlds = [\"*\"]",
        ],
        &[],
        "{world}",
        &["world"],
        &[],
    ));
    type_text(&mut app, "hi");
    press(&mut app, key(KeyCode::Enter));
    on_event(
        &mut app,
        ClientEvent::Reset {
            journal_id: "i".to_owned().into(),
            first_seq: 0,
            last_seq: 0,
        },
    );
    let rows = screen(&mut app);
    assert!(
        rows.iter()
            .any(|row| row.contains("client: 🔶 there is no current world")),
        "{rows:#?}"
    );
}

/// No line that the client adds holds the mark `-- `, also after the owner prefix of an output
/// of all worlds.
#[test]
fn no_line_has_the_mark() {
    let mut app = app(&["alpha/aria"]);
    app.apply_config(config_with(
        &[
            "output",
            "editor below main",
            "output as notices right of main",
            "[outputs.main]",
            r#"show = ["main"]"#,
            "[outputs.notices]",
            "worlds = [\"*\"]",
        ],
        &[],
        "{world}",
        &["world"],
        &[],
    ));
    run_command(&mut app, "/nosuch");
    for _ in 0..app.input().chars().count() {
        press(&mut app, key(KeyCode::Backspace));
    }
    run_command(&mut app, "/layout-list");
    update(
        &mut app,
        Msg::Layouts {
            next: None,
            names: Ok(vec!["default".to_owned()]),
        },
    );
    on_event(
        &mut app,
        event("alpha/aria", Source::SOURCE_CREDENTIAL, "connect aria ****"),
    );
    support::dismiss(&mut app);
    let rows = screen(&mut app);
    let holds = |text: &str| rows.iter().any(|row| row.contains(text));
    assert!(
        holds("alpha/aria: 🔶 unknown command")
            && holds("alpha/aria: 💬 layouts: default")
            && holds("🔌 connect aria ****")
            && !holds("-- "),
        "{rows:#?}"
    );
}

// The statusline notice and the alert bar.

/// The layout of the scenario "A rewritten plan".
const REWRITE: &[&str] = &[
    "output",
    "output as notices right of main",
    "tabs above notices",
    "editor at bottom",
    "statusline below editor",
];

/// The worlds `worlds` at the clock time 0, with the layout [`REWRITE`] and the statusline
/// `left`.
fn rewrite_app(worlds: &[&str], left: &[&str]) -> Client {
    let mut app = app(worlds);
    app.apply_config(config_with(REWRITE, &[], "{world}", left, &[]));
    update(&mut app, Msg::Clock(0));
    app
}

/// Moves the clock of the client to `now_ms`.
fn tick(app: &mut Client, now_ms: i64) {
    update(app, Msg::Tick(now_ms));
}

/// The color 97/175/239 of an info line. The model of a test has no `COLORTERM`, so it draws
/// the nearest color of the 256-color table. The test `the_built_in_values` of mu-config pins
/// the exact color of `notice-info`, so a near color fails there.
const INFO_FG: Color = Color::Indexed(75);

#[test]
fn a_rewritten_plan() {
    let mut app = rewrite_app(&["alpha/aria"], &["notice"]);
    run_command(&mut app, "/block-hide notices");
    let buffer = draw(&mut app);
    let rows = screen(&mut app);
    let main_row = rows[..23]
        .iter()
        .position(|row| row.starts_with(support::INFO) && row.contains("no change"))
        .and_then(|y| u16::try_from(y).ok())
        .unwrap_or_else(|| panic!("an info line in main: {rows:#?}"));
    let status = &rows[23];
    assert!(
        status.starts_with(support::INFO) && status.contains("plan"),
        "{rows:#?}"
    );
    // Each cell of the notice, the leader and the text, takes the color of info, in the
    // statusline and in the pane of main.
    let width = |text: &str| u16::try_from(unicode_width::UnicodeWidthStr::width(text)).unwrap();
    let (left, right, _, _) = support::rect_of(&app, "main");
    let main_text = support::text_row(&app, &buffer, main_row, left - 1..right);
    let off: Vec<(u16, u16)> = (0..width(status))
        .map(|x| (x, 23))
        // The first column of the pane is its status column.
        .chain((left..left + width(&main_text)).map(|x| (x, main_row)))
        // The cell after a wide leader is hidden behind it, as on a terminal.
        .filter(|&(x, y)| x == 0 || width(buffer[(x - 1, y)].symbol()) < 2)
        .filter(|&(x, y)| buffer[(x, y)].fg != INFO_FG)
        .collect();
    assert_eq!(off, [], "{rows:#?}");
}

#[test]
fn a_notice_on_both_sides() {
    let mut app = rewrite_app(&["alpha/aria"], &["notice"]);
    app.apply_config(config_with(
        REWRITE,
        &[],
        "{world}",
        &["notice"],
        &["notice"],
    ));
    run_command(&mut app, "/block-hide notices");
    let buffer = draw(&mut app);
    assert_eq!(
        (buffer[(0, 23)].fg, buffer[(79, 23)].fg),
        (INFO_FG, INFO_FG),
        "{:?}",
        support::row_of(&buffer, 23, 0..80)
    );
}

#[test]
fn the_notice_goes_after_5_seconds() {
    let mut app = rewrite_app(&["alpha/aria"], &["notice"]);
    run_command(&mut app, "/block-hide notices");
    tick(&mut app, 4999);
    let before = bottom_row(&mut app);
    tick(&mut app, 5000);
    assert_eq!(
        (before.contains("plan"), bottom_row(&mut app)),
        (true, String::new())
    );
}

#[test]
fn a_notice_with_no_world() {
    let mut app = rewrite_app(&[], &["world", "state", "notice"]);
    run_command(&mut app, "/block-hide notices");
    let row = bottom_row(&mut app);
    assert!(
        row.starts_with(&format!("no world | {}", support::INFO)),
        "{row}"
    );
}

#[test]
fn a_notice_on_the_right_with_no_world() {
    let mut app = rewrite_app(&[], &["world"]);
    app.apply_config(config_with(
        REWRITE,
        &[],
        "{world}",
        &["world"],
        &["notice"],
    ));
    run_command(&mut app, "/block-hide notices");
    let row = bottom_row(&mut app);
    assert!(
        row.starts_with(&format!("no world | {}", support::INFO)),
        "{row}"
    );
}

/// [`top_of`] for `main`.
fn top_of_main(app: &mut Client) -> (String, bool) {
    top_of(app, "main")
}

/// The first row of the lines of the pane of `name` on an 80 by 24 screen, below its title row if
/// it has one, and whether its first and its last cell are reversed. The cell after a wide
/// grapheme is hidden, and takes no style.
fn top_of(app: &mut Client, name: &str) -> (String, bool) {
    let buffer = draw(app);
    let (left, right, top, _) = support::rect_of(app, name);
    let titled = mu_tui::solved(app, 80, 24)
        .pane_of(&block(name))
        .is_some_and(|pane| pane.title);
    let y = top - 1 + u16::from(titled);
    let reversed = [left - 1, right - 1]
        .iter()
        .all(|&x| buffer[(x, y)].modifier.contains(Modifier::REVERSED));
    (
        support::text_row(app, &buffer, y, left - 1..right),
        reversed,
    )
}

/// The place of each block of the default layout on an 80 by 24 screen.
fn places(app: &Client) -> Vec<(u16, u16, u16, u16)> {
    ["main", "tabs", "editor", "statusline"]
        .map(|name| support::rect_of(app, name))
        .to_vec()
}

#[test]
fn a_refused_hide() {
    let mut app = two_worlds();
    let before = places(&app);
    run_command(&mut app, "/block-hide main");
    let (row, reversed) = top_of_main(&mut app);
    assert!(
        row.starts_with(support::WARNING) && row.contains("main") && reversed,
        "{row}"
    );
    assert_eq!(places(&app), before);
}

/// Deletes each char of the editor.
fn clear_input(app: &mut Client) {
    for _ in 0..app.input().chars().count() {
        press(app, key(KeyCode::Backspace));
    }
}

#[test]
fn a_newer_warning_replaces_the_alert() {
    let mut app = two_worlds();
    run_command(&mut app, "/block-hide main");
    clear_input(&mut app);
    run_command(&mut app, "/nosuch");
    let (row, _) = top_of_main(&mut app);
    assert!(
        row.contains("unknown command") && !row.contains("main"),
        "{row}"
    );
}

#[test]
fn a_warning_goes_after_10_seconds() {
    let mut app = two_worlds();
    update(&mut app, Msg::Clock(0));
    run_command(&mut app, "/block-hide main");
    tick(&mut app, 9999);
    let before = app.shows_an_alert();
    tick(&mut app, 10_000);
    let (row, reversed) = top_of_main(&mut app);
    assert_eq!(
        (before, app.shows_an_alert(), reversed, row),
        (true, false, false, "Welcome, aria.".to_owned())
    );
}

/// An error at the clock time 0: a failed list of the layouts.
fn an_error(app: &mut Client) {
    update(app, Msg::Clock(0));
    update(
        app,
        Msg::Layouts {
            next: None,
            names: Err("boom".to_owned()),
        },
    );
}

#[test]
fn an_error_stays() {
    let mut app = two_worlds();
    an_error(&mut app);
    tick(&mut app, 60_000);
    let (row, reversed) = top_of_main(&mut app);
    assert!(
        row.starts_with(support::ERROR) && row.contains("boom") && reversed,
        "{row}"
    );
}

#[test]
fn the_alert_bar_moves_no_pane() {
    let mut app = laptop_with(sidebar_lines());
    let names = ["main", "notices", "editor"];
    let before = names.map(|name| support::rect_of(&app, name));
    an_error(&mut app);
    assert!(app.shows_an_alert());
    assert_eq!(names.map(|name| support::rect_of(&app, name)), before);
}

#[test]
fn no_chrome_cell_blinks() {
    let mut app = rewrite_app(&["alpha/aria", "beta/bryn"], &["world", "notice"]);
    run_command(&mut app, "/block-hide notices");
    clear_input(&mut app);
    run_command(&mut app, "/nosuch");
    assert!(app.shows_an_alert());
    let buffer = draw(&mut app);
    let blinking = buffer
        .content
        .iter()
        .filter(|cell| {
            cell.modifier
                .intersects(Modifier::SLOW_BLINK | Modifier::RAPID_BLINK)
        })
        .count();
    assert_eq!(blinking, 0);
}

/// Applies a configuration whose field `game-blink` is `game_blink`.
fn set_game_blink(app: &mut Client, game_blink: bool) {
    let mut config = config_with(REWRITE, &[], "{world}", &["world"], &[]);
    config.game_blink = game_blink;
    config.revision = format!("game-blink = {game_blink}");
    app.apply_config(config);
}

/// The color and the blink of the first letter of `text` in the row of `main` that holds it.
fn color_and_blink(app: &mut Client, text: &str) -> (Color, bool) {
    let buffer = draw(app);
    let (left, right, top, bottom) = support::rect_of(app, "main");
    let y = (top - 1..bottom)
        .find(|&y| support::row_of(&buffer, y, left - 1..right).contains(text))
        .unwrap_or_else(|| panic!("no row of main holds {text:?}"));
    let cell = (left - 1..right)
        .map(|x| &buffer[(x, y)])
        .find(|cell| text.starts_with(cell.symbol()))
        .expect("the first letter of the text");
    (cell.fg, cell.modifier.contains(Modifier::SLOW_BLINK))
}

#[test]
fn game_text_does_not_blink() {
    let mut app = app(&["alpha/aria"]);
    set_game_blink(&mut app, false);
    update(&mut app, Msg::Client(game("alpha/aria", "\x1b[5;31malarm")));
    assert_eq!(color_and_blink(&mut app, "alarm"), (Color::Red, false));
}

#[test]
fn game_text_blinks_with_the_setting() {
    let mut app = app(&["alpha/aria"]);
    set_game_blink(&mut app, true);
    update(&mut app, Msg::Client(game("alpha/aria", "\x1b[5;31malarm")));
    assert_eq!(color_and_blink(&mut app, "alarm"), (Color::Red, true));
}

#[test]
fn a_reload_of_game_blink_acts_on_new_lines() {
    let mut app = app(&["alpha/aria"]);
    set_game_blink(&mut app, false);
    update(
        &mut app,
        Msg::Client(game("alpha/aria", "\x1b[5mone\x1b[0m")),
    );
    set_game_blink(&mut app, true);
    update(&mut app, Msg::Client(game("alpha/aria", "\x1b[5mtwo")));
    let blink = ["one", "two"].map(|text| color_and_blink(&mut app, text).1);
    assert_eq!(blink, [false, true]);
}

#[test]
fn esc_dismisses_the_alert() {
    let mut app = two_worlds();
    an_error(&mut app);
    type_text(&mut app, "hi");
    assert_eq!(press(&mut app, key(KeyCode::Escape)), []);
    let (row, reversed) = top_of_main(&mut app);
    assert_eq!(
        (app.shows_an_alert(), reversed, app.input().as_str()),
        (false, false, "hi")
    );
    assert!(row == "Welcome, aria.", "{row}");
    assert!(has_line(&mut app, support::ERROR, "boom"));
}

#[test]
fn esc_with_no_alert() {
    let mut app = two_worlds();
    type_text(&mut app, "hi");
    let before = screen(&mut app);
    assert_eq!(press(&mut app, key(KeyCode::Escape)), []);
    assert_eq!((screen(&mut app), app.input()), (before, "hi".to_owned()));
}

/// The reversed row in the pane of `main` on an 80 by 24 screen, if one shows: the row of the
/// alert bar. A title row of the pane stays above it.
fn alert_row(app: &mut Client) -> Option<String> {
    let buffer = draw(app);
    let (left, right, top, bottom) = support::rect_of(app, "main");
    (top - 1..bottom)
        .find(|&y| buffer[(left - 1, y)].modifier.contains(Modifier::REVERSED))
        .map(|y| support::row_of(&buffer, y, left - 1..right))
}

#[test]
fn a_refused_line_of_a_world_that_lost_the_focus() {
    let mut app = laptop_with(sidebar_lines());
    type_text(&mut app, "hi");
    assert_ne!(press(&mut app, key(KeyCode::Enter)), [] as [Effect; 0]);
    run_command(&mut app, "/world-switch beta/bryn");
    let reply = refused(&released(&app, "alpha/aria", "hi"), "down");
    on_reply(&mut app, reply);
    let on_beta = alert_row(&mut app);
    run_command(&mut app, "/world-switch alpha/aria");
    assert_eq!(
        (on_beta, alert_row(&mut app)),
        (None, Some(support::warning("down")))
    );
    assert_eq!(block_rows(&mut app, "notices").last().unwrap(), "🔶 down");
}

#[test]
fn esc_keeps_the_alert_of_a_world_without_the_focus() {
    let mut app = laptop_with(sidebar_lines());
    type_text(&mut app, "hi");
    assert_ne!(press(&mut app, key(KeyCode::Enter)), [] as [Effect; 0]);
    run_command(&mut app, "/world-switch beta/bryn");
    let reply = refused(&released(&app, "alpha/aria", "hi"), "down");
    on_reply(&mut app, reply);
    press(&mut app, key(KeyCode::Escape));
    run_command(&mut app, "/world-switch alpha/aria");
    assert_eq!(alert_row(&mut app), Some(support::warning("down")));
}

#[test]
fn a_notice_of_no_world() {
    let mut app = starting();
    type_text(&mut app, "hi");
    assert_eq!(press(&mut app, key(KeyCode::Enter)), []);
    assert_eq!(
        update(&mut app, Msg::Listed(Ok(vec![world_of("alpha/aria")]))),
        []
    );
    let (row, reversed) = top_of_main(&mut app);
    assert!(
        reversed && row.starts_with(support::WARNING) && row.contains("no current world"),
        "{row}"
    );
}

#[test]
fn a_warning_of_another_world_keeps_an_error() {
    let mut app = two_worlds();
    an_error(&mut app);
    assert_eq!(support::refuse_a_line(&mut app, "beta/bryn", "down"), []);
    let on_alpha = alert_row(&mut app);
    run_command(&mut app, "/world-switch beta/bryn");
    assert_eq!(
        (on_alpha, alert_row(&mut app)),
        (
            Some(support::error("could not list the layouts: boom")),
            Some(support::warning("down"))
        )
    );
}

/// The list of the worlds changes to `names`.
fn list_as(app: &mut Client, names: &[&str]) {
    update(
        app,
        Msg::Listed(Ok(names.iter().map(|name| world_of(name)).collect())),
    );
}

/// A warning of no world at the clock time `at`: a line sent while the list holds no world. The
/// list then holds `alpha/aria`, which takes the focus.
fn a_warning_of_no_world(app: &mut Client, at: i64) {
    list_as(app, &[]);
    update(app, Msg::Clock(at));
    type_text(app, "hi");
    press(app, key(KeyCode::Enter));
    clear_input(app);
    list_as(app, &["alpha/aria"]);
}

/// A warning of the current world at the clock time `at`: an unknown command.
fn a_warning_of_the_world(app: &mut Client, at: i64) {
    update(app, Msg::Clock(at));
    run_command(app, "/nosuch");
    clear_input(app);
}

#[test]
fn a_newer_notice_of_no_world() {
    let mut app = starting();
    list_as(&mut app, &["alpha/aria"]);
    a_warning_of_the_world(&mut app, 0);
    a_warning_of_no_world(&mut app, 1000);
    assert!(alert_row(&mut app).is_some_and(|text| text.contains("no current world")));
}

#[test]
fn a_newer_notice_of_the_world() {
    let mut app = starting();
    a_warning_of_no_world(&mut app, 0);
    a_warning_of_the_world(&mut app, 1000);
    assert!(alert_row(&mut app).is_some_and(|text| text.contains("unknown command")));
}

#[test]
fn two_notices_at_the_same_time() {
    let mut app = starting();
    a_warning_of_no_world(&mut app, 0);
    a_warning_of_the_world(&mut app, 0);
    assert!(alert_row(&mut app).is_some_and(|text| text.contains("unknown command")));
}

/// An error of `alpha/aria` at the clock time 0, then a warning of no world at 1000.
fn an_error_under_a_warning() -> Client {
    let mut app = starting();
    list_as(&mut app, &["alpha/aria"]);
    an_error(&mut app);
    a_warning_of_no_world(&mut app, 1000);
    app
}

#[test]
fn an_older_error_shows_again() {
    let mut app = an_error_under_a_warning();
    tick(&mut app, 10_999);
    let before = alert_row(&mut app);
    tick(&mut app, 11_000);
    assert_eq!(
        (
            before.is_some_and(|text| text.contains("no current world")),
            alert_row(&mut app)
        ),
        (
            true,
            Some(support::error("could not list the layouts: boom"))
        )
    );
}

#[test]
fn esc_shows_the_older_notice() {
    let mut app = an_error_under_a_warning();
    press(&mut app, key(KeyCode::Escape));
    let first = alert_row(&mut app);
    press(&mut app, key(KeyCode::Escape));
    assert_eq!(
        (first, alert_row(&mut app)),
        (
            Some(support::error("could not list the layouts: boom")),
            None
        )
    );
}

/// The screen of `app` at 60 by 12, one row of text each. A row that starts in reverse, the
/// alert bar, has `▐` in front, and each other row has a space.
fn look(app: &mut Client) -> String {
    let mut terminal = Terminal::new(TestBackend::new(60, 12)).unwrap();
    terminal.draw(|frame| view(app, frame)).unwrap();
    let buffer = terminal.backend().buffer();
    (0..12)
        .map(|y| {
            let mark = if buffer[(0, y)].modifier.contains(Modifier::REVERSED) {
                '▐'
            } else {
                ' '
            };
            format!("{mark}{}", support::row_of(buffer, y, 0..60))
        })
        .collect::<Vec<_>>()
        .join("\n")
}

#[test]
fn the_look_of_a_warning_alert() {
    let mut app = two_worlds();
    run_command(&mut app, "/nosuch");
    insta::assert_snapshot!(look(&mut app));
}

#[test]
fn the_look_of_an_error_alert() {
    let mut app = two_worlds();
    an_error(&mut app);
    insta::assert_snapshot!(look(&mut app));
}

#[test]
fn the_look_of_a_statusline_notice() {
    let mut app = rewrite_app(&["alpha/aria"], &["world", "notice"]);
    run_command(&mut app, "/block-hide notices");
    insta::assert_snapshot!(look(&mut app));
}

#[test]
fn the_look_of_a_system_line() {
    let mut app = two_worlds();
    on_event(
        &mut app,
        ClientEvent::Event(Event {
            world: "alpha/aria".to_owned(),
            kind: EventKind::EVENT_KIND_CONNECTED.into(),
            source: Source::SOURCE_SYSTEM.into(),
            text: "connected".to_owned(),
            ..Default::default()
        }),
    );
    insta::assert_snapshot!(look(&mut app));
}

#[test]
fn a_failed_control_is_an_error_and_a_refused_one_a_warning() {
    let mut app = two_worlds();
    let control = |result| Msg::Control {
        world: "alpha/aria".to_owned(),
        result: Err(result),
    };
    assert_eq!(
        update(&mut app, control(ControlError::Failed("boom".to_owned()))),
        []
    );
    assert_eq!(
        update(
            &mut app,
            control(ControlError::Refused {
                refusal: Refusal::FailedPrecondition,
                reason: "no".to_owned(),
            })
        ),
        []
    );
    assert!(has_line(&mut app, support::ERROR, "alpha/aria: boom"));
    assert!(has_line(&mut app, support::WARNING, "alpha/aria: no"));
}

#[test]
fn a_send_with_no_reply_is_a_warning() {
    let mut app = two_worlds();
    type_text(&mut app, "hi");
    assert_ne!(press(&mut app, key(KeyCode::Enter)), [] as [Effect; 0]);
    let reply = Reply {
        send: released(&app, "alpha/aria", "hi").id(),
        answer: SendAnswer::Refused(ClientError::NoAnswer {
            limit: Duration::from_secs(30),
        }),
    };
    on_reply(&mut app, reply);
    let reason = "the server gave no answer in 30 s, so the game can have the line or not";
    assert!(has_line(&mut app, support::WARNING, reason));
}

// The modal over the panes: its place, its size, its frame, its scroll and the backdrop.

/// Draws `app` on a screen of `width` by `height`.
fn draw_at(app: &mut Client, width: u16, height: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| view(app, frame)).unwrap();
    terminal.backend().buffer().clone()
}

/// Draws `app` at `width` by `height`, presses F1, and draws it again.
fn help_on(app: &mut Client, width: u16, height: u16) -> Buffer {
    draw_at(app, width, height);
    assert_eq!(press(app, key(KeyCode::Function(1))), []);
    assert!(app.modal().is_some(), "F1 opens the help");
    draw_at(app, width, height)
}

#[test]
fn the_help_lists_the_keys_of_arrange_mode() {
    let mut app = two_worlds();
    help_on(&mut app, 120, 30);
    let texts = app.modal().unwrap().view().expect("the entry view").texts();
    let row = texts
        .iter()
        .find(|text| text.starts_with("arrange-save "))
        .cloned()
        .unwrap_or_default();
    assert!(row.contains("ctrl+s"), "{row}");
}

/// The box of the frame of the open modal on `buffer`.
fn modal_area(app: &Client, buffer: &Buffer) -> ratatui::layout::Rect {
    app.modal().expect("a modal").area(buffer.area)
}

/// Whether the cell `x`, `y` is outside `area`.
fn outside(area: ratatui::layout::Rect, x: u16, y: u16) -> bool {
    !area.contains(ratatui::layout::Position { x, y })
}

#[test]
fn the_panes_keep_their_place() {
    let mut app = app(&["alpha/aria"]);
    on_event(&mut app, game("alpha/aria", "hello"));
    let before_rects: Vec<_> = mu_tui::solved(&app, 80, 24)
        .panes
        .iter()
        .map(|pane| pane.area)
        .collect();
    let before = draw(&mut app);
    let after = help_on(&mut app, 80, 24);
    let after_rects: Vec<_> = mu_tui::solved(&app, 80, 24)
        .panes
        .iter()
        .map(|pane| pane.area)
        .collect();
    let area = modal_area(&app, &after);
    let moved: Vec<(u16, u16)> = (0..24)
        .flat_map(|y| (0..80).map(move |x| (x, y)))
        .filter(|&(x, y)| outside(area, x, y) && before[(x, y)] != after[(x, y)])
        .collect();
    assert!(
        before_rects == after_rects && moved.is_empty() && !area.is_empty(),
        "{moved:?}"
    );
}

#[test]
fn a_modal_in_the_center() {
    let mut app = two_worlds();
    let buffer = help_on(&mut app, 120, 40);
    let area = modal_area(&app, &buffer);
    let (left, right) = (area.x, 120 - area.right());
    let (above, below) = (area.y, 40 - area.bottom());
    assert!(
        left.abs_diff(right) <= 1 && above.abs_diff(below) <= 1,
        "{area:?}"
    );
}

#[test]
fn a_screen_too_small_for_the_help() {
    let mut app = two_worlds();
    let buffer = help_on(&mut app, 40, 12);
    // Column 3 and row 2 from 1 are the cell (2, 1), and column 38 and row 11 the cell (37, 10).
    assert_eq!(
        (buffer[(2, 1)].symbol(), buffer[(37, 10)].symbol()),
        ("╭", "╯")
    );
}

#[test]
fn the_size_follows_a_resize() {
    let mut app = two_worlds();
    help_on(&mut app, 80, 24);
    let buffer = draw_at(&mut app, 50, 14);
    let corner = (0..14)
        .flat_map(|y| (0..50).map(move |x| (x, y)))
        .find(|&(x, y)| buffer[(x, y)].symbol() == "╯");
    assert!(
        // The corner is in a column at least 2 before the right edge, and a row at least 1 above
        // the bottom edge.
        corner.is_some_and(|(x, y)| x < 50 - 2 && y < 14 - 1),
        "{corner:?}"
    );
}

#[test]
fn a_resize_after_the_end() {
    let mut app = two_worlds();
    help_on(&mut app, 80, 24);
    assert_eq!(press(&mut app, key(KeyCode::End)), []);
    let buffer = draw_at(&mut app, 200, 150);
    let area = modal_area(&app, &buffer);
    // The last row of the list is above the rule and the two rows of the detail.
    let last = support::row_of(&buffer, area.bottom() - 5, area.x + 2..area.right() - 2);
    let first = support::row_of(&buffer, area.y + 2, area.x + 2..area.right() - 2);
    let texts = app.modal().unwrap().view().expect("the entry view").texts();
    assert!(
        app.modal().unwrap().offset() == 0
            && first.starts_with(texts[0].as_str())
            && last.starts_with(texts[texts.len() - 1].as_str()),
        "{first} / {last}"
    );
}

#[test]
fn the_frame_of_the_help() {
    let mut app = two_worlds();
    let buffer = help_on(&mut app, 80, 24);
    let area = modal_area(&app, &buffer);
    let top = support::row_of(&buffer, area.y, area.x..area.right());
    let at = u16::try_from(top.chars().position(|c| c == 'H').unwrap()).unwrap();
    let title = buffer[(area.x + at, area.y)].clone();
    // The tab in focus has `#61afef` and bold in the built-in theme, so its cell shows how the
    // terminal of the test draws that color.
    let tab = buffer[(1, 0)].clone();
    let backgrounds = (area.y..area.bottom())
        .flat_map(|y| (area.x..area.right()).map(move |x| (x, y)))
        .filter(|&(x, y)| buffer[(x, y)].bg != Color::Reset)
        .count();
    assert!(
        buffer[(area.x, area.y)].symbol() == "╭"
            && top.contains("Help")
            && title.fg == tab.fg
            && title.modifier.contains(Modifier::BOLD)
            && backgrounds == 0,
        "{top} {title:?} {tab:?}"
    );
}

#[test]
fn the_built_in_backdrop_changes_no_cell() {
    let mut app = app(&["alpha/aria"]);
    on_event(&mut app, game("alpha/aria", "\u{1b}[31mred line"));
    let before = draw(&mut app);
    let y = (0..24)
        .find(|&y| support::row_of(&before, y, 1..80).starts_with("red line"))
        .expect("the red line");
    let after = help_on(&mut app, 80, 24);
    let area = modal_area(&app, &after);
    let cells: Vec<&Cell> = (1..9)
        .filter(|&x| outside(area, x, y))
        .map(|x| &after[(x, y)])
        .collect();
    assert!(
        !cells.is_empty()
            && cells
                .iter()
                .all(|cell| cell.fg == Color::Red && !cell.modifier.contains(Modifier::DIM)),
        "{cells:?}"
    );
}

#[test]
fn a_backdrop_that_dims() {
    let mut app = two_worlds();
    let mut config = config_with(&["output", "editor below main"], &[], "{world}", &[], &[]);
    config
        .theme
        .insert("modal-backdrop.dim".to_owned(), "true".to_owned());
    app.apply_config(config);
    // The emoji of a system line ends in the first column of the help.
    for _ in 0..4 {
        on_event(
            &mut app,
            event("alpha/aria", Source::SOURCE_SYSTEM, "a system line"),
        );
    }
    let buffer = help_on(&mut app, 80, 24);
    let area = modal_area(&app, &buffer);
    let plain = (0..24)
        .flat_map(|y| (0..80).map(move |x| (x, y)))
        .filter(|&(x, y)| outside(area, x, y) && !buffer[(x, y)].modifier.contains(Modifier::DIM))
        .count();
    assert_eq!(press(&mut app, key(KeyCode::Escape)), []);
    let closed = draw(&mut app);
    let dim = closed
        .content
        .iter()
        .filter(|cell| cell.modifier.contains(Modifier::DIM))
        .count();
    assert_eq!((plain, dim), (0, 0));
}

/// The cell left of the first text row of the help, for a game line that puts `grapheme` there
/// on a terminal that draws it `width` cells wide.
fn left_of_the_help(grapheme: &str, width: u16) -> (String, String) {
    let mut app = two_worlds();
    let outcome = mu_tui::probe::Outcome {
        complete: true,
        measured: true,
        profile: mu_tui::width::Profile::learn(&[(grapheme, width)]),
        ..Default::default()
    };
    assert_eq!(update(&mut app, Msg::Probe(outcome)), []);
    let buffer = help_on(&mut app, 80, 24);
    let area = modal_area(&app, &buffer);
    assert_eq!(press(&mut app, key(KeyCode::Escape)), []);
    // The status column is the first cell of the row.
    let line = format!("{}{grapheme}", "a".repeat(usize::from(area.x) - 2));
    for _ in 0..24 {
        on_event(&mut app, game("alpha/aria", &line));
    }
    let x = area.x - 1;
    let y = area.y + 1;
    assert_eq!(draw(&mut app)[(x, y)].symbol(), grapheme);
    let buffer = help_on(&mut app, 80, 24);
    (
        buffer[(x, y)].symbol().to_owned(),
        buffer[(area.x, y)].symbol().to_owned(),
    )
}

#[test]
fn a_flag_of_one_cell_stays_next_to_a_modal() {
    assert_eq!(left_of_the_help("🇺🇸", 1), ("🇺🇸".to_owned(), "│".to_owned()));
}

#[test]
fn a_sign_of_two_cells_does_not_cover_the_frame_of_a_modal() {
    assert_eq!(left_of_the_help("①", 2), (" ".to_owned(), "│".to_owned()));
}

#[test]
fn a_move_over_a_rule() {
    // A narrow sidebar puts its rule to the right of the help on a wide screen.
    let mut app = laptop_with(&[
        "output",
        "tabs above main",
        "editor below main",
        "output as notices right of main, 10%",
        "[outputs.main]",
        r#"show = ["main"]"#,
    ]);
    let buffer = help_on(&mut app, 200, 24);
    let area = modal_area(&app, &buffer);
    let (x, y) = (2..22)
        .flat_map(|y| (0..200).map(move |x| (x, y)))
        .find(|&(x, y)| outside(area, x, y) && buffer[(x, y)].symbol() == "│")
        .expect("a rule outside the modal");
    let before = buffer[(x, y)].clone();
    mouse(&mut app, MouseEventKind::Moved, x, y);
    let after = draw_at(&mut app, 200, 24)[(x, y)].clone();
    assert!(
        before == after && !after.modifier.contains(Modifier::BOLD),
        "{after:?}"
    );
}

proptest! {
    #[test]
    fn the_frame_stays_inside_the_margin(
        width in 1u16..=300,
        height in 1u16..=100,
        palette in any::<bool>(),
        filter in "[a-z ]{0,8}",
    ) {
        let layout = if palette {
            mu_tui::entry_view::Layout::Palette
        } else {
            mu_tui::entry_view::Layout::Help
        };
        let mut view = mu_tui::entry_view::EntryView::new(
            layout,
            &mu_tui::Keymap::default(),
            &mu_tui::Keymap::modal(),
            &mu_tui::Keymap::arrange(),
        );
        let full = mu_tui::modal::Modal::new(view.clone());
        view.type_text(&filter);
        let modal = mu_tui::modal::Modal::new(view);
        let screen = ratatui::layout::Rect::new(0, 0, width, height);
        let area = modal.area(screen);
        prop_assert_eq!(area, full.area(screen));
        prop_assert!(area.width <= width.saturating_sub(4) && area.height <= height.saturating_sub(2));
        if !area.is_empty() {
            prop_assert!(area.x >= 2 && area.right() <= width - 2, "{:?}", area);
            prop_assert!(area.y >= 1 && area.bottom() < height, "{:?}", area);
        }
        let rows = modal.rows_in_view(screen);
        prop_assert!(rows >= 1 && rows <= usize::from(height.max(1)));
    }
}

#[test]
fn a_filter_does_not_shrink_the_view() {
    let mut app = two_worlds();
    draw_at(&mut app, 120, 40);
    assert_eq!(
        press(
            &mut app,
            KeyEvent::new(
                KeyCode::Char('p'),
                Modifiers::CONTROL.union(Modifiers::SHIFT)
            )
        ),
        []
    );
    let buffer = draw_at(&mut app, 120, 40);
    let before = modal_area(&app, &buffer);
    type_text(&mut app, "client-quit");
    let buffer = draw_at(&mut app, 120, 40);
    let after = modal_area(&app, &buffer);
    assert_eq!(before, after);
}

fn ctrl_shift_p() -> KeyEvent {
    KeyEvent::new(
        KeyCode::Char('p'),
        Modifiers::CONTROL.union(Modifiers::SHIFT),
    )
}

/// Draws `app` at `width` by `height`, presses Ctrl+Shift+P, types `filter`, and draws it again.
fn palette_on(app: &mut Client, width: u16, height: u16, filter: &str) -> Buffer {
    draw_at(app, width, height);
    assert_eq!(press(app, ctrl_shift_p()), []);
    type_text(app, filter);
    draw_at(app, width, height)
}

/// The row and the text of the first row inside the modal that starts with `start`.
fn modal_row(app: &Client, buffer: &Buffer, start: &str) -> (u16, String) {
    let area = modal_area(app, buffer);
    (area.y + 1..area.bottom() - 1)
        .map(|y| (y, support::row_of(buffer, y, area.x + 2..area.right() - 2)))
        .find(|(_, text)| text.starts_with(start))
        .unwrap_or_else(|| panic!("no row starts with {start}"))
}

/// The cells under `text` in the row `y` of the modal, one for each character, so for text of
/// one-cell characters only.
fn modal_cells(app: &Client, buffer: &Buffer, y: u16, text: &str) -> Vec<Cell> {
    let area = modal_area(app, buffer);
    let row = support::row_of(buffer, y, area.x + 2..area.right() - 2);
    let at = row[..row.find(text).expect("the text")].chars().count();
    let at = u16::try_from(at).unwrap();
    let len = u16::try_from(text.chars().count()).unwrap();
    (0..len)
        .map(|place| buffer[(area.x + 2 + at + place, y)].clone())
        .collect()
}

#[test]
fn the_columns_line_up() {
    let mut app = two_worlds();
    let buffer = palette_on(&mut app, 160, 60, "");
    let column = |name: &str| {
        let entry = mu_tui::ENTRIES
            .iter()
            .find(|entry| entry.name == name)
            .unwrap();
        modal_row(&app, &buffer, &format!("{name} "))
            .1
            .find(entry.description)
    };
    let (send, connect) = (column("editor-send"), column("world-connect"));
    assert!(send.is_some() && send == connect, "{send:?} {connect:?}");
}

#[test]
fn the_matched_characters() {
    let mut app = two_worlds();
    let buffer = palette_on(&mut app, 80, 24, "client-quit");
    let (y, _) = modal_row(&app, &buffer, "client-quit");
    let cells = modal_cells(&app, &buffer, y, "client-quit");
    assert!(
        cells.len() == 11
            && cells.iter().all(|cell| {
                cell.fg == xterm(0x61, 0xaf, 0xef) && cell.modifier.contains(Modifier::BOLD)
            }),
        "{cells:?}"
    );
}

#[test]
fn the_selected_row() {
    let mut app = two_worlds();
    let buffer = palette_on(&mut app, 80, 24, "");
    let area = modal_area(&app, &buffer);
    let columns = area.x + 2..area.right() - 2;
    let reversed = |x: u16, y: u16| buffer[(x, y)].modifier.contains(Modifier::REVERSED);
    let first = columns.clone().all(|x| reversed(x, area.y + 2));
    let second = columns.clone().any(|x| reversed(x, area.y + 3));
    let row = support::row_of(&buffer, area.y + 2, columns.clone());
    let next = support::row_of(&buffer, area.y + 3, columns);
    assert!(
        first
            && !second
            && row.starts_with("editor-send ")
            && next.starts_with("editor-send-lines "),
        "{row} / {next}"
    );
}

#[test]
fn a_heading_and_a_key() {
    let mut app = two_worlds();
    let buffer = help_on(&mut app, 120, 200);
    let (heading, _) = modal_row(&app, &buffer, "── Editor");
    let heading = modal_cells(&app, &buffer, heading, "Editor");
    let (next, _) = modal_row(&app, &buffer, "world-next ");
    let keys = modal_cells(&app, &buffer, next, "alt+right");
    let area = modal_area(&app, &buffer);
    let hint = modal_cells(&app, &buffer, area.y + 1, "type to filter");
    assert!(
        heading.iter().all(
            |cell| cell.fg == xterm(0xc6, 0x78, 0xdd) && cell.modifier.contains(Modifier::BOLD)
        ) && keys.iter().all(|cell| cell.fg == xterm(0xe5, 0xc0, 0x7b))
            && hint.iter().all(|cell| cell.fg == xterm(0x5c, 0x63, 0x70)),
        "{heading:?} {keys:?} {hint:?}"
    );
}

#[test]
fn a_heading_is_a_rule_with_the_name_of_its_group() {
    let mut app = two_worlds();
    let buffer = help_on(&mut app, 120, 200);
    let (y, row) = modal_row(&app, &buffer, "── History ─");
    let name = modal_cells(&app, &buffer, y, "History");
    let area = modal_area(&app, &buffer);
    let lines: Vec<Cell> = (area.x + 2..area.right() - 2)
        .map(|x| buffer[(x, y)].clone())
        .filter(|cell| cell.symbol() == "─")
        .collect();
    let above = support::row_of(&buffer, y - 1, area.x + 2..area.right() - 2);
    assert!(
        buffer[(area.right() - 3, y)].symbol() == "─"
            && name.iter().all(|cell| {
                cell.fg == xterm(0xc6, 0x78, 0xdd) && cell.modifier.contains(Modifier::BOLD)
            })
            && lines.len() > 3
            && lines.iter().all(|cell| cell.fg == xterm(0x61, 0xaf, 0xef))
            && above.trim().is_empty(),
        "{row} / {above}"
    );
}

#[test]
fn a_filter_has_no_rule() {
    let mut app = two_worlds();
    help_on(&mut app, 120, 40);
    type_text(&mut app, "conn");
    let buffer = draw_at(&mut app, 120, 40);
    let area = modal_area(&app, &buffer);
    let rows: Vec<String> = (area.y + 2..area.bottom() - 1)
        .map(|y| support::row_of(&buffer, y, area.x + 2..area.right() - 2))
        .collect();
    assert!(!rows.iter().any(|row| row.contains("── ")), "{rows:?}");
}

proptest! {
    #[test]
    fn the_rule_fills_the_list(width in 0usize..=300) {
        let view = mu_tui::entry_view::EntryView::new(
            mu_tui::entry_view::Layout::Help,
            &mu_tui::Keymap::default(),
            &mu_tui::Keymap::modal(),
            &mu_tui::Keymap::arrange(),
        );
        let styles = mu_tui::entry_view::Styles::default();
        for row in view.rows() {
            if let mu_tui::entry_view::Row::Heading(group) = row {
                let start = 3 + group.heading().len() + 1;
                prop_assert_eq!(view.line(row, &styles, width).width(), width.max(start));
            }
        }
    }
}

/// Whether `cells` is not empty and each cell has the color `fg` and is bold exactly when `bold`.
fn all_in(cells: &[Cell], fg: Color, bold: bool) -> bool {
    !cells.is_empty()
        && cells
            .iter()
            .all(|cell| cell.fg == fg && cell.modifier.contains(Modifier::BOLD) == bold)
}

#[test]
fn the_columns_of_the_help_have_their_styles() {
    let mut app = two_worlds();
    let buffer = help_on(&mut app, 160, 100);
    let (y, row) = modal_row(&app, &buffer, "world-connect ");
    let name = modal_cells(&app, &buffer, y, "world-connect");
    let argument = modal_cells(&app, &buffer, y, "[world]");
    let description = modal_cells(&app, &buffer, y, "connect a world");
    assert!(
        all_in(&name, xterm(0xab, 0xb2, 0xbf), true)
            && all_in(&argument, xterm(0x5c, 0x63, 0x70), false)
            && all_in(&description, xterm(0x7f, 0x84, 0x8e), false),
        "{row}"
    );
}

#[test]
fn a_key_with_an_argument() {
    let mut app = two_worlds();
    support::bind_keys(
        &mut app,
        &[(
            mu_config::KeyContext::Panes,
            &[("f8", "world-switch beta/bryn")],
        )],
    );
    let buffer = help_on(&mut app, 200, 200);
    let (_, row) = modal_row(&app, &buffer, "world-switch ");
    assert!(row.contains("f8 (beta/bryn)"), "{row}");
}

#[test]
fn a_wheel_step_with_an_argument_in_the_help() {
    let mut app = two_worlds();
    support::bind_keys(
        &mut app,
        &[(
            mu_config::KeyContext::Panes,
            &[("wheel-down", "world-connect a/b")],
        )],
    );
    let buffer = help_on(&mut app, 200, 200);
    let (_, row) = modal_row(&app, &buffer, "world-connect ");
    assert!(row.contains("wheel-down (a/b)"), "{row}");
}

#[test]
fn a_keys_text_wider_than_the_column() {
    let mut app = two_worlds();
    let keys: Vec<(String, &str)> = (2..=11).map(|n| (format!("f{n}"), "world-next")).collect();
    let keys: Vec<(&str, &str)> = keys.iter().map(|(key, entry)| (&**key, *entry)).collect();
    support::bind_keys(&mut app, &[(mu_config::KeyContext::Panes, &keys)]);
    let buffer = help_on(&mut app, 120, 200);
    let (_, next) = modal_row(&app, &buffer, "world-next ");
    let (_, connect) = modal_row(&app, &buffer, "world-connect ");
    assert!(
        next.contains("…  switch to the next world") && connect.contains("connect a world"),
        "{next}\n{connect}"
    );
}

#[test]
fn the_default_keys_of_a_place() {
    let mut app = two_worlds();
    let buffer = help_on(&mut app, 200, 200);
    let (_, row) = modal_row(&app, &buffer, "world-switch ");
    assert!(
        row.contains("ctrl+g w 1 (1), ctrl+g w 2 (2)") && !help_has(&app, "world-switch-1"),
        "{row}"
    );
}

#[test]
fn a_description_shows_beside_the_nine_keys_of_a_place() {
    let mut app = two_worlds();
    let buffer = help_on(&mut app, 120, 200);
    let (_, row) = modal_row(&app, &buffer, "world-connect ");
    assert!(row.contains("connect a world"), "{row}");
}

#[test]
fn a_long_keys_text_is_cut() {
    let mut app = two_worlds();
    let buffer = help_on(&mut app, 200, 200);
    let (_, row) = modal_row(&app, &buffer, "world-switch ");
    assert!(
        row.contains("ctrl+g w 1 (1), ctrl+g w 2 (2),…") && !row.contains("ctrl+g w 9 (9)"),
        "{row}"
    );
}

#[test]
fn the_detail_area_holds_each_key() {
    let mut app = two_worlds();
    help_on(&mut app, 200, 60);
    type_text(&mut app, "world-switch");
    let buffer = draw_at(&mut app, 200, 60);
    let detail = detail_of(&app, &buffer);
    assert!(detail.contains("ctrl+g w 9 (9)"), "{detail}");
}

#[test]
fn the_columns_of_the_palette_have_their_styles() {
    let mut app = two_worlds();
    let buffer = palette_on(&mut app, 120, 40, "");
    let (y, row) = modal_row(&app, &buffer, "editor-send-lines ");
    let name = modal_cells(&app, &buffer, y, "editor-send-lines");
    let description = modal_cells(&app, &buffer, y, "send each line");
    assert!(
        all_in(&name, xterm(0xab, 0xb2, 0xbf), true)
            && !name
                .iter()
                .any(|cell| cell.modifier.contains(Modifier::REVERSED))
            && all_in(&description, xterm(0x7f, 0x84, 0x8e), false),
        "{row}"
    );
}

#[test]
fn the_description_of_the_detail_has_its_style() {
    let mut app = two_worlds();
    let buffer = palette_on(&mut app, 80, 24, "client-quit");
    let area = modal_area(&app, &buffer);
    let y = (area.bottom() - 3..area.bottom() - 1)
        .find(|&y| {
            support::row_of(&buffer, y, area.x + 2..area.right() - 2).contains("leave the client")
        })
        .expect("the description in the detail");
    let cells = modal_cells(&app, &buffer, y, "leave the client");
    assert!(all_in(&cells, xterm(0x7f, 0x84, 0x8e), false), "{cells:?}");
}

#[test]
fn a_value_has_the_style_of_a_name() {
    let mut app = two_worlds();
    palette_on(&mut app, 120, 40, "world-connect");
    assert_eq!(press(&mut app, key(KeyCode::Enter)), []);
    let buffer = draw_at(&mut app, 120, 40);
    let (y, row) = modal_row(&app, &buffer, "alpha/aria");
    let cells = modal_cells(&app, &buffer, y, "alpha/aria");
    assert!(all_in(&cells, xterm(0xab, 0xb2, 0xbf), true), "{row}");
}

#[test]
fn a_match_on_a_name() {
    let mut app = two_worlds();
    let buffer = palette_on(&mut app, 80, 24, "editor-undo");
    let (y, row) = modal_row(&app, &buffer, "editor-undo ");
    let cells = modal_cells(&app, &buffer, y, "editor-undo");
    assert!(all_in(&cells, xterm(0x61, 0xaf, 0xef), true), "{row}");
}

#[test]
fn a_layer_sets_the_argument_part() {
    let mut app = two_worlds();
    let mut config = config_with(
        support::sidebar_lines(),
        &[],
        "{world}",
        &["world", "state"],
        &[],
    );
    config
        .theme
        .insert("modal-argument.fg".to_owned(), "\"green\"".to_owned());
    app.apply_config(config);
    let buffer = help_on(&mut app, 160, 100);
    let (y, row) = modal_row(&app, &buffer, "world-connect ");
    let argument = modal_cells(&app, &buffer, y, "[world]");
    let area = modal_area(&app, &buffer);
    let hint = modal_cells(&app, &buffer, area.y + 1, "type to filter");
    assert!(
        all_in(&argument, Color::Green, false) && all_in(&hint, xterm(0x5c, 0x63, 0x70), false),
        "{row}"
    );
}

/// Opens the help of `app` at `width` by `height`, types `filter`, presses Enter, and draws it.
fn page_on(app: &mut Client, width: u16, height: u16, filter: &str) -> Buffer {
    help_on(app, width, height);
    type_text(app, filter);
    assert_eq!(press(app, key(KeyCode::Enter)), []);
    draw_at(app, width, height)
}

/// The rows inside the frame of the modal, inside the padding.
fn page_rows(app: &Client, buffer: &Buffer) -> Vec<String> {
    let area = modal_area(app, buffer);
    (area.y + 1..area.bottom() - 1)
        .map(|y| support::row_of(buffer, y, area.x + 2..area.right() - 2))
        .collect()
}

/// The words of `rows`, joined by one space.
fn words_of(rows: &[String]) -> String {
    rows.iter()
        .flat_map(|row| row.split_whitespace())
        .collect::<Vec<_>>()
        .join(" ")
}

/// The description of the entry `name`.
fn description_of(name: &str) -> &'static str {
    mu_tui::ENTRIES
        .iter()
        .find(|entry| entry.name == name)
        .expect("the entry")
        .description
}

#[test]
fn the_page_of_an_entry_with_keys() {
    let mut app = two_worlds();
    let buffer = page_on(&mut app, 120, 40, "client-quit");
    let rows = page_rows(&app, &buffer);
    let row = |label: &str| rows.iter().find(|row| row.starts_with(label)).cloned();
    assert!(
        app.modal().unwrap().title() == "client-quit"
            && row("group").is_some_and(|row| row.contains("Client"))
            && row("keys").is_some_and(|row| row.contains("ctrl+c"))
            && words_of(&rows).contains(description_of("client-quit")),
        "{rows:#?}"
    );
}

#[test]
fn the_page_of_an_entry_with_an_argument_and_no_key() {
    let mut app = two_worlds();
    let buffer = page_on(&mut app, 120, 40, "players-refresh");
    let rows = page_rows(&app, &buffer);
    assert!(
        rows[0].starts_with("players-refresh [world]")
            && rows
                .iter()
                .any(|row| row.starts_with("keys") && row.contains("no key")),
        "{rows:#?}"
    );
}

#[test]
fn the_parts_of_the_page_have_their_styles() {
    let mut app = two_worlds();
    let buffer = page_on(&mut app, 120, 40, "client-quit");
    let area = modal_area(&app, &buffer);
    let name = modal_cells(&app, &buffer, area.y + 1, "client-quit");
    let (keys, _) = modal_row(&app, &buffer, "keys");
    let keys = modal_cells(&app, &buffer, keys, "ctrl+c");
    let (text, _) = modal_row(&app, &buffer, "leave the client");
    let text = modal_cells(&app, &buffer, text, "leave the client");
    assert!(
        all_in(&name, xterm(0xab, 0xb2, 0xbf), true)
            && all_in(&keys, xterm(0xe5, 0xc0, 0x7b), false)
            && all_in(&text, xterm(0x7f, 0x84, 0x8e), false),
        "{name:?} {keys:?} {text:?}"
    );
}

#[test]
fn a_description_longer_than_the_detail_area() {
    let mut app = two_worlds();
    help_on(&mut app, 40, 40);
    type_text(&mut app, "plan-insert");
    let buffer = draw_at(&mut app, 40, 40);
    let detail = detail_of(&app, &buffer);
    let description = description_of("plan-insert");
    assert!(!detail.contains(description), "{detail}");
    assert_eq!(press(&mut app, key(KeyCode::Enter)), []);
    let buffer = draw_at(&mut app, 40, 40);
    let rows = page_rows(&app, &buffer);
    assert!(words_of(&rows).contains(description), "{rows:#?}");
}

#[test]
fn the_labels_of_the_page() {
    let mut app = two_worlds();
    let buffer = page_on(&mut app, 120, 40, "client-quit");
    let (group, group_row) = modal_row(&app, &buffer, "group");
    let (keys, keys_row) = modal_row(&app, &buffer, "keys");
    let label = modal_cells(&app, &buffer, group, "group")
        .into_iter()
        .chain(modal_cells(&app, &buffer, keys, "keys"))
        .collect::<Vec<_>>();
    assert!(
        group_row.find("Client") == keys_row.find("ctrl+c")
            && all_in(&label, xterm(0x5c, 0x63, 0x70), false),
        "{group_row} / {keys_row}"
    );
}

#[test]
fn the_hint_of_the_page() {
    let mut app = two_worlds();
    let buffer = page_on(&mut app, 120, 40, "");
    let area = modal_area(&app, &buffer);
    let last = support::row_of(&buffer, area.bottom() - 2, area.x + 2..area.right() - 2);
    assert!(last.contains("esc · back"), "{last}");
}

#[test]
fn the_page_does_not_shrink_the_view() {
    let mut app = two_worlds();
    let buffer = help_on(&mut app, 120, 40);
    let before = modal_area(&app, &buffer);
    assert_eq!(press(&mut app, key(KeyCode::Enter)), []);
    let buffer = draw_at(&mut app, 120, 40);
    assert_eq!(modal_area(&app, &buffer), before);
}

#[test]
fn the_look_of_the_page() {
    let mut app = two_worlds();
    let buffer = page_on(&mut app, 80, 24, "world-connect");
    insta::assert_snapshot!(text_rows(&buffer).join("\n"));
}

/// The two text rows of the detail area, joined by a space.
fn detail_of(app: &Client, buffer: &Buffer) -> String {
    let area = modal_area(app, buffer);
    (area.bottom() - 3..area.bottom() - 1)
        .map(|y| support::row_of(buffer, y, area.x + 2..area.right() - 2))
        .collect::<Vec<_>>()
        .join(" ")
        .trim_end()
        .to_owned()
}

#[test]
fn the_palette_has_no_keys_column() {
    let mut app = two_worlds();
    let buffer = palette_on(&mut app, 120, 40, "");
    let (_, send) = modal_row(&app, &buffer, "editor-send ");
    assert!(!send.contains("enter"), "{send}");
}

#[test]
fn the_detail_of_the_selected_entry() {
    let mut app = two_worlds();
    let buffer = palette_on(&mut app, 80, 24, "client-quit");
    let area = modal_area(&app, &buffer);
    let rule = support::row_of(&buffer, area.bottom() - 4, area.x + 2..area.right() - 2);
    let detail = detail_of(&app, &buffer);
    let keys = modal_cells(&app, &buffer, area.bottom() - 3, "ctrl+c");
    assert!(
        rule.chars().all(|c| c == '─')
            && detail.starts_with("ctrl+c, ctrl+d · leave the client")
            && detail.ends_with("the lines not sent yet")
            && keys.iter().all(|cell| cell.fg == xterm(0xe5, 0xc0, 0x7b)),
        "{rule} / {detail}"
    );
}

#[test]
fn an_entry_with_no_key() {
    let mut app = two_worlds();
    let buffer = palette_on(&mut app, 80, 24, "layout-use");
    assert!(
        detail_of(&app, &buffer).starts_with("no key · set the layout of this device"),
        "{}",
        detail_of(&app, &buffer)
    );
}

#[test]
fn the_detail_in_the_argument_step() {
    let mut app = two_worlds();
    palette_on(&mut app, 80, 24, "layout-use-world");
    assert_eq!(press(&mut app, key(KeyCode::Enter)), []);
    let buffer = draw_at(&mut app, 80, 24);
    let detail = detail_of(&app, &buffer);
    assert!(
        app.modal().unwrap().title() == "layout-use-world"
            && detail.starts_with("no key · set the layout of the current world"),
        "{detail}"
    );
}

#[test]
fn no_detail_in_a_small_box() {
    let mut app = two_worlds();
    let buffer = help_on(&mut app, 40, 9);
    let area = modal_area(&app, &buffer);
    let rule = (area.y + 1..area.bottom() - 1).any(|y| {
        let row = support::row_of(&buffer, y, area.x + 2..area.right() - 2);
        !row.is_empty() && row.chars().all(|c| c == '─')
    });
    assert!(!rule && area.height == 7, "{area:?}");
}

#[test]
fn the_cursor_ends_the_filter() {
    let mut app = two_worlds();
    palette_on(&mut app, 80, 24, "foc");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| view(&mut app, frame)).unwrap();
    let area = modal_area(&app, terminal.backend().buffer());
    let cursor = terminal.backend_mut().get_cursor_position().unwrap();
    assert_eq!((cursor.x, cursor.y), (area.x + 2 + 5, area.y + 1));
}

/// The rows of `app` with the help open on a screen of `width` by `height`.
fn help_look(width: u16, height: u16) -> String {
    let mut app = two_worlds();
    let buffer = help_on(&mut app, width, height);
    text_rows(&buffer).join("\n")
}

#[test]
fn the_look_of_the_help_modal() {
    insta::assert_snapshot!(help_look(80, 24));
}

#[test]
fn the_look_of_a_small_help_modal() {
    insta::assert_snapshot!(help_look(40, 12));
}

#[test]
fn the_look_of_the_palette() {
    let mut app = two_worlds();
    let buffer = palette_on(&mut app, 80, 24, "lay");
    insta::assert_snapshot!(text_rows(&buffer).join("\n"));
}

/// The first row of the list of commands on `buffer`, below the row of the filter.
fn first_palette_row(app: &Client, buffer: &Buffer) -> String {
    let area = modal_area(app, buffer);
    support::row_of(buffer, area.y + 2, area.x + 2..area.right() - 2)
}

#[test]
fn two_words_of_a_name() {
    let mut app = two_worlds();
    let buffer = palette_on(&mut app, 80, 24, "wor nex");
    let row = first_palette_row(&app, &buffer);
    assert!(row.starts_with("world-next "), "{row}");
}

#[test]
fn no_loose_match_in_the_list_of_commands() {
    let mut app = two_worlds();
    let buffer = palette_on(&mut app, 80, 24, "wdcnt");
    assert_eq!(first_palette_row(&app, &buffer).trim_end(), "no match");
}

#[test]
fn a_name_that_starts_with_the_filter() {
    // The registry has `history-search` before `search-open`, so only the rank puts
    // `search-open` first.
    let mut app = two_worlds();
    let buffer = palette_on(&mut app, 80, 24, "sear");
    let (search, _) = modal_row(&app, &buffer, "search-open ");
    let (history, _) = modal_row(&app, &buffer, "history-search ");
    assert!(search < history, "{search} {history}");
}

// The registry lists `layout-use` before `layout-use-world`, so this test shows the rows of the
// palette and not the rank. `an_equal_name_before_a_longer_name` in `entry_view.rs` holds the rank.
#[test]
fn an_equal_name() {
    let mut app = two_worlds();
    let buffer = palette_on(&mut app, 80, 24, "layout-use");
    let row = first_palette_row(&app, &buffer);
    let (next, _) = modal_row(&app, &buffer, "layout-use-world ");
    assert!(
        row.starts_with("layout-use ") && next > modal_area(&app, &buffer).y + 2,
        "{row} {next}"
    );
}

// Completion of a command: Tab, Shift+Tab, the ghost text and the argument hint.

/// Types `text` and returns the generation of the last pause that a key asked for.
fn type_for_ghost(app: &mut Client, text: &str) -> Option<u64> {
    let mut generation = None;
    for c in text.chars() {
        for effect in press(app, key(KeyCode::Char(c))) {
            match effect {
                Effect::Wait {
                    after,
                    then: support::Timer::Ghost(each),
                } => {
                    assert_eq!(after, std::time::Duration::from_millis(250));
                    generation = Some(each);
                }
                other => panic!("{other:?}"),
            }
        }
    }
    generation
}

/// Types `text` and ends the pause that its last key asked for.
fn type_and_pause(app: &mut Client, text: &str) {
    let generation = type_for_ghost(app, text).expect("a pause");
    assert_eq!(update(app, Msg::Ghost(generation)), []);
}

/// Ends a pause of each generation from 0 to 63, so a test does not depend on the count.
fn every_pause(app: &mut Client) {
    for generation in 0..64 {
        update(app, Msg::Ghost(generation));
    }
}

/// The first row of the editor with the input focus, with no trailing spaces.
fn editor_row(app: &mut Client) -> String {
    let name = app.input_block().to_string();
    support::block_rows(app, &name)
        .first()
        .cloned()
        .unwrap_or_default()
}

fn shift_tab(app: &mut Client) {
    press(app, KeyEvent::new(KeyCode::BackTab, Modifiers::SHIFT));
}

#[test]
fn tab_completes_a_block_name() {
    let mut app = app(&["alpha/aria"]);
    with_layout(&mut app, TWO_EDITORS);
    type_text(&mut app, "/block-hide scr");
    press(&mut app, key(KeyCode::Tab));
    assert_eq!(app.input(), "/block-hide scratch");
}

#[test]
fn tab_completes_a_match_that_is_not_a_prefix() {
    let mut app = app(&["alpha/aria"]);
    type_text(&mut app, "/isconn");
    press(&mut app, key(KeyCode::Tab));
    assert_eq!(app.input(), "/world-disconnect ");
}

#[test]
fn tab_adds_a_space_after_a_name_with_an_argument() {
    let mut app = app(&["alpha/aria"]);
    type_text(&mut app, "/disc");
    press(&mut app, key(KeyCode::Tab));
    assert_eq!(app.input(), "/world-disconnect ");
}

#[test]
fn tab_takes_the_first_value_of_an_empty_argument() {
    let mut app = app(&["alpha/aria", "beta/bryn"]);
    type_text(&mut app, "/world-switch ");
    press(&mut app, key(KeyCode::Tab));
    assert_eq!(app.input(), "/world-switch alpha/aria");
}

#[test]
fn tab_with_no_match_keeps_the_text() {
    let mut app = app(&["alpha/aria"]);
    type_text(&mut app, "/zzz");
    assert_eq!(press(&mut app, key(KeyCode::Tab)), []);
    assert_eq!(app.input(), "/zzz");
}

#[test]
fn tab_in_game_text_keeps_its_effect() {
    // A Tab with no binding inserts spaces up to the next column that is a multiple of 4.
    let mut app = app(&["alpha/aria"]);
    type_text(&mut app, "a");
    press(&mut app, key(KeyCode::Tab));
    type_text(&mut app, "b");
    assert_eq!(app.input(), "a   b");
}

#[test]
fn tab_on_a_slash_alone_keeps_its_effect() {
    let mut app = app(&["alpha/aria"]);
    type_text(&mut app, "/");
    press(&mut app, key(KeyCode::Tab));
    assert_eq!(app.input(), "/   ");
}

#[test]
fn one_undo_removes_a_completion() {
    let undone: Vec<String> = ["/isconn", "/disc"]
        .iter()
        .map(|typed| {
            let mut app = app(&["alpha/aria"]);
            type_text(&mut app, typed);
            press(&mut app, key(KeyCode::Tab));
            press(&mut app, ctrl('z'));
            app.input()
        })
        .collect();
    assert_eq!(undone, ["/isconn", "/disc"]);
}

#[test]
fn one_redo_puts_a_completion_back() {
    let mut app = app(&["alpha/aria"]);
    type_text(&mut app, "/isconn");
    press(&mut app, key(KeyCode::Tab));
    press(&mut app, ctrl('z'));
    press(
        &mut app,
        KeyEvent::new(KeyCode::Char('z'), Modifiers::CONTROL | Modifiers::SHIFT),
    );
    assert_eq!(app.input(), "/world-disconnect ");
}

proptest! {
    #[test]
    fn a_completion_changes_only_the_word(
        name in "[a-z-]{1,6}",
        arg in prop::option::of("[a-z/]{0,5}"),
    ) {
        let typed = match &arg {
            Some(arg) => format!("/{name} {arg}"),
            None => format!("/{name}"),
        };
        let range = mu_model::command::word(&typed, typed.len()).expect("a command").range;
        let mut app = app(&["alpha/aria", "beta/bryn"]);
        type_text(&mut app, &typed);
        press(&mut app, key(KeyCode::Tab));
        let text = app.input();
        prop_assert!(text.starts_with(&typed[..range.start]), "{:?} -> {:?}", typed, text);
        prop_assert!(!text.contains('\n'), "{:?}", text);
        // The new word holds no space, except one at its end.
        let word = &text[range.start..];
        let word = word.strip_suffix(' ').unwrap_or(word);
        prop_assert!(!word.contains(' '), "{:?} -> {:?}", typed, text);
    }
}

#[test]
fn no_ghost_text_before_the_pause() {
    let mut app = app(&["alpha/aria"]);
    assert!(type_for_ghost(&mut app, "/disc").is_some());
    assert_eq!(editor_row(&mut app), "/disc");
}

#[test]
fn no_ghost_text_for_one_character() {
    let mut app = app(&["alpha/aria"]);
    assert_eq!(type_for_ghost(&mut app, "/d"), None);
    every_pause(&mut app);
    assert_eq!(editor_row(&mut app), "/d");
}

#[test]
fn a_key_hides_the_ghost_text() {
    let mut app = app(&["alpha/aria"]);
    type_and_pause(&mut app, "/world-disc");
    type_text(&mut app, "o");
    assert_eq!(editor_row(&mut app), "/world-disco");
}

#[test]
fn an_old_pause_shows_nothing() {
    let mut app = app(&["alpha/aria"]);
    let old = type_for_ghost(&mut app, "/dis").expect("a pause");
    type_text(&mut app, "c");
    update(&mut app, Msg::Ghost(old));
    assert_eq!(editor_row(&mut app), "/disc");
}

#[test]
fn no_ghost_text_for_game_text() {
    let mut app = app(&["alpha/aria"]);
    assert_eq!(type_for_ghost(&mut app, "look"), None);
    every_pause(&mut app);
    assert_eq!(editor_row(&mut app), "look");
}

#[test]
fn no_ghost_text_with_the_cursor_inside() {
    let mut app = app(&["alpha/aria"]);
    type_text(&mut app, "/disc");
    assert_eq!(press(&mut app, key(KeyCode::Left)), []);
    every_pause(&mut app);
    assert_eq!(editor_row(&mut app), "/disc");
}

#[test]
fn no_ghost_text_for_an_entry_with_no_argument() {
    let mut app = app(&["alpha/aria"]);
    type_text(&mut app, "/client-quit no");
    every_pause(&mut app);
    assert_eq!(editor_row(&mut app), "/client-quit no");
}

#[test]
fn no_ghost_text_on_several_lines() {
    let mut app = app(&["alpha/aria"]);
    type_lines(&mut app, &["x", "/disc"]);
    every_pause(&mut app);
    let name = app.input_block().to_string();
    assert_eq!(support::block_rows(&mut app, &name), ["x", "/disc"]);
}

#[test]
fn a_paste_hides_the_ghost_text() {
    let mut app = app(&["alpha/aria"]);
    let old = type_for_ghost(&mut app, "/world-disc").expect("a pause");
    update(&mut app, Msg::Ghost(old));
    let effects = update(&mut app, Msg::Terminal(TermEvent::Paste("o".to_owned())));
    let new = match effects.as_slice() {
        [
            Effect::Wait {
                then: support::Timer::Ghost(new),
                ..
            },
        ] => *new,
        other => panic!("{other:?}"),
    };
    update(&mut app, Msg::Ghost(old));
    let hidden = editor_row(&mut app);
    update(&mut app, Msg::Ghost(new));
    assert_eq!(
        (hidden.as_str(), editor_row(&mut app).as_str()),
        ("/world-disco", "/world-disconnect")
    );
}

/// The built-in foreground color of `completion-ghost`, as the model of a test draws it.
fn ghost_fg() -> Color {
    xterm(0x5c, 0x63, 0x70)
}

#[test]
fn the_ghost_text_shows_the_rest_of_a_name() {
    let mut app = app(&["alpha/aria"]);
    type_and_pause(&mut app, "/world-disc");
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| view(&mut app, frame)).unwrap();
    let cursor = terminal.backend_mut().get_cursor_position().unwrap();
    let buffer = terminal.backend().buffer().clone();
    let row = support::row_of(&buffer, cursor.y, 0..80);
    let ghost: Vec<Color> = (11..17).map(|x| buffer[(x, cursor.y)].fg).collect();
    assert_eq!(
        (row.as_str(), ghost, cursor.x, app.input()),
        (
            "/world-disconnect",
            vec![ghost_fg(); 6],
            11,
            "/world-disc".to_owned()
        )
    );
}

#[test]
fn the_ghost_text_names_a_match_that_is_not_a_prefix() {
    let mut app = app(&["alpha/aria"]);
    type_and_pause(&mut app, "/isconn");
    assert_eq!(editor_row(&mut app), "/isconn \u{2192} world-disconnect");
}

#[test]
fn the_ghost_text_shows_the_rest_of_a_value() {
    let mut app = app(&["alpha/aria", "beta/bryn"]);
    type_and_pause(&mut app, "/world-switch be");
    assert_eq!(editor_row(&mut app), "/world-switch beta/bryn");
}

#[test]
fn a_layer_sets_the_ghost_text() {
    let mut app = app(&["alpha/aria"]);
    let mut reply = config_with(TWO_EDITORS, &[], "{world}", &[], &[]);
    reply
        .theme
        .insert("completion-ghost.fg".to_owned(), "\"red\"".to_owned());
    app.apply_config(reply);
    type_and_pause(&mut app, "/world-disc");
    let cells = cells_of(&mut app, "/world-disconnect");
    assert_eq!(
        looks(&cells[11..]),
        vec![(Color::Red, Modifier::empty()); 6]
    );
}

proptest! {
    #[test]
    fn a_send_never_holds_the_ghost_text(typed in "/[a-z]{2,6}( [a-z/]{0,4})?") {
        let mut app = app(&["alpha/aria", "beta/bryn"]);
        let generation = type_for_ghost(&mut app, &typed);
        if let Some(generation) = generation {
            update(&mut app, Msg::Ghost(generation));
        }
        prop_assert_eq!(app.input(), typed.clone());
        let sent = press(&mut app, key(KeyCode::Enter));
        let texts: Vec<String> = sent
            .iter()
            .filter_map(|effect| match effect {
                Effect::Send(send) => Some(send.text().to_owned()),
                _ => None,
            })
            .collect();
        prop_assert!(texts.iter().all(|text| typed.ends_with(text.as_str()) || text.is_empty()), "{:?}", texts);
        prop_assert!(app.input() == typed || app.input().is_empty(), "{:?}", app.input());
    }
}

#[test]
fn a_pause_after_shift_tab_keeps_the_cycle() {
    let after_tab = |pause: bool| {
        let mut app = app(&["alpha/aria"]);
        let generation = type_for_ghost(&mut app, "/la").expect("a pause");
        shift_tab(&mut app);
        if pause {
            update(&mut app, Msg::Ghost(generation));
        }
        press(&mut app, key(KeyCode::Tab));
        app.input()
    };
    let cycled = after_tab(false);
    assert_eq!(
        (after_tab(true), cycled.starts_with("/layout-")),
        (cycled, true)
    );
}

#[test]
fn shift_tab_shows_the_next_match() {
    let mut app = app(&["alpha/aria", "beta/bryn"]);
    type_text(&mut app, "/world-switch a");
    shift_tab(&mut app);
    let shown = editor_row(&mut app);
    press(&mut app, key(KeyCode::Tab));
    assert_eq!(
        (shown.as_str(), app.input()),
        (
            "/world-switch a \u{2192} beta/bryn",
            "/world-switch beta/bryn".to_owned()
        )
    );
}

#[test]
fn shift_tab_wraps_to_the_first() {
    let mut app = app(&["alpha/aria", "beta/bryn", "gamma/gil"]);
    type_text(&mut app, "/world-switch ");
    let shown: Vec<String> = (0..4)
        .map(|_| {
            shift_tab(&mut app);
            editor_row(&mut app)
        })
        .collect();
    assert_eq!(
        shown,
        [
            "/world-switch beta/bryn",
            "/world-switch gamma/gil",
            "/world-switch alpha/aria",
            "/world-switch beta/bryn"
        ]
    );
}

#[test]
fn the_hint_of_a_required_argument() {
    let mut app = app(&["alpha/aria"]);
    type_text(&mut app, "/world-switch ");
    let row = editor_row(&mut app);
    let cells = cells_of(&mut app, &row);
    let ghost = cells[14..].iter().all(|cell| cell.fg == ghost_fg());
    assert_eq!(
        (row.as_str(), ghost, app.input()),
        (
            "/world-switch <world>  switch to a world by its name or its place",
            true,
            "/world-switch ".to_owned()
        )
    );
}

#[test]
fn the_hint_of_an_optional_argument() {
    let mut app = app(&["alpha/aria"]);
    type_text(&mut app, "/world-connect");
    assert_eq!(
        editor_row(&mut app),
        "/world-connect [world]  connect a world, the current world by default"
    );
}

#[test]
fn the_hint_of_an_entry_with_no_argument() {
    let mut app = app(&["alpha/aria"]);
    type_text(&mut app, "/client-quit");
    assert_eq!(
        editor_row(&mut app),
        "/client-quit  leave the client; a second quit drops the lines not sent yet"
    );
}

#[test]
fn a_typed_argument_hides_the_hint() {
    let mut app = app(&["alpha/aria", "beta/bryn"]);
    type_text(&mut app, "/world-switch b");
    assert_eq!(editor_row(&mut app), "/world-switch b");
}

#[test]
fn the_hint_stops_at_the_edge() {
    let mut app = app(&["alpha/aria"]);
    type_text(&mut app, "/world-connect");
    let mut terminal = Terminal::new(TestBackend::new(40, 24)).unwrap();
    terminal.draw(|frame| view(&mut app, frame)).unwrap();
    let cursor = terminal.backend_mut().get_cursor_position().unwrap();
    let row = support::row_of(terminal.backend().buffer(), cursor.y, 0..40);
    assert_eq!(row, "/world-connect [world]  connect a world,");
}

#[test]
fn a_hint_is_not_part_of_the_text() {
    let mut app = app(&["alpha/aria"]);
    type_text(&mut app, "/client-quit");
    draw(&mut app);
    assert_eq!(app.input(), "/client-quit");
}

// The completion menu.

fn ctrl_space(app: &mut Client) -> Vec<Effect> {
    press(app, KeyEvent::new(KeyCode::Char(' '), Modifiers::CONTROL))
}

/// The rows of the open completion menu, or `None` with no menu.
fn menu_rows(app: &Client) -> Option<Vec<String>> {
    app.modal()
        .and_then(mu_tui::modal::Modal::menu)
        .map(|menu| menu.rows().map(str::to_owned).collect::<Vec<_>>())
}

/// The selected row of the open completion menu.
fn menu_selected(app: &Client) -> Option<usize> {
    app.modal()
        .and_then(mu_tui::modal::Modal::menu)
        .and_then(mu_tui::completion::Menu::selected)
}

/// A screen of `width` by `height`, after a draw that sets the size of the screen in the model.
fn sized(app: &mut Client, width: u16, height: u16) -> Terminal<TestBackend> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| view(app, frame)).unwrap();
    terminal
}

/// The box of the open modal and the area of the editor with the input focus, after a draw on
/// `terminal`.
fn menu_and_editor(app: &mut Client, terminal: &mut Terminal<TestBackend>) -> (Rect, Rect) {
    terminal.draw(|frame| view(app, frame)).unwrap();
    let screen = terminal.backend().buffer().area;
    let area = app.modal().expect("a modal").area(screen);
    let size = terminal.backend().buffer().area;
    let solved = mu_tui::solved(app, size.width, size.height);
    let editor = solved
        .pane_of(&app.input_block())
        .expect("the editor pane")
        .area;
    (
        area,
        Rect::new(editor.x, editor.y, editor.width, editor.height),
    )
}

#[test]
fn the_menu_of_the_names() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/layo");
    ctrl_space(&mut app);
    let rows = menu_rows(&app).expect("a menu");
    assert_eq!(
        app.modal().map(mu_tui::modal::Modal::title),
        Some("command")
    );
    assert!(
        rows.iter().all(|row| row.starts_with("layout-")),
        "{rows:?}"
    );
}

#[test]
fn a_prefix_ranks_first_in_the_menu() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/se");
    ctrl_space(&mut app);
    let rows = menu_rows(&app).expect("a menu");
    let place = |name: &str| rows.iter().position(|row| row == name);
    assert_eq!(
        (
            rows.first().map(String::as_str),
            place("editor-send-stop").is_some()
        ),
        (Some("search-open"), true),
        "{rows:?}"
    );
}

#[test]
fn the_menu_of_the_worlds() {
    let mut app = app(&["alpha/aria", "beta/bryn"]);
    draw(&mut app);
    type_text(&mut app, "/world-switch ");
    ctrl_space(&mut app);
    assert_eq!(
        (
            app.modal().map(mu_tui::modal::Modal::title),
            menu_rows(&app)
        ),
        (
            Some("world"),
            Some(vec!["alpha/aria".to_owned(), "beta/bryn".to_owned()])
        )
    );
}

#[test]
fn no_menu_for_a_slash_alone() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/");
    ctrl_space(&mut app);
    assert!(app.modal().is_none());
}

#[test]
fn the_menu_shows_at_most_8_rows() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/la");
    ctrl_space(&mut app);
    assert_eq!(menu_rows(&app).map(|rows| rows.len()), Some(8));
}

#[test]
fn undo_is_no_completion() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/und");
    ctrl_space(&mut app);
    let shown = screen(&mut app).iter().any(|row| row.contains("no match"));
    assert_eq!((menu_rows(&app), shown), (Some(Vec::new()), true));
}

#[test]
fn no_loose_match_of_a_name() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/wcn");
    ctrl_space(&mut app);
    let shown = screen(&mut app).iter().any(|row| row.contains("no match"));
    assert_eq!((menu_rows(&app), shown), (Some(Vec::new()), true));
}

#[test]
fn the_menu_sits_above_the_editor() {
    let mut app = app(&["alpha/aria"]);
    let mut terminal = sized(&mut app, 80, 24);
    type_text(&mut app, "/disc");
    ctrl_space(&mut app);
    let (area, editor) = menu_and_editor(&mut app, &mut terminal);
    let buffer = terminal.backend().buffer().clone();
    let rule = buffer[(editor.x, editor.y - 1)].symbol().to_owned();
    assert_eq!(
        (area.x, area.bottom(), rule.as_str(), editor_row(&mut app)),
        (0, editor.y - 1, "─", "/disc".to_owned())
    );
}

#[test]
fn the_menu_on_a_short_screen() {
    let mut app = app(&["alpha/aria"]);
    let mut terminal = sized(&mut app, 80, 8);
    type_text(&mut app, "/la");
    ctrl_space(&mut app);
    let (area, editor) = menu_and_editor(&mut app, &mut terminal);
    let row = support::row_of(terminal.backend().buffer(), editor.y, 0..80);
    let frame = support::row_of(terminal.backend().buffer(), area.bottom() - 1, 0..80);
    let range = format!("1-{}/8", area.height - 2);
    assert_eq!(
        (area.y, area.bottom(), row.as_str(), frame.contains(&range)),
        (0, editor.y - 1, "/la", true),
        "{frame}"
    );
}

#[test]
fn the_menu_on_a_narrow_screen() {
    let world = format!("alpha/{}", "x".repeat(44));
    let mut app = app(&[world.as_str()]);
    let mut terminal = sized(&mut app, 40, 24);
    type_text(&mut app, "/world-connect ");
    ctrl_space(&mut app);
    let (area, _) = menu_and_editor(&mut app, &mut terminal);
    assert_eq!((area.x, area.right()), (0, 40));
}

#[test]
fn the_completion_menu_has_no_backdrop() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    let mut reply = config_with(TWO_EDITORS, &[], "{world}", &[], &[]);
    reply
        .theme
        .insert("modal-backdrop.dim".to_owned(), "true".to_owned());
    app.apply_config(reply);
    type_text(&mut app, "/disc");
    ctrl_space(&mut app);
    let buffer = draw(&mut app);
    let area = app.modal().expect("a modal").area(buffer.area);
    let dim = buffer
        .area
        .positions()
        .any(|at| !area.contains(at) && buffer[at].modifier.contains(Modifier::DIM));
    assert!(!dim);
}

/// The box of the open menu and the area of the editor with the input focus after a draw of
/// `app` on `width` by `height`, or none with no menu open after the draw.
fn menu_after_draw(app: &mut Client, width: u16, height: u16) -> Option<(Rect, Option<Rect>)> {
    sized(app, width, height);
    let screen = Rect::new(0, 0, width, height);
    let area = app.modal()?.area(screen);
    let solved = mu_tui::solved(app, width, height);
    let editor = solved
        .pane_of(&app.input_block())
        .map(|pane| Rect::new(pane.area.x, pane.area.y, pane.area.width, pane.area.height));
    Some((area, editor))
}

proptest! {
    #[test]
    fn the_menu_never_covers_the_editor(
        first in (1u16..=120, 1u16..=40),
        second in (1u16..=120, 1u16..=40),
        layout in 0usize..3,
    ) {
        let mut app = app(&["alpha/aria"]);
        match layout {
            1 => app.apply_config(config_with(TWO_EDITORS, &[], "{world}", &[], &[])),
            2 => app.apply_config(config_with(EDITOR_FIRST, &[], "{world}", &[], &[])),
            _ => {}
        }
        sized(&mut app, first.0, first.1);
        if layout == 1 {
            press(&mut app, alt(KeyCode::Char('e')));
        }
        type_text(&mut app, "/la");
        ctrl_space(&mut app);
        let opened = app.modal().is_some();
        prop_assert!(
            opened || first.0 < MIN_COLUMNS || first.1 < MIN_ROWS,
            "no menu on {:?}",
            first
        );
        for (width, height) in [first, second] {
            let Some((area, editor)) = menu_after_draw(&mut app, width, height) else {
                continue;
            };
            let screen = Rect::new(0, 0, width, height);
            prop_assert!(area.width >= 3 && area.height >= 3, "{:?}", area);
            prop_assert_eq!(area.intersection(screen), area);
            if let Some(editor) = editor {
                prop_assert!(area.intersection(editor).is_empty(), "{:?} {:?}", area, editor);
            }
        }
    }
}

#[test]
fn the_menu_shows_its_whole_title() {
    let mut app = players(&["Al"]);
    type_text(&mut app, "page ");
    ctrl_space(&mut app);
    let buffer = draw(&mut app);
    let modal = app.modal().expect("a modal");
    let title = modal.menu().map(|menu| menu.title().to_owned());
    assert_eq!(
        (modal.area(buffer.area).width, title, menu_rows(&app)),
        (8, Some("name".to_owned()), Some(vec!["Al".to_owned()]))
    );
}

#[test]
fn typing_filters_the_menu() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/la");
    ctrl_space(&mut app);
    let before = menu_rows(&app).map_or(0, |rows| rows.len());
    type_text(&mut app, "you");
    type_text(&mut app, "t-u");
    assert_eq!(
        (before > 1, app.input(), menu_rows(&app)),
        (
            true,
            "/layout-u".to_owned(),
            Some(vec!["layout-use".to_owned(), "layout-use-world".to_owned()])
        )
    );
}

#[test]
fn enter_in_the_menu_accepts_and_does_not_run() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/disc");
    ctrl_space(&mut app);
    let effects = press(&mut app, key(KeyCode::Enter));
    assert_eq!(
        (effects, app.modal().is_none(), app.input()),
        (Vec::new(), true, "/world-disconnect ".to_owned())
    );
}

#[test]
fn esc_in_the_menu_keeps_the_text() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/disc");
    ctrl_space(&mut app);
    press(&mut app, key(KeyCode::Escape));
    assert_eq!(
        (app.modal().is_none(), app.input()),
        (true, "/disc".to_owned())
    );
}

#[test]
fn backspace_in_the_menu_edits_the_command() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/disc");
    ctrl_space(&mut app);
    press(&mut app, key(KeyCode::Backspace));
    assert_eq!(
        (app.input(), app.modal().is_some()),
        ("/dis".to_owned(), true)
    );
}

#[test]
fn backspace_over_the_slash_closes_the_menu() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/d");
    ctrl_space(&mut app);
    press(&mut app, key(KeyCode::Backspace));
    press(&mut app, key(KeyCode::Backspace));
    assert_eq!((app.modal().is_none(), app.input()), (true, String::new()));
}

#[test]
fn a_send_key_in_the_menu_sends_nothing() {
    // A whole command, so a send would disconnect the world.
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/world-disconnect");
    ctrl_space(&mut app);
    let effects = press(&mut app, ctrl('m'));
    assert_eq!(
        (effects, app.modal().is_none(), app.input()),
        (Vec::new(), true, "/world-disconnect".to_owned())
    );
}

#[test]
fn a_letter_in_the_menu_reaches_the_editor() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/dis");
    ctrl_space(&mut app);
    type_text(&mut app, "c");
    assert_eq!(
        (app.input(), app.modal().is_some()),
        ("/disc".to_owned(), true)
    );
}

#[test]
fn left_closes_the_menu() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/disc");
    ctrl_space(&mut app);
    press(&mut app, key(KeyCode::Left));
    type_text(&mut app, "x");
    assert_eq!(
        (app.modal().is_none(), app.input()),
        (true, "/disxc".to_owned())
    );
}

#[test]
fn up_closes_the_menu() {
    let after_up = |menu: bool| {
        let mut app = app(&["alpha/aria"]);
        draw(&mut app);
        run_command(&mut app, "say hi");
        type_text(&mut app, "/disc");
        if menu {
            ctrl_space(&mut app);
            assert!(app.modal().is_some());
        }
        press(&mut app, key(KeyCode::Up));
        (app.modal().is_none(), app.input())
    };
    assert_eq!(after_up(true), after_up(false));
}

#[test]
fn tab_moves_the_selection_of_the_menu() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/la");
    ctrl_space(&mut app);
    press(&mut app, key(KeyCode::Tab));
    let after_tab = menu_selected(&app);
    shift_tab(&mut app);
    assert_eq!((after_tab, menu_selected(&app)), (Some(1), Some(0)));
}

#[test]
fn the_wheel_moves_the_completion_menu() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/la");
    ctrl_space(&mut app);
    wheel(&mut app, MouseEventKind::ScrollDown);
    let after_down = menu_selected(&app);
    wheel(&mut app, MouseEventKind::ScrollUp);
    assert_eq!((after_down, menu_selected(&app)), (Some(1), Some(0)));
}

#[test]
fn the_completion_table_binds_the_wheel_of_the_menu() {
    let mut app = app(&["alpha/aria"]);
    support::bind_keys(
        &mut app,
        &[(mu_config::KeyContext::Completion, &[("wheel-down", "none")])],
    );
    draw(&mut app);
    type_text(&mut app, "/la");
    ctrl_space(&mut app);
    // With no binding, the default of the modal or of the menu moves the selection to the second
    // row.
    wheel(&mut app, MouseEventKind::ScrollDown);
    assert_eq!(menu_selected(&app), Some(0));
}

#[test]
fn a_key_of_the_menu_bound_to_none() {
    let mut app = app(&["alpha/aria"]);
    support::bind_keys(
        &mut app,
        &[(mu_config::KeyContext::Completion, &[("tab", "none")])],
    );
    draw(&mut app);
    type_text(&mut app, "/la");
    ctrl_space(&mut app);
    press(&mut app, key(KeyCode::Tab));
    assert_eq!(
        (menu_selected(&app), app.input()),
        (Some(0), "/la".to_owned())
    );
}

#[test]
fn a_modified_key_of_a_menu_key_bound_to_none() {
    let mut app = app(&["alpha/aria"]);
    support::bind_keys(
        &mut app,
        &[(mu_config::KeyContext::Completion, &[("tab", "none")])],
    );
    draw(&mut app);
    type_text(&mut app, "/la");
    ctrl_space(&mut app);
    press(&mut app, alt(KeyCode::Tab));
    assert!(app.modal().is_none(), "Alt+Tab closes the menu");
}

#[test]
fn a_paste_closes_the_menu() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/dis");
    ctrl_space(&mut app);
    update(&mut app, Msg::Terminal(TermEvent::Paste("c x".to_owned())));
    assert_eq!(
        (app.modal().is_none(), app.input()),
        (true, "/disc x".to_owned())
    );
}

#[test]
fn a_wheel_bound_to_newline() {
    let mut app = app(&["alpha/aria"]);
    support::bind_keys(
        &mut app,
        &[(
            mu_config::KeyContext::Panes,
            &[("wheel-down", "editor-newline")],
        )],
    );
    draw(&mut app);
    type_and_pause(&mut app, "/disc");
    press(&mut app, key(KeyCode::Left));
    press(&mut app, key(KeyCode::Tab));
    wheel(&mut app, MouseEventKind::ScrollDown);
    let after_wheel = app.input();
    press(
        &mut app,
        KeyEvent::new(KeyCode::Char('z'), Modifiers::CONTROL),
    );
    assert_eq!(
        (after_wheel.as_str(), app.input().as_str()),
        ("/world-disconnect \n", "/world-disconnect ")
    );
}

#[test]
fn ctrl_space_closes_the_menu() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/disc");
    ctrl_space(&mut app);
    ctrl_space(&mut app);
    assert_eq!(
        (app.modal().is_none(), app.input()),
        (true, "/disc".to_owned())
    );
}

#[test]
fn an_edit_in_the_menu_hides_the_ghost_text() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_and_pause(&mut app, "/world-disc");
    ctrl_space(&mut app);
    type_and_pause(&mut app, "o");
    let shown = editor_row(&mut app);
    type_text(&mut app, "n");
    assert_eq!(
        (shown.as_str(), editor_row(&mut app).as_str()),
        ("/world-disconnect", "/world-discon")
    );
}

proptest! {
    #[test]
    fn no_key_sends_while_the_menu_is_open(
        code in prop::sample::select(vec![
            KeyCode::Enter,
            KeyCode::Char('m'),
            KeyCode::Char('j'),
            KeyCode::Char('x'),
            KeyCode::Left,
            KeyCode::Up,
            KeyCode::Escape,
            KeyCode::Tab,
            KeyCode::Backspace,
        ]),
        modifiers in prop::sample::select(vec![
            Modifiers::NONE,
            Modifiers::CONTROL,
            Modifiers::ALT,
            Modifiers::SHIFT,
        ]),
    ) {
        let mut app = app(&["alpha/aria"]);
        draw(&mut app);
        type_text(&mut app, "/world-disconnect");
        ctrl_space(&mut app);
        prop_assert!(app.modal().is_some());
        let effects = press(&mut app, KeyEvent::new(code, modifiers));
        let sent = effects.iter().any(|effect| {
            matches!(effect, Effect::Send { .. } | Effect::Connect { .. } | Effect::Disconnect { .. })
        });
        prop_assert!(!sent, "{:?}", effects);
    }
}

#[test]
fn tab_takes_a_whole_name_first() {
    // `layout-use` is the whole name of an entry, and `layout-use-world` also starts with it. The
    // registry lists `layout-use` first, so `a_whole_name_before_a_longer_name` of `mu-model` holds
    // the rank, with the longer name first.
    let mut app = app(&["alpha/aria"]);
    type_text(&mut app, "/layout-use");
    press(&mut app, key(KeyCode::Tab));
    assert_eq!(app.input(), "/layout-use ");
}

#[test]
fn a_key_with_no_edit_ends_the_cycle() {
    let mut app = app(&["alpha/aria", "beta/bryn"]);
    type_text(&mut app, "/world-switch a");
    shift_tab(&mut app);
    press(&mut app, key(KeyCode::PageUp));
    shift_tab(&mut app);
    assert_eq!(editor_row(&mut app), "/world-switch a \u{2192} beta/bryn");
}

#[test]
fn ctrl_enter_in_the_menu_only_closes_it() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/disc");
    ctrl_space(&mut app);
    let effects = press(&mut app, KeyEvent::new(KeyCode::Enter, Modifiers::CONTROL));
    assert_eq!(
        (effects, app.modal().is_none(), app.input()),
        (Vec::new(), true, "/disc".to_owned())
    );
}

#[test]
fn shift_enter_in_the_menu_closes_it_and_breaks_the_line() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/disc");
    ctrl_space(&mut app);
    press(&mut app, KeyEvent::new(KeyCode::Enter, Modifiers::SHIFT));
    assert_eq!(
        (app.modal().is_none(), app.input()),
        (true, "/disc\n".to_owned())
    );
}

#[test]
fn the_menu_is_its_longest_line_and_4_columns_wide() {
    let mut app = app(&["abc/def"]);
    let mut terminal = sized(&mut app, 80, 24);
    type_text(&mut app, "/world-switch ");
    ctrl_space(&mut app);
    let (area, _) = menu_and_editor(&mut app, &mut terminal);
    assert_eq!(area.width, 7 + 4);
}

#[test]
fn tab_over_a_selection_completes_the_whole_word() {
    let mut app = app(&["alpha/aria"]);
    type_text(&mut app, "/disc");
    press(&mut app, key(KeyCode::Home));
    press(&mut app, KeyEvent::new(KeyCode::End, Modifiers::SHIFT));
    press(&mut app, key(KeyCode::Tab));
    assert_eq!(app.input(), "/world-disconnect ");
}

#[test]
fn undo_takes_back_a_completion_into_an_empty_argument() {
    let mut app = app(&["alpha/aria"]);
    type_text(&mut app, "/world-switch  ");
    press(&mut app, key(KeyCode::Left));
    press(&mut app, key(KeyCode::Tab));
    let completed = app.input();
    press(&mut app, ctrl('z'));
    assert_eq!(
        (completed.as_str(), app.input().as_str()),
        ("/world-switch  alpha/aria", "/world-switch  ")
    );
}

#[test]
fn the_ghost_text_comes_back_after_an_undo() {
    let mut app = app(&["alpha/aria"]);
    type_text(&mut app, "/world-disc");
    press(&mut app, key(KeyCode::Tab));
    let generation = press(&mut app, ctrl('z'))
        .into_iter()
        .find_map(|effect| match effect {
            Effect::Wait {
                then: support::Timer::Ghost(generation),
                ..
            } => Some(generation),
            _ => None,
        })
        .expect("a pause");
    update(&mut app, Msg::Ghost(generation));
    assert_eq!(
        (app.input(), editor_row(&mut app)),
        ("/world-disc".to_owned(), "/world-disconnect".to_owned())
    );
}

#[test]
fn no_menu_without_room_above_the_editor() {
    let mut app = app(&["alpha/aria"]);
    sized(&mut app, 80, 24);
    type_text(&mut app, "/disc");
    sized(&mut app, 80, 3);
    ctrl_space(&mut app);
    sized(&mut app, 80, 24);
    assert_eq!(
        (app.modal().is_none(), app.input().as_str()),
        (true, "/disc")
    );
}

/// A layout whose first block is the editor: a rule under it, then the output.
const EDITOR_FIRST: &[&str] = &["output", "editor above main"];

/// The model of `alpha/aria` with the layout `lines`, on a screen of `width` by `height`, after
/// the user typed `text` and pressed Ctrl+Space.
fn menu_in(lines: &[&str], width: u16, height: u16, text: &str) -> (Client, Terminal<TestBackend>) {
    let mut app = app(&["alpha/aria"]);
    app.apply_config(config_with(lines, &[], "{world}", &[], &[]));
    let mut terminal = sized(&mut app, width, height);
    type_text(&mut app, text);
    ctrl_space(&mut app);
    terminal.draw(|frame| view(&mut app, frame)).unwrap();
    (app, terminal)
}

#[test]
fn the_menu_below_an_editor_at_the_top() {
    let (mut app, mut terminal) = menu_in(EDITOR_FIRST, 80, 24, "/disc");
    let (area, editor) = menu_and_editor(&mut app, &mut terminal);
    let rule = terminal.backend().buffer()[(editor.x, editor.bottom())]
        .symbol()
        .to_owned();
    assert_eq!(
        (rule.as_str(), area.y, editor_row(&mut app)),
        ("─", editor.bottom() + 1, "/disc".to_owned())
    );
}

#[test]
fn the_menu_above_with_3_rows_above() {
    // On 8 rows, `lower` takes rows 6 and 7 and the rule above it row 5. `main` takes rows 0 to
    // 2, and the rule above the editor is row 3.
    let lines = [
        "output",
        "editor below main",
        "output as lower below editor, 2",
    ];
    let (mut app, mut terminal) = menu_in(&lines, 80, 8, "/disc");
    let (area, editor) = menu_and_editor(&mut app, &mut terminal);
    assert_eq!((area.y, area.bottom(), editor.y), (0, 3, 4));
}

#[test]
fn the_menu_below_with_2_rows_above() {
    // The output `upper` takes rows 0 and 1, and the rule above the editor is row 2.
    let lines = [
        "output",
        "editor above main",
        "output as upper above editor, 2",
    ];
    let (mut app, mut terminal) = menu_in(&lines, 80, 24, "/disc");
    let (area, editor) = menu_and_editor(&mut app, &mut terminal);
    assert_eq!((editor.y, area.y), (3, editor.bottom() + 1));
}

#[test]
fn the_menu_below_on_a_short_screen() {
    let (mut app, mut terminal) = menu_in(EDITOR_FIRST, 80, 8, "/la");
    let (area, editor) = menu_and_editor(&mut app, &mut terminal);
    assert_eq!((area.y, area.bottom()), (editor.bottom() + 1, 8));
}

/// Whether a modal is open after a draw of `app` on a screen of `width` by `height`.
fn open_after_draw(app: &mut Client, width: u16, height: u16) -> bool {
    sized(app, width, height);
    app.modal().is_some()
}

/// The model of the default layout on 80 by 24 with the menu of `/disc` open.
fn open_disc_menu() -> Client {
    let mut app = app(&["alpha/aria"]);
    sized(&mut app, 80, 24);
    type_text(&mut app, "/disc");
    ctrl_space(&mut app);
    assert!(app.modal().is_some());
    app
}

#[test]
fn a_resize_to_a_short_screen() {
    let mut app = open_disc_menu();
    let short = open_after_draw(&mut app, 80, 3);
    let back = open_after_draw(&mut app, 80, 24);
    assert_eq!((short, back, app.input().as_str()), (false, false, "/disc"));
}

#[test]
fn a_resize_to_a_narrow_screen() {
    let mut app = open_disc_menu();
    let narrow = open_after_draw(&mut app, 2, 24);
    assert_eq!((narrow, app.input().as_str()), (false, "/disc"));
}

#[test]
fn no_menu_with_no_room_beside_the_editor() {
    // On 40 by 8, the long text gives the editor 2 rows, with 2 rows of output above it and 3
    // below it, so the menu with its frame and one row fits on neither side.
    let mut app = app(&["alpha/aria"]);
    with_layout(
        &mut app,
        &[
            "output",
            "editor below main",
            "output as low below editor, 1",
        ],
    );
    sized(&mut app, 40, 8);
    let text = format!("/world-connect {}", "a".repeat(220));
    type_text(&mut app, &text);
    sized(&mut app, 40, 8);
    ctrl_space(&mut app);
    let opened = app.modal().is_some();
    sized(&mut app, 40, 8);
    assert_eq!(
        (opened, app.modal().is_none(), app.input()),
        (false, true, text)
    );
}

#[test]
fn no_menu_on_a_screen_of_2_columns() {
    let mut app = app(&["alpha/aria"]);
    sized(&mut app, 80, 24);
    type_text(&mut app, "/disc");
    sized(&mut app, 2, 24);
    ctrl_space(&mut app);
    sized(&mut app, 80, 24);
    assert_eq!(
        (app.modal().is_none(), app.input().as_str()),
        (true, "/disc")
    );
}

#[test]
fn no_menu_for_an_empty_name() {
    let mut app = app(&["alpha/aria"]);
    draw(&mut app);
    type_text(&mut app, "/ x");
    ctrl_space(&mut app);
    assert!(app.modal().is_none());
}

#[test]
fn a_short_menu_shows_the_rows_in_view() {
    let mut app = app(&["alpha/aria"]);
    let mut terminal = sized(&mut app, 80, 8);
    type_text(&mut app, "/la");
    ctrl_space(&mut app);
    let (area, _) = menu_and_editor(&mut app, &mut terminal);
    let count = menu_rows(&app).expect("a menu").len();
    let rows = area.height - 2;
    let bottom = support::row_of(
        terminal.backend().buffer(),
        area.bottom() - 1,
        area.x..area.right(),
    );
    assert!(bottom.contains(&format!("1-{rows}/{count}")), "{bottom}");
}

// The names of players in a list of names.

/// An event of `world` from `source` that gives `names`.
fn named(world: &str, source: Source, names: &[&str]) -> ClientEvent {
    let ClientEvent::Event(mut given) = event(world, source, "a page") else {
        unreachable!("an event")
    };
    given.player_names = names.iter().map(|name| (*name).to_owned()).collect();
    ClientEvent::Event(given)
}

/// `app` after a list with the world `alpha/aria` and the name commands of the fake world.
fn with_name_commands(mut app: Client) -> Client {
    let listed = World {
        name_commands: ["p", "page", "w", "whisper"].map(str::to_owned).to_vec(),
        ..world_of("alpha/aria")
    };
    assert_eq!(update(&mut app, Msg::Listed(Ok(vec![listed]))), []);
    app
}

/// A drawn model whose world `alpha/aria` has the name commands of the fake world, and whose game
/// paged as each of `names` in order.
fn players(names: &[&str]) -> Client {
    let mut app = with_name_commands(app(&["alpha/aria"]));
    for name in names {
        on_event(&mut app, named("alpha/aria", Source::SOURCE_GAME, &[name]));
    }
    draw(&mut app);
    app
}

/// The text of the editor after the keys of `typed`, `left` presses of Left and a Tab, in a model
/// of `names`.
fn tab_after(names: &[&str], typed: &str, left: usize) -> String {
    let mut app = players(names);
    type_text(&mut app, typed);
    for _ in 0..left {
        press(&mut app, key(KeyCode::Left));
    }
    press(&mut app, key(KeyCode::Tab));
    app.input()
}

/// The rows of the menu that opens after `typed`, in a model of `names`.
fn menu_after(names: &[&str], typed: &str) -> Vec<String> {
    let mut app = players(names);
    type_text(&mut app, typed);
    ctrl_space(&mut app);
    menu_rows(&app).expect("a menu")
}

#[test]
fn names_come_with_a_hidden_echo() {
    let mut app = with_name_commands(app(&["alpha/aria"])).with_echo(mu_config::Echo::Hide);
    on_event(
        &mut app,
        named("alpha/aria", Source::SOURCE_PLAYER, &["Bob"]),
    );
    type_text(&mut app, "page b");
    press(&mut app, key(KeyCode::Tab));
    assert_eq!(app.input(), "page Bob");
}

#[test]
fn the_menu_closes_when_its_world_leaves_the_list() {
    for left in [&[][..], &["beta/bryn"]] {
        let mut app = with_name_commands(app(&["alpha/aria"]));
        on_event(&mut app, named("alpha/aria", Source::SOURCE_GAME, &["Bob"]));
        draw(&mut app);
        type_text(&mut app, "page ");
        ctrl_space(&mut app);
        assert_eq!(menu_rows(&app), Some(vec!["Bob".to_owned()]));
        let worlds = left.iter().map(|name| world_of(name)).collect();
        update(&mut app, Msg::Listed(Ok(worlds)));
        assert_eq!(
            (app.focused(), menu_rows(&app)),
            (left.first().copied(), None)
        );
    }
}

#[test]
fn a_reset_forgets_the_names() {
    let mut app = players(&["Bob"]);
    on_event(
        &mut app,
        ClientEvent::Reset {
            journal_id: "other".to_owned().into(),
            first_seq: 0,
            last_seq: 0,
        },
    );
    type_text(&mut app, "page ");
    ctrl_space(&mut app);
    assert_eq!(menu_rows(&app), Some(Vec::new()));
}

#[test]
fn tab_completes_a_player() {
    for (typed, completed) in [
        ("p bo", "p Bob"),
        ("PAGE bo", "PAGE Bob"),
        ("w bo", "w Bob"),
        ("whisper  bo", "whisper  Bob"),
    ] {
        assert_eq!(tab_after(&["Bob"], typed, 0), completed);
    }
}

#[test]
fn one_undo_removes_a_player() {
    let mut app = players(&["Bob"]);
    type_text(&mut app, "page bo");
    press(&mut app, key(KeyCode::Tab));
    press(&mut app, ctrl('z'));
    assert_eq!(app.input(), "page bo");
}

#[test]
fn tab_completes_inside_a_name_list() {
    assert_eq!(tab_after(&["Bob"], "page Ann, b=hi", 3), "page Ann, Bob=hi");
}

#[test]
fn tab_with_no_name_list_keeps_its_effect() {
    for typed in ["pages bo", "say bo", "page \"bo", "page"] {
        let mut plain = app(&["alpha/aria"]);
        type_text(&mut plain, typed);
        press(&mut plain, key(KeyCode::Tab));
        assert_eq!(tab_after(&["Bob"], typed, 0), plain.input());
    }
}

#[test]
fn tab_after_the_equals_sign_keeps_its_effect() {
    // A Tab with no binding inserts spaces up to the next column that is a multiple of 4.
    assert_eq!(tab_after(&["Bob"], "page Ann=bo", 0), "page Ann=bo ");
}

#[test]
fn tab_takes_the_newest_name() {
    assert_eq!(tab_after(&["Bob", "Ann"], "page ", 0), "page Ann");
}

#[test]
fn an_accepted_name_keeps_the_order() {
    let mut app = players(&["Bob", "Ann"]);
    type_text(&mut app, "page b");
    press(&mut app, key(KeyCode::Tab));
    for _ in 0..3 {
        press(&mut app, key(KeyCode::Backspace));
    }
    ctrl_space(&mut app);
    assert_eq!(menu_rows(&app).expect("a menu"), ["Ann", "Bob"]);
}

#[test]
fn tab_adds_a_comma_after_a_spaced_name() {
    let mut app = players(&["Jo Ann"]);
    type_text(&mut app, "page jo");
    press(&mut app, key(KeyCode::Tab));
    type_text(&mut app, "=hi");
    assert_eq!(app.input(), "page Jo Ann,=hi");
}

#[test]
fn tab_after_a_comma_adds_no_comma() {
    assert_eq!(
        tab_after(&["Jo Ann"], "page Bob, jo", 0),
        "page Bob, Jo Ann"
    );
}

#[test]
fn tab_with_no_player_keeps_the_text() {
    let mut app = players(&["Bob"]);
    type_text(&mut app, "page zz");
    press(&mut app, key(KeyCode::Tab));
    type_text(&mut app, "x");
    assert_eq!(app.input(), "page zzx");
}

/// The names of the list of `text` that do not touch the bytes of `word`.
fn other_names(text: &str, word: &std::ops::Range<usize>) -> Vec<String> {
    mu_config::NameList::parse(text, &["page"])
        .expect("a list")
        .parts()
        .into_iter()
        .filter(|part| part.end < word.start || part.start > word.end)
        .map(|part| text[part].to_owned())
        .collect()
}

proptest! {
    #[test]
    fn a_name_changes_only_the_word(
        list in "([abj]{1,2}(, ?| )){0,3}[abj]{0,2}( [abj]{1,2}){0,3}",
        back in 0_usize..12,
    ) {
        let typed = format!("page {list}=hi");
        let back = back.min(list.len());
        let cursor = "page ".len() + list.len() - back;
        let split = if list.contains(',') { ',' } else { ' ' };
        let start = typed["page ".len()..cursor]
            .rfind(split)
            .map_or("page ".len(), |at| "page ".len() + at + 1);
        let rest = typed[cursor..].find([split, '=']).expect("an equals sign");
        let text = tab_after(&["Bob", "Abba", "Jo Ann"], &typed, back + "=hi".len());
        prop_assert!(text.starts_with(&typed[..start]), "{:?} -> {:?}", typed, text);
        prop_assert!(text.ends_with(&typed[cursor..]), "{:?} -> {:?}", typed, text);
        let commas = text.matches(',').count() - typed.matches(',').count();
        prop_assert!(commas <= 1, "{:?} -> {:?}", typed, text);
        let end = cursor + rest;
        prop_assert_eq!(
            other_names(&typed, &(start..end)),
            other_names(&text, &(start..end + text.len() - typed.len())),
            "{:?} -> {:?}", typed, text
        );
    }
}

#[test]
fn the_ghost_text_shows_the_rest_of_a_player() {
    let mut app = players(&["Bob"]);
    type_and_pause(&mut app, "page Bo");
    let cells = cells_of(&mut app, "page Bob");
    assert_eq!((cells[7].fg, app.input().as_str()), (ghost_fg(), "page Bo"));
}

#[test]
fn the_ghost_text_shows_a_player_in_another_case() {
    let mut app = players(&["Bob"]);
    type_and_pause(&mut app, "page bo");
    assert_eq!(editor_row(&mut app), "page bo \u{2192} Bob");
}

#[test]
fn no_ghost_text_for_one_character_of_a_player() {
    let mut app = players(&["Bob"]);
    assert_eq!(type_for_ghost(&mut app, "page B"), None);
    every_pause(&mut app);
    assert_eq!(editor_row(&mut app), "page B");
}

#[test]
fn shift_tab_shows_the_next_player() {
    let mut app = players(&["Bob", "Ann"]);
    type_text(&mut app, "page ");
    shift_tab(&mut app);
    let ghost = editor_row(&mut app);
    press(&mut app, key(KeyCode::Tab));
    assert_eq!(
        (ghost.as_str(), app.input().as_str()),
        ("page Bob", "page Bob")
    );
}

#[test]
fn the_menu_of_the_players() {
    let mut app = players(&["Bob", "Ann"]);
    type_text(&mut app, "page ");
    ctrl_space(&mut app);
    assert_eq!(
        (
            app.modal().map(mu_tui::modal::Modal::title),
            menu_rows(&app).expect("a menu")
        ),
        (Some("name"), vec!["Ann".to_owned(), "Bob".to_owned()])
    );
}

#[test]
fn no_menu_for_other_game_text() {
    let mut app = players(&["Bob"]);
    type_text(&mut app, "look");
    ctrl_space(&mut app);
    assert!(app.modal().is_none());
}

#[test]
fn no_loose_match_of_a_player() {
    assert_eq!(menu_after(&["Bob"], "page ob"), Vec::<String>::new());
}

#[test]
fn the_menu_leaves_out_a_name_of_the_list() {
    assert_eq!(menu_after(&["Bob", "Ann"], "page ann "), ["Bob"]);
}

#[test]
fn the_menu_leaves_out_a_spaced_name_after_a_name() {
    assert_eq!(menu_after(&["Jo Ann"], "page Bob jo"), Vec::<String>::new());
}

#[test]
fn a_spaced_name_before_other_names() {
    for (typed, left, completed) in [
        ("page jo Bob Carl=hi", 12, "page jo Bob Carl=hi"),
        ("page jo Bob=hi", 7, "page Jo Ann, Bob=hi"),
        ("page jb Bob=hi", 8, "page jb Bob=hi"),
    ] {
        assert_eq!(tab_after(&["Jo Ann"], typed, left), completed);
    }
}

#[test]
fn enter_in_the_menu_accepts_a_player_and_sends_nothing() {
    let mut app = players(&["Bob"]);
    type_text(&mut app, "page b");
    ctrl_space(&mut app);
    let effects = press(&mut app, key(KeyCode::Enter));
    assert_eq!(
        (effects, app.modal().is_none(), app.input()),
        (Vec::new(), true, "page Bob".to_owned())
    );
}

#[test]
fn an_equals_sign_closes_the_menu() {
    let mut app = players(&["Bob"]);
    type_text(&mut app, "page Bob");
    ctrl_space(&mut app);
    let open = app.modal().is_some();
    type_text(&mut app, "=");
    assert_eq!(
        (open, app.modal().is_none(), app.input()),
        (true, true, "page Bob=".to_owned())
    );
}

#[test]
fn a_name_with_text_after_it_gets_no_second_space() {
    let mut app = app(&["alpha/aria", "beta/bryn"]);
    type_text(&mut app, "/disc beta");
    for _ in 0.." beta".len() {
        press(&mut app, key(KeyCode::Left));
    }
    press(&mut app, key(KeyCode::Tab));
    assert_eq!(app.input(), "/world-disconnect beta");
}

#[test]
fn a_reload_changes_the_tabs() {
    let mut app = app(&["alpha/aria"]);
    let tabs = |app: &mut Client| screen(app).remove(0);
    let listed = |app: &mut Client, count: u64, worlds: &[&str]| {
        let asked = update(
            app,
            Msg::Client(ClientEvent::ListChanges {
                instance_id: "i".to_owned().into(),
                count,
            }),
        );
        assert_eq!(asked, [Effect::ListWorlds]);
        let worlds = worlds.iter().map(|world| world_of(world)).collect();
        update(app, Msg::Listed(Ok(worlds)));
    };
    listed(&mut app, 1, &["alpha/aria", "beta/bryn"]);
    let added = tabs(&mut app);
    listed(&mut app, 2, &["beta/bryn"]);
    let removed = tabs(&mut app);
    assert!(
        added.contains("aria")
            && added.contains("bryn")
            && !removed.contains("aria")
            && removed.contains("bryn")
            && app.focused() == Some("beta/bryn"),
        "{added:?} {removed:?}"
    );
}

// Key sequences.

/// Presses each key of `pressed`, and asserts that no key has an effect.
fn press_all(app: &mut Client, pressed: &[KeyEvent]) {
    for each in pressed {
        assert_eq!(press(app, *each), [], "{each:?}");
    }
}

/// Ctrl+G, the default leader key.
fn ctrl_g() -> KeyEvent {
    ctrl('g')
}

fn letter(c: char) -> KeyEvent {
    key(KeyCode::Char(c))
}

/// The statusline of `app` at 80 columns.
fn statusline(app: &Client) -> String {
    mu_tui::statusline::row(app, 80)
}

/// The editor text of `alpha/aria`.
fn aria_input(app: &Client) -> String {
    app.input_of("alpha/aria").unwrap_or_default()
}

#[test]
fn the_default_leader_runs_a_sequence() {
    let mut app = two_worlds();
    press_all(&mut app, &[ctrl_g(), letter('w'), letter('n')]);
    assert_eq!(
        (top(&mut app), app.waiting().is_empty()),
        ("alpha/aria [beta/bryn]".to_owned(), true)
    );
}

#[test]
fn the_leader_changes_the_world() {
    let mut app = two_worlds();
    press_all(&mut app, &[ctrl_g(), letter('w'), letter('n')]);
    assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");
}

#[test]
fn the_old_focus_letter_does_nothing() {
    let mut app = two_worlds();
    press_all(&mut app, &[ctrl_g(), letter('f'), letter('n')]);
    let top = top(&mut app);
    assert!(top.starts_with("[alpha/aria] "), "{top}");
}

#[test]
fn the_leader_from_the_palette() {
    let mut app = two_worlds();
    palette_on(&mut app, 80, 24, "leader-start");
    assert_eq!(press(&mut app, key(KeyCode::Enter)), []);
    let waits = app.modal().is_none() && app.waiting() == [mu_config::Step::Leader];
    press_all(&mut app, &[letter('w'), letter('n')]);
    assert!(waits && top(&mut app) == "alpha/aria [beta/bryn]");
}

#[test]
fn a_later_step_with_a_modifier() {
    let mut app = two_worlds();
    let shift_w = KeyEvent::new(KeyCode::Char('W'), Modifiers::SHIFT);
    press_all(&mut app, &[ctrl_g(), shift_w, letter('n')]);
    assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");
}

#[test]
fn a_sequence_has_no_timeout() {
    let mut app = two_worlds();
    update(&mut app, Msg::Clock(0));
    press_all(&mut app, &[ctrl_g(), letter('w')]);
    update(&mut app, Msg::Clock(3_600_000));
    press_all(&mut app, &[letter('n')]);
    assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");
}

#[test]
fn esc_ends_the_sequence_and_keeps_the_alert() {
    let mut app = two_worlds();
    an_error(&mut app);
    press_all(&mut app, &[ctrl_g(), key(KeyCode::Escape)]);
    let (alert, waiting) = (app.shows_an_alert(), app.waiting().is_empty());
    press_all(&mut app, &[key(KeyCode::Escape)]);
    assert_eq!((alert, waiting, app.shows_an_alert()), (true, true, false));
}

#[test]
fn a_wrong_key_does_nothing() {
    let mut app = two_worlds();
    press_all(&mut app, &[ctrl_g(), letter('x')]);
    let after_x = (
        aria_input(&app),
        app.waiting().is_empty(),
        top(&mut app).replace('*', ""),
    );
    press_all(&mut app, &[letter('n')]);
    assert_eq!(
        (after_x, aria_input(&app)),
        (
            (String::new(), true, "[alpha/aria] beta/bryn".to_owned()),
            "n".to_owned()
        )
    );
}

#[test]
fn ctrl_c_ends_the_sequence() {
    let mut app = two_worlds();
    press_all(&mut app, &[ctrl_g(), ctrl('c')]);
    let (waiting, modal) = (app.waiting().is_empty(), app.modal().is_none());
    let alert = app.shows_an_alert();
    let first = quits(&mut app, ctrl('c'));
    assert_eq!(
        (waiting, modal, alert, first, press(&mut app, ctrl('c'))),
        (true, true, false, false, vec![Effect::Quit])
    );
}

#[test]
fn a_paste_ends_the_sequence() {
    let mut app = two_worlds();
    press_all(&mut app, &[ctrl_g(), letter('w')]);
    update(&mut app, Msg::Terminal(TermEvent::Paste("n".to_owned())));
    assert_eq!(
        (
            app.waiting().is_empty(),
            aria_input(&app),
            top(&mut app).replace('*', "")
        ),
        (true, "n".to_owned(), "[alpha/aria] beta/bryn".to_owned())
    );
}

#[test]
fn output_does_not_end_the_sequence() {
    let mut app = two_worlds();
    press_all(&mut app, &[ctrl_g(), letter('w')]);
    on_event(&mut app, game("alpha/aria", "A breeze blows."));
    press_all(&mut app, &[letter('n')]);
    assert_eq!(top(&mut app).replace('*', ""), "alpha/aria [beta/bryn]");
}

#[test]
fn a_mouse_move_keeps_the_sequence() {
    let mut app = two_worlds();
    draw(&mut app);
    press_all(&mut app, &[ctrl_g(), letter('w')]);
    left(&mut app, MouseEventKind::Moved, 10, 10);
    left(&mut app, MouseEventKind::Up(MouseButton::Left), 10, 10);
    press_all(&mut app, &[letter('n')]);
    assert_eq!(top(&mut app).replace('*', ""), "alpha/aria [beta/bryn]");
}

#[test]
fn a_click_ends_the_sequence() {
    let mut app = two_worlds();
    draw(&mut app);
    press_all(&mut app, &[ctrl_g(), letter('w')]);
    left(&mut app, MouseEventKind::Down(MouseButton::Left), 10, 10);
    left(&mut app, MouseEventKind::Up(MouseButton::Left), 10, 10);
    press_all(&mut app, &[letter('n')]);
    assert_eq!(
        (aria_input(&app), top(&mut app).replace('*', "")),
        ("n".to_owned(), "[alpha/aria] beta/bryn".to_owned())
    );
}

#[test]
fn a_wheel_step_ends_the_sequence() {
    let mut app = two_worlds();
    draw(&mut app);
    press_all(&mut app, &[ctrl_g(), letter('w')]);
    wheel(&mut app, MouseEventKind::ScrollUp);
    assert_eq!(app.waiting(), []);
}

#[test]
fn a_new_configuration_ends_the_sequence() {
    let mut app = two_worlds();
    support::bind_keys(&mut app, &[]);
    press_all(&mut app, &[ctrl_g(), letter('w')]);
    support::bind_keys(
        &mut app,
        &[(mu_config::KeyContext::Panes, &[("alt+x", "client-quit")])],
    );
    assert_eq!(app.waiting(), []);
}

#[test]
fn the_same_configuration_keeps_the_sequence() {
    let mut app = two_worlds();
    support::bind_keys(&mut app, &[]);
    press_all(&mut app, &[ctrl_g(), letter('w')]);
    support::bind_keys(&mut app, &[]);
    press_all(&mut app, &[letter('n')]);
    assert_eq!(top(&mut app), "alpha/aria [beta/bryn]");
}

#[test]
fn the_leader_opens_the_help() {
    let mut app = two_worlds();
    press_all(&mut app, &[ctrl_g(), letter('h')]);
    assert!(help_has(&app, "leader"));
}

#[test]
fn the_leader_opens_a_quote() {
    let mut app = app(&["alpha/aria"]);
    // The search view takes its room from the layout of the last frame.
    screen(&mut app);
    press_all(&mut app, &[ctrl_g(), letter('s')]);
    let effects = press(&mut app, letter('q'));
    assert!(
        matches!(effects.as_slice(), [Effect::SearchLines { .. }]),
        "{effects:?}"
    );
    let view = app.modal().and_then(mu_tui::modal::Modal::search_view);
    let top = view.expect("an open search view").header("alpha/aria");
    assert_eq!(app.modal().map(mu_tui::modal::Modal::title), Some("Search"));
    assert!(top.contains("IC lines"), "{top}");
}

#[test]
fn the_leader_stops_a_send() {
    let mut app = app(&["alpha/aria"]);
    press_all(&mut app, &[ctrl_g(), letter('e'), letter('s')]);
    let warning = support::warning("no send runs for alpha/aria");
    assert!(rows(&mut app).contains(&warning), "{:?}", rows(&mut app));
}

#[test]
fn each_default_chord_still_works() {
    let mut app = two_worlds();
    press(&mut app, alt(KeyCode::Right));
    let moved = top(&mut app) == "alpha/aria [beta/bryn]";
    press(&mut app, key(KeyCode::Function(1)));
    assert!(moved && help_has(&app, "world-next"));
}

#[test]
fn the_hint_after_the_leader() {
    let mut app = two_worlds();
    press_all(&mut app, &[ctrl_g()]);
    assert_eq!(
        statusline(&app),
        "leader: w Worlds  e Editor  p Blocks  t Blocks  l more  s more  h help-toggle  c"
    );
    assert!(
        mu_tui::statusline::row(&app, 200).starts_with(
            "leader: w Worlds  e Editor  p Blocks  t Blocks  l more  s more  h help-toggle  c commands-toggle"
        ),
        "{}",
        mu_tui::statusline::row(&app, 200)
    );
}

#[test]
fn the_hint_after_a_group() {
    let mut app = two_worlds();
    press_all(&mut app, &[ctrl_g(), letter('l')]);
    assert_eq!(
        statusline(&app),
        "leader l: n layout-next  l layout-list  p plan-show  a arrange-start"
    );
}

#[test]
fn a_group_of_more_than_one_kind() {
    let mut app = two_worlds();
    support::bind_keys(
        &mut app,
        &[(
            mu_config::KeyContext::Panes,
            &[("leader x a", "client-quit"), ("leader x b", "world-next")],
        )],
    );
    press_all(&mut app, &[ctrl_g()]);
    assert!(
        mu_tui::statusline::row(&app, 200).ends_with("  x more"),
        "{}",
        statusline(&app)
    );
}

#[test]
fn the_hint_of_a_key_with_an_argument() {
    let mut app = two_worlds();
    support::bind_keys(
        &mut app,
        &[(
            mu_config::KeyContext::Panes,
            &[
                ("leader x 2", "world-switch 2"),
                ("leader x b", "world-switch beta/bryn"),
            ],
        )],
    );
    press_all(&mut app, &[ctrl_g(), letter('x')]);
    let row = mu_tui::statusline::row(&app, 200);
    assert!(
        row.starts_with("leader x: 2 world-switch 2  b world-switch beta/bryn"),
        "{row}"
    );
}

#[test]
fn the_segments_come_back() {
    let mut app = two_worlds();
    let before = statusline(&app);
    press_all(&mut app, &[ctrl_g()]);
    let waiting = statusline(&app);
    press_all(&mut app, &[key(KeyCode::Escape)]);
    assert!(waiting != before && statusline(&app) == before, "{waiting}");
}

#[test]
fn the_help_lists_a_default_sequence() {
    let mut app = two_worlds();
    press(&mut app, key(KeyCode::Function(1)));
    assert!(help_has(&app, "alt+right, alt+down, ctrl+g w n"));
}

/// Whether the help of `app`, with the panes bound to `pairs`, lists `text`.
fn help_after(pairs: &[(&str, &str)], text: &str) -> bool {
    let mut app = two_worlds();
    support::bind_keys(&mut app, &[(mu_config::KeyContext::Panes, pairs)]);
    press(&mut app, key(KeyCode::Function(1)));
    help_has(&app, text)
}

#[test]
fn a_sequence_follows_the_leader_key() {
    assert!(help_after(
        &[("ctrl+o", "leader-start"), ("ctrl+g", "none")],
        "ctrl+o l n"
    ));
}

#[test]
fn a_sequence_with_a_wheel_leader() {
    assert!(help_after(
        &[("wheel-up", "leader-start"), ("ctrl+g", "none")],
        "wheel-up l n"
    ));
}

#[test]
fn a_sequence_with_no_leader_key() {
    assert!(help_after(&[("ctrl+g", "none")], "leader l n"));
}

#[test]
fn a_sequence_cancels_the_second_quit() {
    let mut app = three_lines_sent();
    support::bind_keys(
        &mut app,
        &[(mu_config::KeyContext::Panes, &[("ctrl+o w", "world-next")])],
    );
    press(&mut app, ctrl('c'));
    // The `x` is not a next key, so it ends the wait.
    press_all(&mut app, &[ctrl('o'), letter('x')]);
    assert_eq!(press(&mut app, ctrl('c')), []);
}

#[test]
fn a_sequence_that_completes_nothing_types_nothing() {
    let mut app = two_worlds();
    support::bind_keys(
        &mut app,
        &[(
            mu_config::KeyContext::Panes,
            &[("leader x", "completion-accept")],
        )],
    );
    press_all(&mut app, &[ctrl_g(), letter('x')]);
    assert_eq!(aria_input(&app), "");
}

// The client needs a screen of MIN_COLUMNS and MIN_ROWS.

/// The rows of a screen of `width` by `height` after a draw, with no trailing spaces.
fn rows_sized(app: &mut Client, width: u16, height: u16) -> Vec<String> {
    text_rows(sized(app, width, height).backend().buffer())
}

#[test]
fn a_screen_at_the_minimum() {
    let mut app = two_worlds();
    let rows = rows_sized(&mut app, MIN_COLUMNS, MIN_ROWS);
    assert!(
        rows[7].starts_with("alpha/aria") && rows.iter().all(|row| !row.contains("need 40x8")),
        "{rows:#?}"
    );
}

#[test]
fn a_screen_one_column_too_narrow() {
    let mut app = two_worlds();
    let rows = rows_sized(&mut app, 39, 24);
    assert_eq!(rows[0], "need 40x8, have 39x24");
}

#[test]
fn a_screen_one_row_too_short() {
    let mut app = two_worlds();
    let rows = rows_sized(&mut app, 80, 7);
    assert_eq!(rows[0], "need 40x8, have 80x7");
}

#[test]
fn a_screen_of_one_cell() {
    let mut app = two_worlds();
    assert_eq!(rows_sized(&mut app, 1, 1), ["n"]);
}

#[test]
fn the_screen_grows_back() {
    let mut app = two_worlds();
    rows_sized(&mut app, 30, 24);
    let rows = rows_sized(&mut app, 80, 24);
    assert!(
        rows[23].starts_with("alpha/aria") && rows.iter().all(|row| !row.contains("need 40x8")),
        "{rows:#?}"
    );
}

#[test]
fn only_the_notice_shows_below_the_minimum() {
    for (width, height) in [(39, 24), (80, 7), (1, 1), (39, 7)] {
        let mut app = two_worlds();
        on_event(&mut app, game("alpha/aria", "hello"));
        let rows = rows_sized(&mut app, width, height);
        assert!(rows[1..].iter().all(String::is_empty), "{rows:#?}");
    }
}

#[test]
fn a_screen_of_no_cells_after_the_first_frame_keeps_the_gate() {
    let mut app = two_worlds();
    rows_sized(&mut app, 80, 24);
    sized(&mut app, 0, 0);
    type_text(&mut app, "x");
    assert_eq!(app.input(), "");
}

#[test]
fn keys_before_the_first_frame_act() {
    let mut app = two_worlds();
    type_text(&mut app, "x");
    assert_eq!(app.input(), "x");
}

#[test]
fn a_quit_warning_on_a_small_screen() {
    let mut app = two_worlds();
    type_text(&mut app, "one");
    assert_eq!(
        support::sends_of(&press(&mut app, key(KeyCode::Enter))),
        [("alpha/aria", "one")]
    );
    rows_sized(&mut app, 30, 24);
    assert_eq!(press(&mut app, ctrl('c')), []);
    let rows = rows_sized(&mut app, 30, 24);
    assert_eq!(rows[0], "1 unsent; ctrl+c again quits");
}

#[test]
fn a_quit_hint_on_a_small_screen() {
    let mut app = two_worlds();
    rows_sized(&mut app, 30, 24);
    assert!(!quits_at(&mut app, 0, ctrl('c')));
    let hint = rows_sized(&mut app, 30, 24)[0].clone();
    tick(&mut app, 2000);
    let after = rows_sized(&mut app, 30, 24)[0].clone();
    assert_eq!(
        (hint.as_str(), after.as_str()),
        ("press ctrl+c again to quit", "need 40x8, have 30x24")
    );
}

#[test]
fn a_quit_command_warning_on_a_small_screen() {
    let mut app = one_line_waits();
    assert_eq!(run_command(&mut app, "/client-quit"), []);
    rows_sized(&mut app, 80, 24);
    let rows = rows_sized(&mut app, 30, 24);
    assert!(
        rows[0].starts_with("1 unsent; quit again drops"),
        "{rows:#?}"
    );
}

// A resize below the minimum closes a modal, and output still arrives.

#[test]
fn the_help_closes() {
    let mut app = two_worlds();
    rows_sized(&mut app, 80, 24);
    type_text(&mut app, "draft");
    press(&mut app, key(KeyCode::Function(1)));
    assert!(app.modal().is_some());
    rows_sized(&mut app, 30, 24);
    rows_sized(&mut app, 80, 24);
    assert_eq!(
        (app.modal().is_none(), app.input().as_str()),
        (true, "draft")
    );
}

#[test]
fn output_arrives_on_a_small_screen() {
    let mut app = two_worlds();
    rows_sized(&mut app, 30, 24);
    on_event(&mut app, game("alpha/aria", "ping"));
    rows_sized(&mut app, 80, 24);
    let rows = pane_rows(&mut app);
    let newest = rows.iter().rev().find(|row| !row.is_empty());
    assert_eq!(newest.map(String::as_str), Some("ping"), "{rows:#?}");
}

// Below the minimum only quit acts.

#[test]
fn typing_does_nothing() {
    let mut app = two_worlds();
    rows_sized(&mut app, 80, 24);
    type_text(&mut app, "draft");
    rows_sized(&mut app, 30, 24);
    let mut effects = Vec::new();
    for c in "hi".chars() {
        effects.extend(press(&mut app, key(KeyCode::Char(c))));
    }
    effects.extend(press(&mut app, key(KeyCode::Enter)));
    rows_sized(&mut app, 80, 24);
    assert_eq!((effects, app.input().as_str()), (vec![], "draft"));
}

#[test]
fn a_paste_does_nothing() {
    let mut app = two_worlds();
    rows_sized(&mut app, 30, 24);
    let effects = update(
        &mut app,
        Msg::Terminal(TermEvent::Paste("hello".to_owned())),
    );
    rows_sized(&mut app, 80, 24);
    assert_eq!((effects, app.input().as_str()), (vec![], ""));
}

#[test]
fn a_key_sequence_ends() {
    let mut app = two_worlds();
    rows_sized(&mut app, 80, 24);
    press(&mut app, ctrl('g'));
    assert_ne!(app.waiting(), []);
    rows_sized(&mut app, 30, 24);
    press(&mut app, key(KeyCode::Char('h')));
    rows_sized(&mut app, 80, 24);
    assert_eq!((app.waiting().is_empty(), app.input().as_str()), (true, ""));
    type_text(&mut app, "h");
    assert_eq!(app.input(), "h");
}

#[test]
fn the_line_is_sent_while_a_quit_waits() {
    let mut app = two_worlds();
    type_text(&mut app, "one");
    press(&mut app, key(KeyCode::Enter));
    rows_sized(&mut app, 30, 24);
    assert_eq!(press(&mut app, ctrl('c')), []);
    sent(&mut app, "alpha/aria", "one");
    assert_eq!(
        rows_sized(&mut app, 30, 24)[0],
        "press ctrl+c again to quit"
    );
}

#[test]
fn another_key_cancels_a_quit() {
    let mut app = two_worlds();
    type_text(&mut app, "one");
    press(&mut app, key(KeyCode::Enter));
    rows_sized(&mut app, 30, 24);
    assert_eq!(press(&mut app, ctrl('c')), []);
    let hint = rows_sized(&mut app, 30, 24)[0].clone();
    assert_eq!(press(&mut app, key(KeyCode::Char('x'))), []);
    let cancelled = rows_sized(&mut app, 30, 24)[0].clone();
    assert_eq!(press(&mut app, ctrl('c')), []);
    let again = rows_sized(&mut app, 30, 24)[0].clone();
    assert_eq!(
        [hint.as_str(), cancelled.as_str(), again.as_str()],
        [
            "1 unsent; ctrl+c again quits",
            "need 40x8, have 30x24",
            "1 unsent; ctrl+c again quits"
        ]
    );
}

#[test]
fn another_key_cancels_a_quit_command() {
    let mut app = two_worlds();
    type_text(&mut app, "one");
    press(&mut app, key(KeyCode::Enter));
    type_text(&mut app, "/client-quit");
    assert_eq!(press(&mut app, key(KeyCode::Enter)), []);
    rows_sized(&mut app, 30, 24);
    assert_eq!(press(&mut app, key(KeyCode::Char('x'))), []);
    assert_eq!(press(&mut app, ctrl('c')), []);
}

#[test]
fn a_small_screen_ends_a_selection() {
    let mut app = two_worlds();
    on_event(&mut app, game("alpha/aria", "hello there"));
    rows_sized(&mut app, 80, 24);
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), 0, 2);
    mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), 5, 2);
    rows_sized(&mut app, 30, 24);
    rows_sized(&mut app, 80, 24);
    let effects = mouse(&mut app, MouseEventKind::Up(MouseButton::Left), 5, 2);
    assert_eq!(effects, []);
}

#[test]
fn quit_acts_on_a_small_screen() {
    let mut app = two_worlds();
    rows_sized(&mut app, 30, 24);
    let first = quits(&mut app, ctrl('c'));
    assert_eq!(
        (first, press(&mut app, ctrl('c'))),
        (false, vec![Effect::Quit])
    );
}

// A small screen ends an edit of the layout.

#[test]
fn a_small_screen_ends_arrange_mode() {
    let mut app = laptop_with(sidebar_lines());
    draw(&mut app);
    press(&mut app, alt(KeyCode::Char('l')));
    assert!(app.arranges());
    // The letter c picks the notices, and > makes the block larger.
    type_text(&mut app, "c>");
    assert_ne!(app.layout().lines(), support::sidebar_place());
    rows_sized(&mut app, 30, 24);
    assert!(!app.arranges());
    let rows = rows_sized(&mut app, 80, 24);
    assert_eq!(app.layout().lines(), support::sidebar_place());
    assert!(
        rows.iter()
            .any(|row| row.contains("small, so arrange mode")),
        "{rows:#?}"
    );
    assert!(
        app.notices()
            .iter()
            .any(|notice| notice.contains("the screen was too small")),
        "{:?}",
        app.notices()
    );
}

#[test]
fn a_small_screen_ends_a_drag() {
    let mut app = laptop_with(sidebar_lines());
    draw(&mut app);
    mouse(&mut app, MouseEventKind::Down(MouseButton::Left), 55, 5);
    mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), 45, 5);
    draw(&mut app);
    assert_ne!(app.layout().lines(), support::sidebar_place());
    rows_sized(&mut app, 30, 24);
    let notices = block_rows(&mut app, "notices").join(" ");
    assert!(notices.contains("small, so the drag ended"), "{notices}");
    mouse(&mut app, MouseEventKind::Drag(MouseButton::Left), 40, 5);
    let effects = mouse(&mut app, MouseEventKind::Up(MouseButton::Left), 40, 5);
    assert_eq!(effects, []);
    assert_eq!(app.layout().lines(), support::sidebar_place());
}

// The catch-up: the replay of the journal after a reset.

/// Gives `app` the items of the event stream.
fn stream(app: &mut Client, items: impl IntoIterator<Item = ClientEvent>) {
    for item in items {
        update(app, Msg::Client(item));
    }
}

/// The events `seqs` of `alpha/aria`.
fn events(seqs: std::ops::RangeInclusive<u64>) -> impl Iterator<Item = ClientEvent> {
    seqs.map(|seq| support::numbered("alpha/aria", seq))
}

/// Two worlds after a Reset to the events 1 to 200, with the events 1 to 50 read.
fn in_a_catch_up() -> Client {
    let mut app = two_worlds();
    stream(&mut app, [reset_to(1, 200)]);
    stream(&mut app, events(1..=50));
    app
}

/// Whether a row of `rows` holds `text`.
fn holds(rows: &[String], text: &str) -> bool {
    rows.iter().any(|row| row.contains(text))
}

#[test]
fn a_reset_closes_the_list_of_commands() {
    let mut app = two_worlds();
    run_command(&mut app, "/commands-toggle");
    assert!(app.modal().is_some());
    stream(&mut app, [reset_to(1, 3)]);
    stream(&mut app, events(1..=3));
    assert!(app.modal().is_none());
    assert!(top(&mut app).starts_with("[alpha/aria]"));
}

#[test]
fn a_catch_up_gives_the_waiting_texts_back() {
    let mut app = three_lines_sent();
    stream(&mut app, [reset_to(1, 3)]);
    stream(&mut app, events(1..=3));
    assert_eq!(app.input(), "two");
    up(&mut app);
    assert_eq!(app.input(), "three");
}

#[test]
fn the_box_of_a_catch_up() {
    let mut app = in_a_catch_up();
    let terminal = sized(&mut app, 80, 24);
    let rows = text_rows(terminal.backend().buffer());
    let bar = "█".repeat(10) + &"░".repeat(30);
    let frame = [
        format!("{:18}╭loading the journal{}╮", "", "─".repeat(23)),
        format!("{:18}│ {bar} │", ""),
        format!("{:18}│ {:<40} │", "", "50 of 200 events"),
        format!("{:18}│ {:40} │", "", ""),
        format!("{:18}╰{}╯", "", "─".repeat(42)),
    ];
    assert_eq!(rows[10..15], frame, "{rows:#?}");
    assert!(
        rows[..10].iter().chain(&rows[15..]).all(String::is_empty),
        "{rows:#?}"
    );
    assert!(!terminal.backend().cursor_visible());
}

#[test]
fn the_look_of_the_box_of_a_catch_up() {
    let mut app = in_a_catch_up();
    press(&mut app, ctrl('c'));
    insta::assert_snapshot!(look(&mut app));
}

#[test]
fn each_part_of_the_box_has_its_style() {
    let mut app = two_worlds();
    let mut reply = config_with(TWO_EDITORS, &[], "{world}", &[], &[]);
    for (part, color) in [
        ("modal", "green"),
        ("modal-frame", "blue"),
        ("modal-title", "magenta"),
        ("notice-warning", "yellow"),
    ] {
        reply
            .theme
            .insert(format!("{part}.fg"), format!("\"{color}\""));
    }
    app.apply_config(reply);
    stream(&mut app, [reset_to(1, 200)]);
    stream(&mut app, events(1..=50));
    press(&mut app, ctrl('c'));
    let frame = vec![(Color::Blue, Modifier::empty()); 30];
    let title = vec![(Color::Magenta, Modifier::BOLD); 19];
    assert_eq!(looks(&cells_in_box(&mut app, "╭")), frame[..1]);
    assert_eq!(looks(&cells_in_box(&mut app, "loading the journal")), title);
    assert_eq!(looks(&cells_in_box(&mut app, &"█".repeat(10))), title[..10]);
    assert_eq!(looks(&cells_in_box(&mut app, &"░".repeat(30))), frame);
    assert_eq!(
        looks(&cells_in_box(&mut app, "50 of 200 events")),
        vec![(Color::Green, Modifier::empty()); 16]
    );
    assert_eq!(
        looks(&cells_in_box(&mut app, "press ctrl+c")),
        vec![(Color::Yellow, Modifier::empty()); 12]
    );
}

/// The cells of `text` in the box of a catch-up, on a screen of 80 by 24.
fn cells_in_box(app: &mut Client, text: &str) -> Vec<Cell> {
    let terminal = sized(app, 80, 24);
    let buffer = terminal.backend().buffer();
    let count = text.chars().count();
    let (width, count) = (80, u16::try_from(count).unwrap());
    (0..24)
        .flat_map(|y| (0..=width - count).map(move |x| (x, y)))
        .map(|(x, y)| (x..x + count).map(|x| buffer[(x, y)].clone()).collect())
        .find(|cells: &Vec<Cell>| cells.iter().map(Cell::symbol).collect::<String>() == text)
        .unwrap_or_else(|| panic!("no cells hold {text:?}"))
}

#[test]
fn the_box_counts_the_numbers_of_dropped_events() {
    let mut app = two_worlds();
    stream(&mut app, [reset_to(1, 6)]);
    stream(&mut app, events(1..=2));
    stream(
        &mut app,
        [
            ClientEvent::Lost(mu_client::LostCause::Ended),
            ClientEvent::Resumed { last_seq: 9 },
        ],
    );
    stream(&mut app, events(5..=5));
    let rows = screen(&mut app);
    assert!(holds(&rows, "5 of 9 events"), "{rows:#?}");
}

#[test]
fn the_box_at_the_greatest_number() {
    let mut app = two_worlds();
    stream(&mut app, [reset_to(u64::MAX - 1, u64::MAX)]);
    let rows = screen(&mut app);
    assert!(holds(&rows, "0 of "), "{rows:#?}");
}

#[test]
fn the_box_before_the_first_event() {
    let mut app = two_worlds();
    stream(&mut app, [reset_to(901, 1000)]);
    let rows = screen(&mut app);
    assert!(
        holds(&rows, "0 of 100 events") && holds(&rows, "░") && !holds(&rows, "█"),
        "{rows:#?}"
    );
}

#[test]
fn the_box_counts_from_the_oldest_event() {
    let mut app = two_worlds();
    stream(&mut app, [reset_to(901, 1000)]);
    stream(&mut app, events(901..=925));
    let rows = screen(&mut app);
    assert!(holds(&rows, "25 of 100 events"), "{rows:#?}");
}

#[test]
fn the_box_on_the_smallest_screen() {
    let mut app = in_a_catch_up();
    let rows = rows_sized(&mut app, MIN_COLUMNS, MIN_ROWS);
    assert!(
        rows[2].starts_with("╭loading the journal") && rows[2].ends_with('╮'),
        "{rows:#?}"
    );
    assert!(holds(&rows, "█") && holds(&rows, "50 of 200 events"));
    assert!(
        rows[6].starts_with('╰') && rows[6].ends_with('╯'),
        "{rows:#?}"
    );
}

#[test]
fn a_catch_up_on_a_screen_under_the_minimum() {
    let mut app = in_a_catch_up();
    let rows = rows_sized(&mut app, 39, 24);
    assert_eq!(rows[0], "need 40x8, have 39x24");
    assert!(rows[1..].iter().all(String::is_empty), "{rows:#?}");
}

#[test]
fn the_box_shows_the_hint_of_a_quit() {
    let mut app = in_a_catch_up();
    press(&mut app, ctrl('c'));
    let rows = screen(&mut app);
    assert!(holds(&rows, "│ press ctrl+c again to quit"), "{rows:#?}");
}

#[test]
fn the_box_counts_the_texts_that_wait() {
    let mut app = two_worlds();
    assert_eq!(
        support::sends_of(&run_command(&mut app, "one")),
        [("alpha/aria", "one")]
    );
    stream(&mut app, [reset_to(1, 200)]);
    press(&mut app, ctrl('c'));
    let rows = screen(&mut app);
    assert!(holds(&rows, "│ 1 unsent; ctrl+c again quits"), "{rows:#?}");
}

#[test]
fn the_box_shows_disconnected() {
    let mut app = two_worlds();
    stream(&mut app, [reset_to(1, 6)]);
    stream(&mut app, events(1..=2));
    stream(&mut app, [ClientEvent::Lost(mu_client::LostCause::Ended)]);
    let rows = screen(&mut app);
    assert!(
        holds(&rows, "2 of 6 events") && holds(&rows, "│ disconnected"),
        "{rows:#?}"
    );
    stream(&mut app, [ClientEvent::Resumed { last_seq: 8 }]);
    let rows = screen(&mut app);
    assert!(
        holds(&rows, "2 of 8 events") && !holds(&rows, "disconnected"),
        "{rows:#?}"
    );
}

#[test]
fn the_box_names_the_cause_of_a_lost_server() {
    let mut app = two_worlds();
    stream(&mut app, [reset_to(1, 6)]);
    stream(&mut app, events(1..=2));
    let error = mu_client::ClientError::NoAnswer {
        limit: std::time::Duration::from_secs(15),
    };
    stream(
        &mut app,
        [ClientEvent::Lost(mu_client::LostCause::Failed(error))],
    );
    let rows = screen(&mut app);
    // The cause is longer than one row of the box, so it takes the next one.
    assert!(
        holds(&rows, "│ disconnected: the server gave no answer") && holds(&rows, "│ in 15 s"),
        "{rows:#?}"
    );
}

#[test]
fn a_refusal_takes_the_place_of_the_cause_in_the_box() {
    let mut app = in_a_catch_up();
    let refused = mu_client::NotAccepted(
        "the key of the server is not the key of home-server.example.com: run mu pair on its \
         host, and then mu join here"
            .to_owned(),
    );
    stream(&mut app, [ClientEvent::Lost(mu_client::LostCause::Ended)]);
    stream(&mut app, [ClientEvent::NotAccepted(refused)]);
    let rows = screen(&mut app);
    assert!(
        holds(&rows, "│ join here") && !holds(&rows, "closed the"),
        "{rows:#?}"
    );
}

#[test]
fn a_second_end_keeps_the_first_cause_in_the_box() {
    let mut app = in_a_catch_up();
    stream(&mut app, [ClientEvent::Lost(mu_client::LostCause::Ended)]);
    let error = mu_client::ClientError::NoAnswer {
        limit: std::time::Duration::from_secs(15),
    };
    stream(
        &mut app,
        [ClientEvent::Lost(mu_client::LostCause::Failed(error))],
    );
    let rows = screen(&mut app);
    assert!(
        holds(&rows, "closed the") && !holds(&rows, "no answer"),
        "{rows:#?}"
    );
}

#[test]
fn a_cause_too_long_for_the_screen_ends_with_an_ellipsis() {
    let mut app = in_a_catch_up();
    let refused = mu_client::NotAccepted("no such device. ".repeat(20));
    stream(&mut app, [ClientEvent::NotAccepted(refused)]);
    let rows = rows_sized(&mut app, MIN_COLUMNS, MIN_ROWS);
    assert!(holds(&rows, "…"), "{rows:#?}");
    // The frame of the box stays on the screen.
    assert!(rows[7].starts_with('╰'), "{rows:#?}");
}

#[test]
fn the_hint_shows_in_place_of_disconnected() {
    let mut app = in_a_catch_up();
    stream(&mut app, [ClientEvent::Lost(mu_client::LostCause::Ended)]);
    press(&mut app, ctrl('c'));
    let rows = screen(&mut app);
    assert!(
        holds(&rows, "press ctrl+c again to quit") && !holds(&rows, "disconnected"),
        "{rows:#?}"
    );
}

// The list of the players of a game.

#[test]
fn players_refresh_asks_for_the_current_world() {
    let mut app = two_worlds();
    assert_eq!(
        support::run_command(&mut app, "/players-refresh"),
        [Effect::RefreshPlayerNames {
            world: "alpha/aria".to_owned()
        }]
    );
}

#[test]
fn players_refresh_asks_for_the_world_it_names() {
    let mut app = two_worlds();
    assert_eq!(
        support::run_command(&mut app, "/players-refresh beta/bryn"),
        [Effect::RefreshPlayerNames {
            world: "beta/bryn".to_owned()
        }]
    );
}

#[test]
fn a_hidden_line_gives_no_missing_output_notice() {
    let mut app = two_worlds();
    on_event(
        &mut app,
        game_event("alpha/aria", "Ann   01:23   0s", &["__player_names"]),
    );
    let screen = screen(&mut app);
    assert!(
        !screen
            .iter()
            .any(|row| row.contains("Ann") || row.contains("no output of the layout")),
        "{screen:?}"
    );
}

#[test]
fn a_hidden_line_does_not_mark_its_world() {
    let mut app = two_worlds();
    // The greetings left no mark on the current world, and the other world has one.
    support::run_command(&mut app, "/world-switch beta/bryn");
    support::run_command(&mut app, "/world-switch alpha/aria");
    on_event(
        &mut app,
        game_event("beta/bryn", "hidden", &["__player_names"]),
    );
    let hidden = top(&mut app);
    on_event(&mut app, game("beta/bryn", "A bell rings."));
    assert_eq!(
        (hidden.contains("bryn*"), top(&mut app).contains("bryn*")),
        (false, true),
        "{hidden:?}"
    );
}

#[test]
fn a_person_before_the_first_page() {
    let mut app = with_name_commands(app(&["alpha/aria"]));
    on_event(
        &mut app,
        ClientEvent::Event(Event {
            world: "alpha/aria".to_owned(),
            kind: EventKind::EVENT_KIND_LINE.into(),
            source: Source::SOURCE_GAME.into(),
            text: "Bob   01:23   0s".to_owned(),
            streams: vec!["__player_names".to_owned()],
            listed_names: vec!["Bob".to_owned()],
            ..Default::default()
        }),
    );
    draw(&mut app);
    support::type_text(&mut app, "page bo");
    press(&mut app, key(KeyCode::Tab));
    let screen = screen(&mut app);
    assert!(
        screen.iter().any(|row| row.contains("page Bob")),
        "{screen:?}"
    );
}

// A layout with no `main`: the pane of the world is the first output of the plan, or the output
// in front of its stack.

/// The layout of the scenarios of the scroll keys in a layout with no `main`.
const NO_MAIN_SCROLL: &[&str] = &[
    "output as side",
    "editor below side",
    "output as chat right of side",
    "[outputs.side]",
    r#"show = ["main", "notices"]"#,
    "[outputs.chat]",
    r#"show = ["main"]"#,
];

/// The texts of the rows of the pane of `name` below its title row, with no scroll bar.
fn pane_texts(app: &mut Client, name: &str) -> Vec<String> {
    pane_lines(app, name)
        .into_iter()
        .map(|row| row.split("  ").next().unwrap_or_default().to_owned())
        .collect()
}

/// A client of `alpha/aria` with the layout `lines`, after `count` lines of the game whose texts
/// are their numbers.
fn numbered_in(lines: &[&str], count: u32) -> Client {
    let mut app = app(&["alpha/aria"]);
    with_layout(&mut app, lines);
    for n in 1..=count {
        on_event(&mut app, game("alpha/aria", &n.to_string()));
    }
    draw(&mut app);
    app
}

#[test]
fn page_up_in_a_layout_with_no_main() {
    let mut app = numbered_in(NO_MAIN_SCROLL, 40);
    assert_eq!(pane_texts(&mut app, "side").last().unwrap(), "40");
    press(&mut app, key(KeyCode::PageUp));
    let side = pane_texts(&mut app, "side");
    assert!(!side.contains(&"40".to_owned()), "{side:?}");
    assert_eq!(pane_texts(&mut app, "chat").last().unwrap(), "40");
}

#[test]
fn enter_returns_the_pane_of_the_world_to_the_bottom_in_a_layout_with_no_main() {
    let mut app = numbered_in(NO_MAIN_SCROLL, 40);
    press(&mut app, key(KeyCode::PageUp));
    let side = pane_texts(&mut app, "side");
    assert!(!side.contains(&"40".to_owned()), "{side:?}");
    type_text(&mut app, "hi");
    press(&mut app, key(KeyCode::Enter));
    on_event(&mut app, event("alpha/aria", Source::SOURCE_PLAYER, "hi"));
    on_event(&mut app, game("alpha/aria", "You say, \"hi\""));
    assert_eq!(
        pane_texts(&mut app, "side").last().unwrap(),
        "You say, \"hi\""
    );
}

#[test]
fn top_in_a_layout_with_no_main() {
    let mut app = numbered_in(NO_MAIN_SCROLL, 40);
    press(&mut app, alt(KeyCode::Home));
    assert_eq!(pane_texts(&mut app, "side")[0], "1");
}

// The pane that the wheel and the scroll keys move.

/// The layout of the scenario "The wheel over another pane".
const THREE_OUTPUTS: &[&str] = &[
    "output",
    "editor below main",
    "output as chat right of main",
    "output as dm below chat",
    "[outputs.chat]",
    r#"show = ["main"]"#,
    "[outputs.dm]",
    r#"show = ["main"]"#,
];

/// The layout of the scenario "The wheel over an output with no line".
const EMPTY_DM: &[&str] = &[
    "output",
    "editor below main",
    "output as chat right of main",
    "output as dm below chat",
    "[outputs.chat]",
    r#"show = ["main"]"#,
    "[outputs.dm]",
    r#"show = ["pages"]"#,
];

/// The layout of the scenario "The wheel over a stack". `chat` is in front at the start.
const STACKED_OUTPUTS: &[&str] = &[
    "output",
    "editor below main",
    "output as chat right of main",
    "output as dm with chat",
    "[outputs.chat]",
    r#"show = ["main"]"#,
    "[outputs.dm]",
    r#"show = ["main"]"#,
];

/// The layout of the scenario "Another output in front of main". `main` is in front at the start.
const STACKED_MAIN: &[&str] = &[
    "output",
    "editor below main",
    "output as chat with main",
    "[outputs.chat]",
    r#"show = ["main"]"#,
];

/// The number on the last row of the pane of `name`.
fn newest(app: &mut Client, name: &str) -> String {
    pane_texts(app, name).pop().unwrap_or_default()
}

/// Turns the wheel one step of `kind` over the row `row` of the pane of `name`, from its title row.
fn wheel_over(app: &mut Client, kind: MouseEventKind, name: &str, row: u16) -> Vec<Effect> {
    let (left, _, top, _) = rect_of(app, name);
    let mouse = MouseEvent {
        kind,
        column: left,
        row: top - 1 + row,
        modifiers: Modifiers::NONE,
    };
    update(app, Msg::Terminal(TermEvent::Mouse(mouse)))
}

/// The names in the title rows that are in reverse.
fn reversed_titles(app: &mut Client) -> Vec<String> {
    let buffer = draw(app);
    let solved = mu_tui::solved(app, 80, 24);
    let titles = solved.panes.iter().filter(|pane| pane.title);
    titles
        .map(|pane| {
            (pane.area.x..pane.area.x + pane.area.width)
                .map(|x| &buffer[(x, pane.area.y)])
                .filter(|cell| cell.modifier.contains(Modifier::REVERSED))
                .map(Cell::symbol)
                .collect::<String>()
        })
        .filter(|name| !name.is_empty())
        .collect()
}

/// Binds `key` to `entry` in the layout `lines`.
fn with_layout_and_key(app: &mut Client, lines: &[&str], key: &str, entry: &str) {
    let mut config = config_with(lines, &[], "{world}", &["world", "state"], &["idle"]);
    config.bindings = vec![mu_proto::Binding {
        key: key.to_owned(),
        entry: entry.to_owned(),
        ..Default::default()
    }];
    config.revision.push_str(entry);
    app.apply_config(config);
}

#[test]
fn the_wheel_over_another_pane() {
    let mut app = numbered_in(THREE_OUTPUTS, 40);
    assert_eq!(wheel_over(&mut app, MouseEventKind::ScrollUp, "dm", 3), []);
    assert_eq!(
        ["main", "chat", "dm"].map(|name| newest(&mut app, name)),
        ["40", "40", "37"]
    );
}

#[test]
fn the_wheel_over_a_title_row() {
    let mut app = numbered_in(THREE_OUTPUTS, 40);
    wheel_over(&mut app, MouseEventKind::ScrollUp, "dm", 0);
    assert_eq!(
        ["main", "chat", "dm"].map(|name| newest(&mut app, name)),
        ["40", "40", "37"]
    );
}

#[test]
fn the_wheel_over_a_stack() {
    let mut app = numbered_in(STACKED_OUTPUTS, 40);
    run_command(&mut app, "/pane-next");
    draw(&mut app);
    wheel_over(&mut app, MouseEventKind::ScrollUp, "dm", 3);
    let dm = newest(&mut app, "dm");
    run_command(&mut app, "/pane-next");
    assert_eq!(
        (dm.as_str(), newest(&mut app, "chat").as_str()),
        ("37", "40")
    );
}

#[test]
fn the_wheel_over_a_pane_with_tabs() {
    let mut app = app(&["alpha/aria"]);
    with_layout(
        &mut app,
        &[
            "output",
            "editor below main",
            "output as dm right of main",
            "[outputs.dm]",
            r#"show = ["main"]"#,
            r#"group = "stream""#,
        ],
    );
    for n in 1..=40 {
        on_event(&mut app, game("alpha/aria", &n.to_string()));
    }
    let title = block_rows(&mut app, "dm").remove(0);
    assert!(title.starts_with("[dm] | [all]"), "{title}");
    wheel_over(&mut app, MouseEventKind::ScrollUp, "dm", 3);
    let last = block_rows(&mut app, "dm").pop().unwrap();
    assert!(last.starts_with("37 "), "{last}");
}

#[test]
fn the_wheel_over_the_editor() {
    let mut app = numbered_in(THREE_OUTPUTS, 40);
    press(&mut app, alt(KeyCode::Char('s')));
    press(&mut app, alt(KeyCode::Char('s')));
    assert_eq!(reversed_titles(&mut app), ["[dm]"]);
    wheel_over(&mut app, MouseEventKind::ScrollUp, "editor", 0);
    assert_eq!(
        ["main", "chat", "dm"].map(|name| newest(&mut app, name)),
        ["37", "40", "40"]
    );
}

#[test]
fn the_wheel_over_an_output_with_no_line() {
    let mut app = numbered_in(EMPTY_DM, 40);
    wheel_over(&mut app, MouseEventKind::ScrollUp, "dm", 3);
    assert_eq!(
        ["main", "chat"].map(|name| newest(&mut app, name)),
        ["40", "40"]
    );
}

#[test]
fn another_scroll_entry_on_the_wheel() {
    let mut app = numbered_in(THREE_OUTPUTS, 40);
    with_layout_and_key(&mut app, THREE_OUTPUTS, "wheel-up", "scroll-top");
    draw(&mut app);
    wheel_over(&mut app, MouseEventKind::ScrollUp, "dm", 3);
    assert_eq!(
        (
            pane_texts(&mut app, "dm")[0].as_str(),
            newest(&mut app, "main").as_str()
        ),
        ("1", "40")
    );
}

#[test]
fn another_entry_on_the_wheel() {
    let mut app = two_worlds();
    let mut lines = THREE_OUTPUTS.to_vec();
    // The sentences of a layout come before its tables.
    lines.insert(4, "tabs above main");
    with_layout_and_key(&mut app, &lines, "wheel-down", "world-next");
    let before = top(&mut app);
    assert!(before.contains("[alpha/aria]"), "{before}");
    wheel_over(&mut app, MouseEventKind::ScrollDown, "dm", 3);
    let after = top(&mut app);
    assert!(after.contains("[beta/bryn]"), "{after}");
}

#[test]
fn a_wheel_step_with_an_argument() {
    let mut app = two_worlds();
    let mut lines = THREE_OUTPUTS.to_vec();
    // The sentences of a layout come before its tables.
    lines.insert(4, "tabs above main");
    with_layout_and_key(&mut app, &lines, "wheel-down", "world-switch beta/bryn");
    let before = top(&mut app);
    assert!(before.contains("[alpha/aria]"), "{before}");
    wheel_over(&mut app, MouseEventKind::ScrollDown, "dm", 3);
    let after = top(&mut app);
    assert!(after.contains("[beta/bryn]"), "{after}");
}

#[test]
fn the_wheel_keeps_the_pane_of_the_scroll_keys() {
    let mut app = numbered_in(THREE_OUTPUTS, 60);
    wheel_over(&mut app, MouseEventKind::ScrollUp, "dm", 3);
    press(&mut app, key(KeyCode::PageUp));
    assert_eq!(newest(&mut app, "dm"), "57");
    assert_ne!(newest(&mut app, "main"), "60");
}

#[test]
fn the_scroll_keys_move_the_chosen_pane() {
    let mut app = numbered_in(THREE_OUTPUTS, 40);
    press(&mut app, alt(KeyCode::Char('s')));
    press(&mut app, key(KeyCode::PageUp));
    assert_eq!(
        ["main", "dm"].map(|name| newest(&mut app, name)),
        ["40", "40"]
    );
    assert_ne!(newest(&mut app, "chat"), "40");
}

#[test]
fn a_typed_scroll_command_moves_the_chosen_pane() {
    let mut app = numbered_in(THREE_OUTPUTS, 40);
    press(&mut app, alt(KeyCode::Char('s')));
    run_command(&mut app, "/scroll-top");
    assert_eq!(
        (
            pane_texts(&mut app, "chat")[0].as_str(),
            newest(&mut app, "main").as_str()
        ),
        ("1", "40")
    );
}

#[test]
fn the_chosen_pane_has_no_line() {
    let mut app = numbered_in(EMPTY_DM, 40);
    press(&mut app, alt(KeyCode::Char('s')));
    press(&mut app, alt(KeyCode::Char('s')));
    assert_eq!(reversed_titles(&mut app), ["[dm]"]);
    press(&mut app, key(KeyCode::PageUp));
    assert_eq!(
        ["main", "chat"].map(|name| newest(&mut app, name)),
        ["40", "40"]
    );
}

#[test]
fn another_output_in_front_of_main() {
    let mut app = numbered_in(STACKED_MAIN, 40);
    run_command(&mut app, "/pane-next");
    assert_eq!(block_rows(&mut app, "chat")[0], "main [chat]");
    press(&mut app, key(KeyCode::PageUp));
    let chat = block_rows(&mut app, "chat").pop().unwrap();
    run_command(&mut app, "/pane-next");
    let main = block_rows(&mut app, "main").pop().unwrap();
    assert!(
        !chat.starts_with("40") && main.starts_with("40"),
        "{chat} {main}"
    );
}

#[test]
fn the_screen_has_no_room_for_main() {
    let mut app = app(&["alpha/aria"]);
    with_layout(
        &mut app,
        &[
            "output as chat",
            "editor right of chat",
            "editor as e2 below editor",
            "editor as e3 below e2",
            "editor as e4 below e3",
            "tabs below e4",
            "output below tabs",
            "[outputs.chat]",
            r#"show = ["main"]"#,
        ],
    );
    for n in 1..=40 {
        on_event(&mut app, game("alpha/aria", &n.to_string()));
    }
    draw_sized(&mut app, MIN_ROWS);
    let solved = mu_tui::solved(&app, 80, MIN_ROWS);
    let shown = |name: &str| solved.pane_of(&block(name)).is_some();
    assert_eq!((shown("chat"), shown("main")), (true, false), "{solved:#?}");
    let newest = |app: &mut Client| {
        let buffer = draw_sized(app, MIN_ROWS);
        (0..MIN_ROWS).any(|y| support::text_row(app, &buffer, y, 0..80).starts_with("40"))
    };
    assert!(newest(&mut app));
    press(&mut app, key(KeyCode::PageUp));
    assert!(!newest(&mut app));
}

#[test]
fn the_next_output_pane() {
    let mut app = numbered_in(THREE_OUTPUTS, 40);
    assert_eq!(press(&mut app, alt(KeyCode::Char('s'))), []);
    assert_eq!(reversed_titles(&mut app), ["[chat]"]);
}

#[test]
fn around_the_end() {
    let mut app = numbered_in(THREE_OUTPUTS, 40);
    for _ in 0..3 {
        press(&mut app, alt(KeyCode::Char('s')));
    }
    press(&mut app, key(KeyCode::PageUp));
    assert_ne!(newest(&mut app, "main"), "40");
}

#[test]
fn a_stack_is_one_pane() {
    let mut app = numbered_in(STACKED_OUTPUTS, 40);
    press(&mut app, alt(KeyCode::Char('s')));
    assert_eq!(reversed_titles(&mut app), ["[chat]"]);
    press(&mut app, alt(KeyCode::Char('s')));
    assert_eq!(reversed_titles(&mut app), [""; 0]);
}

#[test]
fn the_order_of_the_screen() {
    let mut app = numbered_in(
        &[
            "output",
            "editor below main",
            "output as chat right of main",
            "output as dm right of main",
        ],
        1,
    );
    press(&mut app, alt(KeyCode::Char('s')));
    assert_eq!(reversed_titles(&mut app), ["[dm]"]);
}

#[test]
fn one_stack_on_the_screen() {
    let mut app = numbered_in(STACKED_MAIN, 40);
    run_command(&mut app, "/pane-next");
    press(&mut app, alt(KeyCode::Char('s')));
    assert_eq!(reversed_titles(&mut app), [""; 0]);
}

#[test]
fn one_output_pane() {
    let mut app = numbered(40);
    press(&mut app, alt(KeyCode::Char('s')));
    press(&mut app, key(KeyCode::PageUp));
    assert_ne!(pane_rows(&mut app).last().unwrap(), "40");
}

#[test]
fn one_output_pane_keeps_the_choice() {
    let mut app = two_worlds();
    app.apply_config(config_with(
        THREE_OUTPUTS,
        &[("beta/bryn", &["output", "editor below main"])],
        "{world}",
        &["world", "state"],
        &["idle"],
    ));
    draw(&mut app);
    press(&mut app, alt(KeyCode::Char('s')));
    press(&mut app, alt(KeyCode::Char('s')));
    assert_eq!(reversed_titles(&mut app), ["[dm]"]);
    press(&mut app, alt(KeyCode::Right));
    draw(&mut app);
    press(&mut app, alt(KeyCode::Char('s')));
    press(&mut app, alt(KeyCode::Left));
    assert_eq!(reversed_titles(&mut app), ["[dm]"]);
}

/// The layout of the scenario "The choice of the default pane". The smallest screen has no room for
/// `main`.
const LATE_MAIN: &[&str] = &[
    "output as chat",
    "editor right of chat",
    "output as dm right of editor",
    "editor as e2 below editor",
    "editor as e3 below e2",
    "editor as e4 below e3",
    "tabs below e4",
    "output below tabs",
    "[outputs.chat]",
    r#"show = ["main"]"#,
    "[outputs.dm]",
    r#"show = ["main"]"#,
];

#[test]
fn the_choice_of_the_default_pane() {
    let mut app = numbered_in(LATE_MAIN, 40);
    draw_sized(&mut app, MIN_ROWS);
    let shown = |app: &Client, height: u16, name: &str| {
        mu_tui::solved(app, 80, height)
            .pane_of(&block(name))
            .is_some()
    };
    assert_eq!(
        ["chat", "dm", "main"].map(|name| shown(&app, MIN_ROWS, name)),
        [true, true, false]
    );
    // The first step gives the scroll keys to `dm`, and the second one gives them back to `chat`.
    press(&mut app, alt(KeyCode::Char('s')));
    press(&mut app, alt(KeyCode::Char('s')));
    draw(&mut app);
    assert!(shown(&app, 24, "main"));
    assert_eq!(reversed_titles(&mut app), [""; 0]);
    press(&mut app, alt(KeyCode::Home));
    assert_eq!(newest(&mut app, "chat"), "40");
    assert_ne!(newest(&mut app, "main"), "40");
}

#[test]
fn a_hidden_block_gives_the_scroll_keys_back() {
    let mut app = numbered_in(THREE_OUTPUTS, 40);
    press(&mut app, alt(KeyCode::Char('s')));
    press(&mut app, alt(KeyCode::Char('s')));
    run_command(&mut app, "/block-hide dm");
    assert_eq!(reversed_titles(&mut app), [""; 0]);
    press(&mut app, key(KeyCode::PageUp));
    assert_ne!(newest(&mut app, "main"), "40");
}

#[test]
fn a_renamed_block_keeps_the_scroll_keys() {
    let mut app = numbered_in(THREE_OUTPUTS, 40);
    press(&mut app, alt(KeyCode::Char('s')));
    press(&mut app, alt(KeyCode::Char('s')));
    run_command(&mut app, "/block-rename dm pages");
    assert_eq!(reversed_titles(&mut app), ["[pages]"]);
    press(&mut app, key(KeyCode::PageUp));
    assert_eq!(newest(&mut app, "main"), "40");
    assert_ne!(newest(&mut app, "pages"), "40");
}

#[test]
fn another_block_takes_the_name() {
    let mut app = numbered_in(THREE_OUTPUTS, 40);
    press(&mut app, alt(KeyCode::Char('s')));
    assert_eq!(reversed_titles(&mut app), ["[chat]"]);
    run_command(&mut app, "/block-hide chat");
    run_command(&mut app, "/block-rename dm chat");
    assert_eq!(block_rows(&mut app, "chat")[0], "[chat]");
    assert_eq!(reversed_titles(&mut app), [""; 0]);
}

/// Chooses `dm` in the layout of `alpha/aria`, renames it to `pages` in arrange mode, and then takes
/// `alpha/aria` off the list before a save. `beta` is the layout entry of `beta/bryn`, if it has one.
fn a_dropped_rename(beta: Option<&[&str]>) -> Client {
    let mut app = two_worlds();
    let worlds: Vec<_> = beta.map(|lines| ("beta/bryn", lines)).into_iter().collect();
    app.apply_config(config_with(
        THREE_OUTPUTS,
        &worlds,
        "{world}",
        &["world", "state"],
        &["idle"],
    ));
    draw(&mut app);
    press(&mut app, alt(KeyCode::Char('s')));
    press(&mut app, alt(KeyCode::Char('s')));
    assert_eq!(reversed_titles(&mut app), ["[dm]"]);
    press(&mut app, alt(KeyCode::Char('l')));
    for typed in "c,pages".chars() {
        press(&mut app, key(KeyCode::Char(typed)));
    }
    press(&mut app, key(KeyCode::Enter));
    let solved = mu_tui::solved(&app, 80, 24);
    let shown = ["dm", "pages"].map(|name| solved.pane_of(&block(name)).is_some());
    assert_eq!((app.arranges(), shown), (true, [false, true]));
    let bryn = World {
        name: "beta/bryn".to_owned(),
        ..Default::default()
    };
    update(&mut app, Msg::Listed(Ok(vec![bryn])));
    assert_eq!((app.focused(), app.arranges()), (Some("beta/bryn"), false));
    app
}

#[test]
fn a_rename_that_goes_back_with_its_world() {
    let mut lines = THREE_OUTPUTS.to_vec();
    lines.insert(4, "tabs above main");
    let mut app = a_dropped_rename(Some(&lines));
    assert_eq!(reversed_titles(&mut app), ["[dm]"]);
}

#[test]
fn a_rename_that_goes_back_in_a_shared_layout() {
    let mut app = a_dropped_rename(None);
    assert_eq!(reversed_titles(&mut app), ["[dm]"]);
}

#[test]
fn another_block_in_front_of_the_stack() {
    let mut app = numbered_in(STACKED_OUTPUTS, 40);
    press(&mut app, alt(KeyCode::Char('s')));
    run_command(&mut app, "/pane-next");
    assert_eq!(reversed_titles(&mut app), ["[dm]"]);
    press(&mut app, key(KeyCode::PageUp));
    assert_ne!(newest(&mut app, "dm"), "40");
}

#[test]
fn a_world_whose_layout_has_no_such_block() {
    let mut app = two_worlds();
    app.apply_config(config_with(
        THREE_OUTPUTS,
        &[("beta/bryn", &["output", "editor below main"])],
        "{world}",
        &["world", "state"],
        &["idle"],
    ));
    for n in 1..=40 {
        on_event(&mut app, game("beta/bryn", &n.to_string()));
    }
    draw(&mut app);
    press(&mut app, alt(KeyCode::Char('s')));
    press(&mut app, alt(KeyCode::Char('s')));
    press(&mut app, alt(KeyCode::Right));
    draw(&mut app);
    press(&mut app, key(KeyCode::PageUp));
    let bryn = block_rows(&mut app, "main").pop().unwrap();
    assert!(!bryn.starts_with("40"), "{bryn}");
    press(&mut app, alt(KeyCode::Left));
    assert_eq!(reversed_titles(&mut app), ["[dm]"]);
}

#[test]
fn the_chosen_pane() {
    let mut app = numbered_in(THREE_OUTPUTS, 40);
    assert_eq!(reversed_titles(&mut app), [""; 0]);
    press(&mut app, alt(KeyCode::Char('s')));
    let buffer = draw(&mut app);
    let (left, _, top, _) = rect_of(&app, "chat");
    let cells: Vec<Cell> = (left - 1..left + 6)
        .map(|x| buffer[(x, top - 1)].clone())
        .collect();
    let text: String = cells.iter().map(Cell::symbol).collect();
    let blue = xterm(0x61, 0xaf, 0xef);
    let look = (
        blue,
        Modifier::BOLD | Modifier::REVERSED | Modifier::UNDERLINED,
    );
    let row = (xterm(0xa8, 0x9d, 0x8d), Modifier::UNDERLINED);
    assert_eq!(text, "[chat] ");
    assert_eq!(looks(&cells[..6]), vec![look; 6]);
    assert_eq!(looks(&cells[6..]), [row]);
    assert_eq!(reversed_titles(&mut app), ["[chat]"]);
}

#[test]
fn a_narrow_stack() {
    let mut app = numbered_in(
        &[
            "output",
            "editor below main",
            "output as a-long-name right of main, 15%",
            "output as dm with a-long-name",
        ],
        40,
    );
    run_command(&mut app, "/pane-next");
    press(&mut app, alt(KeyCode::Char('s')));
    let title = block_rows(&mut app, "dm").remove(0);
    assert!(title.ends_with("[dm]"), "{title}");
    assert_eq!(reversed_titles(&mut app), ["[dm]"]);
}

#[test]
fn a_narrow_stack_in_arrange_mode() {
    let lines = &[
        "output",
        "editor below main",
        "output as abc right of main, 14%",
        "output as dm with abc",
    ];
    let title = |choose: bool| {
        let mut app = numbered_in(lines, 40);
        run_command(&mut app, "/pane-next");
        if choose {
            press(&mut app, alt(KeyCode::Char('s')));
            assert_eq!(reversed_titles(&mut app), ["[dm]"]);
        }
        press(&mut app, alt(KeyCode::Char('l')));
        assert!(app.arranges());
        block_rows(&mut app, "dm").remove(0)
    };
    let plain = title(false);
    assert!(plain.contains("abc") && !plain.contains("[dm]"), "{plain}");
    assert_eq!(title(true), plain);
}

#[test]
fn a_name_wider_than_its_pane() {
    let mut app = numbered_in(
        &[
            "output",
            "editor below main",
            "output as a-long-name-of-an-output left of main, 15%",
        ],
        40,
    );
    let before = text_rows(&draw(&mut app));
    press(&mut app, alt(KeyCode::Char('s')));
    let titles = reversed_titles(&mut app);
    assert!(
        titles.len() == 1 && titles[0].starts_with("[a-long"),
        "{titles:?}"
    );
    assert_eq!(text_rows(&draw(&mut app)), before);
}

#[test]
fn the_chosen_stack_in_arrange_mode() {
    let mut plain = numbered_in(STACKED_OUTPUTS, 40);
    let mut chosen = numbered_in(STACKED_OUTPUTS, 40);
    press(&mut chosen, alt(KeyCode::Char('s')));
    for app in [&mut plain, &mut chosen] {
        press(app, alt(KeyCode::Char('l')));
        assert!(app.arranges());
    }
    let rows = text_rows(&draw(&mut plain));
    assert!(rows.iter().any(|row| row.contains("[chat]")), "{rows:#?}");
    assert_eq!(text_rows(&draw(&mut chosen)), rows);
    // The badges are in reverse too, so the name is a part of the reversed text.
    let marked = [&mut plain, &mut chosen].map(|app| {
        reversed_titles(app)
            .iter()
            .any(|text| text.contains("[chat]"))
    });
    assert_eq!(marked, [false, true]);
}

#[test]
fn back_at_the_pane_of_the_world() {
    let mut app = numbered_in(THREE_OUTPUTS, 40);
    press(&mut app, alt(KeyCode::Char('s')));
    press(&mut app, alt(KeyCode::Char('s')));
    assert_eq!(reversed_titles(&mut app), ["[dm]"]);
    press(&mut app, alt(KeyCode::Char('s')));
    assert_eq!(reversed_titles(&mut app), [""; 0]);
}

#[test]
fn the_leader_gives_the_scroll_keys_to_the_next_pane() {
    let mut app = numbered_in(THREE_OUTPUTS, 40);
    press(&mut app, ctrl('g'));
    press(&mut app, key(KeyCode::Char('s')));
    press(&mut app, key(KeyCode::Char('n')));
    assert_eq!(reversed_titles(&mut app), ["[chat]"]);
}

#[test]
fn the_look_of_the_scroll_marks() {
    let mut app = numbered_in(THREE_OUTPUTS, 40);
    press(&mut app, alt(KeyCode::Char('s')));
    press(&mut app, key(KeyCode::PageUp));
    on_event(&mut app, game("alpha/aria", "41"));
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| view(&mut app, frame)).unwrap();
    insta::assert_snapshot!(terminal.backend());
}

#[test]
fn a_typed_page_up() {
    let mut app = numbered(40);
    run_command(&mut app, "/scroll-page-up");
    let rows = pane_rows(&mut app);
    assert!(!rows.contains(&"40".to_owned()), "{rows:?}");
}

#[test]
fn two_typed_pages() {
    let mut typed = numbered(80);
    let mut pressed = numbered(80);
    for _ in 0..2 {
        run_command(&mut typed, "/scroll-page-up");
        press(&mut pressed, key(KeyCode::PageUp));
    }
    let rows = pane_rows(&mut typed);
    assert_eq!(rows, pane_rows(&mut pressed));
    assert_ne!(rows.last().unwrap(), "80");
}

#[test]
fn a_typed_scroll_next() {
    let mut app = numbered_in(THREE_OUTPUTS, 40);
    press(&mut app, key(KeyCode::PageUp));
    let rows = pane_texts(&mut app, "main");
    assert_ne!(rows.last().unwrap(), "40");
    run_command(&mut app, "/scroll-next");
    assert_eq!(reversed_titles(&mut app), ["[chat]"]);
    assert_eq!(pane_texts(&mut app, "main"), rows);
}

#[test]
fn a_page_up_that_the_send_lines_key_runs() {
    let mut app = numbered(40);
    type_text(&mut app, "/scroll-page-up");
    press(&mut app, alt(KeyCode::Enter));
    let rows = pane_rows(&mut app);
    assert!(!rows.contains(&"40".to_owned()), "{rows:?}");
}

#[test]
fn a_refused_scroll_command() {
    let mut app = numbered(40);
    press(&mut app, key(KeyCode::PageUp));
    run_command(&mut app, "/scroll-top 3");
    let refused = pane_rows(&mut app);
    // The warning shows in the alert bar, and it is the newest line of the pane too.
    let warning = "/scroll-top takes no argument";
    assert!(refused[0].contains(warning), "{refused:?}");
    assert!(refused[17].contains(warning), "{refused:?}");
}

#[test]
fn another_command_returns_the_pane() {
    let mut app = numbered(40);
    press(&mut app, key(KeyCode::PageUp));
    run_command(&mut app, "/plan-show");
    let bottom = pane_rows(&mut app);
    press(&mut app, alt(KeyCode::End));
    assert!(!bottom.contains(&"23".to_owned()), "{bottom:?}");
    assert_eq!(pane_rows(&mut app), bottom);
}

#[test]
fn enter_keeps_the_place_of_another_pane() {
    let mut app = numbered_in(THREE_OUTPUTS, 40);
    wheel_over(&mut app, MouseEventKind::ScrollUp, "dm", 3);
    wheel_over(&mut app, MouseEventKind::ScrollUp, "main", 3);
    assert_eq!(
        ["main", "dm"].map(|name| newest(&mut app, name)),
        ["37", "37"]
    );
    type_text(&mut app, "hi");
    press(&mut app, key(KeyCode::Enter));
    assert_eq!(
        ["main", "dm"].map(|name| newest(&mut app, name)),
        ["40", "37"]
    );
}

#[test]
fn the_alert_bar_in_a_layout_with_no_main() {
    let mut app = app(&["alpha/aria"]);
    with_layout(
        &mut app,
        &[
            "editor",
            "output as chat above editor",
            "output as side left of chat",
            "[outputs.chat]",
            r#"show = ["chan-*", "notices"]"#,
        ],
    );
    let side = block_rows(&mut app, "side");
    run_command(&mut app, "/nosuch");
    let (top, reversed) = top_of(&mut app, "chat");
    assert!(
        top.starts_with(support::WARNING) && top.contains("unknown command") && reversed,
        "{top}"
    );
    assert_eq!(block_rows(&mut app, "side"), side);
}

#[test]
fn the_alert_bar_after_main_is_hidden() {
    let mut app = app(&["alpha/aria"]);
    with_layout(
        &mut app,
        &[
            "output",
            "editor below main",
            "output as notices right of main",
            r#"quiet = ["sent"]"#,
        ],
    );
    run_command(&mut app, "/block-hide main");
    assert!(
        mu_tui::solved(&app, 80, 24)
            .pane_of(&block("main"))
            .is_none(),
        "main still shows"
    );
    clear_input(&mut app);
    run_command(&mut app, "/nosuch");
    let (top, reversed) = top_of(&mut app, "notices");
    assert!(top.contains("unknown command") && reversed, "{top}");
}

#[test]
fn the_hint_in_a_layout_with_no_main() {
    let mut app = after_list(Ok(Vec::new()));
    with_layout(
        &mut app,
        &[
            "output as side",
            "editor below side",
            "output as chat right of side",
            "[outputs.side]",
            r#"show = ["pages", "notices"]"#,
        ],
    );
    let buffer = draw(&mut app);
    let has_hint = |name: &str| {
        let (left, right, top, bottom) = rect_of(&app, name);
        (top - 1..bottom)
            .any(|y| support::row_of(&buffer, y, left - 1..right).contains("No worlds yet"))
    };
    assert!(has_hint("side") && !has_hint("chat"));
}

#[test]
fn the_output_in_front_of_the_stack() {
    let mut app = app(&["alpha/aria"]);
    with_layout(
        &mut app,
        &[
            "output as side",
            "editor below side",
            "output as chat with side",
            "[outputs.side]",
            r#"show = ["pages", "notices"]"#,
        ],
    );
    let next = mu_tui::EntryId::named("pane-next").expect("the entry");
    update(
        &mut app,
        Msg::Run {
            entry: next,
            arg: None,
        },
    );
    assert_eq!(screen(&mut app)[0], "side [chat]");
    for n in 1..=40 {
        on_event(
            &mut app,
            game_event("alpha/aria", &n.to_string(), &["chat"]),
        );
    }
    assert_eq!(pane_texts(&mut app, "chat").last().unwrap(), "40");
    press(&mut app, key(KeyCode::PageUp));
    let chat = pane_texts(&mut app, "chat");
    assert!(!chat.contains(&"40".to_owned()), "{chat:?}");
}

#[test]
fn the_help_lists_the_entries_of_a_tab() {
    let mut app = two_worlds();
    help_on(&mut app, 120, 200);
    let texts = app.modal().unwrap().view().expect("the entry view").texts();
    let blocks = texts
        .iter()
        .position(|text| text.starts_with("── Blocks"))
        .expect("the heading Blocks");
    let after = &texts[blocks + 1..];
    let end = after
        .iter()
        .position(|text| text.starts_with("── "))
        .unwrap_or(after.len());
    let rows = &after[..end];
    for name in ["pane-tab-next ", "pane-tab-prev ", "pane-tab-send "] {
        assert!(
            rows.iter().any(|row| row.starts_with(name)),
            "{name}: {rows:?}"
        );
    }
}

// The rows with a background.

/// The background of the world tab row, the pane tab rows and the statusline.
const BAND: Color = Color::Rgb(52, 44, 66);
/// The text color of a plain name and of the empty cells of a tab row.
const PLAIN_NAME: Color = Color::Rgb(168, 157, 141);
/// The color of the rules and of the underline of a pane tab row.
const FAINT: Color = Color::Rgb(92, 99, 112);
/// The color of a name in front and of an info notice.
const FRONT: Color = Color::Rgb(97, 175, 239);

/// A stack of `main` and `notices` between the world tab row and the statusline.
const STACK_IN_ROWS: &[&str] = &[
    "output",
    "output as notices with main",
    "tabs above main",
    "editor below main",
    "statusline below editor",
];

/// The worlds `worlds` on a terminal with 24-bit colors, with the layout `lines` and the built-in
/// theme with the entries `theme` on top.
fn banded(worlds: &[&str], lines: &[&str], theme: &[(&str, &str)]) -> Client {
    let mut app = app(worlds);
    let outcome = mu_tui::probe::Outcome {
        truecolor: true,
        complete: true,
        measured: true,
        ..Default::default()
    };
    assert_eq!(update(&mut app, Msg::Probe(outcome)), []);
    let mut config = config_with(lines, &[], "{world}", &["world", "state", "notice"], &[]);
    for (key, value) in theme {
        config.theme.insert((*key).to_owned(), (*value).to_owned());
    }
    app.apply_config(config);
    app
}

/// The cells of the row `y` of `buffer` that hold `text`.
fn cells_in(buffer: &Buffer, y: u16, text: &str) -> Vec<Cell> {
    let cells: Vec<&Cell> = (0..buffer.area.width).map(|x| &buffer[(x, y)]).collect();
    let count = text.chars().count();
    cells
        .windows(count)
        .find(|window| window.iter().map(|cell| cell.symbol()).collect::<String>() == text)
        .unwrap_or_else(|| panic!("no {text} in {:?}", text_rows(buffer)[usize::from(y)]))
        .iter()
        .map(|cell| (*cell).clone())
        .collect()
}

/// The backgrounds of the cells of the row `y` in `columns`, from left to right, with one entry for
/// each run of equal cells.
fn grounds(buffer: &Buffer, y: u16, columns: std::ops::Range<u16>) -> Vec<Color> {
    let mut grounds: Vec<Color> = columns.map(|x| buffer[(x, y)].bg).collect();
    grounds.dedup();
    grounds
}

fn underlined(cell: &Cell) -> bool {
    cell.modifier.contains(Modifier::UNDERLINED)
}

#[test]
fn the_whole_world_tab_row() {
    let mut app = banded(&["alpha/aria", "beta/bryn"], &sidebar_lines()[..4], &[]);
    let buffer = draw(&mut app);
    assert_eq!(grounds(&buffer, 0, 0..80), [BAND]);
    assert!(!(0..80).any(|x| underlined(&buffer[(x, 0)])));
}

#[test]
fn two_pane_tab_rows_beside_a_rule() {
    let mut app = banded(&["alpha/aria"], sidebar_lines(), &[]);
    let buffer = draw(&mut app);
    let (_, right, top, _) = rect_of(&app, "main");
    // The rule of columns takes the column after the pane of `main`.
    let (rule, y) = (right, top - 1);
    assert_eq!(y, 2);
    let wrong: Vec<u16> = (0..80)
        .filter(|&x| x != rule)
        .filter(|&x| buffer[(x, y)].bg != BAND || !underlined(&buffer[(x, y)]))
        .collect();
    assert_eq!(wrong, [0; 0]);
    let cell = &buffer[(rule, y)];
    assert_eq!(
        (cell.fg, cell.bg, underlined(cell)),
        (FAINT, Color::Reset, false)
    );
}

#[test]
fn the_column_of_the_scroll_bar() {
    let mut app = banded(&["alpha/aria"], sidebar_lines(), &[]);
    for n in 1..=40 {
        update(
            &mut app,
            support::game_line("alpha/aria", &n.to_string(), &["main"]),
        );
    }
    let buffer = draw(&mut app);
    let (_, right, top, _) = rect_of(&app, "main");
    let (title, bar) = (&buffer[(right - 1, top - 1)], &buffer[(right - 1, top)]);
    assert_ne!(bar.symbol(), " ", "{:#?}", text_rows(&buffer));
    assert_eq!((title.bg, bar.bg), (BAND, Color::Reset));
}

#[test]
fn the_sign_before_the_tabs_of_a_group() {
    let lines = [
        "output",
        "editor below main",
        "output as comms right of main",
        "[outputs.comms]",
        r#"show = ["main"]"#,
        r#"group = "stream""#,
    ];
    let mut app = banded(&["alpha/aria"], &lines, &[]);
    let buffer = draw(&mut app);
    let row = cells_in(&buffer, 0, "[comms] | [all]");
    assert_eq!(
        (row[8].symbol(), row[8].fg, row[8].bg),
        ("|", PLAIN_NAME, BAND)
    );
}

#[test]
fn a_layer_sets_one_row() {
    let theme = [("world-tab-row.bg", "\"blue\"")];
    let mut app = banded(&["alpha/aria"], sidebar_lines(), &theme);
    let buffer = draw(&mut app);
    assert_eq!(grounds(&buffer, 0, 0..80), [Color::Blue]);
    for name in ["main", "notices"] {
        let (left, right, top, _) = rect_of(&app, name);
        assert_eq!(grounds(&buffer, top - 1, left - 1..right), [BAND], "{name}");
    }
}

#[test]
fn a_screen_under_the_minimum_has_no_band() {
    let mut app = banded(&["alpha/aria"], sidebar_lines(), &[]);
    let buffer = draw_at(&mut app, 39, 7);
    assert!(buffer.content.iter().all(|cell| cell.bg == Color::Reset));
}

#[test]
fn a_name_with_a_background_of_its_own() {
    let theme = [("tab.bg", "\"red\"")];
    let mut app = banded(&["alpha/aria", "beta/bryn"], STACK_IN_ROWS, &theme);
    let buffer = draw(&mut app);
    let row = cells_in(&buffer, 0, "[alpha/aria] beta/bryn");
    let grounds: Vec<Color> = row.iter().map(|cell| cell.bg).collect();
    assert_eq!(grounds, [vec![BAND; 13], vec![Color::Red; 9]].concat());
}

#[test]
fn a_name_with_the_background_of_the_terminal() {
    let theme = [("tab.bg", "\"default\"")];
    let mut app = banded(&["alpha/aria", "beta/bryn"], STACK_IN_ROWS, &theme);
    let buffer = draw(&mut app);
    let name = cells_in(&buffer, 0, "beta/bryn");
    assert!(name.iter().all(|cell| cell.bg == Color::Reset));
}

#[test]
fn a_name_takes_off_an_attribute_of_its_row() {
    let theme = [("world-tab-row.italic", "true"), ("tab.italic", "false")];
    let mut app = banded(&["alpha/aria", "beta/bryn"], STACK_IN_ROWS, &theme);
    let buffer = draw(&mut app);
    let italic = |cell: &Cell| cell.modifier.contains(Modifier::ITALIC);
    assert!(cells_in(&buffer, 0, "[alpha/aria]").iter().all(italic));
    assert!(!cells_in(&buffer, 0, "beta/bryn").iter().any(italic));
}

#[test]
fn the_mark_of_unseen_lines_on_the_band() {
    let mut app = banded(&["alpha/aria", "beta/bryn"], STACK_IN_ROWS, &[]);
    update(&mut app, support::game_line("beta/bryn", "hi", &[]));
    let buffer = draw(&mut app);
    let mark = &cells_in(&buffer, 0, "beta/bryn*")[9];
    assert_eq!((mark.fg, mark.bg), (Color::Rgb(229, 192, 123), BAND));
}

#[test]
fn the_name_of_the_pane_with_the_scroll_keys() {
    let mut app = banded(&["alpha/aria"], sidebar_lines(), &[]);
    draw(&mut app);
    press(&mut app, alt(KeyCode::Char('s')));
    let buffer = draw(&mut app);
    let look = Modifier::BOLD | Modifier::REVERSED | Modifier::UNDERLINED;
    for cell in cells_in(&buffer, 2, "[notices]") {
        assert_eq!((cell.fg, cell.bg, cell.modifier), (FRONT, BAND, look));
    }
}

#[test]
fn a_notice_on_the_band_of_the_statusline() {
    let mut app = banded(&["alpha/aria"], REWRITE, &[]);
    update(&mut app, Msg::Clock(0));
    run_command(&mut app, "/block-hide notices");
    let buffer = draw(&mut app);
    let status = text_rows(&buffer).remove(23);
    assert!(status.contains(support::INFO), "{status}");
    // The cell after a wide leader is hidden behind it, as on a terminal.
    let hidden =
        |x: u16| x > 0 && unicode_width::UnicodeWidthStr::width(buffer[(x - 1, 23)].symbol()) > 1;
    let holes: Vec<u16> = (0..80)
        .filter(|&x| !hidden(x) && buffer[(x, 23)].bg != BAND)
        .collect();
    assert_eq!(holes, [0; 0], "{status}");
    let notice = cells_in(&buffer, 23, "no change");
    assert!(notice.iter().all(|cell| cell.fg == FRONT), "{notice:?}");
}

#[test]
fn one_color_under_names_of_two_colors() {
    let mut app = banded(&["alpha/aria"], STACK_IN_ROWS, &[]);
    let buffer = draw(&mut app);
    let row = cells_in(&buffer, 2, "[main] notices");
    assert_ne!(row[0].fg, row[7].fg);
    assert!((0..80).all(|x| buffer[(x, 2)].underline_color == FAINT));
}

#[test]
fn a_color_with_no_underline() {
    let theme = [("world-tab-row.underline-color", "\"red\"")];
    let mut app = banded(&["alpha/aria"], STACK_IN_ROWS, &theme);
    let buffer = draw(&mut app);
    for x in 0..80 {
        let cell = &buffer[(x, 0)];
        assert_eq!(
            (cell.underline_color, underlined(cell)),
            (Color::Red, false)
        );
    }
}

#[test]
fn an_underline_with_no_color() {
    let theme = [("tab-focus.underline", "true")];
    let mut app = banded(&["alpha/aria"], STACK_IN_ROWS, &theme);
    let buffer = draw(&mut app);
    for cell in cells_in(&buffer, 0, "[alpha/aria]") {
        assert_eq!(
            (underlined(&cell), cell.underline_color),
            (true, Color::Reset)
        );
    }
}

#[test]
fn a_name_with_the_line_in_the_color_of_its_text() {
    let theme = [("title.underline-color", "\"default\"")];
    let mut app = banded(&["alpha/aria"], STACK_IN_ROWS, &theme);
    let buffer = draw(&mut app);
    let row = cells_in(&buffer, 2, "[main] notices");
    let lines: Vec<Color> = row.iter().map(|cell| cell.underline_color).collect();
    assert!(row.iter().all(underlined));
    assert_eq!(lines, [vec![FAINT; 7], vec![Color::Reset; 7]].concat());
}

#[test]
fn an_underline_color_without_24_bit_color() {
    let mut app = app(&["alpha/aria"]);
    let mut config = config_with(STACK_IN_ROWS, &[], "{world}", &["world"], &[]);
    config.theme.insert(
        "pane-tab-row.underline-color".to_owned(),
        "\"#ff8700\"".to_owned(),
    );
    app.apply_config(config);
    let buffer = draw(&mut app);
    assert!((0..80).all(|x| buffer[(x, 2)].underline_color == Color::Indexed(208)));
}

/// The colors and the attributes of a cell: the text, the background, the underline, and then
/// bold, dim, italic, underline and reverse.
type CellLook = ([Color; 3], [bool; 5]);

fn look_of(cell: &Cell) -> CellLook {
    let has = |modifier| cell.modifier.contains(modifier);
    (
        [cell.fg, cell.bg, cell.underline_color],
        [
            has(Modifier::BOLD),
            has(Modifier::DIM),
            has(Modifier::ITALIC),
            has(Modifier::UNDERLINED),
            has(Modifier::REVERSED),
        ],
    )
}

/// What a cell shows with the fields of `over` on top of the fields of `row`.
fn layered(row: &mu_config::theme::Style, over: &mu_config::theme::Style) -> CellLook {
    let color = |over: Option<mu_config::theme::Color>, row| match over.or(row) {
        Some(mu_config::theme::Color::Indexed(index)) => Color::Indexed(index),
        _ => Color::Reset,
    };
    let on = |over: Option<bool>, row| over.or(row) == Some(true);
    (
        [
            color(over.fg, row.fg),
            color(over.bg, row.bg),
            color(over.underline_color, row.underline_color),
        ],
        [
            on(over.bold, row.bold),
            on(over.dim, row.dim),
            on(over.italic, row.italic),
            on(over.underline, row.underline),
            on(over.reverse, row.reverse),
        ],
    )
}

/// A style whose colors are of the 256-color table or of the terminal.
fn a_row_style() -> impl Strategy<Value = mu_config::theme::Style> {
    let color = || {
        proptest::option::of(prop_oneof![
            Just(mu_config::theme::Color::Default),
            any::<u8>().prop_map(mu_config::theme::Color::Indexed),
        ])
    };
    let on = || proptest::option::of(any::<bool>());
    ((color(), color(), color()), (on(), on(), on(), on(), on())).prop_map(
        |((fg, bg, underline_color), (bold, dim, italic, underline, reverse))| {
            mu_config::theme::Style {
                fg,
                bg,
                bold,
                dim,
                italic,
                underline,
                underline_color,
                reverse,
                leader: None,
            }
        },
    )
}

proptest! {
    #[test]
    fn each_cell_of_a_row_starts_from_its_row_part(
        styles in proptest::collection::vec(a_row_style(), 9),
    ) {
        use mu_config::theme::{Part, Style, Theme};
        let parts = [
            Part::WorldTabRow,
            Part::Tab,
            Part::TabFocus,
            Part::TabUnseen,
            Part::PaneTabRow,
            Part::Title,
            Part::TitleFront,
            Part::Statusline,
            Part::NoticeInfo,
        ];
        let mut theme = Theme::default();
        for (part, style) in parts.into_iter().zip(styles) {
            *theme.style_mut(part) = style;
        }
        let mut app = app(&["alpha/aria", "beta/bryn"]);
        // The tabs name the notices as their anchor, so no edit of one line hides the notices. mu
        // then writes the whole plan again, and that gives a notice.
        let lines = [
            "output",
            "output as comms with main",
            "output as notices right of main",
            "tabs above notices",
            "editor at bottom",
            "statusline below editor",
        ];
        let mut config = config_with(&lines, &[], "{world}", &["world", "notice"], &[]);
        config.theme = theme.to_reply().into_iter().collect();
        app.apply_config(config);
        update(&mut app, Msg::Clock(0));
        update(&mut app, support::game_line("beta/bryn", "hi", &[]));
        run_command(&mut app, "/block-hide notices");
        support::dismiss(&mut app);
        let buffer = draw(&mut app);
        let top = |name| rect_of(&app, name).2 - 1;
        let empty = Style::default();
        let rows = [
            (top("tabs"), Part::WorldTabRow, vec![
                ("[alpha/aria]", Some(Part::TabFocus)),
                ("beta/bryn", Some(Part::Tab)),
                ("*", Some(Part::TabUnseen)),
            ]),
            (top("main"), Part::PaneTabRow, vec![
                ("[main]", Some(Part::TitleFront)),
                ("comms", Some(Part::Title)),
            ]),
            (top("statusline"), Part::Statusline, vec![
                ("alpha/aria | ", None),
                ("no change", Some(Part::NoticeInfo)),
            ]),
        ];
        // The text of the notice fills the statusline, so only a tab row ends in an empty cell.
        for (name, row) in [("tabs", Part::WorldTabRow), ("main", Part::PaneTabRow)] {
            let last = &buffer[(rect_of(&app, name).1 - 1, top(name))];
            prop_assert_eq!(look_of(last), layered(theme.style(row), &empty), "{}", name);
        }
        for (y, row, names) in rows {
            let row = theme.style(row);
            for (text, part) in names {
                let wanted = layered(row, part.map_or(&empty, |part| theme.style(part)));
                for cell in cells_in(&buffer, y, text) {
                    prop_assert_eq!(look_of(&cell), wanted, "{} in row {}", text, y);
                }
            }
        }
    }
}

/// Noon of 2026-12-26 in UTC, which is the time zone of the client of a test.
const NOON_MS: i64 = 1_798_286_400_000;
const HOUR_MS: i64 = 3_600_000;

/// The event `text` of `alpha/aria`, `hours` hours and `minutes` minutes after the start of
/// 2026-12-26.
fn event_at(app: &mut Client, kind: EventKind, (hours, minutes): (i64, i64), text: &str) {
    let source = match kind {
        EventKind::EVENT_KIND_LINE => Source::SOURCE_GAME,
        _ => Source::SOURCE_SYSTEM,
    };
    let event = Event {
        world: "alpha/aria".to_owned(),
        kind: kind.into(),
        source: source.into(),
        text: text.to_owned(),
        time_ms: NOON_MS + (hours - 12) * HOUR_MS + minutes * 60_000,
        ..Default::default()
    };
    on_event(app, ClientEvent::Event(event));
}

/// The world was away from `lost` to `back`. Its last line before is `lamp`, one minute before
/// `lost`.
fn away(app: &mut Client, lost: (i64, i64), back: (i64, i64)) {
    let lamp = (lost.0, lost.1 - 1);
    event_at(app, EventKind::EVENT_KIND_LINE, lamp, "lamp");
    event_at(
        app,
        EventKind::EVENT_KIND_DISCONNECTED,
        lost,
        "disconnected",
    );
    event_at(app, EventKind::EVENT_KIND_CONNECTED, back, "connected");
}

/// `row` with one `─` for the rule at its end, if it has one.
fn short(row: &str) -> String {
    let words = row.trim_end_matches('─');
    if words == row {
        return row.to_owned();
    }
    format!("{words}─")
}

fn short_rows(app: &mut Client) -> Vec<String> {
    rows(app).iter().map(|row| short(row)).collect()
}

#[test]
fn a_reconnect() {
    let mut app = app(&["alpha/aria"]);
    away(&mut app, (6, 41), (9, 41));
    let rows = short_rows(&mut app);
    assert_eq!(rows[2], "── reconnected 09:41, away 3 h ─", "{rows:#?}");
    assert!(rows[3].contains("connected"), "{rows:#?}");
}

#[test]
fn both_boundaries() {
    let mut app = app(&["alpha/aria"]);
    away(&mut app, (-4, 41), (9, 41));
    let rows = short_rows(&mut app);
    assert_eq!(
        rows[2], "── Sat 26 Dec · reconnected 09:41, away 13 h ─",
        "{rows:#?}"
    );
    assert!(rows[3].contains("connected"), "{rows:#?}");
}

#[test]
fn a_line_far_back() {
    let mut app = app(&["alpha/aria"]);
    for number in 1..=5000 {
        let time = if number < 100 { (-1, 0) } else { (1, 0) };
        let kind = EventKind::EVENT_KIND_LINE;
        event_at(&mut app, kind, time, &number.to_string());
    }
    draw(&mut app);
    press(&mut app, alt(KeyCode::Home));
    assert_eq!(pane_rows(&mut app)[0], "1");
    for _ in 0..5 {
        press(&mut app, key(KeyCode::PageDown));
        draw(&mut app);
    }
    let rows = pane_rows(&mut app);
    let line = rows.iter().position(|row| row == "100").expect("the line");
    assert_eq!(
        (rows[line - 2].as_str(), short(&rows[line - 1]).as_str()),
        ("99", "── Sat 26 Dec ─")
    );
}

#[test]
fn an_output_of_all_the_worlds_names_the_world_of_a_reconnect() {
    let mut app = app(&["alpha/aria"]);
    with_layout(
        &mut app,
        &[
            "output",
            "editor below main",
            "output as all right of main",
            "[outputs.all]",
            "show = [\"*\"]",
            "worlds = [\"*\"]",
        ],
    );
    away(&mut app, (1, 41), (9, 41));
    let rows = pane_lines(&mut app, "all");
    let row = rows
        .iter()
        .find(|row| row.starts_with("── "))
        .expect("a row");
    assert!(
        row.starts_with("── alpha/aria reconnected 09:41"),
        "{rows:#?}"
    );
}

/// Gives `app` the settings of the time dividers.
fn with_dividers(app: &mut Client, date: bool, reconnect: bool) {
    let lines = ["output", "editor below main"];
    let mut config = config_with(&lines, &[], "{world}", &["world"], &[]);
    let kinds = mu_proto::TimeDividers {
        date,
        reconnect,
        ..Default::default()
    };
    config.time_dividers = Some(kinds).into();
    config.revision = format!("{date}{reconnect}");
    app.apply_config(config);
}

/// The time dividers of the pane of `main`.
fn time_dividers(app: &mut Client) -> Vec<String> {
    let rows = short_rows(app).into_iter();
    rows.filter(|row| row.starts_with("── ")).collect()
}

/// A client with a line of 2026-12-24, a line of 2026-12-25 and a reconnect on 2026-12-26.
fn with_both_rows() -> Client {
    let mut app = app(&["alpha/aria"]);
    event_at(&mut app, EventKind::EVENT_KIND_LINE, (-30, 0), "old");
    away(&mut app, (-4, 41), (9, 41));
    app
}

#[test]
fn the_date_goes_off_on_the_screen() {
    let mut app = with_both_rows();
    let shown = [true, false, true].map(|date| {
        with_dividers(&mut app, date, true);
        time_dividers(&mut app)
    });
    let both = [
        "── Fri 25 Dec ─",
        "── Sat 26 Dec · reconnected 09:41, away 13 h ─",
    ];
    let reconnect = ["── reconnected 09:41, away 13 h ─"];
    assert_eq!(shown, [&both[..], &reconnect[..], &both[..]]);
}

#[test]
fn both_kinds_off() {
    let mut app = with_both_rows();
    let lines = |app: &mut Client| {
        let rows = short_rows(app).into_iter();
        rows.filter(|row| !row.starts_with("── "))
            .collect::<Vec<_>>()
    };
    with_dividers(&mut app, true, true);
    let before = lines(&mut app);
    with_dividers(&mut app, false, false);
    assert_eq!(
        (time_dividers(&mut app), lines(&mut app)),
        (Vec::new(), before)
    );
}

/// A client whose top row is the time divider of the line 22, of 60 lines.
fn scrolled_to_the_time_divider() -> Client {
    let mut app = app(&["alpha/aria"]);
    with_dividers(&mut app, true, true);
    for number in 1..=60 {
        let time = if number < 22 { (-1, 0) } else { (1, 0) };
        let kind = EventKind::EVENT_KIND_LINE;
        event_at(&mut app, kind, time, &number.to_string());
    }
    draw(&mut app);
    press(&mut app, alt(KeyCode::Home));
    // Seven steps of the wheel take 21 rows.
    for _ in 0..7 {
        wheel(&mut app, MouseEventKind::ScrollDown);
        draw(&mut app);
    }
    assert_eq!(top_row(&mut app), "── Sat 26 Dec");
    app
}

/// The text of the first row, without the rule at the end of a time divider and without the
/// scroll bar in the last column.
fn top_row(app: &mut Client) -> String {
    rows(app)[0]
        .trim_end_matches(['─', '║', '█', ' '])
        .to_owned()
}

#[test]
fn the_setting_goes_off_with_a_time_divider_at_the_top() {
    let mut app = scrolled_to_the_time_divider();
    with_dividers(&mut app, false, true);
    assert_eq!(top_row(&mut app), "22");
}

#[test]
fn the_setting_goes_off_and_the_newest_line_then_shows() {
    let mut app = app(&["alpha/aria"]);
    // With a second output, a screen of 10 rows gives the pane of `main` 3 rows.
    let lines = ["output", "output as sent below main", "editor below main"];
    let configure = |app: &mut Client, date: bool| {
        let mut config = config_with(&lines, &[], "{world}", &["world"], &[]);
        let kinds = mu_proto::TimeDividers {
            date,
            reconnect: true,
            ..Default::default()
        };
        config.time_dividers = Some(kinds).into();
        config.revision = format!("{date}");
        app.apply_config(config);
    };
    configure(&mut app, true);
    for number in 1..=9 {
        let day = match number {
            8 => -24,
            9 => 0,
            _ => -48,
        };
        let kind = EventKind::EVENT_KIND_LINE;
        event_at(&mut app, kind, (day, 0), &number.to_string());
    }
    let pane = |app: &mut Client| {
        let buffer = draw_sized(app, 10);
        [1, 2, 3].map(|y| {
            let row = support::text_row(app, &buffer, y, 0..80);
            row.trim_end_matches(['─', '║', '█', ' ']).to_owned()
        })
    };
    pane(&mut app);
    // One step of the wheel takes 3 rows back, and one page forward takes 2 rows.
    wheel_over(&mut app, MouseEventKind::ScrollUp, "main", 1);
    pane(&mut app);
    press(&mut app, KeyEvent::from(KeyCode::PageDown));
    assert_eq!(pane(&mut app), ["── Fri 25 Dec", "8", "── Sat 26 Dec"]);
    configure(&mut app, false);
    assert_eq!(pane(&mut app), ["7", "8", "9"]);
}

#[test]
fn new_lines_of_the_game_with_a_time_divider_at_the_top() {
    let mut app = scrolled_to_the_time_divider();
    for text in ["61", "62"] {
        event_at(&mut app, EventKind::EVENT_KIND_LINE, (1, 0), text);
    }
    assert_eq!(top_row(&mut app), "── Sat 26 Dec");
}

#[test]
fn a_time_zone_after_the_start_draws_the_rows_again() {
    let mut app = with_both_rows();
    draw(&mut app);
    let zone = jiff::tz::TimeZone::fixed(jiff::tz::offset(1));
    let mut app = app.with_time_zone(zone);
    assert!(time_dividers(&mut app)[1].contains("reconnected 10:41"));
}

#[test]
fn a_layer_styles_the_time_divider() {
    let mut app = app(&["alpha/aria"]);
    let lines = ["output", "editor below main"];
    let mut config = config_with(&lines, &[], "{world}", &["world"], &[]);
    config.theme.extend([
        ("time-divider.fg".to_owned(), "\"green\"".to_owned()),
        ("time-divider.bold".to_owned(), "true".to_owned()),
    ]);
    app.apply_config(config);
    event_at(&mut app, EventKind::EVENT_KIND_LINE, (-1, 0), "old");
    event_at(&mut app, EventKind::EVENT_KIND_LINE, (1, 0), "new");
    let buffer = draw(&mut app);
    let (left, right, top, _) = rect_of(&app, "main");
    // The rectangle counts from 1, and its first column is the status column.
    let looks = |row: u16| -> Vec<(Color, bool)> {
        (left..right)
            .map(|x| &buffer[(x, top + row - 1)])
            .map(|cell| (cell.fg, cell.modifier.contains(Modifier::BOLD)))
            .collect()
    };
    let bar = buffer[(left - 1, top)].symbol();
    let green = vec![(Color::Green, true); usize::from(right - left)];
    assert_eq!((bar, looks(1)), ("▎", green));
    let plain = |row| looks(row).iter().all(|look| *look == (Color::Reset, false));
    assert!(plain(0) && plain(2));
}

/// A client whose pane shows `one`, a time divider and `two` from row 2 of the screen.
fn one_and_two() -> Client {
    let mut app = app(&["alpha/aria"]);
    event_at(&mut app, EventKind::EVENT_KIND_LINE, (-1, 0), "one");
    event_at(&mut app, EventKind::EVENT_KIND_LINE, (1, 0), "two");
    draw(&mut app);
    app
}

#[test]
fn a_click_on_a_time_divider() {
    let mut app = one_and_two();
    left(&mut app, MouseEventKind::Down(MouseButton::Left), 1, 2);
    left(&mut app, MouseEventKind::Drag(MouseButton::Left), 3, 2);
    left(&mut app, MouseEventKind::Up(MouseButton::Left), 3, 2);
    let selected = reversed_cells(&mut app);
    left(&mut app, MouseEventKind::Down(MouseButton::Left), 5, 3);
    let clicked = left(&mut app, MouseEventKind::Up(MouseButton::Left), 5, 3);
    assert_eq!(
        (selected, clicked, reversed_cells(&mut app)),
        (3, vec![], 0)
    );
}

#[test]
fn a_drag_across_a_time_divider() {
    let mut app = one_and_two();
    left(&mut app, MouseEventKind::Down(MouseButton::Left), 1, 2);
    left(&mut app, MouseEventKind::Drag(MouseButton::Left), 2, 2);
    left(&mut app, MouseEventKind::Drag(MouseButton::Left), 9, 3);
    let over = reversed_cells(&mut app);
    left(&mut app, MouseEventKind::Drag(MouseButton::Left), 3, 4);
    let copied = left(&mut app, MouseEventKind::Up(MouseButton::Left), 3, 4);
    assert_eq!(
        (over, copied),
        (2, vec![Effect::ClipboardWrite("one\ntwo".to_owned())])
    );
}
