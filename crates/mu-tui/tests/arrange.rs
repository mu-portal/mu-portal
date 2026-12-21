//! Arrange mode: the keys, the letters and the drag.

use mu_proto::GetClientConfigResponse;
use mu_tui::view;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::style::Modifier;
use termina::Event as TermEvent;
use termina::event::{KeyCode, KeyEvent, Modifiers, MouseButton, MouseEvent, MouseEventKind};

use support::{
    Client, Effect, LayoutError, Msg, block, game_line, numbered, reset_to, run_command,
    sidebar_lines, update,
};

mod support;

fn game(world: &str, text: &str) -> Msg {
    game_line(world, text, &[])
}

/// Two worlds on the device `laptop`, with the built-in layout `default`.
fn laptop() -> Client {
    let mut app = support::clocked(Client::new([
        "alpha/aria".to_owned(),
        "beta/bryn".to_owned(),
    ]))
    .with_device("laptop");
    update(&mut app, game("alpha/aria", "Welcome, aria."));
    draw(&mut app);
    app
}

/// Two worlds on the device `laptop`, with the player layout `mine` of `lines`.
fn laptop_with(lines: &[&str]) -> Client {
    let mut app = laptop();
    app.apply_config(GetClientConfigResponse {
        revision: format!("{lines:?}"),
        echo: "dim".to_owned(),
        layout_name: "mine".to_owned(),
        layout: support::plan(lines).into(),
        tab_label: "{world}".to_owned(),
        theme: support::builtin_theme(),
        statusline_left: vec!["world".to_owned()],
        ..Default::default()
    });
    draw(&mut app);
    app
}

/// A screen of `width` columns and `height` rows.
fn draw_at(app: &mut Client, width: u16, height: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| view(app, frame)).unwrap();
    terminal.backend().buffer().clone()
}

fn draw_sized(app: &mut Client, width: u16) -> Buffer {
    draw_at(app, width, 24)
}

/// An 80 by 24 screen.
fn draw(app: &mut Client) -> Buffer {
    draw_sized(app, 80)
}

fn rows(app: &mut Client) -> Vec<String> {
    let buffer = draw(app);
    (0..buffer.area.height)
        .map(|y| {
            let row: String = (0..buffer.area.width)
                .map(|x| buffer[(x, y)].symbol())
                .collect();
            row.trim_end().to_owned()
        })
        .collect()
}

fn key(app: &mut Client, code: KeyCode, modifiers: Modifiers) -> Vec<Effect> {
    update(
        app,
        Msg::Terminal(TermEvent::Key(KeyEvent::new(code, modifiers))),
    )
}

/// Presses each char of `keys` as a plain key.
fn keys(app: &mut Client, keys: &str) {
    for typed in keys.chars() {
        assert_eq!(key(app, KeyCode::Char(typed), Modifiers::NONE), []);
    }
}

/// Starts arrange mode with Alt+L.
fn arrange(app: &mut Client) {
    arrange_at(app, 80, 24);
}

/// Starts arrange mode with Alt+L on a screen of `width` columns and `height` rows.
fn arrange_at(app: &mut Client, width: u16, height: u16) -> Buffer {
    draw_at(app, width, height);
    assert_eq!(key(app, KeyCode::Char('l'), Modifiers::ALT), []);
    assert!(app.arranges());
    draw_at(app, width, height)
}

