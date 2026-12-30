//! The question of a quit: what opens it, what answers it, what it names, and how it shows.
//! [`Rows`] stands for the file of the drafts.

use mu_client::{ClientEvent, LostCause};
use mu_config::KeyContext;
use mu_model::{DRAFT_MAX, ReadError};
use mu_proto::GetClientConfigResponse;
use mu_tui::modal::Modal;
use mu_tui::{EntryId, view};
use proptest::prelude::*;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use termina::Event as TermEvent;
use termina::event::{KeyCode, KeyEvent, Modifiers, MouseButton, MouseEvent, MouseEventKind};

use support::{
    Client, Effect, Msg, Rows, bind_keys, block, id, numbered, press, reset_to, run_command,
    send_of, taken, type_text, update,
};

mod support;

const ARIA: &str = "alpha/aria";
const BRYN: &str = "beta/bryn";
const TITLE: &str = "leave the client?";
const KEYS: &str = "enter or space leaves, esc stays";
const SHORT: &str = "leave? enter yes, esc no";
const LOST: &str = "unsaved drafts are lost";
const ONE_LINE: &str = "1 line not sent yet is dropped";
const TWO_LINES: &str = "2 lines not sent yet are dropped";
const BIG: (u16, u16) = (80, 24);
const TWO_EDITORS: &[&str] = &[
    "output",
    "editor below main",
    "editor as notes below editor",
];

/// A client with the two worlds and a line of output, whose drafts are in `rows`.
fn client(rows: &mut Rows) -> Client {
    client_with(rows, &["output", "tabs above main", "editor below main"])
}

/// [`client`] with the layout `lines`.
fn client_with(rows: &mut Rows, lines: &[&str]) -> Client {
    let mut app = Client::with_drafts([ARIA, BRYN].map(str::to_owned));
    set_layout(&mut app, lines);
    update(&mut app, Msg::Clock(0));
    update(&mut app, Msg::Client(numbered(ARIA, 1)));
    draw(&mut app, BIG);
    rows.run(&mut app);
    app
}

/// A client with the two worlds and the layout `lines`, and with no file of the drafts.
fn client_with_no_file(lines: &[&str]) -> Client {
    let mut app = Client::new([ARIA, BRYN].map(str::to_owned));
    set_layout(&mut app, lines);
    update(&mut app, Msg::Clock(0));
    draw(&mut app, BIG);
    app
}

fn set_layout(app: &mut Client, lines: &[&str]) {
    app.apply_config(GetClientConfigResponse {
        revision: format!("{lines:?}"),
        echo: "dim".to_owned(),
        layout_name: "mine".to_owned(),
        layout: support::plan(lines).into(),
        theme: support::builtin_theme(),
        ..Default::default()
    });
}

fn draw(app: &mut Client, (width, height): (u16, u16)) -> Terminal<TestBackend> {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| view(app, frame)).unwrap();
    terminal
}

/// The rows of a screen of `size`, with no trailing spaces.
fn rows_of(app: &mut Client, size: (u16, u16)) -> Vec<String> {
    let terminal = draw(app, size);
    let buffer = terminal.backend().buffer();
    (0..size.1)
        .map(|y| support::row_of(buffer, y, 0..size.0))
        .collect()
}

/// The rows in the frame of the confirm box on a screen of `size`, or none with no box. A row that
/// goes on in the next one is two rows.
fn box_on(app: &mut Client, size: (u16, u16)) -> Option<Vec<String>> {
    let rows = rows_of(app, size);
    let at = rows
        .iter()
        .position(|row| row.contains(&format!("╭{TITLE}")))?;
    let inside = rows[at + 1..].iter().map_while(|row| {
        let (_, rest) = row.split_once('│')?;
        let (text, _) = rest.rsplit_once('│')?;
        Some(text.trim().to_owned())
    });
    Some(inside.collect())
}

/// [`box_on`] a screen of 80 by 24.
fn box_of(app: &mut Client) -> Option<Vec<String>> {
    box_on(app, BIG)
}

/// Whether the confirm box shows.
fn asks(app: &mut Client) -> bool {
    box_of(app).is_some()
}

/// Whether the confirm box has the row `text`.
fn says(app: &mut Client, text: &str) -> bool {
    let rows = box_of(app).expect("the confirm box");
    rows.iter().any(|row| row == text)
}

fn key(app: &mut Client, code: KeyCode) -> Vec<Effect> {
    press(app, code, Modifiers::NONE)
}

fn ctrl(app: &mut Client, c: char) -> Vec<Effect> {
    press(app, KeyCode::Char(c), Modifiers::CONTROL)
}

/// Presses Ctrl+C, which opens the question and does not end the client.
fn ask(app: &mut Client) {
    assert!(!ends(&ctrl(app, 'c')));
}

/// Whether `effects` end the client. They can also hold the wait for the end of a notice.
fn ends(effects: &[Effect]) -> bool {
    effects.contains(&Effect::Quit)
}

fn paste(app: &mut Client, text: &str) -> Vec<Effect> {
    update(app, Msg::Terminal(TermEvent::Paste(text.to_owned())))
}

