//! A bound editor in the client: its label, its unsent texts, its history and its commands.

mod support;

use mu_client::ClientEvent;
use mu_model::{DraftHolder, DraftTarget};
use mu_proto::{EditorTarget, GetClientConfigResponse, World};
use mu_tui::{EntryId, view};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::{Buffer, Cell};
use ratatui::style::Color;
use support::{Client, Msg, Rows, press, type_text, update};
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
    let mut app = support::clocked(Client::new(["alpha/aria".to_owned()]));
    set_up(&mut app, lines, theme);
    page(&mut app, persons);
    app
}

/// Gives `app` the layout of `lines` and the fields of `theme` over the built-in theme.
fn set_up(app: &mut Client, lines: &[&str], theme: &[(&str, &str)]) {
    app.apply_config(config(lines, theme));
}

/// The configuration of the layout `mine` of `lines`, with the fields of `theme` over the
/// built-in theme.
fn config(lines: &[&str], theme: &[(&str, &str)]) -> GetClientConfigResponse {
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
    reply
}

/// The layout with the unbound editor `editor` beside `reply`.
const BOTH: [&str; 4] = [
    "output",
    "output as pages right of main",
    "editor below main",
    "editor as reply below pages",
];

/// A client of `alpha/aria` with the drafts of `rows`, the layout of `place` that binds `reply`
/// to `pages`, a tab for each of `tabs`, and the fields of `theme` over the built-in theme.
fn drafting(rows: &mut Rows, place: &[&str], tabs: &[&str], theme: &[(&str, &str)]) -> Client {
    let tables = [
        "[outputs.pages]",
        r#"show = ["pages"]"#,
        r#"group = "player""#,
        "[editors.reply]",
        r#"to = "pages""#,
    ];
    let lines: Vec<&str> = place.iter().chain(&tables).copied().collect();
    let mut app = Client::with_drafts(["alpha/aria".to_owned()]);
    set_up(&mut app, &lines, theme);
    update(&mut app, Msg::Clock(0));
    for person in tabs {
        page(&mut app, &[person]);
    }
    rows.run(&mut app);
    app
}

/// A file with the free draft `text` of `editor` of `alpha/aria` for the conversation with
/// `person`.
fn waiting(editor: &str, person: &str, text: &str) -> Rows {
    let mut rows = Rows::with(&[("alpha/aria", editor, text)]);
    rows.row(text).target = Some(DraftTarget::Persons(vec![person.to_owned()]));
    rows
}

/// Runs the entry `draft-list`, and the file answers.
fn draft_list(app: &mut Client, rows: &mut Rows) {
    let entry = EntryId::named("draft-list").expect("an entry");
    update(app, Msg::Run { entry, arg: None });
    rows.run(app);
}