/// The text of the last row of an 80 by 24 screen.
fn last_row(app: &mut Client) -> String {
    rows(app)[23].clone()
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

/// The rectangle of the pane of `id` in arrange mode: the first column, the first row, the
/// count of columns and the count of rows, the first two from 0.
fn area_of(app: &Client, id: &str) -> (u16, u16, u16, u16) {
    let area = mu_tui::solved_now(app)
        .pane_of(&block(id))
        .unwrap_or_else(|| panic!("no pane of {id}"))
        .area;
    (area.x, area.y, area.width, area.height)
}

/// The lines of the built-in layout `default`.
const DEFAULT: &[&str] = &[
    "output",
    "tabs above main",
    "editor below main",
    "statusline below editor",
    r#"quiet = ["sent"]"#,
];
const NOTICES_BELOW: &[&str] = &[
    "output",
    "editor below main",
    "output as notices below main",
];

#[test]
fn the_letters() {
    let mut app = laptop();
    arrange(&mut app);
    let rows = rows(&mut app);
    // The keys of the mode take row 23, so the statusline is on row 22, the editor on row 20,
    // and a rule is on each row between two blocks.
    assert!(rows[0].starts_with('A'), "{rows:?}");
    assert!(rows[2].starts_with('B'), "{rows:?}");
    assert!(rows[20].starts_with('C'), "{rows:?}");
    assert!(rows[22].starts_with('D'), "{rows:?}");
    assert!(
        rows[23].starts_with("enter save  esc cancel  a-z pick"),
        "{rows:?}"
    );
}

#[test]
fn typing_in_arrange_mode() {
    let mut app = laptop();
    keys(&mut app, "draft");
    arrange(&mut app);
    keys(&mut app, "z");
    key(&mut app, KeyCode::Escape, Modifiers::NONE);
    assert!(!app.arranges());
    assert_eq!(app.input(), "draft");
}

#[test]
fn events_still_show_in_arrange_mode() {
    let mut app = laptop();
    arrange(&mut app);
    update(&mut app, game("alpha/aria", "A bell rings."));
    let rows = rows(&mut app);
    assert!(rows.iter().any(|row| row == "A bell rings."), "{rows:?}");
}

#[test]
fn the_tabs_go_below_the_output() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "ab");
    key(&mut app, KeyCode::Down, Modifiers::NONE);
    assert_eq!(
        app.layout().lines(),
        [
            "output",
            "editor below main",
            "statusline below editor",
            "tabs below main",
        ]
    );
    let rows = rows(&mut app);
    // The tabs are above the rule over the editor, with the letter of the block on their
    // first cell.
    assert!(rows[18].contains("alpha/aria]"), "{rows:?}");
}

#[test]
fn the_key_j_places_below() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "abj");
    let rows = rows(&mut app);
    let tabs = rows
        .iter()
        .position(|row| row.contains("alpha/aria]"))
        .expect("the row of the tabs");
    let (_, output, _, _) = area_of(&app, "main");
    let (_, editor, _, _) = area_of(&app, "editor");
    assert!(
        usize::from(output) < tabs && tabs < usize::from(editor),
        "{rows:?}"
    );
}

#[test]
fn a_refused_stack() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "cb=");
    assert_eq!(app.layout().lines(), DEFAULT[..4]);
    let rows = rows(&mut app);
    assert!(rows[23].contains("editor"), "{rows:?}");
}

#[test]
fn past_the_neighbor_on_the_left() {
    let mut app = laptop_with(sidebar_lines());
    arrange(&mut app);
    keys(&mut app, "ch");
    let lines = app.layout().lines();
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("output as notices left of main")),
        "{lines:?}"
    );
    // With no pick, `-` hides nothing.
    keys(&mut app, "-");
    assert_eq!(app.layout().lines(), lines);
}

#[test]
fn the_neighbor_with_the_longer_edge() {
    let mut app = laptop_with(sidebar_lines());
    arrange(&mut app);
    // The tabs lie along 55 columns of `main` and along 24 columns of `notices`.
    keys(&mut app, "aj");
    let lines = app.layout().lines();
    assert!(lines.contains(&"tabs below main".to_owned()), "{lines:?}");
}

#[test]
fn two_neighbors_with_the_same_edge() {
    let mut app = laptop_with(&["output", "output as side right of main", "editor at bottom"]);
    arrange_at(&mut app, 81, 24);
    let (main, side) = (area_of(&app, "main"), area_of(&app, "side"));
    assert_eq!(main.2, side.2, "{main:?} {side:?}");
    keys(&mut app, "ck");
    let lines = app.layout().lines();
    assert!(lines.contains(&"editor above main".to_owned()), "{lines:?}");
}

#[test]
fn no_neighbor_on_that_side() {
    let mut app = laptop_with(sidebar_lines());
    arrange(&mut app);
    keys(&mut app, "cl");
    assert_eq!(app.layout().lines(), support::sidebar_place());
    let row = last_row(&mut app);
    assert!(row.contains("notices"), "{row}");
}

#[test]
fn a_new_block_has_no_neighbor() {
    let lines = ["output", "editor below main"];
    let mut app = laptop_with(&lines);
    arrange(&mut app);
    // The list gives the statusline the mark F.
    keys(&mut app, "+fj");
    assert_eq!(app.layout().lines(), lines);
    let row = last_row(&mut app);
    assert!(row.contains("statusline"), "{row}");
}

