//! Arrange mode: the keys, the letters and the drag.

use mu_proto::{Binding, GetClientConfigResponse};
use mu_tui::arrange_view::{FrameKind, Hit, PointKind, overlay};
use mu_tui::probe::Outcome;
use mu_tui::view;
use mu_tui::width::Profile;
use proptest::prelude::*;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::{Buffer, Cell};
use ratatui::style::{Color, Modifier};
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

/// Two worlds on the device `laptop`, on a terminal with 24-bit colors. `lines` is the layout,
/// or the built-in layout `default` with none. `bound` holds the pairs of a key name and an entry
/// of `[keys.arrange]`, and `theme` the pairs of a field of a part and its value, as a layer of
/// `[theme]` sets them.
fn laptop_set(lines: Option<&[&str]>, bound: &[(&str, &str)], theme: &[(&str, &str)]) -> Client {
    let mut app = laptop();
    truecolor(&mut app);
    let mut reply = lines.map_or_else(
        || GetClientConfigResponse {
            revision: "set".to_owned(),
            echo: "dim".to_owned(),
            theme: support::builtin_theme(),
            ..Default::default()
        },
        mine_config,
    );
    reply.revision = format!("{lines:?} {bound:?} {theme:?}");
    reply.arrange_bindings = bound
        .iter()
        .map(|(key, entry)| Binding {
            key: (*key).to_owned(),
            entry: (*entry).to_owned(),
            ..Default::default()
        })
        .collect();
    for (field, value) in theme {
        reply.theme.insert((*field).to_owned(), (*value).to_owned());
    }
    app.apply_config(reply);
    draw(&mut app);
    app
}

/// Tells `app` that its terminal draws 24-bit colors, as `COLORTERM` does for a client.
fn truecolor(app: &mut Client) {
    let outcome = Outcome {
        truecolor: true,
        complete: true,
        measured: true,
        ..Outcome::default()
    };
    assert_eq!(update(app, Msg::Probe(outcome)), []);
}

/// The cell of `column` and `row`, both from 1 as a scenario counts them.
fn at(buffer: &Buffer, column: u16, row: u16) -> &Cell {
    &buffer[(column - 1, row - 1)]
}

/// The text of the cells of `row` in `columns`, all from 1.
fn text_at(buffer: &Buffer, row: u16, columns: std::ops::RangeInclusive<u16>) -> String {
    columns
        .map(|column| at(buffer, column, row).symbol())
        .collect()
}

/// The text of each row of `buffer`.
fn rows_of(buffer: &Buffer) -> Vec<String> {
    (1..=buffer.area.height)
        .map(|row| text_at(buffer, row, 1..=buffer.area.width))
        .collect()
}

/// The characters of the corners of a frame.
const CORNERS: [char; 12] = ['┌', '┐', '└', '┘', '┏', '┓', '┗', '┛', '╔', '╗', '╚', '╝'];

/// The characters of a large mark other than a space.
const BLOCKS: [&str; 3] = ["▀", "▄", "█"];

/// Whether the cell is one of [`BLOCKS`].
fn is_block(cell: &Cell) -> bool {
    BLOCKS.contains(&cell.symbol())
}

/// The cells of the rows `rows` in the columns `columns`, all from 1.
fn cells(
    buffer: &Buffer,
    rows: std::ops::RangeInclusive<u16>,
    columns: std::ops::RangeInclusive<u16>,
) -> Vec<&Cell> {
    rows.flat_map(|row| columns.clone().map(move |column| at(buffer, column, row)))
        .collect()
}

/// The cells of the pane of `name` in arrange mode.
fn pane_cells<'a>(app: &Client, buffer: &'a Buffer, name: &str) -> Vec<&'a Cell> {
    let (x, y, width, height) = area_of(app, name);
    cells(buffer, y + 1..=y + height, x + 1..=x + width)
}

/// Whether the cell is reversed.
fn reversed(cell: &Cell) -> bool {
    cell.modifier.contains(Modifier::REVERSED)
}

const BLUE: Color = Color::Rgb(97, 175, 239);
const YELLOW: Color = Color::Rgb(229, 192, 123);
const PURPLE: Color = Color::Rgb(198, 120, 221);
const GREEN: Color = Color::Rgb(152, 195, 121);
const CYAN: Color = Color::Rgb(86, 182, 194);
const RED: Color = Color::Rgb(224, 108, 117);

/// The first cell of a badge in the pane of `name`: the cell before the mark `mark`.
fn badge<'a>(app: &Client, buffer: &'a Buffer, name: &str, mark: &str) -> &'a Cell {
    let (x, y, width, height) = area_of(app, name);
    let text = format!(" {mark} ");
    (y + 1..=y + height)
        .find_map(|row| {
            let at_column = text_at(buffer, row, x + 1..=x + width).find(&text)?;
            let column = text_at(buffer, row, x + 1..=x + width)[..at_column]
                .chars()
                .count();
            Some(at(buffer, x + 1 + u16::try_from(column).unwrap(), row))
        })
        .unwrap_or_else(|| panic!("no badge {mark} in {name}: {:#?}", rows_of(buffer)))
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

/// The rectangle of the pane of `name` in arrange mode: the first column, the first row, the
/// count of columns and the count of rows, the first two from 0.
fn area_of(app: &Client, name: &str) -> (u16, u16, u16, u16) {
    let area = mu_tui::solved_now(app)
        .pane_of(&block(name))
        .unwrap_or_else(|| panic!("no pane of {name}"))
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
    let buffer = draw(&mut app);
    // The keys of the mode take row 24, so the statusline is on row 23, the editor on row 21,
    // and a rule is on each row between two blocks.
    let badges = [1, 21, 23].map(|row| text_at(&buffer, row, 39..=41));
    assert_eq!(badges, [" A ", " C ", " D "], "{:#?}", rows_of(&buffer));
    assert!(pane_cells(&app, &buffer, "main").into_iter().any(is_block));
    let last = text_at(&buffer, 24, 1..=80);
    assert!(last.contains("ctrl+s") && last.contains("esc"), "{last}");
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
    assert!(
        rows.iter().any(|row| row.contains("A bell rings.")),
        "{rows:?}"
    );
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
    // The tabs are above the rule over the editor.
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
    // The editor lies along more columns of `side` than of `main`, and `main` has the lower
    // slot. So the count of the cells decides, and not the slot.
    let mut app = laptop_with(&[
        "output",
        "output as side right of main, 70%",
        "editor at bottom",
    ]);
    arrange(&mut app);
    let (main, side) = (area_of(&app, "main"), area_of(&app, "side"));
    assert!(side.2 > main.2, "{main:?} {side:?}");
    keys(&mut app, "ck");
    let lines = app.layout().lines();
    assert!(lines.contains(&"editor above side".to_owned()), "{lines:?}");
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
    // The row is the reason alone. The label of the pick also holds `notices`, so the test
    // reads the words of the reason.
    let row = last_row(&mut app);
    assert_eq!(row.trim(), "no pane is right of notices");
}

