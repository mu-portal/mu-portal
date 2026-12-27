//! The status column of an output pane: the source bar, the sign of a hidden character, the mouse on
//! the column and its style.

use mu_client::ClientEvent;
use mu_model::{Input, Picture, PictureAnswer, PictureResult};
use mu_proto::{Event, EventKind, GetClientConfigResponse, Source};
use mu_tui::links::split;
use mu_tui::probe::Outcome;
use mu_tui::view;
use mu_tui::width::Profile;
use proptest::prelude::*;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::{Buffer, Cell};
use ratatui::style::{Color, Modifier};
use termina::Event as TermEvent;
use termina::event::{Modifiers, MouseButton, MouseEvent, MouseEventKind};

use support::{Client, Effect, Msg, game_event, rect_of, row_of, run_command, update, xterm};

mod support;

const ARIA: &str = "alpha/aria";

/// The source bar.
const BAR: &str = "▎";
/// The sign of a line with a hidden character.
const SIGN: &str = "\u{fffd}";
/// An empty cell of the status column.
const EMPTY: &str = " ";

/// The first row of the lines of `main` in the default layout, from 0.
const FIRST: u16 = 2;

/// A client that shows `alpha/aria` in the default layout.
fn client() -> Client {
    support::clocked(Client::new([ARIA.to_owned()]))
}

/// The configuration with the layout `lines` and the built-in theme.
fn config(lines: &[&str]) -> GetClientConfigResponse {
    GetClientConfigResponse {
        revision: format!("{lines:?}"),
        echo: "dim".to_owned(),
        layout_name: "test".to_owned(),
        layout: support::plan(lines).into(),
        theme: support::builtin_theme(),
        ..Default::default()
    }
}

/// A client that shows `alpha/aria` in the layout `lines`.
fn client_with(lines: &[&str]) -> Client {
    let mut app = client();
    app.apply_config(config(lines));
    app
}

/// Gives `app` the event `text` of `alpha/aria` with `kind` and `source`.
fn event(app: &mut Client, kind: EventKind, source: Source, text: &str) {
    let event = Event {
        world: ARIA.to_owned(),
        kind: kind.into(),
        source: source.into(),
        text: text.to_owned(),
        ..Default::default()
    };
    update(app, Msg::Client(ClientEvent::Event(event)));
}

fn game(app: &mut Client, text: &str) {
    update(app, Msg::Client(game_event(ARIA, text, &[])));
}

fn prompt(app: &mut Client, text: &str) {
    let kind = EventKind::EVENT_KIND_PROMPT;
    event(app, kind, Source::SOURCE_GAME, text);
}

/// The world connects, which gives a system line.
fn connects(app: &mut Client) {
    let kind = EventKind::EVENT_KIND_CONNECTED;
    event(app, kind, Source::SOURCE_SYSTEM, "connected");
}

/// Runs the unknown command `command`, which gives a notice, and dismisses the alert bar.
fn notice(app: &mut Client, command: &str) {
    run_command(app, command);
    support::dismiss(app);
}

fn draw(app: &mut Client) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| view(app, frame)).unwrap();
    terminal.backend().buffer().clone()
}

/// The rows of the pane of `name` that are not empty, below its title row: the cell of the status
/// column, and the text to the right of it.
fn rows(app: &mut Client, name: &str) -> Vec<(String, String)> {
    let buffer = draw(app);
    let (left, right, top, bottom) = rect_of(app, name);
    let title = format!("[{name}]");
    (top - 1..bottom)
        .filter(|&y| row_of(&buffer, y, left - 1..right) != title)
        .map(|y| {
            let status = buffer[(left - 1, y)].symbol().to_owned();
            (status, row_of(&buffer, y, left..right))
        })
        .filter(|(status, text)| status != EMPTY || !text.is_empty())
        .collect()
}

/// `status` and `text` as [`rows`] gives them.
fn row(status: &str, text: impl Into<String>) -> (String, String) {
    (status.to_owned(), text.into())
}

fn mouse(app: &mut Client, kind: MouseEventKind, (column, row): (u16, u16)) -> Vec<Effect> {
    let mouse = MouseEvent {
        kind,
        column,
        row,
        modifiers: Modifiers::NONE,
    };
    update(app, Msg::Terminal(TermEvent::Mouse(mouse)))
}