#[test]
fn an_arrow_key_still_moves() {
    let mut app = laptop_with(sidebar_lines());
    arrange(&mut app);
    keys(&mut app, "c");
    key(&mut app, KeyCode::Left, Modifiers::NONE);
    let lines = app.layout().lines();
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("output as notices left of main")),
        "{lines:?}"
    );
}

#[test]
fn add_the_statusline() {
    let mut app = laptop_with(&["output", "editor below main"]);
    arrange(&mut app);
    keys(&mut app, "+");
    let listed = rows(&mut app)[23].clone();
    assert!(listed.contains("f statusline"), "{listed}");
    keys(&mut app, "fb");
    key(&mut app, KeyCode::Down, Modifiers::NONE);
    assert_eq!(app.layout().lines()[2], "statusline below editor");
    // The statusline is on the row above the keys of the mode.
    assert_eq!(area_of(&app, "statusline"), (0, 22, 80, 1));
}

#[test]
fn undo() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "a-");
    assert_eq!(app.layout().lines().len(), 3);
    key(&mut app, KeyCode::Char('z'), Modifiers::CONTROL);
    assert_eq!(app.layout().lines(), DEFAULT[..4]);
    assert!(app.arranges());
}

#[test]
fn a_larger_and_a_smaller_block() {
    let mut app = laptop_with(sidebar_lines());
    arrange(&mut app);
    // The letters follow the screen: tabs, output, notices, editor, statusline.
    keys(&mut app, "c>");
    assert_eq!(
        app.layout().lines()[4],
        "output as notices right of main, 35%"
    );
    keys(&mut app, "<<");
    assert_eq!(
        app.layout().lines()[4],
        "output as notices right of main, 25%"
    );
}

#[test]
fn a_larger_block_stops_at_ninety_percent() {
    let mut app = laptop_with(&[
        "output",
        "editor below main",
        "output as notices right of main, 80%",
    ]);
    // A screen of 300 columns has room for the smallest pane beside 90 percent.
    draw_sized(&mut app, 300);
    assert_eq!(key(&mut app, KeyCode::Char('l'), Modifiers::ALT), []);
    draw_sized(&mut app, 300);
    // The first step shows that the key changes the block.
    keys(&mut app, "b>");
    assert_eq!(
        app.layout().lines()[2],
        "output as notices right of main, 85%"
    );
    // Three more steps ask for 100 percent.
    keys(&mut app, ">>>");
    assert_eq!(
        app.layout().lines()[2],
        "output as notices right of main, 90%"
    );
}

#[test]
fn a_letter_bound_to_undo_still_picks() {
    let mut keymap = mu_tui::Keymap::default();
    keymap.bind(
        mu_tui::Chord::plain(KeyCode::Char('a')),
        mu_tui::EntryId::named("editor-undo").expect("the entry"),
    );
    let mut app = laptop().with_keymap(keymap);
    arrange(&mut app);
    keys(&mut app, "ab");
    key(&mut app, KeyCode::Down, Modifiers::NONE);
    assert_eq!(app.layout().lines()[3], "tabs below main");
    let rows = rows(&mut app);
    assert!(rows[18].contains("alpha/aria]"), "{rows:?}");
}

#[test]
fn esc_drops_the_pick() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "a");
    key(&mut app, KeyCode::Escape, Modifiers::NONE);
    assert!(app.arranges());
    // With no pick, `-` hides nothing.
    keys(&mut app, "-");
    assert_eq!(app.layout().lines(), DEFAULT[..4]);
}

#[test]
fn esc_restores() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "a-");
    assert_eq!(app.layout().lines().len(), 3);
    let effects = key(&mut app, KeyCode::Escape, Modifiers::NONE);
    assert_eq!(effects, []);
    assert!(!app.arranges());
    assert_eq!(app.layout().lines(), DEFAULT[..4]);
}

#[test]
fn enter_saves() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "a-");
    let effects = key(&mut app, KeyCode::Enter, Modifiers::NONE);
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
            device: "laptop".to_owned(),
            then: Some(mu_config::Choice::Default),
        }]
    );
    assert!(!app.arranges());
}

#[test]
fn enter_with_no_change_saves_nothing() {
    let mut app = laptop();
    arrange(&mut app);
    assert_eq!(key(&mut app, KeyCode::Enter, Modifiers::NONE), []);
    assert!(!app.arranges());
}