#[test]
fn a_new_block_has_no_neighbor() {
    let lines = ["output", "editor below main"];
    let mut app = laptop_with(&lines);
    arrange(&mut app);
    // The list gives the statusline the mark F.
    keys(&mut app, "+fj");
    assert_eq!(app.layout().lines(), lines);
    // The row is the reason alone. The label of the pick also holds `statusline`, so the test
    // reads the words of the reason.
    let row = last_row(&mut app);
    assert!(
        row.contains("statusline is a new block") && !row.starts_with(" F statusline"),
        "{row}"
    );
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
    assert!(listed.contains("F statusline"), "{listed}");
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
fn a_smaller_editor_in_arrange_mode() {
    let mut app = laptop_with(&[
        "output",
        "editor below main",
        "editor as scratch right of editor, 40%, max 3",
    ]);
    arrange(&mut app);
    keys(&mut app, "c<");
    assert_eq!(
        app.layout().lines()[2],
        "editor as scratch right of editor, 35%, max 3"
    );
}

#[test]
fn a_larger_editor_with_no_width_yet() {
    let mut app = laptop_with(&[
        "output",
        "editor below main",
        "editor as scratch right of editor",
    ]);
    arrange(&mut app);
    keys(&mut app, "c>");
    assert_eq!(
        app.layout().lines()[2],
        "editor as scratch right of editor, 53%"
    );
}

#[test]
fn an_editor_below_its_anchor_in_arrange_mode() {
    let mut app = laptop();
    let before = app.layout().lines();
    arrange(&mut app);
    keys(&mut app, "c>");
    assert_eq!(app.layout().lines(), before);
    assert!(last_row(&mut app).contains("takes no size"));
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
fn ctrl_s_saves() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "a-");
    let effects = key(&mut app, KeyCode::Char('s'), Modifiers::CONTROL);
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
fn ctrl_s_with_no_change_saves_nothing() {
    let mut app = laptop();
    arrange(&mut app);
    assert_eq!(key(&mut app, KeyCode::Char('s'), Modifiers::CONTROL), []);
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
fn the_part_where_the_block_lands() {
    let mut app = laptop_set(Some(NOTICES_BELOW), &[], &[]);
    arrange(&mut app);
    let (x, y, width, height) = area_of(&app, "main");
    let (from_x, from_y, from_width, from_height) = area_of(&app, "notices");
    mouse(
        &mut app,
        MouseEventKind::Down(MouseButton::Left),
        from_x + from_width / 2,
        from_y + from_height / 2,
    );
    mouse(
        &mut app,
        MouseEventKind::Drag(MouseButton::Left),
        x + width - 1,
        y + height / 2,
    );
    let buffer = draw(&mut app);
    let third = width / 3;
    let rows = y + 1..=y + height;
    let right = cells(&buffer, rows.clone(), x + width - third + 1..=x + width);
    assert!(right.into_iter().all(reversed), "{:#?}", rows_of(&buffer));
    let left = cells(&buffer, rows, x + 1..=x + third);
    assert!(!left.into_iter().any(reversed), "{:#?}", rows_of(&buffer));
}

/// An editor beside another with a width and a `max`.
const SIZED_SCRATCH: &[&str] = &[
    "output",
    "editor below main",
    "editor as scratch right of editor, 37%, max 3",
];

#[test]
fn a_move_in_the_same_direction_keeps_both_sizes() {
    let mut app = laptop_with(SIZED_SCRATCH);
    arrange(&mut app);
    keys(&mut app, "ch");
    assert_eq!(
        app.layout().lines()[2],
        "editor as scratch left of editor, 37%, max 3"
    );
    assert!(!last_row(&mut app).contains("went away"));
}

#[test]
fn a_drag_in_the_same_direction_keeps_both_sizes() {
    let mut app = laptop_with(SIZED_SCRATCH);
    arrange(&mut app);
    let (x, y, _, height) = area_of(&app, "editor");
    drag_block(&mut app, "scratch", (x, y + height / 2));
    assert_eq!(
        app.layout().lines()[2],
        "editor as scratch left of editor, 37%, max 3"
    );
}

#[test]
fn a_move_in_another_direction_keeps_the_max_and_names_the_size() {
    let mut app = laptop_with(SIZED_SCRATCH);
    arrange(&mut app);
    keys(&mut app, "cbj");
    assert_eq!(
        app.layout().lines()[2],
        "editor as scratch below editor, max 3"
    );
    let row = last_row(&mut app);
    assert!(row.contains("the size 37% of scratch went away"), "{row}");
}

#[test]
fn a_move_out_of_a_shared_column_leaves_the_size_to_the_column() {
    let mut app = laptop_with(&[
        "output",
        "editor below main",
        "editor as scratch right of editor, 37%, max 3",
        "output as log above scratch",
    ]);
    arrange(&mut app);
    // `scratch` goes to the left of `editor`.
    let (x, y, _, height) = area_of(&app, "editor");
    drag_block(&mut app, "scratch", (x, y + height / 2));
    let lines = app.layout().lines();
    let sized: Vec<&String> = lines.iter().filter(|line| line.contains("37%")).collect();
    assert_eq!(sized.len(), 1, "{lines:?}");
    assert!(sized[0].starts_with("output as log "), "{lines:?}");
    assert!(!last_row(&mut app).contains("went away"));
}

#[test]
fn a_save_after_a_move_keeps_a_notice_of_the_lost_size() {
    let mut app = laptop_with(SIZED_SCRATCH);
    arrange(&mut app);
    keys(&mut app, "cbj");
    assert_eq!(
        key(&mut app, KeyCode::Char('s'), Modifiers::CONTROL).len(),
        1
    );
    let shown = rows(&mut app).join("\n");
    assert!(
        shown.contains("the size 37% of scratch went away"),
        "{shown}"
    );
}

#[test]
fn a_block_with_no_rule_of_its_own_names_the_command() {
    let mut app = laptop_with(&[
        "output",
        "editor below main",
        "editor as scratch left of editor",
        "output as x right of scratch, 30%",
    ]);
    arrange(&mut app);
    keys(&mut app, "b>");
    let row = last_row(&mut app);
    assert!(
        row.contains("no rule beside scratch sets its size: save, then use /block-size"),
        "{row}"
    );
}

#[test]
fn a_hide_by_a_command_names_the_size_that_it_drops() {
    let mut app = laptop_with(&[
        "output",
        "editor below main",
        "editor as scratch right of editor, 37%, max 3",
        "output as log above scratch",
        "editor as c right of scratch",
    ]);
    run_command(&mut app, "/block-hide log");
    let shown = rows(&mut app).join("\n");
    assert!(
        shown.contains("the size 37% of scratch went away"),
        "{shown}"
    );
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
    let effects = key(&mut app, KeyCode::Char('s'), Modifiers::CONTROL);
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

/// Whether the box that asks before a quit shows.
fn asks(app: &mut Client) -> bool {
    rows(app)
        .iter()
        .any(|row| row.contains("leave the client?"))
}

#[test]
fn ctrl_c_and_ctrl_d_quit_in_arrange_mode() {
    for c in ['c', 'd'] {
        let mut app = laptop();
        arrange(&mut app);
        assert_eq!(key(&mut app, KeyCode::Char(c), Modifiers::CONTROL), []);
        assert!(app.arranges() && asks(&mut app), "Ctrl+{c}");
        let effects = key(&mut app, KeyCode::Enter, Modifiers::NONE);
        assert_eq!(effects, [Effect::Quit], "Ctrl+{c}");
    }
}

#[test]
fn only_an_answer_ends_the_question_in_arrange_mode() {
    let mut app = laptop();
    arrange(&mut app);
    for (code, modifiers) in [
        (KeyCode::Char('c'), Modifiers::CONTROL),
        (KeyCode::Tab, Modifiers::NONE),
        (KeyCode::Char('z'), Modifiers::CONTROL),
        (KeyCode::Char('c'), Modifiers::CONTROL),
    ] {
        assert_eq!(key(&mut app, code, modifiers), []);
        assert!(asks(&mut app), "{code:?}");
    }
    key(&mut app, KeyCode::Escape, Modifiers::NONE);
    assert!(app.arranges() && !asks(&mut app));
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
    let mut app = laptop_keys(&[("f2", "arrange-pick-1"), ("a", "none")]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    assert_eq!(
        text_at(&buffer, 1, 39..=42),
        " F2 ",
        "{:#?}",
        rows_of(&buffer)
    );
}

#[test]
fn a_slot_with_no_key_shows_no_mark() {
    let mut app = laptop_keys(&[("b", "none")]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    let output = pane_cells(&app, &buffer, "main");
    assert_eq!(
        (at(&buffer, 1, 3).symbol(), text_at(&buffer, 1, 39..=41)),
        ("┌", " A ".to_owned())
    );
    assert!(
        !output
            .iter()
            .any(|cell| is_block(cell) || reversed(cell) || cell.symbol() == "B"),
        "{:#?}",
        rows_of(&buffer)
    );
}

#[test]
fn the_last_row_follows_a_rebind() {
    let mut app = laptop_keys(&[("s", "arrange-save"), ("ctrl+s", "none")]);
    arrange(&mut app);
    let row = last_row(&mut app);
    assert!(row.contains("s save") && !row.contains("ctrl+s"), "{row}");
}

#[test]
fn the_pick_row_follows_a_rebind() {
    let mut app = laptop_keys(&[("q", "arrange-cancel"), ("esc", "none")]);
    arrange(&mut app);
    keys(&mut app, "a");
    let row = rows(&mut app)[23].clone();
    assert!(row.contains("q drop") && !row.contains("esc"), "{row}");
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
    let plain = shown.replace(['│', '─', '┴', '┬', '├', '▎'], " ");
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
    let notices = support::block_rows(&mut app, "notices").join(" ");
    let words = "the journal loaded again, so the drag ended";
    assert!(notices.contains(words), "{notices}");
}

#[test]
fn hide_main_in_arrange_mode() {
    let mut app = laptop_with(&[
        "output",
        "editor below main",
        "output as notices right of main",
    ]);
    arrange(&mut app);
    // The pane of `main` has the first slot.
    keys(&mut app, "a-");
    assert!(
        mu_tui::solved_now(&app).pane_of(&block("main")).is_none(),
        "{:?}",
        app.layout().lines()
    );
    let effects = key(&mut app, KeyCode::Escape, Modifiers::NONE);
    assert_eq!(effects, []);
    assert!(mu_tui::solved_now(&app).pane_of(&block("main")).is_some());
}

#[test]
fn the_frame_of_the_output() {
    let mut app = laptop();
    arrange(&mut app);
    let buffer = draw(&mut app);
    let rows = rows_of(&buffer);
    let corners = [(1, 3), (80, 3), (1, 19), (80, 19)]
        .map(|(column, row)| at(&buffer, column, row).symbol().to_owned());
    assert_eq!(corners, ["┌", "┐", "└", "┘"], "{rows:#?}");
    for row in [1, 21] {
        let text = &rows[row - 1];
        assert!(!text.contains(CORNERS) && !text.contains('│'), "{text}");
    }
    for row in [2, 20] {
        assert_eq!(rows[row - 1], "─".repeat(80));
    }
    // The frame takes no cell from a pane.
    assert_eq!(area_of(&app, "main"), (0, 2, 80, 17));
}

#[test]
fn the_frame_of_the_picked_pane() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "b");
    let buffer = draw(&mut app);
    assert_eq!(
        (at(&buffer, 1, 3).symbol(), at(&buffer, 80, 19).symbol()),
        ("┏", "┛")
    );
}

#[test]
fn the_frame_of_the_second_block() {
    let mut app = laptop_with(sidebar_lines());
    arrange(&mut app);
    keys(&mut app, "ab");
    let buffer = draw(&mut app);
    let rows = rows_of(&buffer);
    assert!(
        rows[2].starts_with("[main]") && !rows[2].contains(CORNERS),
        "{rows:#?}"
    );
    let corners = [1, 55, 57].map(|column| at(&buffer, column, 4).symbol().to_owned());
    assert_eq!(corners, ["╔", "╗", "┌"], "{rows:#?}");
}

/// A stack of `main` and `notices` above the editor.
const STACK: &[&str] = &["output", "output as notices with main", "editor below main"];

#[test]
fn the_frame_below_a_title_row() {
    let mut app = laptop_with(STACK);
    arrange(&mut app);
    let buffer = draw(&mut app);
    let title = text_at(&buffer, 1, 1..=80);
    assert!(
        title.contains("[main]") && title.contains("notices") && !title.contains(CORNERS),
        "{title}"
    );
    assert_eq!(at(&buffer, 1, 2).symbol(), "┌");
}

#[test]
fn a_pane_of_three_rows_has_a_frame() {
    let mut app = laptop();
    let buffer = arrange_at(&mut app, 80, 10);
    assert_eq!(
        (at(&buffer, 1, 3).symbol(), at(&buffer, 1, 5).symbol()),
        ("┌", "└"),
        "{:#?}",
        rows_of(&buffer)
    );
}

#[test]
fn a_pane_of_two_rows_has_no_frame() {
    let mut app = laptop();
    let buffer = arrange_at(&mut app, 80, 9);
    let rows = rows_of(&buffer);
    assert!(!rows.iter().any(|row| row.contains(CORNERS)), "{rows:#?}");
    assert_eq!(text_at(&buffer, 3, 39..=41), " B ", "{rows:#?}");
}

#[test]
fn the_frame_goes_away() {
    let mut app = laptop();
    arrange(&mut app);
    key(&mut app, KeyCode::Escape, Modifiers::NONE);
    let rows = rows(&mut app);
    assert!(!rows.iter().any(|row| row.contains(CORNERS)), "{rows:#?}");
}

/// The client of [`laptop_set`] with the built-in layout, after the game sent `lines` more.
fn laptop_lines(lines: &[&str]) -> Client {
    let mut app = laptop_set(None, &[], &[]);
    for line in lines {
        update(&mut app, game("alpha/aria", line));
    }
    app
}

/// The cells of `text` in the first row of `buffer` that holds it.
fn cells_of<'a>(buffer: &'a Buffer, text: &str) -> Vec<&'a Cell> {
    (1..=buffer.area.height)
        .find_map(|row| {
            let line = text_at(buffer, row, 1..=buffer.area.width);
            let start = u16::try_from(line[..line.find(text)?].chars().count()).unwrap();
            let end = start + u16::try_from(text.chars().count()).unwrap();
            Some(cells(buffer, row..=row, start + 1..=end))
        })
        .unwrap_or_else(|| panic!("no {text}: {:#?}", rows_of(buffer)))
}

fn dim(cell: &Cell) -> bool {
    cell.modifier.contains(Modifier::DIM)
}

#[test]
fn a_line_of_a_world() {
    // The line `Welcome, aria.` of the client is the second line of three.
    let mut app = Client::new(["alpha/aria".to_owned()]);
    app = support::clocked(app).with_device("laptop");
    truecolor(&mut app);
    update(&mut app, game("alpha/aria", "one"));
    update(&mut app, game("alpha/aria", "Welcome, aria."));
    update(&mut app, game("alpha/aria", "three"));
    arrange(&mut app);
    let buffer = draw(&mut app);
    assert!(cells_of(&buffer, "aria.").into_iter().all(dim));
    let corner = at(&buffer, 1, 3);
    assert!(corner.symbol() == "┌" && !dim(corner));
    key(&mut app, KeyCode::Escape, Modifiers::NONE);
    let buffer = draw(&mut app);
    assert!(!cells_of(&buffer, "aria.").into_iter().any(dim));
}

#[test]
fn a_layer_changes_one_field_of_a_part() {
    let mut app = laptop_set(None, &[], &[("arrange-pane-2.italic", "true")]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    let frame = cells(&buffer, 3..=3, 1..=80);
    assert!(
        frame
            .iter()
            .all(|cell| cell.fg == YELLOW && cell.modifier.contains(Modifier::ITALIC)),
        "{:?}",
        frame[0]
    );
}

#[test]
fn the_text_of_a_game_keeps_its_color() {
    let mut app = laptop_lines(&["\x1b[31mred text\x1b[0m", "three"]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    let line = cells_of(&buffer, "red text");
    assert!(
        line.iter().all(|cell| dim(cell) && cell.fg == Color::Red),
        "{:?}",
        line[0]
    );
}

#[test]
fn a_badge_in_a_pane_of_one_row() {
    let mut app = laptop_set(None, &[], &[]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    assert_eq!(text_at(&buffer, 1, 39..=41), " A ");
    for cell in cells(&buffer, 1..=1, 39..=41) {
        assert!(
            cell.modifier.contains(Modifier::BOLD) && reversed(cell) && cell.fg == BLUE,
            "{cell:?}"
        );
    }
    assert!(!reversed(at(&buffer, 38, 1)) && !reversed(at(&buffer, 42, 1)));
}

/// Makes sure that the cells of `rows` and `columns` hold a large mark: only spaces and
/// [`BLOCKS`], and one of the blocks at least.
fn assert_large(
    buffer: &Buffer,
    rows: std::ops::RangeInclusive<u16>,
    columns: std::ops::RangeInclusive<u16>,
) {
    let mark = cells(buffer, rows, columns);
    assert!(
        mark.iter()
            .all(|cell| cell.symbol() == " " || is_block(cell))
            && mark.iter().any(|cell| is_block(cell)),
        "{:#?}",
        rows_of(buffer)
    );
}

#[test]
fn a_large_mark() {
    let mut app = laptop_set(None, &[], &[]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    assert_large(&buffer, 9..=12, 37..=44);
    assert!(
        cells(&buffer, 9..=12, 37..=44)
            .iter()
            .all(|cell| cell.fg == YELLOW)
    );
    // The frame is on the rows 3 and 19 and on the columns 1 and 80.
    for row in 4..=18 {
        for column in 2..=79 {
            let inside = (9..=12).contains(&row) && (37..=44).contains(&column);
            assert!(
                inside || !is_block(at(&buffer, column, row)),
                "{column} {row}"
            );
        }
    }
}

#[test]
fn a_large_mark_in_six_rows() {
    let mut app = laptop();
    let buffer = arrange_at(&mut app, 80, 13);
    assert_large(&buffer, 4..=7, 37..=44);
}

#[test]
fn a_badge_one_row_short() {
    let mut app = laptop();
    let buffer = arrange_at(&mut app, 80, 12);
    assert_eq!(at(&buffer, 1, 3).symbol(), "┌");
    assert_eq!(
        text_at(&buffer, 5, 39..=41),
        " B ",
        "{:#?}",
        rows_of(&buffer)
    );
    assert!(!cells(&buffer, 1..=12, 1..=80).into_iter().any(is_block));
}

#[test]
fn a_large_mark_in_twelve_columns() {
    let mut app = laptop_with(&[
        "output",
        "output as side right of main, 12",
        "editor at bottom",
    ]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    assert_eq!(area_of(&app, "side").2, 12);
    assert!(
        pane_cells(&app, &buffer, "side").into_iter().any(is_block),
        "{:#?}",
        rows_of(&buffer)
    );
}

/// Makes sure that the pane of `name` shows a frame and the badge `mark`, and no large mark. The
/// pane has a title row.
fn assert_framed_badge(app: &Client, buffer: &Buffer, name: &str, mark: &str) {
    let (x, y, _, _) = area_of(app, name);
    assert_eq!(
        at(buffer, x + 1, y + 2).symbol(),
        "┌",
        "{:#?}",
        rows_of(buffer)
    );
    badge(app, buffer, name, mark);
    assert!(!pane_cells(app, buffer, name).into_iter().any(is_block));
}

#[test]
fn a_badge_one_column_short() {
    let mut app = laptop_with(&[
        "output",
        "output as side right of main, 11",
        "editor at bottom",
    ]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    assert_eq!(area_of(&app, "side").2, 11);
    assert_framed_badge(&app, &buffer, "side", "B");
}

/// The output `main`, with five outputs in rows right of it.
const COLUMN: &[&str] = &[
    "output",
    "output as b right of main",
    "output as c below b",
    "output as d below c",
    "output as e below d",
    "output as f below e",
    "editor at bottom",
];

/// Six outputs in columns.
const SIX: &[&str] = &[
    "output",
    "output as b right of main",
    "output as c right of b",
    "output as d right of c",
    "output as e right of d",
    "output as f right of e",
    "editor at bottom",
];

#[test]
fn a_badge_in_a_small_frame() {
    let mut app = laptop_with(COLUMN);
    arrange(&mut app);
    let buffer = draw(&mut app);
    assert_framed_badge(&app, &buffer, "b", "B");
}

#[test]
fn a_mark_of_two_characters() {
    let mut app = laptop_keys(&[("f2", "arrange-pick-2"), ("b", "none")]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    assert_large(&buffer, 9..=12, 33..=40);
    assert_large(&buffer, 9..=12, 41..=48);
    let outside = cells(&buffer, 9..=12, 1..=32)
        .into_iter()
        .chain(cells(&buffer, 9..=12, 49..=80));
    assert!(!{ outside }.any(is_block));
}

#[test]
fn a_mark_that_is_not_ascii() {
    let mut app = laptop_set(None, &[("é", "arrange-pick-2"), ("b", "none")], &[]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    assert_eq!(
        text_at(&buffer, 11, 39..=41),
        " É ",
        "{:#?}",
        rows_of(&buffer)
    );
    assert!(cells(&buffer, 11..=11, 39..=41).into_iter().all(reversed));
    assert!(!reversed(at(&buffer, 42, 11)));
}

#[test]
fn the_badge_of_the_picked_block() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "a");
    assert_eq!(text_at(&draw(&mut app), 1, 39..=41), "┃A┃");
    keys(&mut app, "c");
    assert_eq!(text_at(&draw(&mut app), 21, 39..=41), "║C║");
}

#[test]
fn two_blocks_of_a_stack() {
    let mut app = laptop_with(STACK);
    arrange(&mut app);
    let buffer = draw(&mut app);
    let title = text_at(&buffer, 1, 1..=80);
    assert!(
        title.contains("A [main]") && title.contains("B notices"),
        "{title}"
    );
    // One large mark is one character of 8 columns and 4 rows.
    let (_, y, _, height) = area_of(&app, "main");
    let marked: Vec<(u16, u16)> = (y + 1..=y + height)
        .flat_map(|row| (1..=80).map(move |column| (column, row)))
        .filter(|(column, row)| is_block(at(&buffer, *column, *row)))
        .collect();
    let columns = marked.iter().map(|(column, _)| *column);
    let rows = marked.iter().map(|(_, row)| *row);
    let spans = (
        columns.clone().max().unwrap() - columns.min().unwrap(),
        rows.clone().max().unwrap() - rows.min().unwrap(),
    );
    assert!(spans.0 < 8 && spans.1 < 4, "{:#?}", rows_of(&buffer));
}

#[test]
fn marks_of_more_than_one_character() {
    let bound = [
        ("f2", "arrange-pick-1"),
        ("ctrl+a", "arrange-pick-2"),
        ("a", "none"),
        ("b", "none"),
    ];
    let mut app = laptop_set(Some(STACK), &bound, &[]);
    arrange(&mut app);
    let title = text_at(&draw(&mut app), 1, 1..=80);
    assert!(
        title.contains("F2 [main]") && title.contains("CTRL+A notices"),
        "{title}"
    );
}

#[test]
fn a_pick_slot_bound_to_a_wheel_step() {
    let mut app = laptop_keys(&[("wheel-up", "arrange-pick-1"), ("a", "none")]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    let rows = rows_of(&buffer);
    assert!(rows[0].contains(" WHEEL-UP "), "{rows:#?}");
    assert!(!rows[23].contains("no key"), "{rows:#?}");
}

#[test]
fn five_panes() {
    let mut app = laptop_set(Some(sidebar_lines()), &[], &[]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    let colors = [
        badge(&app, &buffer, "tabs", "A").fg,
        at(&buffer, 1, 4).fg,
        at(&buffer, 57, 4).fg,
        badge(&app, &buffer, "editor", "D").fg,
        badge(&app, &buffer, "statusline", "E").fg,
    ];
    assert_eq!(colors, [BLUE, YELLOW, PURPLE, GREEN, CYAN]);
}

/// The color of the frame of the pane of `name`, which has a title row.
fn frame_color(app: &Client, buffer: &Buffer, name: &str) -> Color {
    let (x, y, _, _) = area_of(app, name);
    let corner = at(buffer, x + 1, y + 2);
    assert!(corner.symbol().contains(CORNERS), "{corner:?}");
    corner.fg
}

#[test]
fn the_seventh_pane_touches_the_first() {
    let mut app = laptop_set(Some(COLUMN), &[], &[]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    assert_eq!(frame_color(&app, &buffer, "main"), BLUE);
    assert_eq!(badge(&app, &buffer, "editor", "G").fg, YELLOW);
}

#[test]
fn the_seventh_pane_touches_each_color() {
    let mut app = laptop_set(Some(SIX), &[], &[]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    assert_eq!(badge(&app, &buffer, "editor", "G").fg, BLUE);
    assert_eq!(frame_color(&app, &buffer, "f"), RED);
}

#[test]
fn a_layer_sets_the_part_of_a_pane() {
    let mut app = laptop_set(None, &[], &[("arrange-pane-1.fg", "\"green\"")]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    assert!(
        cells(&buffer, 1..=1, 39..=41)
            .iter()
            .all(|cell| cell.fg == Color::Green)
    );
    assert_eq!(at(&buffer, 1, 3).fg, YELLOW);
}

#[test]
fn a_layer_changes_the_badge() {
    let theme = [
        ("arrange-badge.reverse", "false"),
        ("arrange-badge.underline", "true"),
    ];
    let mut app = laptop_set(None, &[], &theme);
    arrange(&mut app);
    let buffer = draw(&mut app);
    for cell in cells(&buffer, 1..=1, 39..=41) {
        assert!(
            cell.modifier.contains(Modifier::UNDERLINED) && !reversed(cell) && cell.fg == BLUE,
            "{cell:?}"
        );
    }
}

#[test]
fn the_large_mark_of_the_picked_block() {
    let mut app = laptop_set(None, &[], &[]);
    arrange(&mut app);
    keys(&mut app, "b");
    let buffer = draw(&mut app);
    for cell in cells(&buffer, 9..=12, 37..=44) {
        assert!(
            cell.modifier.contains(Modifier::BOLD) && reversed(cell) && cell.fg == YELLOW,
            "{cell:?}"
        );
    }
}

/// The layouts of the property tests: each built-in layout, and the layouts of the scenarios.
fn layouts() -> Vec<Vec<&'static str>> {
    mu_config::layout::BUILT_IN
        .iter()
        .map(|layout| layout.lines.to_vec())
        .chain([sidebar_lines().to_vec(), STACK.to_vec(), COLUMN.to_vec()])
        .collect()
}

/// Whether `inner` lies in `outer`.
fn within(inner: mu_config::layout::Area, outer: mu_config::layout::Area) -> bool {
    inner.x >= outer.x
        && inner.y >= outer.y
        && inner.x + inner.width <= outer.x + outer.width
        && inner.y + inner.height <= outer.y + outer.height
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(48))]
    #[test]
    fn the_overlay_stays_inside_each_pane(
        layout in 0..layouts().len(),
        width in mu_tui::MIN_COLUMNS..=200,
        height in mu_tui::MIN_ROWS..=60,
        picks in "[a-g]{0,2}",
    ) {
        let mut app = laptop_with(&layouts()[layout]);
        arrange_at(&mut app, width, height);
        keys(&mut app, &picks);
        draw_at(&mut app, width, height);
        let shown = overlay(&app).expect("the mode is on");
        for pane in &shown.panes {
            prop_assert!(within(pane.inner, pane.area), "{pane:?}");
            if let Some(mark) = &pane.mark {
                prop_assert!(within(mark.area, pane.inner), "{pane:?}");
            }
            for mark in &pane.titles {
                prop_assert!(within(mark.area, pane.area), "{pane:?}");
            }
        }
    }
}

/// The text of the last row of a screen of `width` columns and 24 rows.
fn last_row_at(app: &mut Client, width: u16) -> String {
    let buffer = draw_at(app, width, 24);
    text_at(&buffer, 24, 1..=width).trim_end().to_owned()
}

/// The last row with no pick, with the default keys.
const NO_PICK: &str = " ARRANGE default  mark pick · + add · w save as · ctrl+s save · esc cancel";

/// The layout of the file `bare.toml` of the scenarios.
const BARE: &[&str] = &["output", "editor below main"];

#[test]
fn the_row_with_no_pick() {
    let mut app = laptop();
    arrange(&mut app);
    assert_eq!(last_row(&mut app), NO_PICK);
}

#[test]
fn the_row_of_a_pick() {
    let mut app = laptop_with(sidebar_lines());
    arrange(&mut app);
    keys(&mut app, "c");
    assert_eq!(
        last_row(&mut app),
        " C notices  h/j/k/l move · , name · . shows · ; omits · - hide · esc drop"
    );
}

#[test]
fn the_row_of_a_second_block() {
    let mut app = laptop_with(sidebar_lines());
    arrange(&mut app);
    keys(&mut app, "db");
    assert_eq!(
        last_row(&mut app),
        " D editor → B main  h/j/k/l side · = stack · esc drop"
    );
}

#[test]
fn a_removed_movement_letter() {
    let mut app = laptop_keys(&[("h", "none")]);
    arrange(&mut app);
    keys(&mut app, "a");
    let row = last_row(&mut app);
    assert!(row.contains("left/j/k/l move"), "{row}");
}

#[test]
fn the_plus_key() {
    let mut app = laptop();
    arrange(&mut app);
    let row = last_row(&mut app);
    assert!(row.contains("+ add") && !row.contains("plus"), "{row}");
}

#[test]
fn a_part_bound_to_a_wheel_step() {
    let mut app = laptop_keys(&[("wheel-down", "arrange-save"), ("ctrl+s", "none")]);
    arrange(&mut app);
    let row = last_row(&mut app);
    assert!(row.contains("wheel-down save"), "{row}");
}

#[test]
fn a_slot_with_no_key() {
    let mut app = laptop_keys(&[("b", "none")]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    assert_eq!(at(&buffer, 1, 3).symbol(), "┌");
    let output = pane_cells(&app, &buffer, "main");
    assert!(!output.iter().any(|cell| is_block(cell) || reversed(cell)));
    let row = last_row(&mut app);
    assert!(row.contains("arrange-pick-2 no key"), "{row}");
    click_pane(&mut app, "main");
    let row = last_row(&mut app);
    assert!(
        row.starts_with(" main ") && row.contains("esc drop"),
        "{row}"
    );
}

#[test]
fn the_undo_part() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "a-");
    assert_eq!(
        last_row_at(&mut app, 100),
        " ARRANGE default  mark pick · + add · ctrl+z undo · w save as · ctrl+s save · esc cancel"
    );
    key(&mut app, KeyCode::Char('z'), Modifiers::CONTROL);
    let row = last_row_at(&mut app, 100);
    assert!(!row.contains("undo"), "{row}");
}

#[test]
fn the_list_of_blocks() {
    let mut app = laptop_with(BARE);
    arrange(&mut app);
    keys(&mut app, "+");
    assert_eq!(
        last_row(&mut app),
        " ADD  C tabs · D output · E editor · F statusline · esc cancel"
    );
}

#[test]
fn a_new_block() {
    let mut app = laptop_with(BARE);
    arrange(&mut app);
    keys(&mut app, "+f");
    assert_eq!(last_row(&mut app), " F statusline  mark onto · esc drop");
}

#[test]
fn a_block_of_the_list_with_no_key() {
    let mut app = laptop_set(Some(BARE), &[("c", "none")], &[]);
    arrange(&mut app);
    keys(&mut app, "+");
    let row = last_row(&mut app);
    assert!(row.contains(" tabs · D output"), "{row}");
}

#[test]
fn the_reason_of_a_refused_change() {
    let mut app = laptop_set(None, &[], &[]);
    arrange(&mut app);
    keys(&mut app, "cb=");
    let buffer = draw(&mut app);
    let row = text_at(&buffer, 24, 1..=80);
    let reason = row.trim();
    assert!(
        reason.contains("editor") && !reason.contains("ARRANGE"),
        "{row}"
    );
    let width = u16::try_from(reason.chars().count()).unwrap();
    for cell in cells(&buffer, 24..=24, 2..=width + 1) {
        assert_eq!(cell.fg, YELLOW, "{cell:?}");
    }
    key(&mut app, KeyCode::Escape, Modifiers::NONE);
    let after = last_row(&mut app);
    assert!(!after.contains(reason), "{after}");
}

#[test]
fn a_movement_letter_is_no_mark() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "h");
    let shown = overlay(&app).expect("the mode is on");
    assert!(
        shown
            .panes
            .iter()
            .all(|pane| pane.frame == Some(FrameKind::Light) || pane.frame.is_none())
    );
    let row = last_row(&mut app);
    assert!(row.starts_with(" ARRANGE"), "{row}");
}

/// Seven outputs in columns, and the editor.
const SEVEN: &[&str] = &[
    "output",
    "output as b right of main",
    "output as c right of b",
    "output as d right of c",
    "output as e right of d",
    "output as f right of e",
    "output as g right of f",
    "editor at bottom",
];

#[test]
fn the_mark_of_the_eighth_block() {
    let mut app = laptop_with(SEVEN);
    arrange(&mut app);
    keys(&mut app, "i");
    let buffer = draw(&mut app);
    let (_, y, _, _) = area_of(&app, "editor");
    let editor = text_at(&buffer, y + 1, 1..=80);
    assert!(editor.contains("┃I┃"), "{:#?}", rows_of(&buffer));
    let row = last_row(&mut app);
    assert!(row.starts_with(" I editor"), "{row}");
}

/// The color of the built-in part `arrange-row`.
const GRAY: Color = Color::Rgb(157, 165, 180);

/// The cells of `text` in the last row of an 80 by 24 screen.
fn row_cells<'a>(buffer: &'a Buffer, text: &str) -> Vec<&'a Cell> {
    let row = text_at(buffer, 24, 1..=80);
    let found = row
        .find(text)
        .unwrap_or_else(|| panic!("no {text} in {row}"));
    let start = u16::try_from(row[..found].chars().count()).unwrap();
    let end = start + u16::try_from(text.chars().count()).unwrap();
    cells(buffer, 24..=24, start + 1..=end)
}

#[test]
fn a_key_name_of_the_last_row() {
    let mut app = laptop_set(None, &[], &[]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    let colors = |text: &str| -> Vec<Color> {
        row_cells(&buffer, text)
            .iter()
            .map(|cell| cell.fg)
            .collect()
    };
    assert_eq!(colors("ctrl+s"), [YELLOW; 6]);
    assert_eq!(colors("save"), [GRAY; 4]);
}

#[test]
fn the_label_of_the_last_row() {
    let mut app = laptop_set(None, &[], &[]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    for cell in row_cells(&buffer, "ARRANGE") {
        assert!(
            cell.modifier.contains(Modifier::BOLD) && reversed(cell) && cell.fg == GRAY,
            "{cell:?}"
        );
    }
    keys(&mut app, "a");
    let buffer = draw(&mut app);
    let label = at(&buffer, 2, 24);
    assert!(
        label.symbol() == "A"
            && label.modifier.contains(Modifier::BOLD)
            && reversed(label)
            && label.fg == BLUE,
        "{label:?}"
    );
}

#[test]
fn a_narrow_screen_with_no_pick() {
    let mut app = laptop();
    arrange_at(&mut app, 40, 24);
    assert_eq!(
        last_row_at(&mut app, 40),
        " ARRANGE  ctrl+s save · esc cancel"
    );
}

#[test]
fn a_narrow_screen_with_a_pick() {
    let mut app = laptop();
    arrange_at(&mut app, 40, 24);
    keys(&mut app, "a");
    assert_eq!(
        last_row_at(&mut app, 40),
        " A tabs  h/j/k/l move · esc drop"
    );
}

#[test]
fn the_row_at_its_own_width() {
    let mut app = laptop();
    arrange_at(&mut app, 74, 24);
    assert_eq!(last_row_at(&mut app, 74), NO_PICK);
}

#[test]
fn one_column_under_the_width_of_the_row() {
    let mut app = laptop();
    arrange_at(&mut app, 73, 24);
    assert_eq!(
        last_row_at(&mut app, 73),
        " ARRANGE  mark pick · + add · w save as · ctrl+s save · esc cancel"
    );
}

#[test]
fn the_undo_part_goes_first() {
    let mut app = laptop();
    arrange_at(&mut app, 80, 24);
    keys(&mut app, "a-");
    assert_eq!(last_row_at(&mut app, 80), NO_PICK);
}

#[test]
fn a_pick_at_80_columns() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "b");
    let row = last_row(&mut app);
    let holds = [", name", ". shows", "; omits", "- hide"].map(|part| row.contains(part));
    let lacks = ["mark onto", "</> size"].map(|part| row.contains(part));
    assert_eq!((holds, lacks), ([true; 4], [false; 2]), "{row}");
}

#[test]
fn enter_does_not_save() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "a-");
    assert_eq!(key(&mut app, KeyCode::Enter, Modifiers::NONE), []);
    assert!(app.arranges());
    let row = last_row(&mut app);
    assert!(row.contains("press ctrl+s to save"), "{row}");
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]
    #[test]
    fn the_last_row_fits_each_width(
        width in mu_tui::MIN_COLUMNS..=200,
        tail in prop::collection::vec(prop::sample::select(vec!['a', 'm', 'z', '0', '9']), 0..mu_config::layout::NAME_MAX),
        // The keys give each form of the row: no pick, a pick, a second block, the list of
        // blocks, a new block, and the undo part.
        form in prop::sample::select(vec!["", "a", "c", "ac", "ca", "+", "+d", "+dc", "a-", "c-"]),
    ) {
        let name: String = std::iter::once('x').chain(tail).collect();
        let third = format!("output as {name} below main");
        let mut app = laptop_with(&["output", "editor below main", &third]);
        arrange_at(&mut app, width, 24);
        keys(&mut app, form);
        draw_at(&mut app, width, 24);
        let row = overlay(&app).expect("the mode is on").row;
        prop_assume!(row.reason.is_none());
        let kept = mu_tui::arrange_view::Row {
            parts: row.parts.iter().filter(|part| part.keep).cloned().collect(),
            ..row.clone()
        };
        prop_assume!(kept.width() <= width);
        prop_assert!(row.width() <= width, "{}", row.text());
        if let Some(last) = row.dropped.last() {
            prop_assert!(row.width_with(last) > width, "{} + {}", row.text(), last.text());
        }
        // The columns of each part are the columns of its text in the row.
        let text: Vec<char> = row.text().chars().collect();
        for part in &row.parts {
            let shown: String = text[usize::from(part.columns.start)..usize::from(part.columns.end)]
                .iter()
                .collect();
            prop_assert_eq!(shown, part.text());
        }
    }
}

/// Presses and releases the left button on the cell of `column` and `row`, both from 1.
fn click(app: &mut Client, column: u16, row: u16) -> Vec<Effect> {
    let left = MouseButton::Left;
    assert_eq!(
        mouse(app, MouseEventKind::Down(left), column - 1, row - 1),
        []
    );
    mouse(app, MouseEventKind::Up(left), column - 1, row - 1)
}

/// Moves the mouse onto the cell of `column` and `row`, both from 1, with no button down.
fn hover(app: &mut Client, column: u16, row: u16) {
    assert_eq!(mouse(app, MouseEventKind::Moved, column - 1, row - 1), []);
}

/// Clicks in the pane of `name`, on a cell below its title row that is a hit cell of no touch
/// point.
fn click_pane(app: &mut Client, name: &str) {
    draw(app);
    let shown = overlay(app).expect("the mode is on");
    let (x, y, width, height) = area_of(app, name);
    let cell = (y..y + height)
        .flat_map(|row| (x..x + width).map(move |column| (column, row)))
        .find(|(column, row)| matches!(shown.hit(*column, *row), Hit::Pane { .. }))
        .expect("a cell of the pane is off its points");
    assert_eq!(click(app, cell.0 + 1, cell.1 + 1), []);
}

/// The column and the row, both from 1, of the first cell of `text` in the pane of `name`.
fn find_in(app: &Client, buffer: &Buffer, name: &str, text: &str) -> Option<(u16, u16)> {
    let (x, y, width, height) = area_of(app, name);
    (y + 1..=y + height).find_map(|row| {
        let line = text_at(buffer, row, x + 1..=x + width);
        let before = line[..line.find(text)?].chars().count();
        Some((x + 1 + u16::try_from(before).unwrap(), row))
    })
}

/// Clicks the touch point `symbol` of the pane of `name`.
fn click_point(app: &mut Client, name: &str, symbol: &str) -> Vec<Effect> {
    let buffer = draw(app);
    let (column, row) = find_in(app, &buffer, name, symbol)
        .unwrap_or_else(|| panic!("no {symbol} in {name}: {:#?}", rows_of(&buffer)));
    click(app, column, row)
}

/// Clicks the first cell of `text` in the last row of an 80 by 24 screen.
fn click_row(app: &mut Client, text: &str) -> Vec<Effect> {
    let row = last_row(app);
    let found = row
        .find(text)
        .unwrap_or_else(|| panic!("no {text} in {row}"));
    let column = u16::try_from(row[..found].chars().count()).unwrap();
    click(app, column + 1, 24)
}

/// The characters of the touch points.
const POINTS: [&str; 5] = ["▲", "▼", "◀", "▶", "◆"];

/// The sidebar layout on a terminal with 24-bit colors, in arrange mode.
fn sidebar() -> Client {
    let mut app = laptop_set(Some(sidebar_lines()), &[], &[]);
    arrange(&mut app);
    app
}

/// The symbol of each cell of `cells`, as a column and a row, both from 1.
fn symbols<const N: usize>(buffer: &Buffer, cells: [(u16, u16); N]) -> [&str; N] {
    cells.map(|(column, row)| at(buffer, column, row).symbol())
}

#[test]
fn no_arrow_before_a_pick() {
    let mut app = sidebar();
    let buffer = draw(&mut app);
    let above = cells(&buffer, 1..=23, 1..=80);
    assert!(
        !above.iter().any(|cell| POINTS.contains(&cell.symbol())),
        "{:#?}",
        rows_of(&buffer)
    );
}

#[test]
fn the_arrows_of_a_pane_with_a_frame() {
    let mut app = sidebar();
    keys(&mut app, "c");
    let buffer = draw(&mut app);
    assert_eq!(
        symbols(&buffer, [(28, 4), (28, 19), (1, 11), (55, 11)]),
        ["▲", "▼", "◀", "▶"],
        "{:#?}",
        rows_of(&buffer)
    );
}

#[test]
fn the_arrows_of_a_pane_of_one_row() {
    let mut app = sidebar();
    keys(&mut app, "c");
    let buffer = draw(&mut app);
    assert_eq!(
        symbols(&buffer, [(2, 1), (5, 1), (76, 1), (79, 1)]),
        ["◀", "▲", "▼", "▶"],
        "{:#?}",
        rows_of(&buffer)
    );
}

#[test]
fn the_arrows_of_the_picked_pane() {
    let mut app = sidebar();
    keys(&mut app, "c");
    let buffer = draw(&mut app);
    assert_eq!(
        symbols(&buffer, [(57, 11), (68, 4), (68, 19), (80, 11)]),
        ["◀", "▲", "▼", "┃"],
        "{:#?}",
        rows_of(&buffer)
    );
}

#[test]
fn the_stack_points() {
    let mut app = sidebar();
    keys(&mut app, "c");
    let buffer = draw(&mut app);
    assert_eq!(symbols(&buffer, [(33, 13), (43, 1)]), ["◆", "◆"]);
    assert_eq!(find_in(&app, &buffer, "notices", "◆"), None);
}

/// The output `main`, and the output `side` of 10 columns right of it.
const NARROW_SIDE: &[&str] = &[
    "output",
    "output as side right of main, 10",
    "editor at bottom",
];

#[test]
fn a_pane_with_no_room_for_the_point() {
    let bound = [("ctrl+b", "arrange-pick-2"), ("b", "none")];
    let mut app = laptop_set(Some(NARROW_SIDE), &bound, &[]);
    arrange(&mut app);
    keys(&mut app, "a");
    let buffer = draw(&mut app);
    assert!(find_in(&app, &buffer, "side", "CTRL+B").is_some());
    assert_eq!(find_in(&app, &buffer, "side", "◆"), None);
    assert!(find_in(&app, &buffer, "side", "▶").is_some());
    // The cell of the point is past the last column, where a draw shows nothing. So the test
    // also reads the points of the pane.
    assert!(!has_stack_point(&app, "side"));
}

/// Whether the pane of `name` has a stack point in the overlay of arrange mode.
fn has_stack_point(app: &Client, name: &str) -> bool {
    let shown = overlay(app).expect("the mode is on");
    let pane = shown
        .panes
        .iter()
        .find(|pane| pane.blocks.contains(&block(name)))
        .unwrap_or_else(|| panic!("no pane of {name}"));
    pane.points
        .iter()
        .any(|point| point.kind == PointKind::Stack)
}

#[test]
fn the_mouse_on_an_arrow() {
    let mut app = sidebar();
    keys(&mut app, "a");
    hover(&mut app, 28, 19);
    let buffer = draw(&mut app);
    assert_eq!(symbols(&buffer, [(28, 19), (28, 4)]), ["▼", "▲"]);
    assert!(reversed(at(&buffer, 28, 19)) && !reversed(at(&buffer, 28, 4)));
    assert!(cells(&buffer, 15..=19, 2..=54).into_iter().all(reversed));
    assert!(!cells(&buffer, 9..=9, 1..=80).into_iter().any(reversed));
}

#[test]
fn the_mouse_moves_away() {
    let mut app = sidebar();
    keys(&mut app, "a");
    hover(&mut app, 28, 19);
    hover(&mut app, 10, 10);
    let buffer = draw(&mut app);
    assert!(at(&buffer, 28, 19).symbol() == "▼" && !reversed(at(&buffer, 28, 19)));
    assert!(!cells(&buffer, 17..=17, 1..=80).into_iter().any(reversed));
}

#[test]
fn the_mouse_on_an_arrow_of_the_picked_pane() {
    let mut app = sidebar();
    keys(&mut app, "c");
    hover(&mut app, 57, 11);
    let buffer = draw(&mut app);
    assert!(reversed(at(&buffer, 10, 10)) && !reversed(at(&buffer, 30, 10)));
    // The arrow under the mouse is outside the part where the block lands, so only
    // `arrange-touch-active` can reverse it. The arrow above it is not under the mouse.
    assert_eq!(symbols(&buffer, [(57, 11), (68, 4)]), ["◀", "▲"]);
    assert!(reversed(at(&buffer, 57, 11)) && !reversed(at(&buffer, 68, 4)));
}

#[test]
fn a_touch_point() {
    let mut app = laptop_set(None, &[], &[]);
    arrange(&mut app);
    keys(&mut app, "a");
    let buffer = draw(&mut app);
    let point = at(&buffer, 40, 3);
    assert!(
        point.symbol() == "▲"
            && point.modifier.contains(Modifier::BOLD)
            && !reversed(point)
            && point.fg == YELLOW,
        "{point:?}"
    );
}

#[test]
fn a_click_picks() {
    let mut app = sidebar();
    click_pane(&mut app, "notices");
    let buffer = draw(&mut app);
    assert!(last_row(&mut app).starts_with(" C notices"));
    assert_eq!(at(&buffer, 57, 4).symbol(), "┏");
}

#[test]
fn a_click_on_the_picked_pane() {
    let mut app = sidebar();
    click_pane(&mut app, "notices");
    click_pane(&mut app, "notices");
    assert!(app.arranges());
    assert!(last_row(&mut app).starts_with(" ARRANGE"));
}

#[test]
fn a_click_on_another_pane() {
    let mut app = sidebar();
    keys(&mut app, "c");
    click_pane(&mut app, "main");
    let buffer = draw(&mut app);
    assert!(last_row(&mut app).starts_with(" B main "));
    assert_eq!(at(&buffer, 57, 4).symbol(), "┌");
}

#[test]
fn a_click_on_a_name_of_a_stack() {
    let mut app = laptop_with(STACK);
    arrange(&mut app);
    let title = text_at(&draw(&mut app), 1, 1..=80);
    let column = u16::try_from(title.find("notices").unwrap()).unwrap();
    assert_eq!(click(&mut app, column + 1, 1), []);
    assert!(last_row(&mut app).starts_with(" B notices"));
}

#[test]
fn an_arrow_of_another_pane() {
    let mut app = sidebar();
    click_pane(&mut app, "tabs");
    assert_eq!(click_point(&mut app, "main", "▼"), []);
    let lines = app.layout().lines();
    assert!(
        lines.iter().any(|line| line == "tabs below main"),
        "{lines:?}"
    );
    assert!(last_row(&mut app).starts_with(" ARRANGE"));
}

#[test]
fn a_click_on_an_arrow_of_the_picked_pane() {
    let mut app = sidebar();
    click_pane(&mut app, "notices");
    assert_eq!(click_point(&mut app, "notices", "◀"), []);
    let lines = app.layout().lines();
    assert!(
        lines
            .iter()
            .any(|line| line.starts_with("output as notices left of main")),
        "{lines:?}"
    );
}

#[test]
fn a_stack_point() {
    let mut app = laptop_with(NOTICES_BELOW);
    arrange(&mut app);
    click_pane(&mut app, "notices");
    assert_eq!(click_point(&mut app, "main", "◆"), []);
    let lines = app.layout().lines();
    assert!(
        lines
            .iter()
            .any(|line| line == "output as notices with main"),
        "{lines:?}"
    );
}

#[test]
fn a_click_on_a_name_below_a_rule() {
    let mut app = laptop_with(&[
        "output",
        "output as low below main",
        "output as notices with low",
        "editor at bottom",
    ]);
    arrange(&mut app);
    let before = [area_of(&app, "main"), area_of(&app, "low")];
    let buffer = draw(&mut app);
    let (column, row) = find_in(&app, &buffer, "low", "notices").unwrap();
    assert_eq!(row, before[1].1 + 1, "{:#?}", rows_of(&buffer));
    assert_eq!(click(&mut app, column, row), []);
    assert!(last_row(&mut app).starts_with(" C notices"));
    assert_eq!([area_of(&app, "main"), area_of(&app, "low")], before);
}

#[test]
fn the_cell_beside_a_point() {
    let mut app = sidebar();
    keys(&mut app, "a");
    assert_eq!(click(&mut app, 29, 19), []);
    let lines = app.layout().lines();
    assert!(
        lines.iter().any(|line| line == "tabs below main"),
        "{lines:?}"
    );
}

#[test]
fn a_cell_beside_two_points() {
    let mut app = laptop_with(NARROW_SIDE);
    arrange(&mut app);
    keys(&mut app, "a");
    let buffer = draw(&mut app);
    let (stack, row) = find_in(&app, &buffer, "side", "◆").unwrap();
    assert_eq!(
        find_in(&app, &buffer, "side", "▶"),
        Some((stack + 2, row)),
        "{:#?}",
        rows_of(&buffer)
    );
    assert_eq!(click(&mut app, stack + 1, row), []);
    assert_eq!(app.layout().lines(), NARROW_SIDE);
    assert!(last_row(&mut app).starts_with(" B side"));
}

#[test]
fn a_stack_point_that_the_rules_refuse() {
    let mut app = laptop();
    arrange(&mut app);
    click_pane(&mut app, "editor");
    assert_eq!(click_point(&mut app, "main", "◆"), []);
    assert_eq!(app.layout().lines(), DEFAULT[..4]);
    assert_eq!(
        last_row(&mut app).trim(),
        "line 3, `editor`: only `output` blocks share a pane"
    );
}

/// The cell of each touch point of `shown`, with the first block of its pane and its kind, and
/// each of its hit cells.
fn point_cells(shown: &mu_tui::arrange_view::Overlay) -> Vec<(String, PointKind, u16, u16)> {
    shown
        .panes
        .iter()
        .flat_map(|pane| {
            pane.points.iter().flat_map(move |point| {
                let first = pane.blocks[0].to_string();
                point
                    .hit
                    .iter()
                    .map(move |column| (first.clone(), point.kind, *column, point.cell.1))
            })
        })
        .collect()
}

/// The keys that do what the point of `kind` in the pane with the mark `mark` does. A point of
/// the pane of the pick has no mark to press.
fn keys_of_point(kind: PointKind, mark: Option<&str>) -> String {
    use mu_config::layout::Side;
    let step = match kind {
        PointKind::Arrow(Side::Left) => "h",
        PointKind::Arrow(Side::Below) => "j",
        PointKind::Arrow(Side::Above) => "k",
        PointKind::Arrow(Side::Right) => "l",
        PointKind::Stack => "=",
    };
    format!("{}{step}", mark.unwrap_or_default().to_lowercase())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(8))]
    #[test]
    fn a_click_on_each_shown_point_acts_on_it(
        layout in 0..layouts().len(),
        width in 60..=120u16,
        height in 16..=36u16,
        pick in "[a-e]",
    ) {
        let lines = layouts()[layout].clone();
        let start = || {
            let mut app = laptop_with(&lines);
            arrange_at(&mut app, width, height);
            keys(&mut app, &pick);
            let buffer = draw_at(&mut app, width, height);
            (app, buffer)
        };
        let (app, buffer) = start();
        let shown = overlay(&app).expect("the mode is on");
        // The buffer shows each point of the overlay, and no other.
        let mut drawn = Vec::new();
        for row in 1..height {
            for column in 1..=width {
                if POINTS.contains(&at(&buffer, column, row).symbol()) {
                    drawn.push((column - 1, row - 1));
                }
            }
        }
        let mut points: Vec<(u16, u16)> = shown
            .panes
            .iter()
            .flat_map(|pane| pane.points.iter().map(|point| point.cell))
            .collect();
        points.sort_unstable_by_key(|(column, row)| (*row, *column));
        prop_assert_eq!(drawn, points);
        for (first, kind, column, row) in point_cells(&shown) {
            let pane = shown.panes.iter().find(|pane| pane.blocks[0].as_str() == first).unwrap();
            let picked = pane.state == mu_tui::arrange_view::PaneState::Picked;
            let mark = pane.mark.as_ref().map(|mark| mark.text.as_str());
            prop_assume!(picked || mark.is_some_and(|mark| mark.chars().count() == 1));
            let (mut clicked, _) = start();
            let left = MouseButton::Left;
            mouse(&mut clicked, MouseEventKind::Down(left), column, row);
            mouse(&mut clicked, MouseEventKind::Up(left), column, row);
            let (mut typed, _) = start();
            keys(&mut typed, &keys_of_point(kind, mark.filter(|_| !picked)));
            prop_assert_eq!(
                clicked.layout().lines(),
                typed.layout().lines(),
                "{:?} at {} {}",
                kind,
                column,
                row
            );
            let rows = [&mut clicked, &mut typed].map(|app| {
                let buffer = draw_at(app, width, height);
                text_at(&buffer, height, 1..=width)
            });
            prop_assert_eq!(&rows[0], &rows[1]);
        }
    }
}