fn mouse(app: &mut Client, kind: MouseEventKind, column: u16, row: u16) -> Vec<Effect> {
    let mouse = MouseEvent {
        kind,
        column,
        row,
        modifiers: Modifiers::NONE,
    };
    update(app, Msg::Terminal(TermEvent::Mouse(mouse)))
}

fn text(app: &Client, editor: &str) -> String {
    app.text_of(app.focused().map(id), &block(editor))
        .unwrap_or_default()
}

/// Gives the input focus to `editor`, the other one of two editors.
fn focus(app: &mut Client, editor: &str) {
    let entry = EntryId::named("editor-next").expect("an entry");
    update(app, Msg::Run { entry, arg: None });
    assert_eq!(app.input_block(), block(editor));
}

/// Ends the pause before a save, and then the save.
fn save(app: &mut Client, rows: &mut Rows) {
    update(app, Msg::Drafts);
    rows.run(app);
}

/// Sends `one` and `two` to the current world. The server answers neither. Gives the send of `one`.
fn two_lines_wait(app: &mut Client) -> mu_client::Send {
    let first = send_of(&run_command(app, "one"));
    run_command(app, "two");
    first
}

/// Runs `client-quit` from the list of commands.
fn quit_from_the_list(app: &mut Client) -> Vec<Effect> {
    press(
        app,
        KeyCode::Char('p'),
        Modifiers::CONTROL | Modifiers::SHIFT,
    );
    assert_eq!(app.modal().map(Modal::title), Some("Commands"));
    type_text(app, "client-quit");
    key(app, KeyCode::Enter)
}

/// Starts a catch-up to the event 6, and reads the events up to `read`.
fn catch_up(app: &mut Client, read: u64) {
    update(app, Msg::Client(reset_to(1, 6)));
    read_events(app, 1..=read);
}

fn read_events(app: &mut Client, seqs: impl IntoIterator<Item = u64>) {
    for seq in seqs {
        update(app, Msg::Client(numbered(ARIA, seq)));
    }
}

// What opens the question.

#[test]
fn ctrl_c_and_ctrl_d_ask() {
    for c in ['c', 'd'] {
        let mut app = client(&mut Rows::default());
        type_text(&mut app, "hi");
        assert_eq!(ctrl(&mut app, c), []);
        assert_eq!(
            (asks(&mut app), text(&app, "editor")),
            (true, "hi".to_owned())
        );
    }
}

#[test]
fn a_held_key_never_leaves() {
    let mut app = client(&mut Rows::default());
    for _ in 0..30 {
        assert_eq!(ctrl(&mut app, 'd'), []);
    }
    assert!(asks(&mut app));
}

#[test]
fn a_key_sequence_asks() {
    let mut app = client(&mut Rows::default());
    bind_keys(
        &mut app,
        &[(KeyContext::Panes, &[("leader q", "client-quit")])],
    );
    ctrl(&mut app, 'g');
    assert_eq!(key(&mut app, KeyCode::Char('q')), []);
    assert!(asks(&mut app));
}

#[test]
fn a_wheel_step_asks() {
    let mut app = client(&mut Rows::default());
    bind_keys(
        &mut app,
        &[(KeyContext::Panes, &[("wheel-down", "client-quit")])],
    );
    draw(&mut app, BIG);
    assert_eq!(mouse(&mut app, MouseEventKind::ScrollDown, 10, 5), []);
    assert!(asks(&mut app));
}

#[test]
fn a_wheel_step_asks_in_a_modal_and_in_arrange_mode() {
    for (context, opener, held) in [
        (KeyContext::Modal, KeyCode::Function(1), Modifiers::NONE),
        (KeyContext::Arrange, KeyCode::Char('l'), Modifiers::ALT),
    ] {
        let mut app = client(&mut Rows::default());
        bind_keys(&mut app, &[(context, &[("wheel-down", "client-quit")])]);
        press(&mut app, opener, held);
        assert!(app.modal().is_some() || app.arranges(), "{context:?}");
        draw(&mut app, BIG);
        let effects = mouse(&mut app, MouseEventKind::ScrollDown, 10, 5);
        assert!(!ends(&effects) && asks(&mut app), "{context:?}");
    }
}

#[test]
fn the_question_takes_the_place_of_the_help() {
    let mut app = client(&mut Rows::default());
    key(&mut app, KeyCode::Function(1));
    assert_eq!(app.modal().map(Modal::title), Some("Help"));
    ask(&mut app);
    assert_eq!((asks(&mut app), app.modal().is_none()), (true, true));
    key(&mut app, KeyCode::Escape);
    assert_eq!((asks(&mut app), app.modal().is_none()), (false, true));
}

// What answers it.

#[test]
fn enter_and_space_leave() {
    for code in [KeyCode::Enter, KeyCode::Char(' ')] {
        let mut app = client(&mut Rows::default());
        ask(&mut app);
        assert_eq!(key(&mut app, code), [Effect::Quit], "{code:?}");
    }
}