/// Drags from the middle of the pane of `from` to the cell `to`, and releases there.
fn drag_block(app: &mut Client, from: &str, to: (u16, u16)) {
    let (x, y, width, height) = area_of(app, from);
    mouse(
        app,
        MouseEventKind::Down(MouseButton::Left),
        x + width / 2,
        y + height / 2,
    );
    mouse(app, MouseEventKind::Drag(MouseButton::Left), to.0, to.1);
    draw(app);
    mouse(app, MouseEventKind::Up(MouseButton::Left), to.0, to.1);
}

#[test]
fn a_drag_to_the_right_edge() {
    let mut app = laptop_with(NOTICES_BELOW);
    arrange(&mut app);
    let (x, y, width, height) = area_of(&app, "main");
    drag_block(&mut app, "notices", (x + width - 1, y + height / 2));
    assert_eq!(app.layout().lines()[2], "output as notices right of main");
    let (notices, output) = (area_of(&app, "notices"), area_of(&app, "main"));
    assert!(
        notices.0 > output.0 + output.2 - 1,
        "{notices:?} {output:?}"
    );
}

#[test]
fn a_drag_to_the_middle_stacks() {
    let mut app = laptop_with(NOTICES_BELOW);
    arrange(&mut app);
    let (x, y, width, height) = area_of(&app, "main");
    drag_block(&mut app, "notices", (x + width / 2, y + height / 2));
    assert_eq!(app.layout().lines()[2], "output as notices with main");
}

#[test]
fn the_drop_part_is_marked() {
    let mut app = laptop_with(NOTICES_BELOW);
    arrange(&mut app);
    let (x, y, width, height) = area_of(&app, "main");
    let (from_x, from_y, from_width, from_height) = area_of(&app, "notices");
    mouse(
        &mut app,
        MouseEventKind::Down(MouseButton::Left),
        from_x + from_width / 2,
        from_y + from_height / 2,
    );
    let target = (x + width - 1, y + height / 2);
    mouse(
        &mut app,
        MouseEventKind::Drag(MouseButton::Left),
        target.0,
        target.1,
    );
    let buffer = draw(&mut app);
    let marked =
        |column: u16, row: u16| buffer[(column, row)].modifier.contains(Modifier::REVERSED);
    // The right third of the pane has the mark, and its middle has none.
    assert!(marked(target.0, target.1));
    assert!(marked(x + width - width / 3, y + height / 2));
    assert!(!marked(x + width / 2, y + height / 2));
}

const ANCHORED: &[&str] = &[
    "output",
    "output as notices right of main",
    "tabs above notices",
    "editor at bottom",
];

#[test]
fn a_change_that_writes_the_plan_again_gives_a_notice_at_the_save() {
    let mut app = laptop_with(ANCHORED);
    arrange(&mut app);
    // The letters follow the screen: main, tabs, notices, editor.
    keys(&mut app, "c-");
    assert!(
        !app.layout()
            .lines()
            .iter()
            .any(|line| line.contains("notices"))
    );
    let effects = key(&mut app, KeyCode::Enter, Modifiers::NONE);
    assert!(
        matches!(effects.as_slice(), [Effect::SaveLayout { .. }]),
        "{effects:?}"
    );
    assert!(
        app.notices().iter().any(|line| line.contains("plan")),
        "{:?}",
        app.notices()
    );
}

#[test]
fn a_new_configuration_ends_arrange_mode() {
    let mut app = laptop_with(&["output", "editor below main"]);
    arrange(&mut app);
    keys(&mut app, "b");
    let other = ["output", "tabs above main", "editor below main"];
    app.apply_config(GetClientConfigResponse {
        revision: "other".to_owned(),
        echo: "dim".to_owned(),
        layout_name: "other".to_owned(),
        layout: support::plan(&other).into(),
        tab_label: "{world}".to_owned(),
        theme: support::builtin_theme(),
        ..Default::default()
    });
    assert!(!app.arranges());
    // Esc has no older layout to put under the new name.
    key(&mut app, KeyCode::Escape, Modifiers::NONE);
    assert_eq!(app.layout_name(), "other");
    assert_eq!(app.layout().lines(), other);
}

/// The configuration of [`laptop_with`] for `lines`.
fn mine_config(lines: &[&str]) -> GetClientConfigResponse {
    GetClientConfigResponse {
        revision: format!("{lines:?}"),
        echo: "dim".to_owned(),
        layout_name: "mine".to_owned(),
        layout: support::plan(lines).into(),
        tab_label: "{world}".to_owned(),
        theme: support::builtin_theme(),
        statusline_left: vec!["world".to_owned()],
        ..Default::default()
    }
}