#[test]
fn a_click_on_save() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "a-");
    let effects = click_row(&mut app, "ctrl+s");
    assert!(
        matches!(effects.as_slice(), [Effect::SaveLayout { .. }]),
        "{effects:?}"
    );
    assert!(!app.arranges());
}

#[test]
fn a_click_on_cancel() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "a-");
    assert_eq!(click_row(&mut app, "esc"), []);
    assert!(!app.arranges());
    assert_eq!(app.layout().lines(), DEFAULT[..4]);
}

#[test]
fn a_click_on_undo() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "a-");
    let row = last_row_at(&mut app, 100);
    let found = row.find("undo").expect("the undo part");
    let column = u16::try_from(row[..found].chars().count()).unwrap();
    assert_eq!(click(&mut app, column + 1, 24), []);
    assert!(app.arranges());
    assert_eq!(app.layout().lines(), DEFAULT[..4]);
}

#[test]
fn add_with_the_mouse_alone() {
    let mut app = laptop_with(BARE);
    arrange(&mut app);
    assert_eq!(click_row(&mut app, "add"), []);
    assert_eq!(click_row(&mut app, "statusline"), []);
    assert_eq!(click_point(&mut app, "editor", "▼"), []);
    let lines = app.layout().lines();
    assert!(
        lines.iter().any(|line| line == "statusline below editor"),
        "{lines:?}"
    );
}