#[test]
fn esc_stays() {
    let mut app = client(&mut Rows::default());
    type_text(&mut app, "hi");
    ask(&mut app);
    assert_eq!(key(&mut app, KeyCode::Escape), []);
    type_text(&mut app, "x");
    assert_eq!(
        (asks(&mut app), text(&app, "editor")),
        (false, "hix".to_owned())
    );
}

#[test]
fn another_key_does_nothing() {
    let mut app = client(&mut Rows::default());
    type_text(&mut app, "hi");
    ask(&mut app);
    for code in [
        KeyCode::Char('x'),
        KeyCode::Char('y'),
        KeyCode::Char('n'),
        KeyCode::Tab,
        KeyCode::Up,
        KeyCode::Backspace,
        KeyCode::Function(1),
    ] {
        assert_eq!(key(&mut app, code), [], "{code:?}");
        assert!(asks(&mut app), "{code:?}");
    }
    for c in ['c', 'd'] {
        assert_eq!(ctrl(&mut app, c), []);
        assert!(asks(&mut app), "Ctrl+{c}");
    }
    key(&mut app, KeyCode::Escape);
    assert_eq!(
        (text(&app, "editor"), app.modal().is_none()),
        ("hi".to_owned(), true)
    );
}

#[test]
fn a_key_with_a_modifier_does_nothing() {
    let mut app = client(&mut Rows::default());
    ask(&mut app);
    for (code, held) in [
        (KeyCode::Enter, Modifiers::SHIFT),
        (KeyCode::Enter, Modifiers::ALT),
        (KeyCode::Char(' '), Modifiers::CONTROL),
        (KeyCode::Char(' '), Modifiers::SHIFT),
        (KeyCode::Escape, Modifiers::ALT),
    ] {
        assert_eq!(press(&mut app, code, held), [], "{held:?} {code:?}");
        assert!(asks(&mut app), "{held:?} {code:?}");
    }
}

#[test]
fn a_paste_and_the_mouse_do_nothing() {
    let mut app = client_with(&mut Rows::default(), TWO_EDITORS);
    read_events(&mut app, 2..=40);
    type_text(&mut app, "hi");
    let before = rows_of(&mut app, BIG);
    ask(&mut app);
    paste(&mut app, "one\n");
    let (left, _, top, _) = support::rect_of(&app, "notes");
    for kind in [MouseEventKind::Down, MouseEventKind::Up] {
        mouse(&mut app, kind(MouseButton::Left), left - 1, top - 1);
    }
    mouse(&mut app, MouseEventKind::ScrollUp, 10, 5);
    assert!(asks(&mut app));
    key(&mut app, KeyCode::Escape);
    assert_eq!(app.input_block(), block("editor"));
    assert_eq!(rows_of(&mut app, BIG), before);
}

#[test]
fn ctrl_c_can_confirm() {
    let mut app = client(&mut Rows::default());
    bind_keys(
        &mut app,
        &[(KeyContext::Confirm, &[("ctrl+c", "modal-run")])],
    );
    assert_eq!(app.notices_of(mu_tui::Level::Warning), [""; 0]);
    ask(&mut app);
    assert!(says(&mut app, KEYS));
    assert!(ends(&ctrl(&mut app, 'c')));
}

#[test]
fn a_key_of_a_layer_confirms() {
    let mut app = client(&mut Rows::default());
    bind_keys(&mut app, &[(KeyContext::Confirm, &[("y", "modal-run")])]);
    ask(&mut app);
    assert!(ends(&key(&mut app, KeyCode::Char('y'))));
}

#[test]
fn space_bound_to_none_does_nothing() {
    let mut app = client(&mut Rows::default());
    bind_keys(&mut app, &[(KeyContext::Confirm, &[("space", "none")])]);
    ask(&mut app);
    assert_eq!(key(&mut app, KeyCode::Char(' ')), []);
    assert_eq!(
        box_of(&mut app),
        Some(vec!["enter leaves, esc stays".to_owned()])
    );
}

// What does not close it.

#[test]
fn a_new_size_keeps_the_question() {
    let mut app = client(&mut Rows::default());
    ask(&mut app);
    let small = rows_of(&mut app, (30, 24));
    assert_eq!((small[0].as_str(), asks(&mut app)), (SHORT, true));
}

#[test]
fn the_end_of_a_catch_up_keeps_the_question() {
    let mut app = client(&mut Rows::default());
    catch_up(&mut app, 2);
    ask(&mut app);
    read_events(&mut app, 3..=6);
    assert!(asks(&mut app));
    assert!(ends(&key(&mut app, KeyCode::Enter)));
}

#[test]
fn the_start_of_a_catch_up_keeps_the_question() {
    let mut app = client(&mut Rows::default());
    type_text(&mut app, "hi");
    ask(&mut app);
    catch_up(&mut app, 6);
    assert_eq!(
        (asks(&mut app), text(&app, "editor")),
        (true, "hi".to_owned())
    );
}