#[test]
fn a_configuration_with_the_same_revision_keeps_arrange_mode() {
    let lines = ["output", "editor below main"];
    let mut app = laptop_with(&lines);
    arrange(&mut app);
    // The fetch after a failed save can bring the same configuration again.
    app.apply_config(mine_config(&lines));
    assert!(app.arranges());
    assert!(
        !app.notices()
            .iter()
            .any(|line| line.contains("arrange mode ended"))
    );
}

#[test]
fn a_failed_save_ends_arrange_mode_with_its_own_reason() {
    let mut app = laptop_with(&["output", "editor below main"]);
    run_command(&mut app, "/block-place tabs at top");
    arrange(&mut app);
    let effects = update(
        &mut app,
        Msg::LayoutSaved(Err(LayoutError::Failed("down".to_owned()))),
    );
    assert_eq!(effects, [Effect::FetchConfig]);
    assert!(!app.arranges());
    let ended: Vec<&str> = app
        .notices()
        .into_iter()
        .filter(|line| line.contains("arrange mode ended"))
        .collect();
    assert_eq!(ended.len(), 1, "{:?}", app.notices());
    assert!(ended[0].contains("did not take the change"), "{ended:?}");
    assert!(!ended[0].contains("configuration changed"), "{ended:?}");
}

#[test]
fn a_focus_move_ends_arrange_mode_and_puts_the_layout_back() {
    let lines = ["output", "tabs above main", "editor below main"];
    let mut app = laptop_with(&lines);
    arrange(&mut app);
    // The letters follow the screen: tabs, main, editor. The key `-` hides the tabs.
    keys(&mut app, "a-");
    assert_ne!(app.layout().lines(), lines);
    update(
        &mut app,
        Msg::Run {
            entry: mu_tui::EntryId::named("world-next").expect("an entry"),
            arg: None,
        },
    );
    assert!(!app.arranges());
    // The layout is one layout for both worlds here, and it is the one from before the mode.
    assert_eq!(app.layout().lines(), lines);
    assert!(
        app.notices()
            .iter()
            .any(|line| line.contains("the current world changed")
                && line.contains("arrange mode ended")),
        "{:?}",
        app.notices()
    );
}

/// An output `comms` of every world below `main`, with a table.
const COMMS_BELOW: &[&str] = &[
    "output",
    "editor below main",
    "output as comms below main",
    "[outputs.comms]",
    r#"show = ["chan-*"]"#,
    r#"omit = ["chan-ooc"]"#,
    "worlds = [\"*\"]",
];

#[test]
fn a_move_keeps_the_table() {
    let mut app = laptop_with(COMMS_BELOW);
    let table = app.layout().outputs().clone();
    arrange(&mut app);
    let (x, y, width, height) = area_of(&app, "main");
    drag_block(&mut app, "comms", (x + width - 1, y + height / 2));
    assert_eq!(app.layout().lines()[2], "output as comms right of main");
    assert_eq!(app.layout().outputs(), &table);
}

#[test]
fn a_place_command_keeps_the_table() {
    let mut app = laptop_with(COMMS_BELOW);
    let table = app.layout().outputs().clone();
    run_command(&mut app, "/block-place output as comms right of main");
    assert_eq!(app.layout().lines()[2], "output as comms right of main");
    assert_eq!(app.layout().outputs(), &table);
}

#[test]
fn an_arrange_entry_is_no_command() {
    let mut app = laptop();
    let effects = run_command(&mut app, "/arrange-save");
    let warning = rows(&mut app)
        .into_iter()
        .rev()
        .find(|row| support::is_warning(row))
        .unwrap_or_default();
    assert!(
        app.input() == "/arrange-save"
            && effects.is_empty()
            && !app.arranges()
            && warning
                .contains("/arrange-save is not a command, because it acts only in arrange mode"),
        "{warning}"
    );
}

/// Two worlds on the device `laptop`, with the bindings `pairs` in `[keys.arrange]`.
fn laptop_keys(pairs: &[(&str, &str)]) -> Client {
    let mut app = laptop();
    support::bind_keys(&mut app, &[(mu_config::KeyContext::Arrange, pairs)]);
    draw(&mut app);
    app
}