/// The first row of the screen that holds the title `pages`, which has the tabs.
fn tab_row(app: &mut Client) -> String {
    let buffer = draw(app, 80);
    row(&buffer, place_of(&buffer, "[pages] |").1)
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

/// The rows of a screen of 80 columns.
fn screen(app: &mut Client) -> String {
    let buffer = draw(app, 80);
    (0..buffer.area.height)
        .map(|y| row(&buffer, y) + "\n")
        .collect()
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
fn the_look_of_a_conversation() {
    let mut app = bound(&WIDE, &["Bob"], &[]);
    click(&mut app, 80, "Bob");
    insta::assert_snapshot!(screen(&mut app));
}

#[test]
fn the_look_of_the_tab_all() {
    let mut app = bound(&WIDE, &["Bob"], &[]);
    insta::assert_snapshot!(screen(&mut app));
}

#[test]
fn the_look_of_an_editor_with_no_target() {
    let lines = [
        &WIDE[..1],
        &WIDE[2..],
        &["[editors.reply]", r#"to = "pages""#],
    ]
    .concat();
    let mut app = paged(&lines, &["Bob"], &[]);
    insta::assert_snapshot!(screen(&mut app));
}

#[test]
fn the_look_of_a_tab_with_unsent_text() {
    let mut app = bound(&WIDE, &["Bob"], &[]);
    page(&mut app, &["Joe"]);
    click(&mut app, 80, "Bob");
    type_text(&mut app, "yes");
    click(&mut app, 80, "Joe");
    insta::assert_snapshot!(screen(&mut app));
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
    // The returned text has the cursor at its start, so the command goes into an empty editor.
    press(&mut app, KeyCode::Char('e'), Modifiers::CONTROL);
    for _ in 0.."yes".len() {
        press(&mut app, KeyCode::Backspace, Modifiers::NONE);
    }
    support::run_command(&mut app, "/editor-set reply to none");
    assert_eq!(app.input(), "");
    let buffer = draw(&mut app, 80);
    let (_, _, _, line) = support::rect_of(&app, "reply");
    assert!(
        !row(&buffer, line).contains(" to "),
        "{}",
        row(&buffer, line)
    );
}

#[test]
fn a_refused_line_of_another_world() {
    let mut app = support::clocked(Client::new(["alpha/aria", "beta/bryn"].map(str::to_owned)));
    let tables = [
        "[outputs.pages]",
        r#"show = ["pages"]"#,
        r#"group = "player""#,
        "[editors.reply]",
        r#"to = "pages""#,
    ];
    let lines: Vec<&str> = BOTH.iter().chain(&tables).copied().collect();
    set_up(&mut app, &lines, &[]);
    focus(&mut app, "editor");
    type_text(&mut app, "look");
    let send = support::send_of(&press(&mut app, KeyCode::Enter, Modifiers::NONE));
    support::run_command(&mut app, "/world-next");
    focus(&mut app, "reply");
    update(
        &mut app,
        Msg::Reply(support::refused(&send, "not connected")),
    );
    support::run_command(&mut app, "/world-next");
    let editor = app.editor(&support::block("editor"));
    assert_eq!(
        editor.map(mu_tui::EditorState::text).as_deref(),
        Some("look")
    );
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
fn the_words_of_the_table_editor_target() {
    let mut app = bound(&WIDE, &["Bob"], &[]);
    page(&mut app, &["Joe"]);
    let tables = [
        "[outputs.pages]",
        r#"show = ["pages"]"#,
        r#"group = "player""#,
        "[editors.reply]",
        r#"to = "pages""#,
    ];
    let lines: Vec<&str> = WIDE.iter().chain(&tables).copied().collect();
    let mut words = config(&lines, &[]);
    // A client takes a configuration with a new revision.
    words.revision = "words".to_owned();
    words.editor_target = EditorTarget {
        label: "> {tab}".to_owned(),
        new_page: "new".to_owned(),
        no_target: "none".to_owned(),
        draft_mark: "✎".to_owned(),
        ..Default::default()
    }
    .into();
    app.apply_config(words);
    click(&mut app, 80, "Bob");
    type_text(&mut app, "yes");
    click(&mut app, 80, "Joe");
    let buffer = draw(&mut app, 80);
    let (_, _, _, line) = support::rect_of(&app, "reply");
    let line = row(&buffer, line);
    assert!(line.contains(" > Joe "), "{line}");
    let tabs = tab_row(&mut app);
    assert!(tabs.contains("Bob✎"), "{tabs}");
}

#[test]
fn a_color_for_a_conversation() {
    let mut app = bound(&WIDE, &["Bob"], &[("editor-target.fg", "\"green\"")]);
    click(&mut app, 80, "Bob");
    let label = cells(&draw(&mut app, 80), "to Bob");
    assert!(label.iter().all(|cell| cell.fg == Color::Green));
}

#[test]
fn a_draft_comes_back_to_another_spelling() {
    let mut rows = waiting("reply", "bob", "yes");
    let mut app = drafting(&mut rows, &WIDE, &["Bob"], &[]);
    click(&mut app, 80, "Bob");
    rows.run(&mut app);
    assert_eq!(app.input(), "yes");
}

#[tokio::test]
async fn a_draft_of_a_conversation_after_a_restart() {
    let mut rows = Rows::default();
    let mut app = drafting(&mut rows, &WIDE, &["Bob"], &[]);
    click(&mut app, 80, "Bob");
    type_text(&mut app, "yes, one mom");
    rows.quit(&mut app).await;
    rows.row("yes, one mom").holder = DraftHolder::Nobody;

    let mut app = drafting(&mut rows, &WIDE, &["Bob"], &[]);
    assert_eq!(app.input(), "");
    click(&mut app, 80, "Bob");
    assert_eq!(app.input(), "yes, one mom");
    click(&mut app, 80, "all");
    assert_eq!(app.input(), "");
}

#[test]
fn pull_a_page_into_an_ordinary_editor() {
    let mut rows = waiting("reply", "Bob", "secret");
    let mut app = drafting(&mut rows, &BOTH, &["Joe"], &[]);
    // The list takes its room from the screen of the last draw.
    draw(&mut app, 80);
    draft_list(&mut app, &mut rows);
    let shown = row(
        &draw(&mut app, 80),
        place_of(&draw(&mut app, 80), "secret").1,
    );
    assert!(shown.contains("to Bob"), "{shown}");
    press(&mut app, KeyCode::Enter, Modifiers::NONE);
    rows.run(&mut app);
    assert_eq!(app.input(), "");
    assert!(app.modal().is_some());
    let alert = app.alert().expect("a warning");
    assert!(alert.contains("Bob"), "{alert}");
}

#[test]
fn pull_a_page_into_its_conversation() {
    // A draft of the editor `notes`, which `reply` does not take by itself.
    let mut rows = waiting("notes", "Bob", "secret");
    let mut app = drafting(&mut rows, &WIDE, &["Bob"], &[]);
    click(&mut app, 80, "Bob");
    rows.run(&mut app);
    draft_list(&mut app, &mut rows);
    press(&mut app, KeyCode::Enter, Modifiers::NONE);
    rows.run(&mut app);
    assert_eq!(app.input(), "secret");
}

#[test]
fn pull_after_a_rename_with_the_list_open() {
    let mut rows = waiting("notes", "Bob", "secret");
    let mut app = drafting(&mut rows, &WIDE, &["Bob"], &[]);
    click(&mut app, 80, "Bob");
    rows.run(&mut app);
    draft_list(&mut app, &mut rows);
    let entry = EntryId::named("block-rename").expect("an entry");
    let arg = Some("reply answer".to_owned());
    update(&mut app, Msg::Run { entry, arg });
    rows.run(&mut app);
    press(&mut app, KeyCode::Enter, Modifiers::NONE);
    rows.run(&mut app);
    assert_eq!(app.input(), "secret");
}

#[test]
fn a_waiting_reply() {
    let mut app = bound(&WIDE, &["Bob"], &[]);
    page(&mut app, &["Joe"]);
    click(&mut app, 80, "Bob");
    type_text(&mut app, "yes, one mom");
    click(&mut app, 80, "Joe");
    let tabs = tab_row(&mut app);
    assert!(tabs.contains("Bob~"), "{tabs}");
    assert!(tabs.contains("[Joe]") && !tabs.contains("[Joe]~"), "{tabs}");
}

#[test]
fn the_mark_after_a_restart() {
    let mut rows = waiting("reply", "Bob", "yes");
    let mut app = drafting(&mut rows, &WIDE, &["Bob"], &[]);
    let tabs = tab_row(&mut app);
    assert!(tabs.contains("Bob~"), "{tabs}");
}

#[test]
fn the_mark_goes_with_the_text() {
    let mut app = bound(&WIDE, &["Bob"], &[]);
    page(&mut app, &["Joe"]);
    click(&mut app, 80, "Bob");
    type_text(&mut app, "y");
    click(&mut app, 80, "Joe");
    click(&mut app, 80, "Bob");
    press(&mut app, KeyCode::Backspace, Modifiers::NONE);
    click(&mut app, 80, "Joe");
    let tabs = tab_row(&mut app);
    assert!(tabs.contains("Bob") && !tabs.contains('~'), "{tabs}");
}

#[test]
fn a_color_for_the_mark() {
    let mut app = bound(&WIDE, &["Bob"], &[("tab-draft.fg", "\"magenta\"")]);
    page(&mut app, &["Joe"]);
    click(&mut app, 80, "Bob");
    type_text(&mut app, "yes");
    click(&mut app, 80, "Joe");
    let marked = cells(&draw(&mut app, 80), "Bob~");
    assert_eq!(marked[3].fg, Color::Magenta);
    assert!(marked[..3].iter().all(|cell| cell.fg != Color::Magenta));
}

/// Types `text` in the editor with the input focus and sends it, and the server takes the line.
fn send(app: &mut Client, text: &str) {
    type_text(app, text);
    let effects = press(app, KeyCode::Enter, Modifiers::NONE);
    let send = support::send_of(&effects);
    update(app, Msg::Reply(support::taken(&send)));
}

/// A client whose layout binds `reply` to `pages`, with the tabs `Bob` and `Joe`. The world has
/// a page form.
fn two_persons(place: &[&str]) -> Client {
    let mut app = bound(place, &["Bob"], &[]);
    page(&mut app, &["Joe"]);
    let world = World {
        reply_form: "page {names}={text}".to_owned(),
        ..support::world_of("alpha/aria")
    };
    update(&mut app, Msg::Listed(Ok(vec![world])));
    app
}

fn focus(app: &mut Client, block: &str) {
    // A click finds its pane on the screen of the last draw.
    draw(app, 80);
    let (first, _, top, _) = support::rect_of(app, block);
    click_at(app, first - 1, top - 1);
}

/// Presses Up, and gives what the editor with the input focus holds then.
fn up(app: &mut Client) -> String {
    press(app, KeyCode::Up, Modifiers::NONE);
    app.input()
}

#[test]
fn up_in_the_conversation() {
    let mut app = two_persons(&WIDE);
    click(&mut app, 80, "Bob");
    send(&mut app, "yes");
    click(&mut app, 80, "Joe");
    send(&mut app, "sure");
    click(&mut app, 80, "Bob");
    assert_eq!(up(&mut app), "yes");
}

#[test]
fn a_rename_with_the_history_search_open() {
    let mut app = two_persons(&BOTH);
    click(&mut app, 80, "Bob");
    focus(&mut app, "editor");
    for text in ["look", "north", "west"] {
        send(&mut app, text);
    }
    focus(&mut app, "reply");
    send(&mut app, "yes");
    send(&mut app, "sure");
    press(&mut app, KeyCode::Char('r'), Modifiers::CONTROL);
    let entry = EntryId::named("block-rename").expect("an entry");
    let arg = Some("reply answer".to_owned());
    update(&mut app, Msg::Run { entry, arg });
    press(&mut app, KeyCode::Enter, Modifiers::NONE);
    assert_eq!(app.input(), "sure");
}

#[test]
fn the_same_text_to_two_persons() {
    let mut app = two_persons(&WIDE);
    click(&mut app, 80, "Bob");
    send(&mut app, "yes");
    click(&mut app, 80, "Joe");
    send(&mut app, "yes");
    assert_eq!(up(&mut app), "yes");
    click(&mut app, 80, "Bob");
    assert_eq!(up(&mut app), "yes");
}

#[test]
fn a_walk_stays_with_its_conversation() {
    let mut app = two_persons(&WIDE);
    click(&mut app, 80, "Bob");
    send(&mut app, "yes");
    type_text(&mut app, "half");
    assert_eq!(up(&mut app), "yes");
    click(&mut app, 80, "Joe");
    press(&mut app, KeyCode::Down, Modifiers::NONE);
    assert_eq!(app.input(), "");
}

#[test]
fn a_command_with_no_target() {
    let place = [
        "output",
        "editor below main",
        "editor as reply below editor",
        "[outputs.pages]",
        r#"show = ["pages"]"#,
        r#"group = "player""#,
        "[editors.reply]",
        r#"to = "pages""#,
    ];
    let mut app = paged(&place, &["Bob"], &[]);
    focus(&mut app, "reply");
    support::run_command(&mut app, "/search-open dragon");
    press(&mut app, KeyCode::Escape, Modifiers::NONE);
    focus(&mut app, "editor");
    assert_eq!(up(&mut app), "");
}

/// The layout with `reply` between the unbound editor `editor` and the bottom edge.
const STACKED: [&str; 8] = [
    "output",
    "editor below main",
    "editor as reply below editor",
    "[outputs.pages]",
    r#"show = ["pages"]"#,
    r#"group = "player""#,
    "[editors.reply]",
    r#"to = "pages""#,
];

#[test]
fn no_target_with_no_page_form() {
    let mut app = paged(&STACKED, &["Bob"], &[]);
    let buffer = draw(&mut app, 80);
    let (_, _, _, line) = support::rect_of(&app, "reply");
    let line = row(&buffer, line);
    assert!(line.contains(" no target "), "{line}");
    assert!(!line.contains("name=text"), "{line}");
}

#[test]
fn a_command_from_a_bound_editor_is_not_paged() {
    let mut app = two_persons(&BOTH);
    focus(&mut app, "reply");
    click(&mut app, 80, "Bob");
    type_text(&mut app, "/search-open dragon");
    let effects = press(&mut app, KeyCode::Enter, Modifiers::NONE);
    assert!(support::sends_of(&effects).is_empty(), "{effects:?}");
    let buffer = draw(&mut app, 80);
    let (column, _) = place_of(&buffer, "> dragon");
    assert!(column < 80);
}

#[test]
fn a_command_for_a_conversation_of_another_world() {
    let mut app = support::clocked(Client::new(["alpha/aria", "beta/bryn"].map(str::to_owned)));
    let tables = [
        "[outputs.pages]",
        r#"show = ["pages"]"#,
        r#"group = "player""#,
        r#"worlds = ["*"]"#,
        "[editors.reply]",
        r#"to = "pages""#,
    ];
    let lines: Vec<&str> = WIDE.iter().chain(&tables).copied().collect();
    set_up(&mut app, &lines, &[]);
    let game = support::game_event("beta/bryn", "Bob pages: hi", &["pages"]);
    let ClientEvent::Event(mut event) = game else {
        unreachable!("a game event");
    };
    event.page_names = vec!["Bob".to_owned()];
    update(&mut app, Msg::Client(ClientEvent::Event(event)));
    focus(&mut app, "reply");
    click(&mut app, 80, "bryn:Bob");
    support::run_command(&mut app, "/search-open dragon");
    press(&mut app, KeyCode::Escape, Modifiers::NONE);
    assert_eq!(up(&mut app), "/search-open dragon");
}

#[test]
fn up_in_an_editor_with_no_binding() {
    let mut app = two_persons(&BOTH);
    focus(&mut app, "editor");
    send(&mut app, "look");
    focus(&mut app, "reply");
    click(&mut app, 80, "Bob");
    send(&mut app, "yes");
    focus(&mut app, "editor");
    assert_eq!(up(&mut app), "look");
}

#[test]
fn a_page_line_is_in_no_history() {
    let mut app = two_persons(&BOTH);
    focus(&mut app, "reply");
    click(&mut app, 80, "Bob");
    send(&mut app, "hi");
    send(&mut app, "/pane-tab-send hi");
    assert_eq!(app.history("alpha/aria"), Some(vec![]));
    assert_eq!(up(&mut app), "/pane-tab-send hi");
    assert_eq!(up(&mut app), "hi");
    assert_eq!(up(&mut app), "hi");
}