/// A drag with the left button on the drawn screen. Gives the effects of the release.
fn drag(app: &mut Client, from: (u16, u16), to: (u16, u16)) -> Vec<Effect> {
    draw(app);
    mouse(app, MouseEventKind::Down(MouseButton::Left), from);
    mouse(app, MouseEventKind::Drag(MouseButton::Left), to);
    mouse(app, MouseEventKind::Up(MouseButton::Left), to)
}

fn copy(text: impl Into<String>) -> [Effect; 1] {
    [Effect::ClipboardWrite(text.into())]
}

/// Tells `app` what the startup probe learned of the terminal.
fn probed(app: &mut Client, outcome: Outcome) {
    let outcome = Outcome {
        complete: true,
        measured: true,
        ..outcome
    };
    assert_eq!(update(app, Msg::Probe(outcome)), []);
}

// The column.

#[test]
fn a_line_of_80_letters_takes_two_rows() {
    let mut app = client();
    game(&mut app, &"a".repeat(80));
    assert_eq!(
        rows(&mut app, "main"),
        [row(EMPTY, "a".repeat(79)), row(EMPTY, "a")]
    );
}

#[test]
fn two_panes_next_to_each_other() {
    let mut app = client_with(&[
        "output",
        "editor below main",
        "output as side right of main",
        "[outputs.side]",
        r#"show = ["pages"]"#,
    ]);
    game(&mut app, "one");
    update(&mut app, Msg::Client(game_event(ARIA, "two", &["pages"])));
    assert_eq!(rows(&mut app, "main"), [row(EMPTY, "one")]);
    assert_eq!(rows(&mut app, "side"), [row(EMPTY, "two")]);
}

#[test]
fn the_bar_with_wide_ambiguous_characters() {
    let mut app = client();
    let profile = Profile::learn(&[("①", 2)]);
    assert_eq!((profile.width(BAR), profile.width(SIGN)), (2, 2));
    probed(
        &mut app,
        Outcome {
            profile,
            ..Outcome::default()
        },
    );
    notice(&mut app, "/nosuch");
    assert_eq!(
        rows(&mut app, "main"),
        [row(BAR, support::warning("unknown command /nosuch"))]
    );
}

#[test]
fn a_picture_starts_in_the_second_column() {
    let mut app = client();
    app.core.draw_pictures();
    probed(
        &mut app,
        Outcome {
            graphics: true,
            ..Outcome::default()
        },
    );
    let url = "https://example.com/a.png".to_owned();
    let ClientEvent::Event(line) = game_event(ARIA, "look", &[]) else {
        unreachable!("a game event is an event");
    };
    let line = Event {
        seq: 1,
        image_urls: vec![url.clone()],
        ..line
    };
    update(&mut app, Msg::Client(ClientEvent::Event(line)));
    // The client asks for the picture of a line that a frame showed.
    draw(&mut app);
    mu_tui::update(&mut app, mu_tui::Msg::Drawn);
    app.port.feed(Input::Picture(PictureAnswer {
        url,
        result: PictureResult::Picture(Picture {
            content_id: "a".to_owned(),
            width: 20,
            height: 20,
            png: b"PNG".to_vec(),
        }),
    }));
    update(&mut app, Msg::Clock(1));
    let buffer = draw(&mut app);
    // The line `look` is above its picture of 2 columns.
    let placeholders: Vec<u16> = (0..80)
        .filter(|&x| {
            split(buffer[(x, FIRST + 1)].symbol())
                .1
                .starts_with('\u{10eeee}')
        })
        .collect();
    assert_eq!(placeholders, [1, 2]);
}

/// The terminal draws no cell after a wide character, so the emoji of the leader, which ends in the
/// first column of a modal, must go.
#[test]
fn a_modal_over_a_system_line_keeps_its_frame() {
    let mut app = client();
    connects(&mut app);
    connects(&mut app);
    run_command(&mut app, "/help-toggle");
    let buffer = draw(&mut app);
    let left: Vec<&str> = (0..3).map(|x| buffer[(x, FIRST + 1)].symbol()).collect();
    assert_eq!(left, [BAR, " ", "│"]);
}

// The source bar.

#[test]
fn a_system_line_has_the_bar() {
    let mut app = client();
    connects(&mut app);
    assert_eq!(
        rows(&mut app, "main"),
        [row(BAR, support::system("connected"))]
    );
}