#[test]
fn a_lost_server_keeps_the_question() {
    let mut app = client(&mut Rows::default());
    ask(&mut app);
    update(&mut app, Msg::Client(ClientEvent::Lost(LostCause::Ended)));
    assert!(asks(&mut app));
    assert!(ends(&key(&mut app, KeyCode::Enter)));
}

#[test]
fn a_new_configuration_keeps_the_question_and_gives_it_new_keys() {
    let mut app = client(&mut Rows::default());
    ask(&mut app);
    bind_keys(&mut app, &[(KeyContext::Confirm, &[("y", "modal-run")])]);
    assert!(asks(&mut app));
    assert!(ends(&key(&mut app, KeyCode::Char('y'))));
}

#[test]
fn a_change_of_the_current_world_keeps_the_question() {
    let mut app = client(&mut Rows::default());
    ask(&mut app);
    update(&mut app, Msg::Listed(Ok(vec![support::world_of(BRYN)])));
    assert_eq!(app.focused(), Some(BRYN));
    assert!(asks(&mut app));
}

// The lines that the quit drops.

#[test]
fn the_box_counts_the_lines_that_wait() {
    let mut app = client(&mut Rows::default());
    let one = two_lines_wait(&mut app);
    ask(&mut app);
    assert!(says(&mut app, TWO_LINES));
    let two = send_of(&update(&mut app, Msg::Reply(taken(&one))));
    assert!(says(&mut app, ONE_LINE));
    update(&mut app, Msg::Reply(taken(&two)));
    assert_eq!(box_of(&mut app), Some(vec![KEYS.to_owned()]));
}

#[test]
fn the_box_counts_the_lines_of_each_world() {
    let mut app = client(&mut Rows::default());
    run_command(&mut app, "one");
    run_command(&mut app, &format!("/world-switch {BRYN}"));
    run_command(&mut app, "two");
    ask(&mut app);
    assert!(says(&mut app, TWO_LINES));
}

#[test]
fn a_box_with_nothing_to_lose_has_only_its_keys() {
    let mut rows = Rows::default();
    let mut app = client(&mut rows);
    type_text(&mut app, "hi");
    save(&mut app, &mut rows);
    ask(&mut app);
    rows.run(&mut app);
    assert_eq!(box_of(&mut app), Some(vec![KEYS.to_owned()]));
}

// The drafts that the quit loses.

/// A client whose one editor holds `hi`, after the save of `hi` failed.
fn failed_save(rows: &mut Rows) -> Client {
    let mut app = client(rows);
    rows.fails = true;
    type_text(&mut app, "hi");
    save(&mut app, rows);
    let alert = app.alert().unwrap_or_default();
    assert!(alert.contains("the drafts are not saved"), "{alert}");
    app
}

#[test]
fn a_failed_save_is_a_loss() {
    let mut app = failed_save(&mut Rows::default());
    ask(&mut app);
    assert!(says(&mut app, LOST));
}

#[test]
fn a_client_with_no_file_loses_its_text() {
    let mut app = client_with_no_file(&["output", "editor below main"]);
    type_text(&mut app, "hi");
    ask(&mut app);
    assert!(says(&mut app, LOST));
}

#[test]
fn a_failed_save_of_another_world_is_a_loss() {
    let mut app = failed_save(&mut Rows::default());
    let entry = EntryId::named("world-switch").expect("an entry");
    let arg = Some(BRYN.to_owned());
    update(&mut app, Msg::Run { entry, arg });
    assert_eq!(app.focused(), Some(BRYN));
    assert_eq!(text(&app, "editor"), "");
    assert!(!ends(&run_command(&mut app, "/client-quit")));
    assert!(says(&mut app, LOST));
}

#[test]
fn a_text_over_the_limit_is_a_loss_and_one_at_the_limit_is_none() {
    for (length, is_lost) in [(DRAFT_MAX, false), (DRAFT_MAX + 1, true)] {
        let mut rows = Rows::default();
        let mut app = client(&mut rows);
        paste(&mut app, &"a".repeat(length));
        save(&mut app, &mut rows);
        ask(&mut app);
        rows.run(&mut app);
        assert_eq!(text(&app, "editor").len(), length);
        assert_eq!(says(&mut app, LOST), is_lost, "{length} bytes");
    }
}

#[test]
fn a_text_of_no_world_is_a_loss() {
    let mut app = client(&mut Rows::default());
    update(&mut app, Msg::Listed(Ok(Vec::new())));
    assert_eq!(app.focused(), None);
    type_text(&mut app, "hi");
    ask(&mut app);
    assert!(says(&mut app, LOST));
}

/// A client with two editors and the saved draft `hi` in `notes`, whose file then takes no write.
/// `editor` has the input focus.
fn saved_notes(rows: &mut Rows) -> Client {
    let mut app = client_with(rows, TWO_EDITORS);
    focus(&mut app, "notes");
    type_text(&mut app, "hi");
    save(&mut app, rows);
    assert_eq!(rows.only(), Some("hi"));
    focus(&mut app, "editor");
    rows.fails = true;
    app
}