#[test]
fn an_entry_of_the_panes_does_nothing_in_arrange_mode() {
    let mut app = laptop();
    let focused = app.focused().map(str::to_owned);
    arrange(&mut app);
    assert_eq!(key(&mut app, KeyCode::Right, Modifiers::ALT), []);
    assert!(app.arranges() && app.focused().map(str::to_owned) == focused);
}

#[test]
fn undo_on_another_key() {
    let mut app = laptop_keys(&[("u", "editor-undo")]);
    arrange(&mut app);
    keys(&mut app, "a-");
    assert_eq!(app.layout().lines().len(), 3);
    keys(&mut app, "u");
    assert!(app.arranges() && app.layout().lines() == DEFAULT[..4]);
}

#[test]
fn undo_keeps_the_editor_text() {
    let mut app = laptop();
    keys(&mut app, "draft");
    arrange(&mut app);
    keys(&mut app, "a-");
    key(&mut app, KeyCode::Char('z'), Modifiers::CONTROL);
    assert_eq!(app.layout().lines(), DEFAULT[..4]);
    key(&mut app, KeyCode::Escape, Modifiers::NONE);
    assert_eq!((app.input().as_str(), app.arranges()), ("draft", false));
}

#[test]
fn ctrl_c_quits_in_arrange_mode() {
    let mut app = laptop();
    arrange(&mut app);
    let first = key(&mut app, KeyCode::Char('c'), Modifiers::CONTROL);
    assert_eq!((first, app.arranges()), (vec![], true));
    assert_eq!(
        key(&mut app, KeyCode::Char('c'), Modifiers::CONTROL),
        [Effect::Quit]
    );
}

#[test]
fn ctrl_d_quits_in_arrange_mode() {
    let mut app = laptop();
    arrange(&mut app);
    let first = key(&mut app, KeyCode::Char('d'), Modifiers::CONTROL);
    assert_eq!(
        (first, key(&mut app, KeyCode::Char('d'), Modifiers::CONTROL)),
        (vec![], vec![Effect::Quit])
    );
}

#[test]
fn another_key_cancels_a_quit_in_arrange_mode() {
    let mut app = laptop();
    arrange(&mut app);
    let mut effects = Vec::new();
    for (code, modifiers) in [
        (KeyCode::Char('c'), Modifiers::CONTROL),
        (KeyCode::Tab, Modifiers::NONE),
        (KeyCode::Char('c'), Modifiers::CONTROL),
        (KeyCode::Char('z'), Modifiers::CONTROL),
        (KeyCode::Char('c'), Modifiers::CONTROL),
    ] {
        effects.extend(key(&mut app, code, modifiers));
    }
    assert!(!effects.contains(&Effect::Quit), "{effects:?}");
}

#[test]
fn the_wheel_does_nothing_in_arrange_mode() {
    let mut app = laptop();
    for number in 0..60 {
        update(&mut app, game("alpha/aria", &format!("line {number}")));
    }
    key(&mut app, KeyCode::PageUp, Modifiers::NONE);
    arrange(&mut app);
    let before = rows(&mut app);
    for kind in [MouseEventKind::ScrollUp, MouseEventKind::ScrollDown] {
        assert_eq!(mouse(&mut app, kind, 10, 10), []);
        assert_eq!(rows(&mut app), before, "{kind:?}");
    }
}

#[test]
fn a_wheel_binding_in_arrange_mode() {
    let mut app = laptop_keys(&[("wheel-up", "editor-undo")]);
    arrange(&mut app);
    keys(&mut app, "a-");
    assert_eq!(mouse(&mut app, MouseEventKind::ScrollUp, 10, 10), []);
    assert!(app.arranges() && app.layout().lines() == DEFAULT[..4]);
}

#[test]
fn a_removed_arrange_key_does_nothing() {
    let mut app = laptop_keys(&[("esc", "none")]);
    arrange(&mut app);
    assert_eq!(key(&mut app, KeyCode::Escape, Modifiers::NONE), []);
    assert!(app.arranges());
}

#[test]
fn ctrl_with_a_letter_picks() {
    let mut app = laptop();
    arrange(&mut app);
    key(&mut app, KeyCode::Char('a'), Modifiers::CONTROL);
    keys(&mut app, "-");
    assert_eq!(
        app.layout().lines(),
        ["output", "editor below main", "statusline below editor",]
    );
}