#[test]
fn each_row_of_a_notice_has_the_bar() {
    let mut app = client();
    let command = format!("/{}", "x".repeat(99));
    notice(&mut app, &command);
    assert_eq!(
        rows(&mut app, "main"),
        [
            row(BAR, support::warning("unknown command")),
            row(BAR, &command[..79]),
            row(BAR, &command[79..]),
        ]
    );
}

#[test]
fn an_echo_and_an_anti_idle_line_have_the_bar() {
    let mut app = client_with(&[
        "output",
        "editor below main",
        "output as sent right of main",
    ]);
    let kind = EventKind::EVENT_KIND_INPUT;
    event(&mut app, kind, Source::SOURCE_PLAYER, "look");
    event(&mut app, kind, Source::SOURCE_SYSTEM, "@@");
    assert_eq!(
        rows(&mut app, "sent"),
        [row(BAR, "> look"), row(BAR, "> @@")]
    );
}

#[test]
fn a_game_copies_a_system_line() {
    let mut app = client();
    game(&mut app, "🔌 connect aria ****");
    assert_eq!(rows(&mut app, "main"), [row(EMPTY, "🔌 connect aria ****")]);
}

#[test]
fn a_game_copies_an_echo() {
    let mut app = client();
    game(&mut app, "> look");
    assert_eq!(rows(&mut app, "main"), [row(EMPTY, "> look")]);
}

#[test]
fn a_game_draws_the_bar() {
    let mut app = client();
    game(&mut app, "▎🔌 connected");
    assert_eq!(rows(&mut app, "main"), [row(EMPTY, "▎🔌 connected")]);
}

#[test]
fn a_prompt_has_no_bar() {
    let mut app = client();
    prompt(&mut app, "HP: 10>");
    assert_eq!(rows(&mut app, "main"), [row(EMPTY, "HP: 10>")]);
}

#[test]
fn a_pane_of_all_worlds() {
    let mut app = client_with(&[
        "output",
        "editor below main",
        "output as all right of main",
        "[outputs.all]",
        r#"show = ["main"]"#,
        r#"worlds = ["*"]"#,
    ]);
    connects(&mut app);
    game(&mut app, "hello");
    assert_eq!(
        rows(&mut app, "all"),
        [
            row(BAR, format!("alpha/aria: {}", support::system("connected"))),
            row(EMPTY, "alpha/aria: hello"),
        ]
    );
}

// The sign.

#[test]
fn a_hidden_character_gives_the_sign() {
    let mut app = client();
    game(&mut app, "g\u{202e}old");
    assert_eq!(rows(&mut app, "main"), [row(SIGN, "gold")]);
}

#[test]
fn each_row_of_the_line_has_the_sign() {
    let mut app = client();
    game(&mut app, &format!("\u{202e}{}", "a".repeat(80)));
    assert_eq!(
        rows(&mut app, "main"),
        [row(SIGN, "a".repeat(79)), row(SIGN, "a")]
    );
}

#[test]
fn a_prompt_with_a_hidden_character_has_the_sign() {
    let mut app = client();
    prompt(&mut app, "HP\u{202e}>");
    assert_eq!(rows(&mut app, "main"), [row(SIGN, "HP>")]);
}

#[test]
fn a_control_character_gives_no_sign() {
    let mut app = client();
    game(&mut app, "a\u{7}b");
    assert_eq!(rows(&mut app, "main"), [row(EMPTY, "a\u{fffd}b")]);
}

// The mouse.

#[test]
fn a_drag_from_the_column() {
    let mut app = client();
    notice(&mut app, "/nosuch");
    let line = support::warning("unknown command /nosuch");
    assert_eq!(rows(&mut app, "main"), [row(BAR, line.clone())]);
    // The leader takes two cells, so the last letter is one column further than its place.
    let last = u16::try_from(line.chars().count()).unwrap() + 1;
    assert_eq!(drag(&mut app, (0, FIRST), (last, FIRST)), copy(line));
}

#[test]
fn a_drag_to_the_column() {
    let mut app = client();
    game(&mut app, "g\u{202e}old");
    assert_eq!(drag(&mut app, (4, FIRST), (0, FIRST)), copy("gold"));
}