#[test]
fn a_failed_save_of_an_editor_that_is_empty_now_is_no_loss() {
    let mut rows = Rows::default();
    let mut app = saved_notes(&mut rows);
    type_text(&mut app, "x");
    save(&mut app, &mut rows);
    assert!(app.alert().is_some());
    key(&mut app, KeyCode::Backspace);
    ask(&mut app);
    rows.run(&mut app);
    assert_eq!(box_of(&mut app), Some(vec![KEYS.to_owned()]));
}

#[test]
fn an_empty_editor_is_no_loss() {
    let mut rows = Rows::default();
    let mut app = failed_save(&mut rows);
    ctrl(&mut app, 'u');
    ask(&mut app);
    rows.run(&mut app);
    assert_eq!(box_of(&mut app), Some(vec![KEYS.to_owned()]));
}

#[test]
fn a_save_that_runs_is_no_loss() {
    let mut app = client(&mut Rows::default());
    type_text(&mut app, "hi");
    ask(&mut app);
    assert!(!app.take_draft_steps().is_empty(), "a save runs");
    assert_eq!(box_of(&mut app), Some(vec![KEYS.to_owned()]));
}

#[test]
fn the_question_starts_a_save_and_names_its_failure() {
    let mut rows = Rows::default();
    let mut app = client(&mut rows);
    rows.fails = true;
    type_text(&mut app, "hi");
    ask(&mut app);
    assert!(!says(&mut app, LOST));
    rows.run(&mut app);
    assert!(says(&mut app, LOST));
}

#[test]
fn the_question_runs_a_failed_save_again() {
    let mut rows = Rows::default();
    let mut app = failed_save(&mut rows);
    rows.fails = false;
    ask(&mut app);
    rows.run(&mut app);
    assert_eq!(rows.only(), Some("hi"));
    assert_eq!(box_of(&mut app), Some(vec![KEYS.to_owned()]));
}

#[test]
fn a_question_lets_a_pull_end() {
    let mut rows = Rows::with(&[(BRYN, "notes", "two")]);
    let mut app = client(&mut rows);
    run_command(&mut app, "/draft-list *");
    rows.run(&mut app);
    key(&mut app, KeyCode::Enter);
    ask(&mut app);
    assert!(asks(&mut app));
    key(&mut app, KeyCode::Escape);
    rows.run(&mut app);
    assert_eq!(text(&app, "editor"), "two");
}

// The command and the list of commands.

#[test]
fn a_command_with_nothing_to_lose_leaves() {
    let mut app = client(&mut Rows::default());
    assert!(ends(&run_command(&mut app, "/client-quit")));
    let mut app = client(&mut Rows::default());
    assert_eq!(quit_from_the_list(&mut app), [Effect::Quit]);
}

#[test]
fn a_command_asks_while_a_line_waits() {
    let mut app = client(&mut Rows::default());
    run_command(&mut app, "one");
    assert!(!ends(&run_command(&mut app, "/client-quit")));
    assert!(says(&mut app, ONE_LINE));
    assert!(ends(&key(&mut app, KeyCode::Enter)));
}

#[test]
fn the_list_of_commands_asks_while_a_line_waits() {
    let mut app = client(&mut Rows::default());
    run_command(&mut app, "one");
    assert_eq!(quit_from_the_list(&mut app), []);
    assert_eq!((asks(&mut app), app.modal().is_none()), (true, true));
}

#[test]
fn a_command_asks_with_a_failed_save_in_another_editor() {
    let mut rows = Rows::default();
    let mut app = client_with(&mut rows, TWO_EDITORS);
    rows.fails = true;
    focus(&mut app, "notes");
    type_text(&mut app, "hi");
    save(&mut app, &mut rows);
    focus(&mut app, "editor");
    assert!(!ends(&run_command(&mut app, "/client-quit")));
    assert!(says(&mut app, LOST));
}

#[test]
fn a_command_asks_with_a_text_that_no_save_took() {
    let mut app = client_with_no_file(TWO_EDITORS);
    focus(&mut app, "notes");
    type_text(&mut app, "hi");
    focus(&mut app, "editor");
    assert!(!ends(&run_command(&mut app, "/client-quit")));
    assert!(says(&mut app, LOST));
}

#[test]
fn a_command_asks_with_a_text_over_the_limit_in_another_editor() {
    let mut rows = Rows::default();
    let mut app = client_with(&mut rows, TWO_EDITORS);
    focus(&mut app, "notes");
    paste(&mut app, &"a".repeat(DRAFT_MAX + 1));
    focus(&mut app, "editor");
    assert!(!ends(&run_command(&mut app, "/client-quit")));
    assert!(says(&mut app, LOST));
}

#[test]
fn a_failed_save_of_the_command_itself_is_no_loss() {
    let mut rows = Rows::default();
    let mut app = saved_notes(&mut rows);
    type_text(&mut app, "/client-quit");
    save(&mut app, &mut rows);
    assert!(app.alert().is_some());
    assert!(ends(&key(&mut app, KeyCode::Enter)));
}

