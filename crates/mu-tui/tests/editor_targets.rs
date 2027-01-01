//! The label of a bound editor on the line below it, read from the drawn screen.

mod support;

use mu_client::ClientEvent;
use mu_proto::{GetClientConfigResponse, World};
use mu_tui::view;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::{Buffer, Cell};
use ratatui::style::Color;
use support::{Client, Msg, press, type_text, update};
use termina::Event as TermEvent;
use termina::event::{KeyCode, Modifiers, MouseButton, MouseEvent, MouseEventKind};

/// The layout with the editor `reply` over the full width.
const WIDE: [&str; 4] = [
    "output",
    "output as pages above main",
    "editor as reply below main",
    "statusline below reply",
];

/// The layout with `reply` at the bottom edge, below the pane of the pages.
const EDGE: [&str; 3] = [
    "output",
    "output as pages right of main",
    "editor as reply below pages",
];

/// A client of `alpha/aria` with the layout of `place` that binds `reply` to `pages`, a tab
/// of `persons`, and the fields of `theme` over the built-in theme.
fn bound(place: &[&str], persons: &[&str], theme: &[(&str, &str)]) -> Client {
    let tables = [
        "[outputs.pages]",
        r#"show = ["pages"]"#,
        r#"group = "player""#,
        "[editors.reply]",
        r#"to = "pages""#,
    ];
    let lines: Vec<&str> = place.iter().chain(&tables).copied().collect();
    paged(&lines, persons, theme)
}

/// A client of `alpha/aria` with the layout of `lines`, a tab of `persons` in each output of
/// pages, and the fields of `theme` over the built-in theme.
fn paged(lines: &[&str], persons: &[&str], theme: &[(&str, &str)]) -> Client {
    let mut reply = GetClientConfigResponse {
        revision: "bound".to_owned(),
        echo: "dim".to_owned(),
        theme: support::builtin_theme(),
        layout_name: "mine".to_owned(),
        layout: support::plan(lines).into(),
        ..Default::default()
    };
    for (field, value) in theme {
        reply.theme.insert((*field).to_owned(), (*value).to_owned());
    }
    let mut app = support::clocked(Client::new(["alpha/aria".to_owned()]));
    app.apply_config(reply);
    page(&mut app, persons);
    app
}

/// A page of `persons` that the game of `alpha/aria` sends.
fn page(app: &mut Client, persons: &[&str]) {
    let game = support::game_event("alpha/aria", "Bob pages: hi", &["pages"]);
    let ClientEvent::Event(mut event) = game else {
        unreachable!("a game event");
    };
    event.page_names = persons.iter().map(ToString::to_string).collect();
    update(app, Msg::Client(ClientEvent::Event(event)));
}

fn draw(app: &mut Client, width: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, 24)).expect("a terminal");
    terminal.draw(|frame| view(app, frame)).expect("a frame");
    terminal.backend().buffer().clone()
}

fn row(buffer: &Buffer, y: u16) -> String {
    (0..buffer.area.width)
        .map(|x| buffer[(x, y)].symbol())
        .collect()
}

/// The column and the row of the first `text` on the screen.
fn place_of(buffer: &Buffer, text: &str) -> (u16, u16) {
    (0..buffer.area.height)
        .find_map(|y| {
            let row = row(buffer, y);
            let bytes = row.find(text)?;
            let column = u16::try_from(row[..bytes].chars().count()).expect("a column");
            Some((column, y))
        })
        .unwrap_or_else(|| panic!("no {text} on the screen"))
}

/// Clicks the first `text` on a screen of `width` columns.
fn click(app: &mut Client, width: u16, text: &str) {
    let (column, row) = place_of(&draw(app, width), text);
    click_at(app, column, row);
}

/// Clicks the cell at `column` and `row`, from 0.
fn click_at(app: &mut Client, column: u16, row: u16) {
    for kind in [
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
    ] {
        let event = MouseEvent {
            kind,
            column,
            row,
            modifiers: Modifiers::NONE,
        };
        update(app, Msg::Terminal(TermEvent::Mouse(event)));
    }
}

/// The line below `reply`, which holds its label.
fn label_line(buffer: &Buffer, label: &str) -> String {
    row(buffer, place_of(buffer, label).1)
}

/// The cells of `text` on the screen.
fn cells(buffer: &Buffer, text: &str) -> Vec<Cell> {
    let (column, row) = place_of(buffer, text);
    (column..)
        .take(text.chars().count())
        .map(|x| buffer[(x, row)].clone())
        .collect()
}

#[test]
fn the_line_of_a_bound_editor() {
    let mut app = bound(&WIDE, &["Bob"], &[]);
    click(&mut app, 120, "Bob");
    type_text(&mut app, "yes");
    let line = label_line(&draw(&mut app, 120), "to Bob");
    assert!(line.starts_with("─ to Bob ─"), "{line}");
    assert!(
        line.trim_end_matches('─')
            .ends_with(" 3 chars · 1 word · 1 line · <1% of 1 MiB "),
        "{line}"
    );
}

#[test]
fn the_line_of_the_tab_all() {
    let mut app = bound(&WIDE, &["Bob"], &[]);
    click(&mut app, 60, "Bob");
    assert!(label_line(&draw(&mut app, 60), "to Bob").starts_with("─ to Bob ─"));
    click(&mut app, 60, "all");
    let line = label_line(&draw(&mut app, 60), "no target");
    assert!(
        line.contains(" no target · name=text starts a page "),
        "{line}"
    );
}