#[test]
fn none_on_a_modified_key_does_not_fall_back() {
    let mut app = laptop_keys(&[("ctrl+a", "none")]);
    arrange(&mut app);
    key(&mut app, KeyCode::Char('a'), Modifiers::CONTROL);
    keys(&mut app, "-");
    assert_eq!(app.layout().lines(), DEFAULT[..4]);
}

#[test]
fn a_rebound_pick_key_moves_the_mark() {
    let mut app = laptop_keys(&[("f2", "arrange-pick-2"), ("b", "none")]);
    arrange(&mut app);
    let rows = rows(&mut app);
    assert!(rows[2].starts_with("F2"), "{rows:?}");
}

#[test]
fn a_slot_with_no_key_shows_no_mark() {
    let mut app = laptop_keys(&[("b", "none")]);
    arrange(&mut app);
    let rows = rows(&mut app);
    assert!(
        rows[0].starts_with('A') && rows[2].starts_with("Welcome"),
        "{rows:?}"
    );
}

#[test]
fn the_last_row_follows_a_rebind() {
    let mut app = laptop();
    arrange(&mut app);
    let default = rows(&mut app)[23].clone();
    key(&mut app, KeyCode::Escape, Modifiers::NONE);
    support::bind_keys(
        &mut app,
        &[(
            mu_config::KeyContext::Arrange,
            &[
                ("s", "arrange-save"),
                ("enter", "none"),
                ("f2", "arrange-pick-2"),
            ],
        )],
    );
    arrange(&mut app);
    let rebound = rows(&mut app)[23].clone();
    assert!(
        default.contains("a-z pick")
            && rebound.starts_with("s save  esc cancel  marks pick")
            && !rebound.contains("enter"),
        "{default} / {rebound}"
    );
}

#[test]
fn the_pick_row_follows_a_rebind() {
    let mut app = laptop_keys(&[("q", "arrange-cancel"), ("esc", "none")]);
    arrange(&mut app);
    keys(&mut app, "a");
    let row = rows(&mut app)[23].clone();
    assert!(row.contains("q drops") && !row.contains("esc"), "{row}");
}

#[test]
fn the_leader_starts_arrange_mode() {
    let mut app = laptop();
    draw(&mut app);
    for (code, modifiers) in [
        (KeyCode::Char('g'), Modifiers::CONTROL),
        (KeyCode::Char('l'), Modifiers::NONE),
        (KeyCode::Char('a'), Modifiers::NONE),
    ] {
        assert_eq!(key(&mut app, code, modifiers), []);
    }
    assert!(app.arranges());
}

/// A layout that needs 43 columns, so on a screen of 40 columns its split of `y`, `z1` and
/// `z2` gets 19 columns, too few for its three panes of 10 columns and two dividers.
const NESTED: &[&str] = &[
    "output",
    "editor below main",
    "output as x right of main",
    "output as y below x",
    "output as z1 right of y",
    "output as z2 right of z1",
];

/// The rows of a screen of `width` columns, with no trailing spaces.
fn rows_sized(app: &mut Client, width: u16) -> Vec<String> {
    let buffer = draw_sized(app, width);
    (0..buffer.area.height)
        .map(|y| {
            (0..buffer.area.width)
                .map(|x| buffer[(x, y)].symbol().to_owned())
                .collect::<String>()
                .trim_end()
                .to_owned()
        })
        .collect()
}

#[test]
fn a_larger_block_in_a_small_split_keeps_its_size() {
    let mut app = laptop_with(NESTED);
    draw_sized(&mut app, 40);
    arrange(&mut app);
    draw_sized(&mut app, 40);
    // The letter d picks `z1`.
    keys(&mut app, "d>");
    assert_eq!(app.layout().lines(), NESTED);
    let shown = rows_sized(&mut app, 40);
    assert!(shown[23].contains("no room"), "{shown:#?}");
}

#[test]
fn a_border_that_cannot_move_says_why() {
    let mut app = laptop_with(NESTED);
    draw_sized(&mut app, 40);
    let divider = area_of(&app, "z1").0 - 1;
    mouse(
        &mut app,
        MouseEventKind::Down(MouseButton::Left),
        divider,
        15,
    );
    mouse(
        &mut app,
        MouseEventKind::Drag(MouseButton::Left),
        divider - 3,
        15,
    );
    let effects = mouse(
        &mut app,
        MouseEventKind::Up(MouseButton::Left),
        divider - 3,
        15,
    );
    assert_eq!(effects, []);
    assert_eq!(app.layout().lines(), NESTED);
    // The panes are narrow, so the hint wraps: the test reads its words.
    let shown = rows_sized(&mut app, 40).join(" ");
    let plain = shown.replace(['│', '─', '┴', '┬', '├'], " ");
    let words: Vec<&str> = plain.split_whitespace().collect();
    assert!(words.join(" ").contains("has no room"), "{shown}");
}