#[test]
fn a_command_asks_with_a_text_and_a_file_that_did_not_open() {
    let mut rows = Rows::default();
    rows.read_error = Some(ReadError::NotOpen);
    let mut app = client_with(&mut rows, TWO_EDITORS);
    focus(&mut app, "notes");
    type_text(&mut app, "hi");
    focus(&mut app, "editor");
    assert!(!ends(&run_command(&mut app, "/client-quit")));
    assert!(says(&mut app, LOST));
}

#[test]
fn a_command_with_no_file_and_no_other_text_leaves() {
    let mut app = client_with_no_file(&["output", "editor below main"]);
    assert!(ends(&run_command(&mut app, "/client-quit")));
}

// How it shows.

#[test]
fn the_box_hides_the_cursor() {
    let mut app = client(&mut Rows::default());
    assert!(draw(&mut app, BIG).backend().cursor_visible());
    ask(&mut app);
    assert!(!draw(&mut app, BIG).backend().cursor_visible());
}

#[test]
fn the_box_hides_the_cursor_of_the_text_line_of_arrange_mode() {
    let mut app = client(&mut Rows::default());
    press(&mut app, KeyCode::Char('l'), Modifiers::ALT);
    key(&mut app, KeyCode::Char('w'));
    assert!(draw(&mut app, BIG).backend().cursor_visible());
    ask(&mut app);
    assert!(asks(&mut app));
    assert!(!draw(&mut app, BIG).backend().cursor_visible());
}

#[test]
fn the_box_names_the_keys_of_a_layer() {
    let mut app = client(&mut Rows::default());
    let keys: &[(&str, &str)] = &[
        ("enter", "none"),
        ("space", "none"),
        ("esc", "none"),
        ("y", "modal-run"),
        ("n", "modal-close"),
    ];
    bind_keys(&mut app, &[(KeyContext::Confirm, keys)]);
    ask(&mut app);
    assert_eq!(box_of(&mut app), Some(vec!["y leaves, n stays".to_owned()]));
}

#[test]
fn key_names_that_are_too_long_go_on_in_the_next_row() {
    let mut app = client(&mut Rows::default());
    let keys: &[(&str, &str)] = &[
        ("enter", "none"),
        ("space", "none"),
        ("esc", "none"),
        ("ctrl+alt+shift+pagedown", "modal-run"),
        ("ctrl+alt+shift+pageup", "modal-run"),
        ("ctrl+alt+shift+backspace", "modal-close"),
    ];
    bind_keys(&mut app, &[(KeyContext::Confirm, keys)]);
    ask(&mut app);
    let rows = box_on(&mut app, (40, 8)).expect("the confirm box");
    assert!(rows.len() > 1, "{rows:?}");
    let whole = "ctrl+alt+shift+pagedown or ctrl+alt+shift+pageup leaves, \
                 ctrl+alt+shift+backspace stays";
    assert_eq!(rows.join(" "), whole);
}

/// A client with two lines that wait and a draft that is not saved, whose quit asks.
fn both_losses() -> Client {
    let mut rows = Rows::default();
    let mut app = client(&mut rows);
    two_lines_wait(&mut app);
    rows.run(&mut app);
    rows.fails = true;
    type_text(&mut app, "hi");
    ask(&mut app);
    rows.run(&mut app);
    app
}

#[test]
fn each_row_is_whole_on_the_smallest_screen() {
    let mut app = both_losses();
    let rows = [TWO_LINES, LOST, KEYS].map(str::to_owned);
    assert_eq!(box_on(&mut app, (40, 8)), Some(rows.to_vec()));
}

#[test]
fn the_look_of_the_box() {
    let mut app = both_losses();
    insta::assert_snapshot!(
        "the_box_on_80_columns",
        rows_of(&mut app, (80, 12)).join("\n")
    );
    insta::assert_snapshot!(
        "the_box_on_40_columns",
        rows_of(&mut app, (40, 8)).join("\n")
    );
}

#[test]
fn a_small_screen_asks_in_its_first_row() {
    let mut app = client(&mut Rows::default());
    draw(&mut app, (30, 24));
    ask(&mut app);
    let mut rows = rows_of(&mut app, (30, 24));
    assert_eq!(rows.remove(0), SHORT);
    assert!(rows.iter().all(String::is_empty), "{rows:?}");
    key(&mut app, KeyCode::Escape);
    assert_eq!(rows_of(&mut app, (30, 24))[0], "need 40x8, have 30x24");
}

#[test]
fn a_small_screen_names_the_losses() {
    let mut app = client(&mut Rows::default());
    two_lines_wait(&mut app);
    draw(&mut app, (39, 24));
    ask(&mut app);
    assert_eq!(rows_of(&mut app, (39, 24))[0], format!("2 unsent; {SHORT}"));
    let mut app = both_losses();
    let first = rows_of(&mut app, (80, 7)).remove(0);
    assert_eq!(first, format!("2 unsent, unsaved draft; {SHORT}"));
    let mut app = failed_save(&mut Rows::default());
    ask(&mut app);
    let first = rows_of(&mut app, (80, 7)).remove(0);
    assert_eq!(first, format!("unsaved draft; {SHORT}"));
}