#[test]
fn a_click_on_one_key_of_a_part() {
    let mut app = sidebar();
    keys(&mut app, "c");
    // The part `size` does not fit 80 columns.
    let row = rows_sized(&mut app, 90)[23].clone();
    let column = row.chars().position(|symbol| symbol == '<').expect("a key");
    let column = u16::try_from(column).expect("a column");
    assert_eq!(click(&mut app, column + 1, 24), []);
    let lines = app.layout().lines();
    assert!(
        lines
            .iter()
            .any(|line| line == "output as notices right of main, 25%"),
        "{lines:?}"
    );
    assert!(last_row(&mut app).starts_with(" C notices"));
}

#[test]
fn a_click_on_a_word_with_no_entry() {
    let mut app = laptop();
    arrange(&mut app);
    assert_eq!(click_row(&mut app, "pick"), []);
    assert!(app.arranges());
    assert!(last_row(&mut app).starts_with(" ARRANGE"));
    assert_eq!(app.layout().lines(), DEFAULT[..4]);
}

/// The screen of 80 columns and 24 rows as text, one line for each row.
fn look(app: &mut Client) -> String {
    rows(app).join("\n")
}

#[test]
fn the_look_of_arrange_mode() {
    let mut app = laptop();
    arrange(&mut app);
    insta::assert_snapshot!(look(&mut app));
}