// A Reset of the event stream ends an edit of the layout.

/// Gives `app` the events 1 to 3 of `alpha/aria`, which end a catch-up to 3.
fn catch_up(app: &mut Client) {
    for seq in 1..=3 {
        update(app, Msg::Client(numbered("alpha/aria", seq)));
    }
}

/// Starts arrange mode and makes the block of the notices larger.
fn arrange_larger_notices() -> Client {
    let mut app = laptop_with(sidebar_lines());
    arrange(&mut app);
    keys(&mut app, "c>");
    assert_ne!(app.layout().lines(), support::sidebar_place());
    app
}

fn says(app: &Client, text: &str) -> bool {
    app.notices().iter().any(|notice| notice.contains(text))
}

#[test]
fn a_reset_in_arrange_mode() {
    let mut app = arrange_larger_notices();
    update(&mut app, Msg::Client(reset_to(1, 3)));
    catch_up(&mut app);
    assert!(!app.arranges());
    assert_eq!(app.layout().lines(), support::sidebar_place());
    let text = "the journal loaded again, so arrange mode ended with no save";
    assert!(says(&app, text), "{:?}", app.notices());
}

#[test]
fn a_second_reset_keeps_the_ended_edit() {
    let mut app = arrange_larger_notices();
    update(&mut app, Msg::Client(reset_to(1, 3)));
    update(&mut app, Msg::Client(reset_to(1, 3)));
    catch_up(&mut app);
    let text = "the journal loaded again, so arrange mode ended with no save";
    assert!(says(&app, text), "{:?}", app.notices());
}

#[test]
fn a_reset_to_an_empty_journal_after_a_drag() {
    let mut app = laptop_with(sidebar_lines());
    let border = area_of(&app, "notices").0 - 1;
    let left = MouseButton::Left;
    mouse(&mut app, MouseEventKind::Down(left), border, 8);
    mouse(&mut app, MouseEventKind::Drag(left), border - 9, 8);
    update(&mut app, Msg::Client(reset_to(1, 3)));
    update(&mut app, Msg::Client(reset_to(0, 0)));
    let shown = support::block_rows(&mut app, "notices").join(" ");
    assert!(shown.contains("again, so the drag ended"), "{shown}");
}

#[test]
fn a_reset_during_a_drag() {
    let mut app = laptop_with(sidebar_lines());
    let border = area_of(&app, "notices").0 - 1;
    let left = MouseButton::Left;
    mouse(&mut app, MouseEventKind::Down(left), border, 8);
    mouse(&mut app, MouseEventKind::Drag(left), border - 9, 8);
    assert_ne!(app.layout().lines(), support::sidebar_place());
    update(&mut app, Msg::Client(reset_to(1, 3)));
    mouse(&mut app, MouseEventKind::Up(left), border - 9, 8);
    catch_up(&mut app);
    mouse(&mut app, MouseEventKind::Drag(left), border - 20, 8);
    assert_eq!(app.layout().lines(), support::sidebar_place());
    let shown = rows(&mut app);
    for words in ["the journal loaded", "again, so the drag ended"] {
        assert!(shown.iter().any(|row| row.contains(words)), "{shown:#?}");
    }
}

#[test]
fn hide_main_in_arrange_mode() {
    let mut app = laptop_with(&[
        "output",
        "editor below main",
        "output as notices right of main",
    ]);
    arrange(&mut app);
    let (x, y, _, _) = area_of(&app, "main");
    let letter = draw(&mut app)[(x, y)].symbol().to_lowercase();
    keys(&mut app, &format!("{letter}-"));
    assert!(
        mu_tui::solved_now(&app).pane_of(&block("main")).is_none(),
        "{:?}",
        app.layout().lines()
    );
    let effects = key(&mut app, KeyCode::Escape, Modifiers::NONE);
    assert_eq!(effects, []);
    assert!(mu_tui::solved_now(&app).pane_of(&block("main")).is_some());
}