/// Whether a row of an 80 by 24 screen holds `text`.
fn shows(app: &mut Client, text: &str) -> bool {
    rows_of(app, BIG).iter().any(|row| row.contains(text))
}

#[test]
fn the_box_of_a_catch_up_asks() {
    let mut app = client(&mut Rows::default());
    catch_up(&mut app, 2);
    ask(&mut app);
    let shown = ["2 of 6 events", SHORT, TITLE].map(|text| shows(&mut app, text));
    assert_eq!(shown, [true, true, false]);
}

#[test]
fn the_box_of_a_catch_up_counts_the_lines_that_wait() {
    let mut app = client(&mut Rows::default());
    run_command(&mut app, "one");
    catch_up(&mut app, 2);
    ask(&mut app);
    assert!(shows(&mut app, &format!("1 unsent; {SHORT}")));
}

// A keymap that leaves a question with no answer.

/// The warning about the table `keys.confirm`, or none.
fn confirm_warning(app: &Client) -> Option<&'static str> {
    let mut warnings = app.notices_of(mu_tui::Level::Warning).into_iter();
    warnings.find(|text| text.contains("keys.confirm"))
}

#[test]
fn a_confirm_keymap_with_no_answer_is_refused() {
    let mut app = client(&mut Rows::default());
    let no_cancel: &[(&str, &str)] = &[("esc", "none"), ("y", "modal-run")];
    bind_keys(&mut app, &[(KeyContext::Confirm, no_cancel)]);
    let warning = confirm_warning(&app).expect("a warning");
    assert!(
        warning.contains("modal-run") && warning.contains("modal-close"),
        "{warning}"
    );
    ask(&mut app);
    assert_eq!(key(&mut app, KeyCode::Char('y')), []);
    assert!(asks(&mut app));
    key(&mut app, KeyCode::Escape);
    assert!(!asks(&mut app));

    let mut app = client(&mut Rows::default());
    let no_confirm: &[(&str, &str)] = &[("enter", "none"), ("space", "none")];
    bind_keys(&mut app, &[(KeyContext::Confirm, no_confirm)]);
    assert!(confirm_warning(&app).is_some());
    ask(&mut app);
    assert!(ends(&key(&mut app, KeyCode::Enter)));
}

#[test]
fn a_refused_confirm_keymap_gives_the_default_keys_and_not_the_last_ones() {
    let mut app = client(&mut Rows::default());
    bind_keys(&mut app, &[(KeyContext::Confirm, &[("y", "modal-run")])]);
    let refused: &[(&str, &str)] = &[("esc", "none")];
    bind_keys(&mut app, &[(KeyContext::Confirm, refused)]);
    assert!(confirm_warning(&app).is_some());
    ask(&mut app);
    assert!(!ends(&key(&mut app, KeyCode::Char('y'))));
    assert!(ends(&key(&mut app, KeyCode::Enter)));
}

#[test]
fn one_key_for_each_answer_is_enough() {
    let mut app = client(&mut Rows::default());
    bind_keys(&mut app, &[(KeyContext::Confirm, &[("space", "none")])]);
    assert_eq!(confirm_warning(&app), None);
}

// The invariants of the question.

/// Where the client is when the user asks to quit.
#[derive(Clone, Copy, Debug)]
enum Place {
    Panes,
    Help,
    Commands,
    Drafts,
    History,
    Search,
    Menu,
    Arrange,
    SmallScreen,
    CatchUp,
}

/// Something that happens while the question is open.
#[derive(Clone, Debug)]
enum Act {
    Key(KeyCode, Modifiers),
    Paste(String),
    Mouse(MouseEventKind, u16, u16),
    Tick(i64),
    Size(u16, u16),
}

fn place() -> impl Strategy<Value = Place> {
    proptest::sample::select(vec![
        Place::Panes,
        Place::Help,
        Place::Commands,
        Place::Drafts,
        Place::History,
        Place::Search,
        Place::Menu,
        Place::Arrange,
        Place::SmallScreen,
        Place::CatchUp,
    ])
}

/// A client with the text `/la` in its editor, brought to `place`.
fn client_in(place: Place) -> Client {
    let mut rows = Rows::with(&[(ARIA, "notes", "two")]);
    let mut app = client(&mut rows);
    type_text(&mut app, "/la");
    match place {
        Place::Panes => {}
        Place::Help => drop(key(&mut app, KeyCode::Function(1))),
        Place::Commands => {
            let held = Modifiers::CONTROL | Modifiers::SHIFT;
            press(&mut app, KeyCode::Char('p'), held);
        }
        Place::Drafts => {
            let entry = EntryId::named("draft-list").expect("an entry");
            update(&mut app, Msg::Run { entry, arg: None });
            rows.run(&mut app);
        }
        Place::History => drop(ctrl(&mut app, 'r')),
        Place::Search => drop(ctrl(&mut app, 'f')),
        Place::Menu => drop(ctrl(&mut app, ' ')),
        Place::Arrange => drop(press(&mut app, KeyCode::Char('l'), Modifiers::ALT)),
        Place::SmallScreen => drop(draw(&mut app, (30, 24))),
        Place::CatchUp => catch_up(&mut app, 2),
    }
    let has_modal = !matches!(
        place,
        Place::Panes | Place::Arrange | Place::SmallScreen | Place::CatchUp
    );
    assert_eq!(app.modal().is_some(), has_modal, "{place:?}");
    assert_eq!(app.arranges(), matches!(place, Place::Arrange));
    app
}