#[test]
fn the_look_of_a_pick() {
    let mut app = laptop_with(sidebar_lines());
    arrange(&mut app);
    keys(&mut app, "c");
    insta::assert_snapshot!(look(&mut app));
}

#[test]
fn the_look_of_a_second_block() {
    let mut app = laptop_with(sidebar_lines());
    arrange(&mut app);
    keys(&mut app, "db");
    insta::assert_snapshot!(look(&mut app));
}

#[test]
fn the_look_of_the_list_of_blocks() {
    let mut app = laptop_with(BARE);
    arrange(&mut app);
    keys(&mut app, "+");
    insta::assert_snapshot!(look(&mut app));
}

#[test]
fn the_look_of_a_stack_in_arrange_mode() {
    let mut app = laptop_with(STACK);
    arrange(&mut app);
    insta::assert_snapshot!(look(&mut app));
}

/// The column of the divider left of `notices`, from 0.
fn divider(app: &Client) -> u16 {
    area_of(app, "notices").0 - 1
}

/// Presses the left button on the divider of the sidebar layout, and drags it to `column`, from
/// 0, with the button down.
fn drag_divider(app: &mut Client, column: u16) {
    let left = MouseButton::Left;
    let from = divider(app);
    assert_eq!(mouse(app, MouseEventKind::Down(left), from, 9), []);
    assert_eq!(mouse(app, MouseEventKind::Drag(left), column, 9), []);
}

/// The sidebar layout in arrange mode, after a drag of its divider from column 55 to column 39,
/// both from 0, and the release.
fn resized_in_the_mode() -> Client {
    let mut app = laptop_with(sidebar_lines());
    arrange(&mut app);
    assert_eq!(divider(&app), 55);
    drag_divider(&mut app, 39);
    let release = mouse(&mut app, MouseEventKind::Up(MouseButton::Left), 39, 9);
    assert_eq!(release, []);
    app
}

/// The lines of the plan of the one save of `effects`.
fn saved_plan(effects: &[Effect]) -> &[String] {
    match effects {
        [Effect::SaveLayout { plan, .. }] => &plan.place,
        _ => panic!("not one save: {effects:?}"),
    }
}

#[test]
fn a_drag_of_a_divider_in_the_mode() {
    let app = resized_in_the_mode();
    assert_eq!(divider(&app), 39);
    assert!(app.arranges());
}

#[test]
fn ctrl_s_saves_the_new_size() {
    let mut app = resized_in_the_mode();
    let effects = key(&mut app, KeyCode::Char('s'), Modifiers::CONTROL);
    let plan = saved_plan(&effects);
    assert!(
        plan.iter()
            .any(|line| line == "output as notices right of main, 50%"),
        "{plan:?}"
    );
}

#[test]
fn undo_takes_the_drag_back() {
    let mut app = resized_in_the_mode();
    key(&mut app, KeyCode::Char('z'), Modifiers::CONTROL);
    assert_eq!(divider(&app), 55);
    let before = app.layout().lines();
    key(&mut app, KeyCode::Char('z'), Modifiers::CONTROL);
    assert_eq!(app.layout().lines(), before);
}

#[test]
fn esc_restores_the_size() {
    let mut app = resized_in_the_mode();
    assert_eq!(key(&mut app, KeyCode::Escape, Modifiers::NONE), []);
    assert!(!app.arranges());
    assert_eq!(divider(&app), 55);
}

#[test]
fn the_rule_under_the_mouse_in_the_mode() {
    let mut app = sidebar();
    hover(&mut app, 56, 10);
    let buffer = draw(&mut app);
    for cell in cells(&buffer, 3..=19, 56..=56) {
        assert!(
            cell.modifier.contains(Modifier::BOLD) && cell.fg == BLUE,
            "{cell:?}"
        );
    }
}

#[test]
fn ctrl_s_during_a_drag() {
    let mut app = laptop_with(sidebar_lines());
    arrange(&mut app);
    drag_divider(&mut app, 39);
    let effects = key(&mut app, KeyCode::Char('s'), Modifiers::CONTROL);
    assert_eq!(saved_plan(&effects).len(), 5);
    assert!(!app.arranges());
    let left = MouseButton::Left;
    assert_eq!(mouse(&mut app, MouseEventKind::Drag(left), 29, 9), []);
    assert_eq!(mouse(&mut app, MouseEventKind::Up(left), 29, 9), []);
    assert_eq!(divider(&app), 39);
}

#[test]
fn esc_during_a_drag() {
    let mut app = laptop_with(sidebar_lines());
    arrange(&mut app);
    drag_divider(&mut app, 39);
    assert_eq!(key(&mut app, KeyCode::Escape, Modifiers::NONE), []);
    assert!(!app.arranges());
    assert_eq!(divider(&app), 55);
    let left = MouseButton::Left;
    assert_eq!(mouse(&mut app, MouseEventKind::Drag(left), 29, 9), []);
    assert_eq!(mouse(&mut app, MouseEventKind::Up(left), 29, 9), []);
    assert_eq!(divider(&app), 55);
}

/// The sidebar layout after a drag of its divider to column 50, from 0, and Alt+L with the
/// button down, and what Alt+L asked for.
fn started_during_a_drag() -> (Client, Vec<Effect>) {
    let mut app = laptop_with(sidebar_lines());
    drag_divider(&mut app, 50);
    let effects = key(&mut app, KeyCode::Char('l'), Modifiers::ALT);
    draw(&mut app);
    (app, effects)
}

#[test]
fn the_mode_starts_during_a_drag() {
    let (app, effects) = started_during_a_drag();
    assert!(app.arranges());
    assert_eq!(divider(&app), 50);
    let plan = saved_plan(&effects);
    let size = plan
        .iter()
        .find_map(|line| line.strip_prefix("output as notices right of main, "))
        .and_then(|size| size.strip_suffix('%'))
        .and_then(|size| size.parse::<u16>().ok());
    assert!(size.is_some_and(|size| size > 30), "{plan:?}");
}

#[test]
fn the_old_layout_does_not_come_back() {
    let (mut app, _) = started_during_a_drag();
    keys(&mut app, "a-");
    assert_eq!(
        mouse(&mut app, MouseEventKind::Up(MouseButton::Left), 50, 9),
        []
    );
    key(&mut app, KeyCode::Char('s'), Modifiers::CONTROL);
    key(&mut app, KeyCode::Char('n'), Modifiers::CONTROL);
    draw(&mut app);
    let lines = app.layout().lines();
    assert!(
        !lines.iter().any(|line| line.starts_with("tabs")),
        "{lines:?}"
    );
    assert_eq!(divider(&app), 50);
}

#[test]
fn a_late_release_saves_nothing() {
    let (mut app, _) = started_during_a_drag();
    // The server answers the save of the drag. A client sends one save at a time.
    update(&mut app, Msg::LayoutSaved(Ok(None)));
    let left = MouseButton::Left;
    // The button is still down. A report in the mode does not go on with the drag that the
    // start of the mode ended.
    assert_eq!(mouse(&mut app, MouseEventKind::Drag(left), 30, 9), []);
    assert_eq!(divider(&app), 50);
    keys(&mut app, "a-");
    let effects = key(&mut app, KeyCode::Char('s'), Modifiers::CONTROL);
    assert_eq!(saved_plan(&effects).len(), 4);
    assert_eq!(mouse(&mut app, MouseEventKind::Drag(left), 51, 9), []);
    assert_eq!(mouse(&mut app, MouseEventKind::Up(left), 51, 9), []);
    let lines = app.layout().lines();
    assert!(
        !lines.iter().any(|line| line.starts_with("tabs")),
        "{lines:?}"
    );
}

#[test]
fn esc_after_such_a_start() {
    let (mut app, _) = started_during_a_drag();
    assert_eq!(key(&mut app, KeyCode::Escape, Modifiers::NONE), []);
    assert!(!app.arranges());
    assert_eq!(divider(&app), 50);
}

#[test]
fn the_picked_block_behind_the_front_of_a_stack() {
    // The badge and the picked mark are both reversed in the built-in theme, so a layer makes the
    // picked mark alone italic.
    let theme = [("arrange-picked.italic", "true")];
    let mut app = laptop_set(Some(STACK), &[], &theme);
    arrange(&mut app);
    keys(&mut app, "b");
    let buffer = draw(&mut app);
    let title = text_at(&buffer, 1, 1..=80);
    let column = |text: &str| {
        let found = title
            .find(text)
            .unwrap_or_else(|| panic!("no {text}: {title}"));
        u16::try_from(title[..found].chars().count()).unwrap() + 1
    };
    let italic = |cell: &Cell| cell.modifier.contains(Modifier::ITALIC);
    // `notices` is picked, and `main` is in front. So the mark B of the title row has the
    // style of the picked block, and the mark A and the large mark of `main` do not.
    assert!(italic(at(&buffer, column("B notices"), 1)), "{title}");
    assert!(!italic(at(&buffer, column("A [main]"), 1)), "{title}");
    let large: Vec<&Cell> = pane_cells(&app, &buffer, "main")
        .into_iter()
        .filter(|cell| is_block(cell))
        .collect();
    assert!(!large.is_empty() && !large.into_iter().any(italic));
}

#[test]
fn a_drag_from_a_touch_point() {
    let mut app = laptop_with(NOTICES_BELOW);
    arrange(&mut app);
    // With `main` picked, the pane of `notices` shows its stack point.
    keys(&mut app, "a");
    let buffer = draw(&mut app);
    let (column, row) = find_in(&app, &buffer, "notices", "◆").expect("the stack point");
    let (x, y, width, height) = area_of(&app, "main");
    let to = (x + width - 1, y + height / 2);
    let left = MouseButton::Left;
    mouse(&mut app, MouseEventKind::Down(left), column - 1, row - 1);
    mouse(&mut app, MouseEventKind::Drag(left), to.0, to.1);
    draw(&mut app);
    mouse(&mut app, MouseEventKind::Up(left), to.0, to.1);
    assert_eq!(app.layout().lines()[2], "output as notices right of main");
}

#[test]
fn a_drag_from_a_name_of_a_title_row() {
    let mut app = laptop_with(STACK);
    arrange(&mut app);
    let buffer = draw(&mut app);
    let title = text_at(&buffer, 1, 1..=80);
    let found = title.find("notices").expect("the name of the block");
    let column = u16::try_from(title[..found].chars().count()).unwrap();
    // The title row is the first row, so no rule is above it and the press takes no border.
    let (x, y, width, _) = area_of(&app, "editor");
    let to = (x + width - 1, y);
    let left = MouseButton::Left;
    mouse(&mut app, MouseEventKind::Down(left), column, 0);
    mouse(&mut app, MouseEventKind::Drag(left), to.0, to.1);
    draw(&mut app);
    mouse(&mut app, MouseEventKind::Up(left), to.0, to.1);
    assert_eq!(
        app.layout().lines(),
        [
            "output",
            "editor below main",
            "output as notices right of editor"
        ]
    );
}

#[test]
fn a_press_on_a_point_and_a_release_in_its_pane() {
    let mut app = sidebar();
    keys(&mut app, "a");
    let buffer = draw(&mut app);
    let (column, row) = find_in(&app, &buffer, "main", "◆").expect("the stack point");
    let shown = overlay(&app).expect("the mode is on");
    let (x, y, width, height) = area_of(&app, "main");
    let plain = (y..y + height)
        .flat_map(|row| (x..x + width).map(move |column| (column, row)))
        .find(|(column, row)| matches!(shown.hit(*column, *row), Hit::Pane { .. }))
        .expect("a cell of the pane is off its points");
    let left = MouseButton::Left;
    mouse(&mut app, MouseEventKind::Down(left), column - 1, row - 1);
    mouse(&mut app, MouseEventKind::Up(left), plain.0, plain.1);
    // The release is a click on the pane, so it picks `main` in place of the tabs, and the
    // layout stays.
    assert_eq!(app.layout().lines(), support::sidebar_place());
    let row = last_row(&mut app);
    assert!(row.starts_with(" B main "), "{row}");
}

#[test]
fn the_badge_in_front_of_the_picked_block_of_a_stack() {
    let mut app = laptop_with(&[
        "output",
        "output as side right of main, 11",
        "output as notices with side",
        "editor at bottom",
    ]);
    arrange(&mut app);
    // `notices` is picked, and `side` is in front of its pane. The heavy bars are the ones
    // of the mark of the picked block, so the badge of `side` has none.
    keys(&mut app, "c");
    let row = last_row(&mut app);
    assert!(row.starts_with(" C notices "), "{row}");
    let buffer = draw(&mut app);
    assert!(find_in(&app, &buffer, "side", " B ").is_some());
    assert_eq!(find_in(&app, &buffer, "side", "┃B┃"), None);
}

/// The first cell of the pane of `name` whose hit `wanted` accepts.
fn cell_where(app: &Client, name: &str, wanted: impl Fn(&Hit) -> bool) -> (u16, u16) {
    let shown = overlay(app).expect("the mode is on");
    let (x, y, width, height) = area_of(app, name);
    (y..y + height)
        .flat_map(|row| (x..x + width).map(move |column| (column, row)))
        .find(|(column, row)| wanted(&shown.hit(*column, *row)))
        .expect("the pane has such a cell")
}

/// Whether the hit is a cell of a title row off each name.
const fn off_a_name(hit: &Hit) -> bool {
    matches!(hit, Hit::Title { block: None, .. })
}

#[test]
fn a_press_in_a_pane_and_a_release_on_its_title_row() {
    let mut app = sidebar();
    let body = cell_where(&app, "main", |hit| matches!(hit, Hit::Pane { .. }));
    let title = cell_where(&app, "main", off_a_name);
    let left = MouseButton::Left;
    mouse(&mut app, MouseEventKind::Down(left), body.0, body.1);
    mouse(&mut app, MouseEventKind::Up(left), title.0, title.1);
    let row = last_row(&mut app);
    assert!(row.starts_with(" B main "), "{row}");
}

#[test]
fn a_press_on_a_point_and_a_release_on_the_title_row() {
    let mut app = sidebar();
    keys(&mut app, "a");
    let buffer = draw(&mut app);
    let (column, row) = find_in(&app, &buffer, "main", "◆").expect("the stack point");
    let title = cell_where(&app, "main", off_a_name);
    let left = MouseButton::Left;
    mouse(&mut app, MouseEventKind::Down(left), column - 1, row - 1);
    mouse(&mut app, MouseEventKind::Up(left), title.0, title.1);
    assert_eq!(app.layout().lines(), support::sidebar_place());
    let row = last_row(&mut app);
    assert!(row.starts_with(" B main "), "{row}");
}