#[test]
fn a_long_group_of_names() {
    let place = [
        "output",
        "output as pages right of main, 20",
        "editor as reply below pages",
    ];
    let mut app = bound(&place, &["Bartholomew", "Anastasia", "Bob"], &[]);
    click(&mut app, 80, "Bart");
    let (first, last, _, _) = support::rect_of(&app, "reply");
    assert_eq!(last - first + 1, 20);
    let line = label_line(&draw(&mut app, 80), "to ");
    assert!(line.contains(" to Bartholomew+2 "), "{line}");
}

#[test]
fn a_bound_editor_at_the_bottom_edge() {
    let mut app = bound(&EDGE, &["Bob"], &[]);
    click(&mut app, 80, "Bob");
    let buffer = draw(&mut app, 80);
    assert!(
        row(&buffer, 23).contains("─ to Bob ─"),
        "{}",
        row(&buffer, 23)
    );
    let (_, _, _, last_row) = support::rect_of(&app, "reply");
    assert_eq!(last_row, 23);
}

#[test]
fn two_outputs_of_pages() {
    let lines = [
        "output",
        "output as pages right of main",
        "editor as reply below pages",
        "output as friends below reply",
        "editor as answer below friends",
        "[outputs.pages]",
        r#"show = ["pages"]"#,
        r#"group = "player""#,
        "[outputs.friends]",
        r#"show = ["pages"]"#,
        r#"group = "player""#,
        "[editors.reply]",
        r#"to = "pages""#,
        "[editors.answer]",
        r#"to = "friends""#,
    ];
    let mut app = paged(&lines, &["Bob"], &[]);
    // The first `Bob` on the screen is the tab of `pages`.
    click(&mut app, 80, "Bob");
    let (first, _, top, _) = support::rect_of(&app, "answer");
    click_at(&mut app, first - 1, top - 1);
    press(&mut app, KeyCode::Char('.'), Modifiers::ALT);
    let buffer = draw(&mut app, 80);
    let (_, _, _, reply_line) = support::rect_of(&app, "reply");
    let (_, _, _, answer_line) = support::rect_of(&app, "answer");
    assert!(
        row(&buffer, reply_line).contains(" to Bob "),
        "{}",
        row(&buffer, reply_line)
    );
    assert!(
        row(&buffer, answer_line).contains(" to Bob "),
        "{}",
        row(&buffer, answer_line)
    );
}

#[test]
fn a_step_to_another_tab_and_back() {
    let mut app = bound(&WIDE, &["Bob"], &[]);
    page(&mut app, &["Joe"]);
    click(&mut app, 80, "Bob");
    type_text(&mut app, "yes, one mom");
    click(&mut app, 80, "Joe");
    assert_eq!(app.input(), "");
    click(&mut app, 80, "Bob");
    assert_eq!(app.input(), "yes, one mom");
}

#[test]
fn a_refused_page() {
    let mut app = bound(&WIDE, &["Bob"], &[]);
    let world = World {
        reply_form: "page {names}={text}".to_owned(),
        ..support::world_of("alpha/aria")
    };
    update(&mut app, Msg::Listed(Ok(vec![world])));
    click(&mut app, 80, "Bob");
    type_text(&mut app, "yes");
    let send = support::send_of(&press(&mut app, KeyCode::Enter, Modifiers::NONE));
    assert_eq!((send.text(), app.input().as_str()), ("page Bob=yes", ""));
    update(
        &mut app,
        Msg::Reply(support::refused(&send, "not connected")),
    );
    assert_eq!(app.input(), "yes");
    support::run_command(&mut app, "/editor-set reply to none");
    assert_eq!(app.input(), "");
}

#[test]
fn the_binding_goes() {
    let place = [
        "output",
        "output as pages above main",
        "editor as reply below main",
        "editor as other below reply",
    ];
    let mut app = bound(&place, &["Bob"], &[]);
    click(&mut app, 80, "Bob");
    type_text(&mut app, "secret");
    let (first, _, top, _) = support::rect_of(&app, "other");
    click_at(&mut app, first - 1, top - 1);
    support::run_command(&mut app, "/editor-set reply to none");
    let reply = support::block("reply");
    let held = |app: &Client| app.editor(&reply).map(mu_tui::EditorState::text);
    assert_eq!(held(&app).unwrap_or_default(), "");
    support::run_command(&mut app, "/editor-set reply to pages");
    assert_eq!(held(&app).as_deref(), Some("secret"));
}

#[test]
fn the_label_of_no_target_stands_out() {
    let mut app = bound(&WIDE, &["Bob"], &[]);
    click(&mut app, 80, "Bob");
    let buffer = draw(&mut app, 80);
    let line = buffer[(0, place_of(&buffer, "to Bob").1)].clone();
    let before = cells(&buffer, "to Bob");
    assert!(before.iter().all(|cell| cell.style() == line.style()));
    click(&mut app, 80, "all");
    let buffer = draw(&mut app, 80);
    let label = cells(&buffer, "no target");
    // The built-in color of an info notice.
    assert!(
        label.iter().all(|cell| cell.fg == Color::Indexed(75)),
        "{:?}",
        label[0]
    );
}

#[test]
fn a_color_for_a_conversation() {
    let mut app = bound(&WIDE, &["Bob"], &[("editor-target.fg", "\"green\"")]);
    click(&mut app, 80, "Bob");
    let label = cells(&draw(&mut app, 80), "to Bob");
    assert!(label.iter().all(|cell| cell.fg == Color::Green));
}