fn act() -> impl Strategy<Value = Act> {
    let code = prop_oneof![
        proptest::char::any().prop_map(KeyCode::Char),
        proptest::char::range(' ', '~').prop_map(KeyCode::Char),
        (1u8..=12).prop_map(KeyCode::Function),
        proptest::sample::select(vec![
            KeyCode::Enter,
            KeyCode::Escape,
            KeyCode::Tab,
            KeyCode::BackTab,
            KeyCode::Backspace,
            KeyCode::Delete,
            KeyCode::Up,
            KeyCode::Down,
            KeyCode::Left,
            KeyCode::Right,
            KeyCode::Home,
            KeyCode::End,
            KeyCode::PageUp,
            KeyCode::PageDown,
        ]),
    ];
    let mouse = proptest::sample::select(vec![
        MouseEventKind::Down(MouseButton::Left),
        MouseEventKind::Drag(MouseButton::Left),
        MouseEventKind::Up(MouseButton::Left),
        MouseEventKind::ScrollUp,
        MouseEventKind::ScrollDown,
    ]);
    prop_oneof![
        6 => (code, held()).prop_map(|(code, held)| Act::Key(code, held)),
        1 => "[a-z \n]{0,8}".prop_map(Act::Paste),
        2 => (mouse, 0u16..90, 0u16..30).prop_map(|(kind, x, y)| Act::Mouse(kind, x, y)),
        1 => (0i64..100_000).prop_map(Act::Tick),
        1 => (1u16..120, 1u16..40).prop_map(|(width, height)| Act::Size(width, height)),
    ]
}

/// Each set of the modifiers of a key.
fn held() -> impl Strategy<Value = Modifiers> {
    let each = vec![
        Modifiers::SHIFT,
        Modifiers::CONTROL,
        Modifiers::ALT,
        Modifiers::SUPER,
    ];
    proptest::sample::subsequence(each, 0..=4)
        .prop_map(|held| held.into_iter().fold(Modifiers::NONE, Modifiers::union))
}

/// Whether `act` is a default key of the confirm context.
const fn answers(act: &Act) -> bool {
    matches!(
        act,
        Act::Key(KeyCode::Enter | KeyCode::Escape | KeyCode::Char(' '), held) if held.is_empty()
    )
}

/// Gives `act` to `app`. Gives the effects.
fn give(app: &mut Client, act: &Act) -> Vec<Effect> {
    match act {
        Act::Key(code, held) => press(app, *code, *held),
        Act::Paste(text) => paste(app, text),
        Act::Mouse(kind, column, row) => mouse(app, *kind, *column, *row),
        Act::Tick(now) => update(app, Msg::Tick(*now)),
        Act::Size(width, height) => {
            draw(app, (*width, *height));
            Vec::new()
        }
    }
}

/// Whether the question shows, read from its short form. Draws the client on a screen of 39 by 7.
fn is_open(app: &mut Client) -> bool {
    rows_of(app, (39, 7))[0].contains("leave?")
}

proptest! {
    #[test]
    fn no_other_input_answers_the_question(
        place in place(),
        acts in proptest::collection::vec(act(), 1..20),
    ) {
        let mut app = client_in(place);
        prop_assert!(!ends(&ctrl(&mut app, 'c')));
        for act in acts.iter().filter(|act| !answers(act)) {
            let effects = give(&mut app, act);
            prop_assert!(!ends(&effects), "{:?}", act);
            prop_assert!(support::sends_of(&effects).is_empty(), "{:?}", act);
        }
        prop_assert!(is_open(&mut app));
        prop_assert_eq!(text(&app, "editor"), "/la");
        prop_assert!(!ends(&key(&mut app, KeyCode::Escape)));
        prop_assert!(!is_open(&mut app));
        prop_assert_eq!(text(&app, "editor"), "/la");
    }

    #[test]
    fn no_press_of_a_quit_key_ends_the_client(
        place in place(),
        presses in proptest::collection::vec(
            (proptest::sample::select(vec!['c', 'd']), 0i64..5_000),
            1..40,
        ),
    ) {
        let mut app = client_in(place);
        let mut now = 0;
        for (c, wait) in presses {
            now += wait;
            let event = KeyEvent::new(KeyCode::Char(c), Modifiers::CONTROL);
            let effects = support::update_at(&mut app, now, Msg::Terminal(TermEvent::Key(event)));
            prop_assert!(!ends(&effects), "{:?}", effects);
        }
        prop_assert!(is_open(&mut app));
    }
}