#[test]
fn the_badge_in_front_of_the_second_block_of_a_stack() {
    let mut app = laptop_with(&[
        "output",
        "output as side right of main, 11",
        "output as notices with side",
        "editor at bottom",
    ]);
    arrange(&mut app);
    // `main` is picked and `notices` is the second block. `side` is in front of the pane of
    // `notices`, and the double bars are the ones of the mark of the second block.
    keys(&mut app, "ac");
    let row = last_row(&mut app);
    assert!(row.starts_with(" A main → C notices "), "{row}");
    let buffer = draw(&mut app);
    assert!(find_in(&app, &buffer, "side", " B ").is_some());
    assert_eq!(find_in(&app, &buffer, "side", "║B║"), None);
}

#[test]
fn a_key_during_a_drag_of_a_border_in_the_mode() {
    let mut app = laptop_with(sidebar_lines());
    arrange(&mut app);
    drag_divider(&mut app, 39);
    // The step of the mode ends the drag, so the next report of the mouse moves nothing.
    keys(&mut app, "a-");
    let hidden = app.layout().lines();
    assert!(
        !hidden.contains(&"tabs above main".to_owned()),
        "{hidden:?}"
    );
    let left = MouseButton::Left;
    assert_eq!(mouse(&mut app, MouseEventKind::Drag(left), 30, 9), []);
    assert_eq!(mouse(&mut app, MouseEventKind::Up(left), 30, 9), []);
    assert_eq!(app.layout().lines(), hidden);
    // The undo list holds the hide, then the drag.
    key(&mut app, KeyCode::Char('z'), Modifiers::CONTROL);
    let lines = app.layout().lines();
    assert!(lines.contains(&"tabs above main".to_owned()), "{lines:?}");
    assert_eq!(divider(&app), 39);
    key(&mut app, KeyCode::Char('z'), Modifiers::CONTROL);
    assert_eq!(divider(&app), 55);
}

#[test]
fn a_size_key_at_the_limit_is_no_step_of_the_undo_list() {
    let mut app = laptop_with(sidebar_lines());
    arrange(&mut app);
    keys(&mut app, "c");
    keys(&mut app, &">".repeat(30));
    let largest = app.layout().lines();
    keys(&mut app, ">");
    assert_eq!(app.layout().lines(), largest);
    key(&mut app, KeyCode::Char('z'), Modifiers::CONTROL);
    assert_ne!(app.layout().lines(), largest);
}

#[test]
fn no_part_of_the_second_mark_with_no_pick_key() {
    let letters: Vec<String> = ('a'..='z')
        .filter(|letter| !"hjkl".contains(*letter))
        .map(String::from)
        .collect();
    let bound: Vec<(&str, &str)> = letters.iter().map(|key| (key.as_str(), "none")).collect();
    let mut app = laptop_set(None, &bound, &[]);
    arrange(&mut app);
    click_pane(&mut app, "main");
    let row = last_row_at(&mut app, 100);
    assert!(row.contains("move") && !row.contains("onto"), "{row}");
}

#[test]
fn a_click_on_a_pane_while_the_list_of_blocks_shows() {
    let mut app = laptop_with(BARE);
    arrange(&mut app);
    keys(&mut app, "+");
    assert!(last_row(&mut app).starts_with(" ADD "));
    click_pane(&mut app, "main");
    assert_eq!(last_row(&mut app).trim(), "main is no block of the list");
    // The list is closed, so the next mark picks a block of the screen.
    keys(&mut app, "a");
    let row = last_row(&mut app);
    assert!(row.starts_with(" A main "), "{row}");
}

/// Two outputs and the editor, the layout of the scenarios of a name.
const NAMED: &[&str] = &[
    "output",
    "editor below main",
    "output as main-2 right of main",
];

/// The layout `NAMED` in arrange mode, with `main-2` picked.
fn picked_main_2(bound: &[(&str, &str)]) -> Client {
    let mut app = laptop_set(Some(NAMED), bound, &[]);
    arrange(&mut app);
    click_pane(&mut app, "main-2");
    app
}

fn enter(app: &mut Client) -> Vec<Effect> {
    key(app, KeyCode::Enter, Modifiers::NONE)
}

fn save_key(app: &mut Client) -> Vec<Effect> {
    key(app, KeyCode::Char('s'), Modifiers::CONTROL)
}

fn shows_text(app: &mut Client, text: &str) -> bool {
    rows(app).iter().any(|row| row.contains(text))
}

#[test]
fn name_a_pane() {
    let mut app = picked_main_2(&[]);
    keys(&mut app, ",channels");
    assert_eq!(enter(&mut app), []);
    assert!(shows_text(&mut app, "[channels]"), "{:#?}", rows(&mut app));
    let row = last_row(&mut app);
    assert!(app.arranges() && row.contains(" channels  "), "{row}");
}

#[test]
fn undo_takes_the_name_back() {
    let mut app = picked_main_2(&[]);
    keys(&mut app, ",channels");
    enter(&mut app);
    key(&mut app, KeyCode::Char('z'), Modifiers::CONTROL);
    assert!(shows_text(&mut app, "[main-2]"), "{:#?}", rows(&mut app));
}

#[test]
fn a_taken_name_keeps_the_line() {
    let mut app = picked_main_2(&[]);
    keys(&mut app, ",main");
    enter(&mut app);
    let row = last_row(&mut app);
    assert!(
        row.starts_with(" NAME main-2  main  ") && row.contains("another block"),
        "{row}"
    );
}

#[test]
fn letters_are_text_in_the_name_line() {
    let mut app = picked_main_2(&[]);
    keys(&mut app, ",ab-w");
    assert_eq!(last_row(&mut app).trim_end(), " NAME main-2  ab-w");
    assert_eq!(app.layout().lines(), NAMED);
}

#[test]
fn esc_closes_the_line() {
    let mut app = picked_main_2(&[]);
    keys(&mut app, ",x");
    key(&mut app, KeyCode::Escape, Modifiers::NONE);
    let row = last_row(&mut app);
    assert!(app.arranges() && !row.contains("NAME"), "{row}");
    assert_eq!(app.layout().lines(), NAMED);
}

#[test]
fn save_from_the_line() {
    let mut app = picked_main_2(&[]);
    keys(&mut app, ",channels");
    let effects = save_key(&mut app);
    assert!(!app.arranges());
    let lines = saved_plan(&effects);
    assert!(
        lines.iter().any(|line| line.contains("as channels ")),
        "{lines:?}"
    );
}

#[test]
fn a_refused_text_with_the_save_key() {
    let mut app = picked_main_2(&[]);
    keys(&mut app, ",with");
    assert_eq!(save_key(&mut app), []);
    let row = last_row(&mut app);
    assert!(
        app.arranges() && row.starts_with(" NAME main-2  with"),
        "{row}"
    );
}

#[test]
fn a_bound_letter_is_text() {
    let mut app = picked_main_2(&[("s", "arrange-save"), ("q", "arrange-cancel")]);
    keys(&mut app, ",sq");
    assert!(app.arranges());
    assert_eq!(last_row(&mut app).trim_end(), " NAME main-2  sq");
}

#[test]
fn enter_bound_to_save() {
    let mut app = picked_main_2(&[("enter", "arrange-save")]);
    keys(&mut app, ",side");
    let effects = enter(&mut app);
    assert!(!app.arranges());
    let lines = saved_plan(&effects);
    assert!(
        lines.iter().any(|line| line.contains("as side ")),
        "{lines:?}"
    );
}

#[test]
fn add_and_name() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "+");
    let row = last_row(&mut app);
    let mark = row
        .split(" · ")
        .find_map(|part| part.trim().strip_suffix(" output"))
        .and_then(|part| part.chars().last())
        .unwrap_or_else(|| panic!("no output in {row}"));
    keys(&mut app, &format!("{}bl", mark.to_ascii_lowercase()));
    let row = last_row(&mut app);
    assert!(row.contains(" main-2  "), "{row}");
}

#[test]
fn name_before_the_place() {
    let mut app = laptop_with(BARE);
    arrange(&mut app);
    keys(&mut app, "+d,");
    let row = last_row(&mut app);
    assert!(row.contains("place") && !row.contains("NAME"), "{row}");
}

#[test]
fn the_built_in_layout() {
    let mut app = laptop();
    arrange(&mut app);
    let row = last_row(&mut app);
    assert!(row.starts_with(" ARRANGE default"), "{row}");
}

#[test]
fn a_long_name_on_a_narrow_screen() {
    let mut app = laptop();
    app.apply_config(GetClientConfigResponse {
        revision: "long".to_owned(),
        echo: "dim".to_owned(),
        layout_name: "n".repeat(64),
        layout: support::plan(NAMED).into(),
        ..GetClientConfigResponse::default()
    });
    arrange_at(&mut app, 40, 24);
    let row = last_row_at(&mut app, 40);
    assert!(row.contains("ctrl+s") && row.contains("esc"), "{row}");
}

/// Opens the line of `w`, and answers the question for the names with `names`.
fn save_as_line(app: &mut Client, names: &[&str]) {
    let asked = key(app, KeyCode::Char('w'), Modifiers::NONE);
    assert_eq!(asked, [Effect::LearnLayouts]);
    let names = names.iter().map(|&name| name.to_owned()).collect();
    assert_eq!(update(app, Msg::LayoutNames(Ok(names))), []);
}

#[test]
fn a_taken_layout_name_keeps_the_line() {
    let mut app = laptop();
    arrange(&mut app);
    save_as_line(&mut app, &["evening"]);
    keys(&mut app, "evening");
    assert_eq!(enter(&mut app), []);
    let row = last_row(&mut app);
    assert!(app.arranges() && row.contains("exists"), "{row}");
}

#[test]
fn the_name_on_the_screen_is_not_taken() {
    let mut app = laptop_with(NAMED);
    app.apply_config(mine_config(NAMED));
    arrange(&mut app);
    save_as_line(&mut app, &["mine"]);
    keys(&mut app, "mine");
    let effects = enter(&mut app);
    assert!(!app.arranges(), "{effects:?}");
    assert_eq!(saved_plan(&effects).len(), 3);
}

#[test]
fn a_long_text_leaves_room_for_the_reason() {
    let mut app = picked_main_2(&[]);
    keys(&mut app, &format!(",{}", "a".repeat(70)));
    assert_eq!(enter(&mut app), []);
    let row = last_row(&mut app);
    assert!(row.contains("at most 64"), "{row}");
}

#[test]
fn a_long_name_leaves_the_text_line_its_text() {
    let name = "a".repeat(40);
    let second = format!("output as {name} right of main");
    let mut app = laptop_set(Some(&["output", "editor below main", &second]), &[], &[]);
    arrange_at(&mut app, 40, 24);
    click_pane(&mut app, &name);
    keys(&mut app, ",xy");
    let row = last_row_at(&mut app, 40);
    assert!(row.contains("xy"), "{row}");
}

#[test]
fn the_lines_stay() {
    let mut app = laptop_with(NAMED);
    update(
        &mut app,
        game_line("alpha/aria", "[Public] Bob: hi", &["main-2"]),
    );
    arrange(&mut app);
    click_pane(&mut app, "main-2");
    keys(&mut app, ",channels");
    enter(&mut app);
    // The mode draws the marks over the lines, so the save ends it first.
    save_key(&mut app);
    assert!(
        shows_text(&mut app, "[Public] Bob: hi"),
        "{:#?}",
        rows(&mut app)
    );
}

#[test]
fn esc_in_the_mode() {
    let mut app = laptop_with(NAMED);
    update(
        &mut app,
        game_line("alpha/aria", "[Public] Bob: hi", &["main-2"]),
    );
    arrange(&mut app);
    click_pane(&mut app, "main-2");
    keys(&mut app, ",channels");
    enter(&mut app);
    key(&mut app, KeyCode::Escape, Modifiers::NONE);
    key(&mut app, KeyCode::Escape, Modifiers::NONE);
    assert!(!app.arranges());
    assert_eq!(app.layout().lines(), NAMED);
    assert!(
        shows_text(&mut app, "[Public] Bob: hi"),
        "{:#?}",
        rows(&mut app)
    );
}

#[test]
fn the_text_stays() {
    let lines = [
        "output",
        "editor below main",
        "editor as scratch below editor",
    ];
    let mut app = laptop_with(&lines);
    let run = |app: &mut Client, entry: &str, arg: Option<&str>| {
        update(
            app,
            Msg::Run {
                entry: mu_tui::EntryId::named(entry).expect("an entry"),
                arg: arg.map(str::to_owned),
            },
        );
    };
    run(&mut app, "editor-next", None);
    for typed in "draft".chars() {
        key(&mut app, KeyCode::Char(typed), Modifiers::NONE);
    }
    run(&mut app, "block-rename", Some("scratch notes"));
    key(&mut app, KeyCode::Char('!'), Modifiers::NONE);
    let notes = mu_config::layout::BlockName::new("notes").expect("a name");
    let text = app.editor(&notes).map(mu_tui::EditorState::text);
    assert_eq!(text.as_deref(), Some("draft!"));
}

/// The `omit` of the output `block` of the layout on the screen.
fn omit_of(app: &Client, block: &str) -> Vec<String> {
    app.layout().table(&support::block(block)).omit.to_texts()
}

#[test]
fn the_omit_line_leaves_pages_out_of_main() {
    let mut app = laptop();
    arrange(&mut app);
    click_pane(&mut app, "main");
    keys(&mut app, ";");
    let row = last_row(&mut app);
    assert!(row.starts_with(" OMIT main "), "{row}");
    keys(&mut app, "pages");
    enter(&mut app);
    let effects = save_key(&mut app);
    let [Effect::SaveLayout { plan, .. }] = effects.as_slice() else {
        panic!("not one save: {effects:?}");
    };
    let omit = plan.outputs.get("main").map(|table| table.omit.clone());
    assert_eq!(omit, Some(vec!["pages".to_owned()]), "{plan:?}");
}

#[test]
fn an_empty_omit_line_leaves_out_nothing() {
    let lines = [
        "output",
        "editor below main",
        "output as side right of main",
        "[outputs.side]",
        r#"omit = ["pages"]"#,
    ];
    let mut app = laptop_with(&lines);
    arrange(&mut app);
    click_pane(&mut app, "side");
    keys(&mut app, ";");
    let row = last_row(&mut app);
    assert!(row.starts_with(" OMIT side  pages  "), "{row}");
    for _ in "pages".chars() {
        key(&mut app, KeyCode::Backspace, Modifiers::NONE);
    }
    enter(&mut app);
    assert!(
        app.layout().tables_text().is_empty(),
        "{:?}",
        app.layout().tables_text()
    );
}

#[test]
fn an_undo_takes_the_omit_back() {
    let mut app = laptop();
    arrange(&mut app);
    click_pane(&mut app, "main");
    keys(&mut app, ";pages");
    enter(&mut app);
    assert_eq!(omit_of(&app, "main"), ["pages"]);
    key(&mut app, KeyCode::Char('z'), Modifiers::CONTROL);
    assert_eq!(omit_of(&app, "main"), Vec::<String>::new());
}

/// Types `text` on the omit line of `main` of the built-in layout `default`, and gives the last
/// row after Enter. Checks that the line stays open and that the layout does not change.
fn refused_omit(text: &str) -> String {
    let mut app = laptop();
    arrange(&mut app);
    click_pane(&mut app, "main");
    let before = app.layout().clone();
    keys(&mut app, ";");
    keys(&mut app, text);
    enter(&mut app);
    assert_eq!(app.layout(), &before);
    let row = last_row(&mut app);
    assert!(row.starts_with(" OMIT main "), "{row}");
    row
}

#[test]
fn a_refused_omit_keeps_the_line() {
    let row = refused_omit("!pages");
    assert!(row.contains("!pages:"), "{row}");
}

#[test]
fn an_omit_of_the_notices_keeps_the_line() {
    let row = refused_omit("notices");
    assert!(row.contains("`notices`"), "{row}");
}