#[test]
fn a_drag_from_the_column_of_the_second_row() {
    let mut app = client();
    game(&mut app, &format!("{}bcd", "a".repeat(79)));
    let row = FIRST + 1;
    assert_eq!(drag(&mut app, (0, row), (3, row)), copy("bcd"));
}

#[test]
fn a_press_on_the_column_of_a_prompt() {
    let mut app = client();
    game(&mut app, "hello");
    prompt(&mut app, "HP: 10>");
    // The prompt is on the last row of the pane.
    let row = rect_of(&app, "main").3 - 1;
    assert_eq!(row_of(&draw(&mut app), row, 1..80), "HP: 10>");
    let effects = drag(&mut app, (0, row), (3, FIRST));
    let reversed = |cell: &Cell| cell.modifier.contains(Modifier::REVERSED);
    assert_eq!(effects, []);
    assert!(!draw(&mut app).content().iter().any(reversed));
}

// The style.

/// The symbol and the foreground color of the status column in the first `count` rows of `main`.
fn colors(app: &mut Client, count: u16) -> Vec<(String, Color)> {
    let buffer = draw(app);
    (FIRST..FIRST + count)
        .map(|y| &buffer[(0, y)])
        .map(|cell| (cell.symbol().to_owned(), cell.fg))
        .collect()
}

#[test]
fn the_built_in_color() {
    let mut app = client();
    probed(
        &mut app,
        Outcome {
            truecolor: true,
            ..Outcome::default()
        },
    );
    notice(&mut app, "/nosuch");
    game(&mut app, "g\u{202e}old");
    let color = Color::Rgb(198, 120, 221);
    assert_eq!(
        colors(&mut app, 2),
        [(BAR.to_owned(), color), (SIGN.to_owned(), color)]
    );
}

#[test]
fn a_layer_sets_the_source_bar() {
    let mut app = client();
    let mut config = config(&["output", "editor below main"]);
    let entry = ("source-bar.fg".to_owned(), "\"green\"".to_owned());
    config.theme.extend([entry]);
    app.apply_config(config);
    notice(&mut app, "/nosuch");
    // This layout has no tabs, so `main` starts in the first row.
    let cell = draw(&mut app)[(0, 0)].clone();
    assert_eq!((cell.symbol(), cell.fg), (BAR, Color::Green));
}

#[test]
fn a_game_background_stays_out() {
    let mut app = client();
    game(&mut app, "\u{1b}[41mred");
    let buffer = draw(&mut app);
    assert_eq!(
        (buffer[(0, FIRST)].bg, buffer[(1, FIRST)].bg),
        (Color::Reset, Color::Red)
    );
}

/// A piece of a text of a game: any character, or one that could reach another column.
fn piece() -> impl Strategy<Value = String> {
    prop_oneof![
        any::<char>().prop_map(String::from),
        "[a-z ]{1,60}",
        prop::sample::select(vec![
            "▎",
            "\u{fffd}",
            "\u{202e}",
            "\u{2066}",
            "漢",
            "①",
            "👩‍👩‍👧",
            "🏴\u{e0067}\u{e007f}",
            "\u{1b}[41m",
            "\u{1b}[7m",
            "\u{1b}[1G",
            "\u{301}",
            "\r",
            "\u{8}",
            "\t",
        ])
        .prop_map(str::to_owned),
    ]
}

proptest! {
    #[test]
    fn a_game_line_leaves_the_status_column_alone(
        pieces in proptest::collection::vec(piece(), 1..12),
        is_prompt in any::<bool>(),
        wide in any::<bool>(),
    ) {
        let text = pieces.concat();
        let mut app = client();
        let ambiguous = if wide { 2 } else { 1 };
        probed(&mut app, Outcome { profile: Profile::learn(&[("①", ambiguous)]), ..Outcome::default() });
        if is_prompt {
            prompt(&mut app, &text);
        } else {
            game(&mut app, &text);
        }
        let buffer = draw(&mut app);
        let empty = Cell::default();
        let mut sign = Cell::default();
        sign.set_symbol(SIGN).set_fg(xterm(0xc6, 0x78, 0xdd));
        // The last rows of the screen are the rule, the editor, a rule and the statusline.
        for y in FIRST..20 {
            let cell = &buffer[(0, y)];
            prop_assert!(*cell == empty || *cell == sign, "{y}: {cell:?} for {text:?}");
        }
    }
}