#[test]
fn an_editor_leaves_out_nothing() {
    let mut app = laptop();
    arrange(&mut app);
    click_pane(&mut app, "editor");
    keys(&mut app, ";");
    let row = last_row(&mut app);
    assert!(
        row.contains("shows no streams") && !row.contains("OMIT"),
        "{row}"
    );
}

#[test]
fn the_omit_line_completes_a_stream() {
    let mut app = laptop_with(NAMED);
    update(
        &mut app,
        game_line("alpha/aria", "[Public] Bob: hi", &["chan-public"]),
    );
    arrange(&mut app);
    click_pane(&mut app, "main-2");
    keys(&mut app, ";chan-p");
    key(&mut app, KeyCode::Tab, Modifiers::NONE);
    let row = last_row(&mut app);
    assert!(row.starts_with(" OMIT main-2  chan-public  "), "{row}");
}

#[test]
fn a_new_block_opens_no_line() {
    let mut app = laptop_with(BARE);
    arrange(&mut app);
    keys(&mut app, "+d;");
    let row = last_row(&mut app);
    assert!(row.contains("place") && !row.contains("OMIT"), "{row}");
}

const OMIT_PAGES: &[&str] = &[
    "output",
    "editor below main",
    "[outputs.main]",
    r#"omit = ["pages"]"#,
];

/// The rows of the pane of `name` that hold `shows` or `omits`, each with its row from 1 and
/// its text.
fn lists_of(app: &mut Client, name: &str) -> Vec<(u16, String)> {
    let buffer = draw(app);
    let (x, y, width, height) = area_of(app, name);
    (y + 1..=y + height)
        .filter_map(|row| {
            let text = text_at(&buffer, row, x + 1..=x + width);
            let at = text.find("shows ").or_else(|| text.find("omits "))?;
            let text = text[at..].trim_end_matches([' ', '┃', '│']).to_owned();
            Some((row, text))
        })
        .collect()
}

#[test]
fn the_picked_pane_shows_both_lists() {
    let mut app = laptop_with(OMIT_PAGES);
    arrange(&mut app);
    click_pane(&mut app, "main");
    let lists = lists_of(&mut app, "main");
    let [(first, shows), (second, omits)] = lists.as_slice() else {
        panic!("not two rows: {lists:?}");
    };
    assert_eq!(
        (shows.as_str(), omits.as_str(), *second),
        ("shows main notices", "omits pages", first + 1)
    );
    let overlay = overlay(&app).expect("the mode is on");
    let pane = overlay.pane(&block("main")).expect("the pane of main");
    let mark = pane.mark.as_ref().expect("a mark").area;
    assert!(*first > mark.y + mark.height, "{first} {mark:?}");
    let buffer = draw(&mut app);
    for row in &pane.lists {
        for column in row.area.x..row.area.x + row.area.width {
            let cell = &buffer[(column, row.area.y)];
            assert!(!cell.modifier.contains(Modifier::DIM), "{cell:?}");
            // `arrange-badge` over the part of the pane.
            let badge = Modifier::BOLD | Modifier::REVERSED;
            let part = buffer[(mark.x, mark.y)].fg;
            assert!(cell.fg == part && cell.modifier.contains(badge), "{cell:?}");
        }
    }
}

#[test]
fn a_pane_with_no_omit_shows_one_list() {
    let mut app = laptop();
    arrange(&mut app);
    click_pane(&mut app, "main");
    let lists: Vec<String> = lists_of(&mut app, "main")
        .into_iter()
        .map(|(_, text)| text)
        .collect();
    assert_eq!(lists, ["shows main notices"]);
}

#[test]
fn no_pick_shows_no_list() {
    let mut app = laptop();
    arrange(&mut app);
    let rows = rows(&mut app);
    assert!(
        rows.iter().all(|row| !row.contains("shows main")),
        "{rows:#?}"
    );
}

#[test]
fn a_wide_list_ends_with_dots() {
    let lines = [
        "output",
        "editor below main",
        "output as side right of main, 20",
        "[outputs.side]",
        r#"show = ["chan-public", "chan-newbie"]"#,
    ];
    let mut app = laptop_with(&lines);
    arrange(&mut app);
    click_pane(&mut app, "side");
    let lists = lists_of(&mut app, "side");
    let [(_, shows)] = lists.as_slice() else {
        panic!("not one row: {lists:?}");
    };
    assert!(
        shows.starts_with("shows chan-public") && shows.ends_with('…'),
        "{shows}"
    );
}

#[test]
fn a_small_pane_shows_no_list() {
    let lines = [
        "output",
        "editor below main",
        "output as side below main, 2",
    ];
    let mut app = laptop_with(&lines);
    arrange(&mut app);
    click_pane(&mut app, "side");
    assert_eq!(lists_of(&mut app, "side"), []);
}

/// The count of the list rows of the output `side` with an `omit`, in a pane of `rows` rows.
fn lists_at(rows: u16) -> usize {
    let side = format!("output as side below main, {rows}");
    let lines = [
        "output",
        "editor below main",
        side.as_str(),
        "[outputs.side]",
        r#"omit = ["pages"]"#,
    ];
    let mut app = laptop_with(&lines);
    arrange(&mut app);
    click_pane(&mut app, "side");
    lists_of(&mut app, "side").len()
}

#[test]
fn both_lists_need_room_for_both() {
    assert_eq!((lists_at(9), lists_at(10)), (0, 2));
}

#[test]
fn point_a_pane_at_the_channels() {
    let mut app = picked_main_2(&[]);
    keys(&mut app, ",channels");
    enter(&mut app);
    keys(&mut app, ".chan-*");
    enter(&mut app);
    let effects = save_key(&mut app);
    let [Effect::SaveLayout { plan, .. }] = effects.as_slice() else {
        panic!("not one save: {effects:?}");
    };
    let show = plan
        .outputs
        .get("channels")
        .and_then(|table| table.show.clone());
    assert_eq!(show, Some(vec!["chan-*".to_owned()]), "{plan:?}");
}

#[test]
fn an_empty_text() {
    let lines = [
        "output",
        "editor below main",
        "output as side right of main",
        "[outputs.side]",
        r#"show = ["pages"]"#,
    ];
    let mut app = laptop_with(&lines);
    arrange(&mut app);
    click_pane(&mut app, "side");
    keys(&mut app, ".");
    let row = last_row(&mut app);
    assert!(row.starts_with(" SHOW side  pages  "), "{row}");
    for _ in "pages".chars() {
        key(&mut app, KeyCode::Backspace, Modifiers::NONE);
    }
    enter(&mut app);
    assert_eq!(app.layout().lines(), lines[..3]);
    assert!(
        app.layout().tables_text().is_empty(),
        "{:?}",
        app.layout().tables_text()
    );
}

#[test]
fn an_editor_shows_no_streams() {
    let mut app = laptop();
    arrange(&mut app);
    click_pane(&mut app, "editor");
    keys(&mut app, ".");
    let row = last_row(&mut app);
    assert!(
        row.contains("shows no streams") && !row.contains("SHOW"),
        "{row}"
    );
}

#[test]
fn complete_a_stream() {
    let mut app = laptop_with(NAMED);
    update(
        &mut app,
        game_line("alpha/aria", "[Public] Bob: hi", &["chan-public"]),
    );
    arrange(&mut app);
    click_pane(&mut app, "main-2");
    keys(&mut app, ".chan-p");
    key(&mut app, KeyCode::Tab, Modifiers::NONE);
    let row = last_row(&mut app);
    assert!(row.starts_with(" SHOW main-2  chan-public  "), "{row}");
}

#[test]
fn a_built_in_name() {
    let mut app = laptop();
    arrange(&mut app);
    save_as_line(&mut app, &[]);
    keys(&mut app, "default");
    assert_eq!(enter(&mut app), []);
    let row = last_row(&mut app);
    assert!(
        app.arranges() && row.starts_with(" SAVE AS  default  ") && row.contains("built-in"),
        "{row}"
    );
}

#[test]
fn save_as_ends_the_mode() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "a-");
    save_as_line(&mut app, &[]);
    keys(&mut app, "evening");
    let effects = enter(&mut app);
    assert!(!app.arranges());
    assert_eq!(saved_plan(&effects).len(), 3);
    assert_eq!(app.layout().lines().len(), 3);
}

#[test]
fn two_long_names_fit_a_narrow_screen() {
    let (one, two) = ("a".repeat(40), "b".repeat(40));
    let lines = [
        "output".to_owned(),
        "editor below main".to_owned(),
        format!("output as {one} right of main"),
        format!("output as {two} below {one}"),
    ];
    let lines: Vec<&str> = lines.iter().map(String::as_str).collect();
    let mut app = laptop_with(&lines);
    arrange(&mut app);
    keys(&mut app, "bc");
    let row = last_row(&mut app);
    assert!(
        row.contains("aaaa…") && row.contains("bbbb…") && row.trim_end().ends_with("esc drop"),
        "{row}"
    );
}

#[test]
fn an_enter_names_a_plus_save_key_as_plus() {
    let mut app = laptop_keys(&[("plus", "arrange-save"), ("ctrl+s", "none")]);
    arrange(&mut app);
    assert_eq!(key(&mut app, KeyCode::Enter, Modifiers::NONE), []);
    let row = last_row(&mut app);
    assert!(row.contains("press + to save"), "{row}");
}

#[test]
fn a_pick_with_no_block_names_a_plus_key_as_plus() {
    let mut app = laptop_keys(&[("plus", "arrange-pick-22")]);
    arrange(&mut app);
    keys(&mut app, "+");
    let row = last_row(&mut app);
    assert!(row.contains("+ is no block of the screen"), "{row}");
}

/// The background of the world tab row, the pane tab rows and the statusline.
const BAND: Color = Color::Rgb(52, 44, 66);

/// The entry of `[theme]` that turns the reverse of a badge off, so that its background shows.
const FLAT_BADGE: (&str, &str) = ("arrange-badge.reverse", "false");

#[test]
fn a_badge_on_the_world_tab_row() {
    let mut app = laptop_set(None, &[], &[FLAT_BADGE]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    assert_eq!(text_at(&buffer, 1, 39..=41), " A ");
    for cell in cells(&buffer, 1..=1, 39..=41) {
        assert_eq!((cell.fg, cell.bg), (BLUE, BAND));
    }
}

#[test]
fn a_touch_point_on_the_world_tab_row() {
    let mut app = laptop_set(None, &[], &[]);
    arrange(&mut app);
    keys(&mut app, "b");
    let buffer = draw(&mut app);
    let shown = overlay(&app).unwrap();
    let points: Vec<(u16, u16)> = shown
        .panes
        .iter()
        .flat_map(|pane| pane.points.iter().map(|point| point.cell))
        .filter(|cell| cell.1 == 0)
        .collect();
    assert!(!points.is_empty(), "{:#?}", rows_of(&buffer));
    for cell in points {
        assert_eq!(buffer[cell].bg, BAND, "{cell:?}");
    }
}

#[test]
fn a_badge_in_a_pane_tab_row() {
    let mut app = laptop_set(Some(STACK), &[], &[FLAT_BADGE]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    for (name, mark) in [("A [main]", "A"), ("B notices", "B")] {
        let cell = cells_of(&buffer, name)[0];
        assert_eq!((cell.symbol(), cell.bg), (mark, BAND));
    }
}

#[test]
fn a_badge_on_a_statusline_above_the_last_row() {
    let lines = ["output", "statusline above main", "editor below main"];
    let mut app = laptop_set(Some(&lines), &[], &[FLAT_BADGE]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    let (x, y, width, _) = area_of(&app, "statusline");
    let row = cells(&buffer, y + 1..=y + 1, x + 1..=x + width);
    assert!(row.iter().all(|cell| cell.bg == BAND), "{row:?}");
    assert!(
        row.iter()
            .any(|cell| cell.modifier.contains(Modifier::BOLD))
    );
}

#[test]
fn arrange_mode_on_a_tabs_pane_of_many_rows() {
    let lines = ["output", "editor below main", "tabs right of main"];
    let mut app = laptop_set(Some(&lines), &[], &[]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    let (x, y, width, height) = area_of(&app, "tabs");
    assert!(height > 1);
    let columns = x + 1..=x + width;
    let first = cells(&buffer, y + 1..=y + 1, columns.clone());
    let below = cells(&buffer, y + 2..=y + height, columns);
    assert!(first.iter().all(|cell| cell.bg == BAND), "{first:?}");
    assert_eq!(first[0].symbol(), "┌");
    assert!(below.iter().any(|cell| is_block(cell)));
    assert!(below.iter().all(|cell| cell.bg == Color::Reset));
}

/// The layout with one output and the editor, with `sent` quiet.
const ONE_PANE: &[&str] = &["output", "editor below main", r#"quiet = ["sent"]"#];

/// [`ONE_PANE`] with a `main` that leaves out the pages.
const MAIN_OMITS_PAGES: &[&str] = &[
    "output",
    "editor below main",
    r#"quiet = ["sent"]"#,
    "[outputs.main]",
    r#"omit = ["pages"]"#,
];

/// Gives `app` one line of `alpha/aria` in `streams`.
fn line_in(app: &mut Client, streams: &[&str]) {
    update(app, game_line("alpha/aria", "a line", streams));
}

/// The row of the streams that no pane shows, if the screen holds one.
fn named_row(app: &mut Client) -> Option<String> {
    rows(app)
        .into_iter()
        .find(|row| row.contains("No pane shows"))
}

/// Whether the box of the streams that no pane shows is on the screen.
fn box_shows(app: &mut Client) -> bool {
    rows(app).iter().any(|row| row.contains("╭not shown"))
}

/// Arrange mode on [`ONE_PANE`], after a line of the stream `chan-public` alone.
fn with_an_unshown_channel() -> Client {
    let mut app = laptop_with(ONE_PANE);
    line_in(&mut app, &["chan-public"]);
    arrange(&mut app);
    app
}

/// [`with_an_unshown_channel`], with the box open.
fn with_the_box() -> Client {
    let mut app = with_an_unshown_channel();
    keys(&mut app, "'");
    assert!(box_shows(&mut app));
    app
}

#[test]
fn a_channel_with_no_pane_is_named() {
    let mut app = laptop();
    line_in(&mut app, &["chan-public"]);
    arrange(&mut app);
    assert_eq!(rows(&mut app)[22], " No pane shows: chan-public · ' list");
}

#[test]
fn no_row_when_each_stream_shows() {
    let mut app = laptop();
    line_in(&mut app, &["main"]);
    arrange(&mut app);
    assert_eq!(named_row(&mut app), None);
}

#[test]
fn the_row_goes_away_with_an_undo() {
    let mut app = laptop();
    line_in(&mut app, &["pages", "main"]);
    arrange(&mut app);
    click_pane(&mut app, "main");
    keys(&mut app, ";pages");
    enter(&mut app);
    assert_eq!(
        named_row(&mut app).as_deref(),
        Some(" No pane shows: pages · ' list")
    );
    key(&mut app, KeyCode::Char('z'), Modifiers::CONTROL);
    assert_eq!(named_row(&mut app), None);
}

#[test]
fn names_with_no_room_are_counted() {
    let mut app = laptop_with(ONE_PANE);
    for stream in ["chan-a", "chan-b", "chan-c"] {
        line_in(&mut app, &[stream]);
    }
    let buffer = arrange_at(&mut app, 40, 24);
    let row = text_at(&buffer, 23, 1..=40);
    assert_eq!(row.trim_end(), " No pane shows: chan-a +2 · ' list");
}

#[test]
fn names_show_at_their_exact_width() {
    let mut app = laptop_with(ONE_PANE);
    for stream in ["chan-a", "chan-b", "chan-c"] {
        line_in(&mut app, &[stream]);
    }
    arrange_at(&mut app, 47, 24);
    let rows = [47, 46].map(|width| {
        let buffer = draw_at(&mut app, width, 24);
        text_at(&buffer, 23, 1..=width).trim_end().to_owned()
    });
    assert_eq!(
        rows,
        [
            " No pane shows: chan-a, chan-b, chan-c · ' list",
            " No pane shows: chan-a, chan-b +1 · ' list",
        ]
    );
}

#[test]
fn the_row_shows_the_bound_key() {
    let bound = [("'", "none"), ("f8", "arrange-list-unshown")];
    let mut app = laptop_set(Some(ONE_PANE), &bound, &[]);
    line_in(&mut app, &["chan-public"]);
    arrange(&mut app);
    assert_eq!(
        named_row(&mut app).as_deref(),
        Some(" No pane shows: chan-public · f8 list")
    );
    let mut app = laptop_set(Some(ONE_PANE), &[("'", "none")], &[]);
    line_in(&mut app, &["chan-public"]);
    arrange(&mut app);
    assert_eq!(
        named_row(&mut app).as_deref(),
        Some(" No pane shows: chan-public")
    );
}

/// The row of the unshown streams on the layout of `lines`, after a line in `streams`.
fn row_after(lines: &[&str], streams: &[&str]) -> Option<String> {
    let mut app = laptop_with(lines);
    line_in(&mut app, streams);
    arrange(&mut app);
    named_row(&mut app)
}

#[test]
fn a_page_that_main_shows_is_not_named() {
    assert_eq!(row_after(ONE_PANE, &["pages", "main"]), None);
}

#[test]
fn a_page_that_main_omits_is_named() {
    assert_eq!(
        row_after(MAIN_OMITS_PAGES, &["pages", "main"]).as_deref(),
        Some(" No pane shows: pages · ' list")
    );
}

#[test]
fn a_page_in_another_pane_is_not_named() {
    let mut lines = MAIN_OMITS_PAGES.to_vec();
    lines.insert(2, "output as pages right of main");
    assert_eq!(row_after(&lines, &["pages", "main"]), None);
}

#[test]
fn a_typed_omit_name_is_named() {
    let mut app = laptop();
    arrange(&mut app);
    click_pane(&mut app, "main");
    keys(&mut app, ";pages");
    enter(&mut app);
    assert_eq!(
        named_row(&mut app).as_deref(),
        Some(" No pane shows: pages · ' list")
    );
}

/// [`ONE_PANE`] with an output `side` with the table of `worlds`, `show` and `omit` lines.
fn with_side<'a>(table: &[&'a str]) -> Vec<&'a str> {
    let mut lines = vec![
        "output",
        "editor below main",
        "output as side right of main",
        r#"quiet = ["sent"]"#,
        "[outputs.side]",
    ];
    lines.extend(table);
    lines
}

#[test]
fn a_page_that_main_shows_is_not_named_for_another_omit() {
    let lines = with_side(&[r#"show = ["*"]"#, r#"omit = ["pages"]"#]);
    assert_eq!(row_after(&lines, &["pages", "main"]), None);
}

#[test]
fn an_omit_of_another_world_is_not_named() {
    let lines = with_side(&[r#"worlds = ["beta/*"]"#, r#"omit = ["pages"]"#]);
    assert_eq!(row_after(&lines, &["main"]), None);
}

#[test]
fn a_stream_of_another_world_is_not_named() {
    let mut app = laptop_with(ONE_PANE);
    update(&mut app, game_line("beta/bryn", "a line", &["chan-public"]));
    arrange(&mut app);
    assert_eq!(named_row(&mut app), None);
}

#[test]
fn a_new_line_adds_its_stream() {
    let mut app = laptop_with(ONE_PANE);
    arrange(&mut app);
    assert_eq!(named_row(&mut app), None);
    line_in(&mut app, &["chan-public"]);
    assert_eq!(
        named_row(&mut app).as_deref(),
        Some(" No pane shows: chan-public · ' list")
    );
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]
    #[test]
    fn the_row_of_unshown_streams_fits_each_width(
        width in mu_tui::MIN_COLUMNS..=200,
        names in prop::collection::btree_set("[a-z]{1,30}", 1..12),
    ) {
        let mut app = laptop_with(ONE_PANE);
        let names: Vec<String> = names.iter().map(|name| format!("x{name}")).collect();
        for name in &names {
            line_in(&mut app, &[name]);
        }
        let buffer = arrange_at(&mut app, width, 24);
        let row = text_at(&buffer, 23, 1..=width);
        let listed = row
            .trim_end()
            .strip_prefix(" No pane shows: ")
            .and_then(|rest| rest.strip_suffix(" · ' list"));
        let Some(listed) = listed else {
            panic!("the row is cut: {row}");
        };
        // The count of the names that the row holds.
        let shown = (0..=names.len()).find(|&count| {
            let rest = names.len() - count;
            listed
                == match (count, rest) {
                    (_, 0) => names.join(", "),
                    (0, _) => format!("+{rest}"),
                    _ => format!("{} +{rest}", names[..count].join(", ")),
                }
        });
        let Some(shown) = shown else {
            panic!("not the names in their order: {row}");
        };
        // One more name does not fit.
        if shown < names.len() {
            let rest = names.len() - shown - 1;
            let tail = if rest == 0 { String::new() } else { format!(" +{rest}") };
            let longer = format!(
                " No pane shows: {}{tail} · ' list",
                names[..=shown].join(", ")
            );
            prop_assert!(longer.chars().count() > usize::from(width), "{longer}");
        }
    }
}

#[test]
fn the_box_names_the_reason() {
    let mut app = laptop_with(MAIN_OMITS_PAGES);
    line_in(&mut app, &["pages", "main"]);
    line_in(&mut app, &["chan-public"]);
    arrange(&mut app);
    keys(&mut app, "'");
    assert!(box_shows(&mut app));
    let rows = rows(&mut app);
    for line in [
        "chan-public  no pane shows it",
        "pages        main omits it",
    ] {
        assert!(rows.iter().any(|row| row.contains(line)), "{rows:?}");
    }
}

#[test]
fn a_click_on_the_row_opens_the_box() {
    let mut app = with_an_unshown_channel();
    assert_eq!(click(&mut app, 2, 23), []);
    assert!(box_shows(&mut app));
}

#[test]
fn the_box_of_unshown_streams_changes_nothing() {
    let mut app = with_an_unshown_channel();
    let before = app.layout().clone();
    keys(&mut app, "'");
    enter(&mut app);
    for code in [KeyCode::Down, KeyCode::PageDown, KeyCode::Backspace] {
        assert_eq!(key(&mut app, code, Modifiers::NONE), []);
    }
    assert!(box_shows(&mut app));
    assert_eq!(app.layout(), &before);
}

#[test]
fn no_box_with_nothing_to_list() {
    let mut app = laptop();
    arrange(&mut app);
    keys(&mut app, "'");
    assert_eq!(last_row(&mut app), " each stream shows in a pane");
    assert!(!box_shows(&mut app));
}

#[test]
fn the_end_of_the_mode_closes_the_box() {
    // A new configuration.
    let mut app = with_the_box();
    app.apply_config(mine_config(&[
        "output",
        "tabs above main",
        "editor below main",
    ]));
    assert_eq!((app.arranges(), box_shows(&mut app)), (false, false));

    // A failed save of a change from before the mode.
    let mut app = laptop_with(ONE_PANE);
    run_command(&mut app, "/block-place tabs at top");
    line_in(&mut app, &["chan-public"]);
    arrange(&mut app);
    keys(&mut app, "'");
    assert!(box_shows(&mut app));
    update(
        &mut app,
        Msg::LayoutSaved(Err(LayoutError::Failed("down".to_owned()))),
    );
    assert_eq!((app.arranges(), box_shows(&mut app)), (false, false));

    // A change of the current world.
    let mut app = with_the_box();
    update(
        &mut app,
        Msg::Run {
            entry: mu_tui::EntryId::named("world-next").expect("an entry"),
            arg: None,
        },
    );
    assert_eq!((app.arranges(), box_shows(&mut app)), (false, false));
}

#[test]
fn a_letter_under_the_box_picks_no_block() {
    let mut app = with_the_box();
    keys(&mut app, "a");
    key(&mut app, KeyCode::Escape, Modifiers::NONE);
    assert!(!box_shows(&mut app));
    let row = last_row(&mut app);
    assert!(row.starts_with(" ARRANGE "), "{row}");
}

#[test]
fn no_key_under_the_box_reaches_the_editor() {
    let mut app = with_the_box();
    keys(&mut app, "abc");
    enter(&mut app);
    key(&mut app, KeyCode::Escape, Modifiers::NONE);
    key(&mut app, KeyCode::Escape, Modifiers::NONE);
    assert_eq!((app.input().as_str(), app.arranges()), ("", false));
}

#[test]
fn esc_under_the_box_goes_back_to_the_mode() {
    let mut app = with_the_box();
    let before = app.layout().clone();
    key(&mut app, KeyCode::Escape, Modifiers::NONE);
    assert!(!box_shows(&mut app));
    assert_eq!(app.layout(), &before);
    keys(&mut app, "+");
    let row = last_row(&mut app);
    assert!(row.starts_with(" ADD"), "{row}");
}

#[test]
fn the_open_box_takes_a_new_stream() {
    let mut app = with_the_box();
    line_in(&mut app, &["chan-newbie"]);
    let rows = rows(&mut app);
    let line = "chan-newbie  no pane shows it";
    assert!(rows.iter().any(|row| row.contains(line)), "{rows:?}");
}

#[test]
fn a_long_name_is_cut_and_the_reason_stays() {
    let mut app = laptop_with(ONE_PANE);
    line_in(&mut app, &["chan-a-very-long-name-of-a-channel"]);
    arrange_at(&mut app, 40, 24);
    keys(&mut app, "'");
    let rows = rows_sized(&mut app, 40);
    assert!(
        rows.iter().any(|row| row.contains("…  no pane shows it")),
        "{rows:?}"
    );
}

/// Two outputs, `side` below `main`, with `sent` quiet.
const TWO_PANES: &[&str] = &[
    "output",
    "editor below main",
    "output as side below main",
    r#"quiet = ["sent"]"#,
];

#[test]
fn a_box_ends_a_drag_of_a_block() {
    let mut app = laptop_with(TWO_PANES);
    line_in(&mut app, &["chan-public"]);
    arrange(&mut app);
    let (x, y, width, height) = area_of(&app, "main");
    let (column, row) = (x + width / 2, y + height / 2);
    let (_, side_y, _, side_height) = area_of(&app, "side");
    let to = side_y + side_height - 1;
    let left = MouseButton::Left;
    mouse(&mut app, MouseEventKind::Down(left), column, row);
    mouse(&mut app, MouseEventKind::Drag(left), column, to);
    keys(&mut app, "'");
    mouse(&mut app, MouseEventKind::Up(left), column, to);
    key(&mut app, KeyCode::Escape, Modifiers::NONE);
    draw(&mut app);
    assert_eq!(overlay(&app).and_then(|shown| shown.landing), None);
}

#[test]
fn a_click_stays_a_click_when_the_row_appears() {
    let mut app = laptop_with(ONE_PANE);
    arrange(&mut app);
    let (x, y, width, height) = area_of(&app, "main");
    // The last row of `main`, which is no pane when the row appears.
    let (column, row) = (x + width / 2, y + height - 1);
    let left = MouseButton::Left;
    mouse(&mut app, MouseEventKind::Down(left), column, row);
    line_in(&mut app, &["chan-public"]);
    draw(&mut app);
    mouse(&mut app, MouseEventKind::Up(left), column, row);
    let row = last_row(&mut app);
    assert!(row.starts_with(" A main "), "{row}");
}

#[test]
fn the_unshown_row_has_the_style_of_the_last_row() {
    let mut app = laptop_set(None, &[], &[]);
    line_in(&mut app, &["chan-public"]);
    arrange(&mut app);
    let buffer = draw(&mut app);
    let label = cells(&buffer, 23..=23, 2..=14);
    assert_eq!(text_at(&buffer, 23, 2..=14), "No pane shows");
    let grey = Color::Rgb(157, 165, 180);
    assert!(label.iter().all(|cell| cell.fg == grey), "{label:?}");
}

#[test]
fn a_long_key_name_leaves_out_the_key() {
    let bound = [
        ("'", "none"),
        ("ctrl+alt+shift+backspace", "arrange-list-unshown"),
    ];
    let mut app = laptop_set(None, &bound, &[]);
    line_in(&mut app, &["chan-public"]);
    let buffer = arrange_at(&mut app, 40, 24);
    let row = text_at(&buffer, 23, 1..=40);
    assert_eq!(row.trim_end(), " No pane shows: chan-public");
}

/// Tells `app` that its terminal draws `…` in 2 cells.
fn wide_ellipsis(app: &mut Client) {
    let outcome = Outcome {
        profile: Profile::learn(&[("…", 2)]),
        complete: true,
        measured: true,
        ..Outcome::default()
    };
    assert_eq!(update(app, Msg::Probe(outcome)), []);
}

#[test]
fn a_wide_ellipsis_leaves_the_reason_whole() {
    let mut app = laptop_set(None, &[], &[]);
    wide_ellipsis(&mut app);
    line_in(&mut app, &["chan-a-very-long-name-of-a-channel"]);
    arrange_at(&mut app, 40, 24);
    keys(&mut app, "'");
    let rows = rows_of(&draw_at(&mut app, 40, 24));
    assert!(
        rows.iter().any(|row| row.contains("no pane shows it")),
        "{rows:?}"
    );
}

#[test]
fn a_wide_ellipsis_takes_one_cell_more_of_a_list() {
    let shown = |wide: bool| {
        let lines = [
            "output",
            "editor below main",
            "output as side right of main, 20",
            "[outputs.side]",
            r#"show = ["chan-public", "chan-newbie"]"#,
        ];
        let mut app = laptop_with(&lines);
        if wide {
            wide_ellipsis(&mut app);
        }
        arrange(&mut app);
        click_pane(&mut app, "side");
        lists_of(&mut app, "side")[0].1.chars().count()
    };
    assert_eq!(shown(true), shown(false) - 1);
}

/// The cell of the first character of `text`, at its first place on the screen.
fn cell_of<'a>(buffer: &'a Buffer, text: &str) -> &'a Cell {
    let rows = rows_of(buffer);
    let found = rows.iter().enumerate().find_map(|(row, line)| {
        let column = line[..line.find(text)?].chars().count();
        Some((u16::try_from(column).ok()?, u16::try_from(row).ok()?))
    });
    &buffer[found.unwrap_or_else(|| panic!("no `{text}`: {rows:#?}"))]
}

#[test]
fn the_unshown_box_and_the_key_of_its_row_have_their_parts() {
    let theme = [
        ("modal.fg", "\"#010101\""),
        ("modal-frame.fg", "\"#020202\""),
        ("modal-title.fg", "\"#030303\""),
        ("arrange-key.underline", "true"),
    ];
    let mut app = laptop_set(None, &[], &theme);
    line_in(&mut app, &["chan-public"]);
    arrange(&mut app);
    keys(&mut app, "'");
    let buffer = draw(&mut app);
    let colors =
        ["chan-public  no pane", "╭not", "not shown"].map(|text| cell_of(&buffer, text).fg);
    assert_eq!(colors, [1, 2, 3].map(|grey| Color::Rgb(grey, grey, grey)));
    let underlined = ["' list", "No pane shows"].map(|text| {
        cell_of(&buffer, text)
            .modifier
            .contains(Modifier::UNDERLINED)
    });
    assert_eq!(underlined, [true, false]);
}

#[test]
fn the_look_of_the_omit_line() {
    let mut app = laptop_with(OMIT_PAGES);
    arrange(&mut app);
    click_pane(&mut app, "main");
    keys(&mut app, ";");
    insta::assert_snapshot!(look(&mut app));
}

#[test]
fn the_look_of_the_unshown_box() {
    let mut app = laptop_with(MAIN_OMITS_PAGES);
    line_in(&mut app, &["pages", "main"]);
    line_in(&mut app, &["chan-public"]);
    arrange(&mut app);
    keys(&mut app, "'");
    insta::assert_snapshot!(look(&mut app));
}
