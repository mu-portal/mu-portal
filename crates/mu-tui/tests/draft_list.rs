//! The draft list: how it opens, its rows, its worlds, the pull and the delete. [`Rows`] stands for
//! the file.

use mu_client::WorldId;
use mu_config::KeyContext;
use mu_model::{DRAFT_MAX, DraftHolder, DraftId, DraftStep, ReadError};
use mu_proto::GetClientConfigResponse;
use mu_tui::modal::{Modal, ModalKind};
use mu_tui::{EntryId, Keymap, view};
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::{Buffer, Cell};
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use termina::Event as TermEvent;
use termina::event::{KeyCode, Modifiers, MouseEvent, MouseEventKind};

use support::{
    Client, Effect, Msg, Rows, Timer, bind_keys, block, id, other_id, press, refused, reset_to,
    run_command, send_of, taken, type_text, update, world_as, world_of, xterm,
};

mod support;

const ARIA: &str = "alpha/aria";
const BRYN: &str = "beta/bryn";
const GIL: &str = "gamma/gil";
const MINUTE: i64 = 60_000;
const HOUR: i64 = 60 * MINUTE;
const DAY: i64 = 24 * HOUR;
/// The time of each test.
const NOON: i64 = 1_000 * DAY;
/// The id of a world that the client does not know, and its last characters.
const UNKNOWN: (&str, &str) = ("01ARZ3NDEKA1B2C3D4F6G7H8J9", "F6G7H8J9");
const TWO_EDITORS: &[&str] = &[
    "output",
    "editor below main",
    "editor as notes below editor",
];
const ONE_EDITOR: &[&str] = &["output", "editor below main"];

/// A client with the worlds `names` at noon, on a screen of 80 by 24. Its first editor has its
/// draft.
fn client_of(rows: &mut Rows, names: &[&str]) -> Client {
    let mut app = Client::with_drafts(names.iter().map(ToString::to_string));
    ready(&mut app, rows);
    app
}

/// [`client_of`] with the worlds of Aria and Bryn.
fn client(rows: &mut Rows) -> Client {
    client_of(rows, &[ARIA, BRYN])
}

/// [`client`] with the layout `lines`.
fn client_with(rows: &mut Rows, lines: &[&str]) -> Client {
    let mut app = Client::with_drafts([ARIA, BRYN].map(str::to_owned));
    set_layout(&mut app, lines);
    ready(&mut app, rows);
    app
}

fn ready(app: &mut Client, rows: &mut Rows) {
    update(app, Msg::Clock(NOON));
    draw(app);
    rows.run(app);
}

/// The next start of the client after `rows` lost its running client.
fn restart(rows: &mut Rows) -> Client {
    for row in &mut rows.all {
        row.holder = DraftHolder::Nobody;
    }
    client(rows)
}

fn set_layout(app: &mut Client, lines: &[&str]) {
    configure(app, lines, &[]);
}

/// Gives `app` the layout `lines`, and the built-in theme with the parts of `theme`.
fn configure(app: &mut Client, lines: &[&str], theme: &[(&str, &str)]) {
    let mut reply = GetClientConfigResponse {
        revision: format!("{lines:?}{theme:?}"),
        echo: "dim".to_owned(),
        layout_name: "mine".to_owned(),
        layout: support::plan(lines).into(),
        theme: support::builtin_theme(),
        ..Default::default()
    };
    let parts = theme.iter().copied();
    let parts = parts.map(|(part, value)| (part.to_owned(), value.to_owned()));
    reply.theme.extend(parts);
    app.apply_config(reply);
}

fn draw_at(app: &mut Client, width: u16, height: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| view(app, frame)).unwrap();
    terminal.backend().buffer().clone()
}

fn draw(app: &mut Client) -> Buffer {
    draw_at(app, 80, 24)
}

fn run(app: &mut Client, entry: &str, arg: Option<&str>) {
    let entry = EntryId::named(entry).expect("an entry");
    let arg = arg.map(str::to_owned);
    update(app, Msg::Run { entry, arg });
}

/// Goes to `world`, whose editor gets its draft.
fn go(app: &mut Client, rows: &mut Rows, world: &str) {
    run(app, "world-switch", Some(world));
    rows.run(app);
}

/// Opens the list with its drafts. The text of the editor stays.
fn open(app: &mut Client, rows: &mut Rows, arg: Option<&str>) {
    run(app, "draft-list", arg);
    rows.run(app);
    assert_eq!(app.modal().map(Modal::kind), Some(ModalKind::Drafts));
}

/// Types the command `text` and presses Enter. Then the file answers.
fn command(app: &mut Client, rows: &mut Rows, text: &str) {
    run_command(app, text);
    rows.run(app);
}

fn key(app: &mut Client, code: KeyCode) -> Vec<Effect> {
    press(app, code, Modifiers::NONE)
}

fn ctrl(app: &mut Client, c: char) {
    press(app, KeyCode::Char(c), Modifiers::CONTROL);
}

fn paste(app: &mut Client, text: &str) {
    update(app, Msg::Terminal(TermEvent::Paste(text.to_owned())));
}

fn wheel(app: &mut Client, kind: MouseEventKind) {
    let mouse = MouseEvent {
        kind,
        column: 10,
        row: 10,
        modifiers: Modifiers::NONE,
    };
    update(app, Msg::Terminal(TermEvent::Mouse(mouse)));
}

/// Presses Enter. Then the file answers.
fn enter(app: &mut Client, rows: &mut Rows) {
    key(app, KeyCode::Enter);
    rows.run(app);
}

/// Selects the draft with `text` from the last row upward, and pulls it.
fn pull(app: &mut Client, rows: &mut Rows, text: &str) {
    select(app, text);
    enter(app, rows);
}

/// Selects the row that holds `text`, from the last row upward.
fn select(app: &mut Client, text: &str) {
    let shown = list(app);
    let at = shown.iter().position(|row| row.contains(text));
    let at = at.unwrap_or_else(|| panic!("no row with {text}: {shown:?}"));
    for _ in at + 1..shown.len() {
        key(app, KeyCode::Up);
    }
}

fn title(app: &Client) -> Option<&str> {
    app.modal().map(Modal::title)
}

/// The rows inside the box of the list, less the search row, with no frame and no padding.
fn list_at(app: &mut Client, width: u16) -> Vec<String> {
    let buffer = draw_at(app, width, 24);
    let area = box_of(app, &buffer);
    (area.y + 1..area.bottom() - 2)
        .map(|y| support::row_of(&buffer, y, area.x + 2..area.right() - 2))
        .collect()
}

fn list(app: &mut Client) -> Vec<String> {
    list_at(app, 80)
}

fn box_of(app: &Client, buffer: &Buffer) -> Rect {
    app.modal().expect("a modal").area(buffer.area)
}

/// The search row, with no frame and no padding.
fn search_row(app: &mut Client) -> String {
    let buffer = draw(app);
    let area = box_of(app, &buffer);
    support::row_of(&buffer, area.bottom() - 2, area.x + 2..area.right() - 2)
}

/// The cells of the row `y` of `buffer` that show `text`.
fn cells_of(buffer: &Buffer, y: u16, text: &str) -> Vec<Cell> {
    let row: Vec<&str> = (0..buffer.area.width)
        .map(|x| buffer[(x, y)].symbol())
        .collect();
    let at = (0..row.len()).find(|at| row[*at..].concat().starts_with(text));
    let at = at.unwrap_or_else(|| panic!("no {text} in {row:?}"));
    let cells = (at..at + text.chars().count()).map(|x| u16::try_from(x).unwrap());
    cells.map(|x| buffer[(x, y)].clone()).collect()
}

/// The text of `editor` of the current world.
fn text(app: &Client, editor: &str) -> String {
    text_in(app, app.focused().map(id), editor)
}

fn text_in(app: &Client, world: Option<WorldId>, editor: &str) -> String {
    app.text_of(world, &block(editor)).unwrap_or_default()
}

/// Ends the pause before a save, and then the save.
fn save(app: &mut Client, rows: &mut Rows) {
    update(app, Msg::Drafts);
    rows.run(app);
}

/// Sends `text` to the current world, whose server does not answer yet.
fn send(app: &mut Client, text: &str) -> mu_client::Send {
    send_of(&run_command(app, text))
}

/// Refuses `sent`, whose text comes back into its editor.
fn refuse(app: &mut Client, sent: &mu_client::Send) {
    update(app, Msg::Reply(refused(sent, "no")));
}

/// A client whose history has `texts`, the oldest first, with no draft in `rows`.
fn with_history(rows: &mut Rows, texts: &[&str]) -> Client {
    let mut app = client(rows);
    for text in texts {
        let sent = send(&mut app, text);
        update(&mut app, Msg::Reply(taken(&sent)));
    }
    app
}

fn unknown_world() -> WorldId {
    WorldId::parse(UNKNOWN.0).expect("an id")
}

/// The id of the draft `text` in `rows`.
fn draft(rows: &mut Rows, text: &str) -> DraftId {
    rows.row(text).id
}

// How the list opens.

/// The free drafts `one` of Aria and `two` of Bryn. The first editor of each world is `editor`,
/// so these drafts have another one, and no start takes them.
fn one_and_two() -> Rows {
    Rows::with(&[(ARIA, "notes", "one"), (BRYN, "notes", "two")])
}

#[test]
fn the_current_world() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    command(&mut app, &mut rows, "/draft-list");
    assert_eq!(title(&app), Some("Drafts: alpha/aria"));
    let shown = list(&mut app);
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert!(shown[0].ends_with("one"), "{shown:?}");
}

#[test]
fn a_typed_command_is_no_draft() {
    let mut rows = Rows::default();
    let mut app = client(&mut rows);
    type_text(&mut app, "/draft-list");
    save(&mut app, &mut rows);
    assert_eq!(rows.only(), Some("/draft-list"));
    enter(&mut app, &mut rows);
    assert_eq!(list(&mut app), ["no draft"]);
    assert_eq!(rows.only(), None);
}

#[test]
fn a_named_world() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    command(&mut app, &mut rows, "/draft-list beta/bryn");
    assert_eq!(title(&app), Some("Drafts: beta/bryn"));
    let shown = list(&mut app);
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert!(shown[0].ends_with("two"), "{shown:?}");
}

#[test]
fn all_worlds() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    command(&mut app, &mut rows, "/draft-list *");
    assert_eq!(title(&app), Some("Drafts: all worlds"));
    assert_eq!(
        list(&mut app),
        [
            "notes  alpha/aria  1000 d ago  one",
            "notes  beta/bryn   1000 d ago  two"
        ]
    );
}

#[test]
fn an_unknown_name() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    command(&mut app, &mut rows, "/draft-list gamma/gil");
    assert_eq!(title(&app), None);
    let alert = app.alert().expect("a warning");
    assert!(alert.contains(GIL), "{alert}");
    assert_eq!(text(&app, "editor"), "/draft-list gamma/gil");
}

#[test]
fn a_key_with_a_world_that_left() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    bind_keys(
        &mut app,
        &[(KeyContext::Panes, &[("alt+d", "draft-list gamma/gil")])],
    );
    press(&mut app, KeyCode::Char('d'), Modifiers::ALT);
    assert_eq!(title(&app), None);
    let alert = app.alert().expect("a warning");
    assert!(alert.contains(GIL), "{alert}");
}

#[test]
fn the_list_of_commands_opens_the_list() {
    let mut rows = Rows::default();
    let mut app = client(&mut rows);
    type_text(&mut app, "half a pose");
    press(
        &mut app,
        KeyCode::Char('p'),
        Modifiers::CONTROL | Modifiers::SHIFT,
    );
    type_text(&mut app, "draft-list");
    key(&mut app, KeyCode::Enter);
    enter(&mut app, &mut rows);
    assert_eq!(title(&app), Some("Drafts: alpha/aria"));
    assert_eq!(list(&mut app), ["no draft"]);
    assert_eq!(text(&app, "editor"), "half a pose");
}

#[test]
fn a_key_with_an_argument() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    bind_keys(
        &mut app,
        &[(KeyContext::Panes, &[("alt+d", "draft-list *")])],
    );
    press(&mut app, KeyCode::Char('d'), Modifiers::ALT);
    assert_eq!(title(&app), Some("Drafts: all worlds"));
}

#[test]
fn no_current_world() {
    let mut rows = one_and_two();
    let mut app = client_of(&mut rows, &[]);
    assert_eq!(app.focused(), None);
    open(&mut app, &mut rows, None);
    assert_eq!(title(&app), Some("Drafts: all worlds"));
    select(&mut app, "one");
    enter(&mut app, &mut rows);
    assert_eq!(app.alert().as_deref(), Some("a pull needs a current world"));
    assert_eq!(
        (text(&app, "editor"), rows.sorted()),
        (String::new(), vec!["one", "two"])
    );
    assert!(app.modal().is_some());
}

#[test]
fn no_room() {
    let mut rows = one_and_two();
    let middle = ["output", "editor below main", "statusline below editor"];
    let mut app = client_with(&mut rows, &middle);
    support::type_lines(&mut app, &["a", "b"]);
    draw_at(&mut app, 80, 8);
    run(&mut app, "draft-list", None);
    assert_eq!(title(&app), None);
    let alert = app.alert().expect("a warning");
    assert!(alert.contains("no room"), "{alert}");
}

// The rows.

#[test]
fn the_order_and_the_age() {
    let mut rows = Rows::default();
    let aria = id(ARIA);
    rows.add(aria, "editor", "new", NOON - 30_000);
    rows.add(aria, "notes", "old", NOON - 3 * DAY);
    rows.add(aria, "say", "mid", NOON - HOUR);
    // The first editor of the client is `pose`, so no start takes a draft of `editor`.
    let mut app = client_with(&mut rows, &["output", "editor as pose below main"]);
    open(&mut app, &mut rows, None);
    assert_eq!(
        list(&mut app),
        [
            "notes   3 d ago  old",
            "say     1 h ago  mid",
            "editor  now      new"
        ]
    );
    let buffer = draw(&mut app);
    let last = box_of(&app, &buffer).bottom() - 3;
    let is_selected = |y| cells_of(&buffer, y, "ago").iter().all(is_reversed);
    assert!(cells_of(&buffer, last, "new").iter().all(is_reversed));
    assert!(!is_selected(last - 1) && !is_selected(last - 2));
}

fn is_reversed(cell: &Cell) -> bool {
    cell.modifier.contains(Modifier::REVERSED)
}

#[test]
fn the_steps_of_the_age() {
    let mut rows = Rows::default();
    for (at, before) in [
        59_999,
        MINUTE,
        HOUR - 1,
        HOUR,
        DAY - 1,
        DAY,
        400 * DAY,
        -HOUR,
    ]
    .into_iter()
    .enumerate()
    {
        rows.add(id(ARIA), "notes", &format!("t{at}"), NOON - before);
    }
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    assert_eq!(
        list(&mut app),
        [
            "notes  400 d ago  t6",
            "notes  1 d ago    t5",
            "notes  23 h ago   t4",
            "notes  1 h ago    t3",
            "notes  59 m ago   t2",
            "notes  1 m ago    t1",
            "notes  now        t0",
            "notes  now        t7",
        ]
    );
}

#[test]
fn the_age_follows_the_clock() {
    let mut rows = Rows::default();
    rows.add(id(ARIA), "notes", "one", NOON);
    // This layout shows no time, so only the list needs the clock.
    let mut app = client_with(&mut rows, ONE_EDITOR);
    let entry = EntryId::named("draft-list").expect("an entry");
    let effects = update(&mut app, Msg::Run { entry, arg: None });
    let is_tick = |effect: &Effect| {
        matches!(
            effect,
            Effect::Wait {
                then: Timer::Tick,
                ..
            }
        )
    };
    assert!(effects.iter().any(is_tick), "{effects:?}");
    rows.run(&mut app);
    assert_eq!(list(&mut app), ["notes  now  one"]);
    update(&mut app, Msg::Tick(NOON + MINUTE));
    assert_eq!(list(&mut app), ["notes  1 m ago  one"]);
}

#[test]
fn a_draft_in_use() {
    let mut rows = one_and_two();
    rows.row("one").holder = DraftHolder::Another;
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    assert_eq!(list(&mut app), ["notes  in use  one"]);
}

#[test]
fn a_world_that_the_server_does_not_list() {
    let mut rows = Rows::default();
    rows.add(unknown_world(), "notes", "one", NOON);
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, Some("*"));
    let world = format!("unknown world {}", UNKNOWN.1);
    assert_eq!(list(&mut app), [format!("notes  {world}  now  one")]);
}

#[test]
fn no_draft() {
    let mut rows = Rows::default();
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    assert_eq!(list(&mut app), ["no draft"]);
    enter(&mut app, &mut rows);
    assert!(app.modal().is_some());
}

#[test]
fn a_screen_of_40_columns() {
    let mut rows = Rows::default();
    rows.add(
        id(ARIA),
        "a-long-name-of-an-editor",
        "one\ntwo and more",
        NOON,
    );
    rows.add(unknown_world(), "notes", "three", NOON - HOUR);
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, Some("*"));
    // 36 columns, of which the editor and the world take at most 9 each. An unknown world keeps
    // its end.
    assert_eq!(
        list_at(&mut app, 40),
        [
            "notes      \u{2026}F6G7H8J9  1 h ago  three",
            "a-long-n\u{2026}  alpha/ar\u{2026}  now      one\u{23ce}\u{2026}"
        ]
    );
}

#[test]
fn a_wide_character_in_the_name_of_a_world() {
    let wide = "gamma/漢字漢字漢字漢字";
    let mut rows = Rows::with(&[(wide, "notes", "one"), (ARIA, "notes", "two")]);
    let mut app = client_of(&mut rows, &[ARIA, wide]);
    open(&mut app, &mut rows, Some("*"));
    let shown = list_at(&mut app, 53);
    // 49 columns. The others and a quarter for the text take 33, so the world has 16. A character
    // of 2 columns does not fit in the last one before the sign.
    assert!(shown[0].contains("gamma/漢字漢字\u{2026} "), "{shown:?}");
    let column = |row: &str, text: &str| {
        let before = &row[..row.find(text).expect("the text")];
        mu_tui::width::Profile::default().width_of(before)
    };
    assert_eq!(column(&shown[0], "1000 d"), column(&shown[1], "1000 d"));
}

#[test]
fn a_text_of_several_lines() {
    let mut rows = Rows::with(&[(ARIA, "notes", "one\ntwo")]);
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    assert_eq!(list(&mut app), ["notes  1000 d ago  one\u{23ce}two"]);
}

// The worlds.

#[test]
fn one_round_of_the_worlds() {
    let mut rows = Rows::with(&[(GIL, "notes", "one")]);
    rows.add(unknown_world(), "notes", "two", 0);
    let mut app = client_of(&mut rows, &[ARIA, BRYN, GIL]);
    open(&mut app, &mut rows, None);
    let mut titles = vec![title(&app).expect("a title").to_owned()];
    for _ in 0..4 {
        ctrl(&mut app, 'w');
        titles.push(title(&app).expect("a title").to_owned());
    }
    let unknown = format!("Drafts: unknown world {}", UNKNOWN.1);
    assert_eq!(
        titles,
        [
            "Drafts: alpha/aria",
            "Drafts: all worlds",
            "Drafts: gamma/gil",
            &unknown,
            "Drafts: alpha/aria"
        ]
    );
}

#[test]
fn a_world_with_no_draft_is_one_step() {
    let mut rows = one_and_two();
    let mut app = client_of(&mut rows, &[ARIA, BRYN, GIL]);
    open(&mut app, &mut rows, Some(GIL));
    assert_eq!(title(&app), Some("Drafts: gamma/gil"));
    ctrl(&mut app, 'w');
    assert_eq!(title(&app), Some("Drafts: alpha/aria"));
}

#[test]
fn the_count_of_the_other_worlds() {
    let mut rows = one_and_two();
    rows.add(id(BRYN), "notes", "three", 0);
    rows.add(unknown_world(), "notes", "four", 0);
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    let row = search_row(&mut app);
    assert!(row.ends_with("3 more in other worlds"), "{row}");
    ctrl(&mut app, 'w');
    assert_eq!(search_row(&mut app), "> type to filter");
}

#[test]
fn a_delete_that_waits_takes_the_place_of_the_count() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    ctrl(&mut app, 'x');
    let row = search_row(&mut app);
    assert!(row.ends_with("any other key keeps the draft"), "{row}");
    assert!(!row.contains("more in other worlds"), "{row}");
    key(&mut app, KeyCode::Escape);
    let row = search_row(&mut app);
    assert!(row.ends_with("1 more in other worlds"), "{row}");
}

#[test]
fn the_note_does_not_cover_a_long_search_text() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    type_text(&mut app, &"0123456789".repeat(9));
    let row = search_row(&mut app);
    assert!(row.starts_with("> "), "{row}");
    assert!(row.ends_with("789  1 more in other worlds"), "{row}");
}

#[test]
fn the_search_text_stays() {
    let mut rows = Rows::with(&[
        (ARIA, "notes", "rain one"),
        (BRYN, "notes", "rain two"),
        (BRYN, "notes", "sun"),
    ]);
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    type_text(&mut app, "rain");
    ctrl(&mut app, 'w');
    let shown = list(&mut app);
    let texts: Vec<bool> = shown.iter().map(|row| row.contains("rain")).collect();
    // The box has the rows of all drafts of the scope, so one is empty.
    assert_eq!(texts, [false, true, true], "{shown:?}");
    assert_eq!(shown[0], "");
    assert!(search_row(&mut app).starts_with("> rain"));
}

#[test]
fn the_entries_of_the_list_do_nothing_in_the_history_search() {
    let mut rows = Rows::default();
    let mut app = with_history(&mut rows, &["one", "two"]);
    ctrl(&mut app, 'r');
    let before = draw(&mut app);
    for c in ['w', 'x'] {
        ctrl(&mut app, c);
        assert_eq!(draw(&mut app), before, "{c}");
    }
    assert_eq!(title(&app), Some("History"));
}

#[test]
fn the_entries_of_the_search_view_do_nothing_in_the_list() {
    let mut rows = Rows::with(&[(ARIA, "notes", "one"), (ARIA, "notes", "two")]);
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    let before = draw(&mut app);
    let keymap = Keymap::modal();
    let mut count = 0;
    for (chord, _) in keymap
        .chords()
        .filter(|(_, bound)| bound.entry.entry().name.starts_with("search-"))
    {
        press(&mut app, chord.code, chord.modifiers);
        assert_eq!(draw(&mut app), before, "{chord:?}");
        count += 1;
    }
    assert!(count > 0);
}

// The search text.

#[test]
fn a_word_in_a_later_line() {
    let mut rows = Rows::with(&[(ARIA, "notes", "one"), (ARIA, "notes", "two\nrain")]);
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    type_text(&mut app, "rain");
    let shown = list(&mut app);
    assert_eq!(shown, ["", "notes  1000 d ago  two\u{23ce}rain"]);
    let buffer = draw(&mut app);
    let y = box_of(&app, &buffer).bottom() - 3;
    let bold = |text| {
        let cells = cells_of(&buffer, y, text);
        cells
            .iter()
            .all(|cell| cell.modifier.contains(Modifier::BOLD))
    };
    assert_eq!((bold("rain"), bold("two")), (true, false));
}

#[test]
fn two_equal_texts() {
    let mut rows = Rows::with(&[(ARIA, "say", "one"), (ARIA, "notes", "one")]);
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    assert_eq!(
        list(&mut app),
        ["say    1000 d ago  one", "notes  1000 d ago  one"]
    );
}

#[test]
fn no_match() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    type_text(&mut app, "zzz");
    enter(&mut app, &mut rows);
    assert_eq!(list(&mut app), ["no match"]);
    for _ in 0..3 {
        key(&mut app, KeyCode::Backspace);
    }
    assert!(list(&mut app)[0].ends_with("one"));
}

// How the list follows the client.

#[test]
fn the_current_world_leaves() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    update(&mut app, Msg::Listed(Ok(vec![world_of(BRYN)])));
    assert_eq!((title(&app), app.focused()), (None, Some(BRYN)));
}

#[test]
fn a_new_name_of_a_world() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    let aria = world_as("alpha/ava", id(ARIA));
    update(&mut app, Msg::Listed(Ok(vec![aria, world_of(BRYN)])));
    draw(&mut app);
    assert_eq!(title(&app), Some("Drafts: alpha/ava"));
}

#[test]
fn a_list_that_does_not_load() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    rows.read_error = Some(ReadError::Failed);
    command(&mut app, &mut rows, "/draft-list");
    assert_eq!(title(&app), None);
    assert_eq!(
        app.alert().as_deref(),
        Some("the drafts did not load: the disk is full")
    );
}

#[test]
fn a_client_with_no_file() {
    let mut app = Client::new([ARIA.to_owned()]);
    draw(&mut app);
    run(&mut app, "draft-list", None);
    assert_eq!(title(&app), None);
    let alert = app.alert().expect("a warning");
    assert!(alert.starts_with("the drafts did not load: "), "{alert}");
}

#[test]
fn esc_closes_the_list() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    type_text(&mut app, "three");
    open(&mut app, &mut rows, None);
    key(&mut app, KeyCode::Escape);
    assert_eq!(
        (title(&app), text(&app, "editor")),
        (None, "three".to_owned())
    );
}

#[test]
fn before_the_drafts_load() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    run(&mut app, "draft-list", None);
    key(&mut app, KeyCode::Enter);
    ctrl(&mut app, 'x');
    assert_eq!(list(&mut app), ["reading the drafts"]);
    rows.run(&mut app);
    assert_eq!(list(&mut app).len(), 1);
    assert_eq!((text(&app, "editor"), rows.all.len()), (String::new(), 2));
}

#[test]
fn an_answer_of_a_list_that_closed() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    run(&mut app, "draft-list", None);
    let steps = app.take_draft_steps();
    key(&mut app, KeyCode::Escape);
    run(&mut app, "draft-list", None);
    for step in steps {
        let answer = rows.answer(step);
        app.answer_draft(answer);
    }
    assert_eq!(list(&mut app), ["reading the drafts"]);
}

#[test]
fn the_wheel_moves_the_selection() {
    let mut rows = Rows::with(&[(ARIA, "notes", "one"), (ARIA, "notes", "two")]);
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    wheel(&mut app, MouseEventKind::ScrollUp);
    enter(&mut app, &mut rows);
    assert_eq!(text(&app, "editor"), "one");
}

// What the list looks like.

/// A list of all worlds with a question on the row of `two`.
fn asking_list() -> Client {
    let mut rows = Rows::default();
    rows.add(id(ARIA), "notes", "one\nand rain", NOON - 3 * DAY);
    rows.add(id(BRYN), "editor", "in another client", NOON - HOUR);
    rows.add(unknown_world(), "say", "a lost pose", NOON - 2 * MINUTE);
    rows.add(id(ARIA), "notes", "two", NOON);
    rows.row("in another client").holder = DraftHolder::Another;
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, Some("*"));
    app
}

fn look(app: &mut Client) -> String {
    let buffer = draw(app);
    let rows: Vec<String> = (0..24)
        .map(|y| support::row_of(&buffer, y, 0..80))
        .collect();
    rows.join("\n")
}

#[test]
fn the_list_has_no_backdrop() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    configure(&mut app, ONE_EDITOR, &[("modal-backdrop.dim", "true")]);
    open(&mut app, &mut rows, None);
    let buffer = draw(&mut app);
    let area = box_of(&app, &buffer);
    let dim = buffer
        .area
        .positions()
        .any(|at| !area.contains(at) && buffer[at].modifier.contains(Modifier::DIM));
    assert!(!dim);
}

#[test]
fn the_look_of_the_draft_list() {
    insta::assert_snapshot!(look(&mut asking_list()));
}

#[test]
fn the_look_of_a_question() {
    let mut app = asking_list();
    ctrl(&mut app, 'x');
    insta::assert_snapshot!(look(&mut app));
}

#[test]
fn the_look_of_an_empty_draft_list() {
    let mut rows = Rows::default();
    rows.add(id(BRYN), "notes", "one", NOON);
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    insta::assert_snapshot!(look(&mut app));
}

#[test]
fn each_part_of_a_row_has_its_style() {
    let mut app = client(&mut Rows::default());
    let theme = [
        ("modal-name", "bright-cyan"),
        ("modal-argument", "bright-yellow"),
        ("modal-description", "bright-blue"),
        ("modal-filter", "bright-magenta"),
        ("modal-title", "bright-green"),
        ("modal-frame", "bright-red"),
    ];
    let mut parts: std::collections::HashMap<String, String> = support::builtin_theme();
    for (part, style) in theme {
        let color = parts.get_mut(&format!("{part}.fg")).expect("a color");
        *color = format!("\"{style}\"");
    }
    app.apply_config(GetClientConfigResponse {
        revision: "colors".to_owned(),
        echo: "dim".to_owned(),
        theme: parts.into_iter().collect(),
        ..Default::default()
    });
    let mut rows = Rows::default();
    rows.add(id(ARIA), "notes", "one\ntwo", NOON - HOUR);
    rows.add(id(BRYN), "notes", "last", NOON);
    open(&mut app, &mut rows, Some("*"));
    let buffer = draw(&mut app);
    let area = box_of(&app, &buffer);
    let y = area.bottom() - 4;
    let color = |y, text| {
        let cells = cells_of(&buffer, y, text);
        assert!(cells.iter().all(|cell| cell.fg == cells[0].fg), "{text}");
        cells[0].fg
    };
    let plain = color(y, "one");
    assert_eq!(color(y, "two"), plain);
    let expected = [
        (y, "notes", "bright-cyan"),
        (y, ARIA, "bright-yellow"),
        (y, "1 h ago", "bright-blue"),
        (y, "\u{23ce}", "bright-magenta"),
        (area.y, "Drafts: all worlds", "bright-green"),
        (area.y, "\u{256d}", "bright-red"),
    ];
    for (y, text, name) in expected {
        let wanted: ratatui::style::Color = name.parse().expect("a color");
        assert_eq!(color(y, text), wanted, "{text}");
    }
    assert_ne!(plain, xterm(0, 0, 0));
}

// The pull.

#[tokio::test]
async fn an_empty_editor() {
    let mut rows = Rows::with(&[(ARIA, "notes", "one"), (ARIA, "notes", "two")]);
    let mut app = client(&mut rows);
    let two = draft(&mut rows, "two");
    open(&mut app, &mut rows, None);
    pull(&mut app, &mut rows, "two");
    assert_eq!(
        (title(&app), text(&app, "editor")),
        (None, "two".to_owned())
    );
    let row = rows.row("two");
    assert_eq!(
        (row.id, row.world, row.editor.as_str()),
        (two, id(ARIA), "editor")
    );

    // The cursor is after the text, and the next save keeps the draft.
    type_text(&mut app, "!");
    assert_eq!(text(&app, "editor"), "two!");
    assert_eq!(rows.quit(&mut app).await, None);
    assert_eq!(rows.row("two!").id, two);
    let app = restart(&mut rows);
    assert_eq!(text(&app, "editor"), "two!");
}

/// After a pull, the text that the editor held is a draft in the file.
#[test]
fn a_pull_keeps_the_old_text() {
    let mut rows = Rows::with(&[(BRYN, "notes", "two")]);
    let mut app = client(&mut rows);
    // The client did not save this text yet.
    type_text(&mut app, "one");
    open(&mut app, &mut rows, Some(BRYN));
    pull(&mut app, &mut rows, "two");
    assert_eq!(text(&app, "editor"), "two");
    let aria = id(ARIA);
    assert_eq!(
        rows.texts(),
        [(aria, "editor", "one"), (aria, "editor", "two")]
    );
    assert_eq!(rows.row("one").holder, DraftHolder::Nobody);

    open(&mut app, &mut rows, None);
    assert_eq!(list(&mut app), ["editor  now  one"]);
    pull(&mut app, &mut rows, "one");
    assert_eq!(text(&app, "editor"), "one");
    open(&mut app, &mut rows, None);
    assert_eq!(list(&mut app), ["editor  now  two"]);
}

#[test]
fn an_editor_that_shows_an_entry_of_the_history() {
    let mut rows = Rows::with(&[(BRYN, "notes", "two")]);
    let mut app = with_history(&mut rows, &["old"]);
    type_text(&mut app, "one");
    key(&mut app, KeyCode::Up);
    assert_eq!(text(&app, "editor"), "old");
    open(&mut app, &mut rows, Some(BRYN));
    pull(&mut app, &mut rows, "two");
    key(&mut app, KeyCode::Down);
    assert_eq!(text(&app, "editor"), "two");
    assert_eq!(rows.sorted(), ["one", "two"]);
}

#[test]
fn a_pulled_draft_ends_with_a_clear_or_a_send_at_once() {
    let inputs: [fn(&mut Client); 2] = [
        |app| ctrl(app, 'u'),
        |app| {
            key(app, KeyCode::Enter);
        },
    ];
    for input in inputs {
        let mut rows = Rows::with(&[(BRYN, "notes", "two")]);
        let mut app = client(&mut rows);
        open(&mut app, &mut rows, Some(BRYN));
        pull(&mut app, &mut rows, "two");
        assert_eq!(text(&app, "editor"), "two");
        input(&mut app);
        rows.run(&mut app);
        assert_eq!((text(&app, "editor").as_str(), rows.only()), ("", None));
    }
}

/// Moves the input focus to the other editor of [`TWO_EDITORS`].
fn next_editor(app: &mut Client) {
    press(app, KeyCode::Char('e'), Modifiers::ALT);
}

#[test]
fn an_edited_entry_of_the_history_keeps_the_text_before_the_walk() {
    let mut rows = Rows::with(&[(BRYN, "notes", "two")]);
    let mut app = with_history(&mut rows, &["old"]);
    type_text(&mut app, "one");
    key(&mut app, KeyCode::Up);
    type_text(&mut app, "x");
    open(&mut app, &mut rows, Some(BRYN));
    pull(&mut app, &mut rows, "two");
    assert_eq!(rows.sorted(), ["two", "xold"]);
    key(&mut app, KeyCode::Up);
    assert_eq!(text(&app, "editor"), "one");
}

#[test]
fn a_pull_and_a_delete_keep_the_text_of_a_walk_in_another_editor() {
    let changes: [fn(&mut Client, &mut Rows); 2] = [
        |app, rows| {
            open(app, rows, Some(BRYN));
            pull(app, rows, "two");
        },
        |app, rows| {
            type_text(app, "two");
            next_editor(app);
            open(app, rows, None);
            ctrl(app, 'x');
            enter(app, rows);
            key(app, KeyCode::Escape);
            next_editor(app);
        },
    ];
    for change in changes {
        let mut rows = Rows::with(&[(BRYN, "notes", "two")]);
        let mut app = client_with(&mut rows, TWO_EDITORS);
        let sent = send(&mut app, "old");
        update(&mut app, Msg::Reply(taken(&sent)));
        type_text(&mut app, "one");
        key(&mut app, KeyCode::Up);
        next_editor(&mut app);
        change(&mut app, &mut rows);
        next_editor(&mut app);
        assert_eq!(app.focused(), Some(ARIA));
        // The send of the entry ends the draft `one`, so only the history has it.
        key(&mut app, KeyCode::Enter);
        key(&mut app, KeyCode::Up);
        key(&mut app, KeyCode::Up);
        let shown = [text(&app, "editor"), text(&app, "notes")];
        assert!(shown.contains(&"one".to_owned()), "{shown:?}");
    }
}

#[test]
fn an_open_history_search_shows_the_text_that_a_pull_or_a_delete_adds() {
    let starts: [fn(&mut Client, &mut Rows); 2] = [
        |app, rows| open(app, rows, Some(BRYN)),
        |app, rows| {
            next_editor(app);
            open(app, rows, None);
            select(app, "xold");
            ctrl(app, 'x');
        },
    ];
    for start in starts {
        let mut rows = Rows::with(&[(BRYN, "notes", "two")]);
        let mut app = client_with(&mut rows, TWO_EDITORS);
        let sent = send(&mut app, "old");
        update(&mut app, Msg::Reply(taken(&sent)));
        // The search opens with the text of the editor, which is `xold` in the pull.
        type_text(&mut app, "one xold");
        key(&mut app, KeyCode::Up);
        type_text(&mut app, "x");
        start(&mut app, &mut rows);
        key(&mut app, KeyCode::Enter);
        key(&mut app, KeyCode::Escape);
        ctrl(&mut app, 'r');
        assert_eq!(title(&app), Some("History"));
        let has_one = |shown: &[String]| shown.iter().any(|row| row.contains("one"));
        let before = list(&mut app);
        assert!(!has_one(&before), "{before:?}");
        rows.run(&mut app);
        let after = list(&mut app);
        assert!(has_one(&after), "{after:?}");
    }
}

/// A client with the list open on the draft `two` of `notes`. The layout then shows `notes`, and
/// the file did not give its draft yet.
fn with_a_new_editor(rows: &mut Rows, before: fn(&mut Client)) -> Client {
    let mut app = client_with(rows, ONE_EDITOR);
    open(&mut app, rows, None);
    before(&mut app);
    set_layout(&mut app, TWO_EDITORS);
    update(&mut app, Msg::Tick(NOON));
    key(&mut app, KeyCode::Enter);
    rows.run(&mut app);
    app
}

#[test]
fn a_pull_waits_for_the_draft_of_a_new_editor() {
    let mut rows = Rows::with(&[(ARIA, "notes", "two")]);
    let mut app = with_a_new_editor(&mut rows, |_| ());
    let texts = |app: &Client| [text(app, "editor"), text(app, "notes")];
    assert_eq!(texts(&app), ["", "two"]);
    pull(&mut app, &mut rows, "two");
    assert_eq!(texts(&app), ["two", ""]);
    save(&mut app, &mut rows);
    assert_eq!(rows.texts(), [(id(ARIA), "editor", "two")]);
}

#[test]
fn a_delete_waits_for_the_draft_of_a_new_editor() {
    let mut rows = Rows::with(&[(ARIA, "notes", "two")]);
    let mut app = with_a_new_editor(&mut rows, |app| ctrl(app, 'x'));
    assert_eq!(
        (text(&app, "notes").as_str(), rows.only()),
        ("two", Some("two"))
    );
    ctrl(&mut app, 'x');
    enter(&mut app, &mut rows);
    assert_eq!((text(&app, "notes").as_str(), rows.only()), ("", None));
}

#[test]
fn another_id_of_a_world_that_has_drafts_under_both() {
    let mut rows = Rows::with(&[(ARIA, "notes", "one")]);
    rows.add(other_id(ARIA), "notes", "two", 1);
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, Some(ARIA));
    assert_eq!(list(&mut app).len(), 1);
    update(&mut app, Msg::Client(reset_to(0, 0)));
    let aria = world_as(ARIA, other_id(ARIA));
    update(&mut app, Msg::Listed(Ok(vec![aria, world_of(BRYN)])));
    assert_eq!(
        list(&mut app),
        ["notes  1000 d ago  one", "notes  999 d ago   two"]
    );
}

/// Opens the list and starts the pull of its last row. The file does not answer yet.
fn start_pull(app: &mut Client, rows: &mut Rows, arg: Option<&str>) {
    open(app, rows, arg);
    key(app, KeyCode::Enter);
}

#[test]
fn a_text_that_comes_during_the_pull() {
    let mut rows = Rows::with(&[(BRYN, "notes", "two")]);
    let mut app = client(&mut rows);
    let sent = send(&mut app, "three");
    start_pull(&mut app, &mut rows, Some(BRYN));
    refuse(&mut app, &sent);
    rows.run(&mut app);
    assert_eq!(text(&app, "editor"), "two\nthree");
    save(&mut app, &mut rows);
    assert_eq!(rows.only(), Some("two\nthree"));
}

#[test]
fn no_save_names_the_old_draft_during_a_pull() {
    let mut rows = Rows::with(&[(BRYN, "notes", "two")]);
    let mut app = client(&mut rows);
    let sent = send(&mut app, "three");
    type_text(&mut app, "one");
    open(&mut app, &mut rows, Some(BRYN));
    key(&mut app, KeyCode::Enter);
    let pull = app.take_draft_steps();
    assert!(matches!(pull[..], [DraftStep::Pull { .. }]), "{pull:?}");
    refuse(&mut app, &sent);
    app.take_draft_waits();
    update(&mut app, Msg::Drafts);
    assert_eq!(app.take_draft_steps(), []);
    for step in pull {
        let answer = rows.answer(step);
        app.answer_draft(answer);
    }
    // The new text of the editor waits for its save now.
    assert_eq!(app.take_draft_waits().len(), 1);
    save(&mut app, &mut rows);
    let live = text(&app, "editor");
    assert!(
        live.starts_with("two\n") && live.contains("three"),
        "{live}"
    );
    assert_eq!(rows.sorted(), ["one", &live]);
}

#[test]
fn a_held_enter() {
    let mut rows = Rows::with(&[(ARIA, "notes", "one"), (ARIA, "notes", "two")]);
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    key(&mut app, KeyCode::Enter);
    ctrl(&mut app, 'x');
    key(&mut app, KeyCode::Up);
    key(&mut app, KeyCode::Enter);
    rows.run(&mut app);
    assert_eq!(text(&app, "editor"), "two");
    assert_eq!(rows.sorted(), ["one", "two"]);
}

#[test]
fn a_running_pull_takes_no_other_entry() {
    let mut rows = Rows::with(&[(BRYN, "notes", "two")]);
    let mut app = client(&mut rows);
    start_pull(&mut app, &mut rows, Some(BRYN));
    run(&mut app, "world-next", None);
    assert_eq!(app.focused(), Some(ARIA));
    rows.run(&mut app);
    assert_eq!(
        (title(&app), text(&app, "editor")),
        (None, "two".to_owned())
    );
}

#[tokio::test]
async fn a_quit_during_the_pull() {
    let mut rows = Rows::with(&[(BRYN, "notes", "two")]);
    let mut app = client(&mut rows);
    let sent = send(&mut app, "three");
    type_text(&mut app, "one");
    start_pull(&mut app, &mut rows, Some(BRYN));
    refuse(&mut app, &sent);
    assert_eq!(rows.quit(&mut app).await, None);
    let texts = rows.sorted();
    assert_eq!(texts.len(), 3, "{texts:?}");
    assert!(
        texts.contains(&"one") && texts.contains(&"two"),
        "{texts:?}"
    );
    assert!(texts.iter().any(|text| text.contains("three")), "{texts:?}");
}

#[tokio::test]
async fn a_quit_during_the_pull_with_no_new_text() {
    let mut rows = Rows::with(&[(BRYN, "notes", "two")]);
    let mut app = client(&mut rows);
    type_text(&mut app, "one");
    start_pull(&mut app, &mut rows, Some(BRYN));
    assert_eq!(rows.quit(&mut app).await, None);
    assert_eq!(rows.sorted(), ["one", "two"]);
}

#[tokio::test]
async fn a_quit_during_the_pull_after_a_clear() {
    // The old text ends if the pull does not work. If it works, the old text stays a draft.
    let cases = [
        (DraftHolder::Another, vec!["two"]),
        (DraftHolder::Nobody, vec!["one", "two"]),
    ];
    for (holder, left) in cases {
        let mut rows = Rows::with(&[(BRYN, "notes", "two")]);
        let mut app = client(&mut rows);
        type_text(&mut app, "one");
        start_pull(&mut app, &mut rows, Some(BRYN));
        rows.row("two").holder = holder;
        key(&mut app, KeyCode::Escape);
        ctrl(&mut app, 'u');
        assert_eq!(text(&app, "editor"), "");
        assert_eq!(rows.quit(&mut app).await, None);
        assert_eq!(rows.sorted(), left);
    }
}

#[test]
fn two_clients() {
    let mut rows = one_and_two();
    let mut first = client(&mut rows);
    let mut second = client(&mut rows);
    open(&mut first, &mut rows, None);
    open(&mut second, &mut rows, None);
    pull(&mut first, &mut rows, "one");
    rows.row("one").holder = DraftHolder::Another;
    pull(&mut second, &mut rows, "one");
    assert_eq!(
        (text(&first, "editor"), text(&second, "editor")),
        ("one".to_owned(), String::new())
    );
}

#[test]
fn esc_during_the_pull() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    start_pull(&mut app, &mut rows, None);
    key(&mut app, KeyCode::Escape);
    assert_eq!(title(&app), None);
    type_text(&mut app, "x");
    rows.run(&mut app);
    assert_eq!(text(&app, "editor"), "one\nx");
    // A new list stays open.
    start_pull(&mut app, &mut rows, Some(BRYN));
    key(&mut app, KeyCode::Escape);
    run(&mut app, "draft-list", None);
    rows.run(&mut app);
    assert_eq!(title(&app), Some("Drafts: alpha/aria"));
}

#[test]
fn a_rename_of_the_editor_during_the_pull() {
    let mut rows = Rows::with(&[(BRYN, "notes", "two")]);
    let mut app = client_with(&mut rows, TWO_EDITORS);
    press(&mut app, KeyCode::Char('e'), Modifiers::ALT);
    start_pull(&mut app, &mut rows, Some(BRYN));
    key(&mut app, KeyCode::Escape);
    run(&mut app, "block-rename", Some("notes log"));
    rows.run(&mut app);
    assert_eq!(text(&app, "log"), "two");
    save(&mut app, &mut rows);
    assert_eq!(rows.texts(), [(id(ARIA), "log", "two")]);
}

#[test]
fn another_id_of_the_world_during_the_pull() {
    let mut rows = Rows::with(&[(BRYN, "notes", "two")]);
    let mut app = client(&mut rows);
    start_pull(&mut app, &mut rows, Some(BRYN));
    update(&mut app, Msg::Client(reset_to(0, 0)));
    let aria = world_as(ARIA, other_id(ARIA));
    update(&mut app, Msg::Listed(Ok(vec![aria, world_of(BRYN)])));
    rows.run(&mut app);
    assert_eq!(text_in(&app, Some(other_id(ARIA)), "editor"), "two");
    save(&mut app, &mut rows);
    assert_eq!(rows.texts(), [(other_id(ARIA), "editor", "two")]);
}

#[test]
fn an_editor_of_another_world() {
    let mut rows = Rows::default();
    let mut app = client(&mut rows);
    go(&mut app, &mut rows, BRYN);
    type_text(&mut app, "two");
    go(&mut app, &mut rows, ARIA);
    // The client did not save this text yet, and the list shows it.
    open(&mut app, &mut rows, Some(BRYN));
    pull(&mut app, &mut rows, "two");
    assert_eq!(text(&app, "editor"), "two");
    go(&mut app, &mut rows, BRYN);
    assert_eq!(text(&app, "editor"), "");
    save(&mut app, &mut rows);
    assert_eq!(rows.texts(), [(id(ARIA), "editor", "two")]);
}

#[test]
fn an_editor_that_the_layout_does_not_show() {
    let mut rows = Rows::with(&[(ARIA, "notes", "two")]);
    let mut app = client_with(&mut rows, TWO_EDITORS);
    assert_eq!(text(&app, "notes"), "two");
    set_layout(&mut app, ONE_EDITOR);
    draw(&mut app);
    open(&mut app, &mut rows, None);
    pull(&mut app, &mut rows, "two");
    set_layout(&mut app, TWO_EDITORS);
    rows.run(&mut app);
    assert_eq!(
        (text(&app, "editor"), text(&app, "notes")),
        ("two".to_owned(), String::new())
    );
    assert_eq!(rows.only(), Some("two"));
}

/// A client whose editor `notes` holds a saved `two` and then a text over the limit, and whose
/// editor `editor` has the input focus.
fn with_a_large_text(rows: &mut Rows) -> (Client, String) {
    let mut app = client_with(rows, TWO_EDITORS);
    press(&mut app, KeyCode::Char('e'), Modifiers::ALT);
    type_text(&mut app, "two");
    save(&mut app, rows);
    paste(&mut app, &"a".repeat(DRAFT_MAX + 1 - "two".len()));
    let large = text(&app, "notes");
    assert_eq!(large.len(), DRAFT_MAX + 1);
    press(&mut app, KeyCode::Char('e'), Modifiers::ALT);
    save(&mut app, rows);
    (app, large)
}

#[test]
fn a_text_over_the_limit_moves() {
    let mut rows = Rows::default();
    let (mut app, large) = with_a_large_text(&mut rows);
    open(&mut app, &mut rows, None);
    pull(&mut app, &mut rows, "two");
    assert_eq!(text(&app, "editor"), large);
    assert_eq!(text(&app, "notes"), "");
}

#[test]
fn the_other_editor_shows_an_entry_of_the_history() {
    let mut rows = Rows::default();
    let mut app = client_with(&mut rows, TWO_EDITORS);
    let sent = send(&mut app, "old");
    update(&mut app, Msg::Reply(taken(&sent)));
    press(&mut app, KeyCode::Char('e'), Modifiers::ALT);
    type_text(&mut app, "two");
    key(&mut app, KeyCode::Up);
    assert_eq!(text(&app, "notes"), "old");
    press(&mut app, KeyCode::Char('e'), Modifiers::ALT);
    open(&mut app, &mut rows, None);
    pull(&mut app, &mut rows, "two");
    assert_eq!(
        (text(&app, "editor"), text(&app, "notes")),
        ("two".to_owned(), String::new())
    );
}

// A pull that does not work.

#[test]
fn a_pull_of_a_draft_in_use() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    rows.row("one").holder = DraftHolder::Another;
    enter(&mut app, &mut rows);
    assert_eq!(
        app.alert().as_deref(),
        Some("another client uses this draft")
    );
    assert_eq!(text(&app, "editor"), "");
    // The list loaded the drafts again.
    assert_eq!(list(&mut app), ["notes  in use  one"]);
}

#[test]
fn a_pull_of_a_draft_that_is_gone() {
    let mut rows = Rows::with(&[(ARIA, "notes", "two"), (ARIA, "notes", "one")]);
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    rows.all.retain(|row| row.text != "one");
    enter(&mut app, &mut rows);
    assert_eq!(app.alert().as_deref(), Some("this draft is gone"));
    assert_eq!(list(&mut app), ["notes  1000 d ago  two"]);
}

#[test]
fn a_pull_with_a_text_that_is_not_saved() {
    let mut rows = Rows::with(&[(BRYN, "notes", "two")]);
    let mut app = client(&mut rows);
    type_text(&mut app, "one");
    rows.fails = true;
    open(&mut app, &mut rows, Some(BRYN));
    pull(&mut app, &mut rows, "two");
    assert_eq!(text(&app, "editor"), "one");
    assert!(app.modal().is_some());
    let alert = app.alert().expect("a warning");
    assert!(alert.ends_with("the disk is full"), "{alert}");
    // The text is still saved when the file takes writes again.
    rows.fails = false;
    enter(&mut app, &mut rows);
    assert_eq!(
        (text(&app, "editor"), rows.sorted()),
        ("two".to_owned(), vec!["one", "two"])
    );
}

#[test]
fn a_pull_into_a_text_over_the_limit() {
    let mut rows = Rows::with(&[(BRYN, "notes", "two")]);
    let mut app = client(&mut rows);
    paste(&mut app, &"a".repeat(DRAFT_MAX + 1));
    open(&mut app, &mut rows, Some(BRYN));
    // The warning of the save before the list goes first.
    update(&mut app, Msg::Tick(NOON + HOUR));
    assert_eq!(app.alert(), None);
    pull(&mut app, &mut rows, "two");
    assert_eq!(text(&app, "editor").len(), DRAFT_MAX + 1);
    assert!(list(&mut app)[0].ends_with("two"));
    let warning = mu_model::draft_too_large(&block("editor"));
    assert_eq!(app.alert(), Some(warning));
}

#[test]
fn a_text_that_comes_during_a_pull_that_fails() {
    let mut rows = Rows::with(&[(BRYN, "notes", "two")]);
    let mut app = client(&mut rows);
    let sent = send(&mut app, "three");
    start_pull(&mut app, &mut rows, Some(BRYN));
    refuse(&mut app, &sent);
    rows.row("two").holder = DraftHolder::Another;
    rows.run(&mut app);
    assert_eq!(text(&app, "editor"), "three");
    save(&mut app, &mut rows);
    assert_eq!(rows.sorted(), ["three", "two"]);
}

// The delete.

#[test]
fn a_delete() {
    let mut rows = Rows::with(&[(ARIA, "notes", "one"), (ARIA, "notes", "two")]);
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    select(&mut app, "one");
    ctrl(&mut app, 'x');
    let shown = list(&mut app);
    assert_eq!(shown[0], "notes  1000 d ago  Enter deletes this: one");
    let row = search_row(&mut app);
    assert!(row.ends_with("any other key keeps the draft"), "{row}");
    enter(&mut app, &mut rows);
    assert_eq!(list(&mut app), ["notes  1000 d ago  two"]);
    assert_eq!(
        (rows.only(), text(&app, "editor")),
        (Some("two"), String::new())
    );
}

#[test]
fn a_held_key() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    for _ in 0..5 {
        ctrl(&mut app, 'x');
        rows.run(&mut app);
    }
    assert!(list(&mut app)[0].contains("Enter deletes this: one"));
    assert_eq!(rows.all.len(), 2);
}

#[test]
fn esc_keeps_the_draft() {
    let mut rows = one_and_two();
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    ctrl(&mut app, 'x');
    key(&mut app, KeyCode::Escape);
    assert_eq!(list(&mut app), ["notes  1000 d ago  one"]);
    enter(&mut app, &mut rows);
    assert_eq!(text(&app, "editor"), "one");
}

#[test]
fn another_key_keeps_the_draft() {
    let mut rows = Rows::with(&[(ARIA, "notes", "one"), (ARIA, "notes", "two")]);
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    ctrl(&mut app, 'x');
    key(&mut app, KeyCode::Up);
    let shown = list(&mut app);
    assert!(!shown.concat().contains("Enter"), "{shown:?}");
    enter(&mut app, &mut rows);
    assert_eq!(
        (text(&app, "editor"), rows.all.len()),
        ("one".to_owned(), 2)
    );
}

/// An input of the terminal, by a name for a failure.
type Input = (String, Box<dyn Fn(&mut Client)>);

/// Each default key of the modal context but the ones of `modal-run` and `draft-delete`. Also a
/// character, a paste, a key with no binding, a click and the wheel.
fn other_inputs() -> Vec<Input> {
    let keymap = Keymap::modal();
    let keys = keymap
        .chords()
        .filter(|(_, bound)| !["modal-run", "draft-delete"].contains(&bound.entry.entry().name));
    let mut inputs: Vec<Input> = keys
        .map(|(chord, _)| -> Input {
            let run = move |app: &mut Client| drop(press(app, chord.code, chord.modifiers));
            (format!("{chord:?}"), Box::new(run))
        })
        .collect();
    assert!(inputs.len() > 10);
    inputs.extend::<[Input; 6]>([
        ("a character".into(), Box::new(|app| type_text(app, "t"))),
        ("a paste".into(), Box::new(|app| paste(app, "t"))),
        (
            "a key with no binding".into(),
            Box::new(|app| ctrl(app, 'y')),
        ),
        (
            "a click".into(),
            Box::new(|app| wheel(app, MouseEventKind::Down(termina::event::MouseButton::Left))),
        ),
        (
            "the wheel up".into(),
            Box::new(|app| wheel(app, MouseEventKind::ScrollUp)),
        ),
        (
            "the wheel down".into(),
            Box::new(|app| wheel(app, MouseEventKind::ScrollDown)),
        ),
    ]);
    inputs
}

/// Only `modal-run` deletes a draft.
#[test]
fn no_other_key_deletes() {
    for (name, input) in other_inputs() {
        let mut rows = Rows::with(&[(ARIA, "notes", "tone"), (ARIA, "notes", "two")]);
        let mut app = client(&mut rows);
        open(&mut app, &mut rows, None);
        ctrl(&mut app, 'x');
        input(&mut app);
        rows.run(&mut app);
        assert_eq!(rows.sorted(), ["tone", "two"], "{name}");
        if app.modal().is_some() {
            enter(&mut app, &mut rows);
        }
        assert_eq!(rows.sorted(), ["tone", "two"], "{name} and Enter");
    }
}

#[test]
fn a_character_and_a_paste_keep_the_draft() {
    let inputs: [fn(&mut Client); 2] = [|app| type_text(app, "t"), |app| paste(app, "t")];
    for input in inputs {
        let mut rows = one_and_two();
        let mut app = client(&mut rows);
        open(&mut app, &mut rows, Some("*"));
        select(&mut app, "two");
        ctrl(&mut app, 'x');
        input(&mut app);
        enter(&mut app, &mut rows);
        assert_eq!(text(&app, "editor"), "two");
        assert_eq!(rows.sorted(), ["one", "two"]);
    }
}

#[test]
fn a_delete_of_a_draft_in_use() {
    let mut rows = one_and_two();
    rows.row("one").holder = DraftHolder::Another;
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    ctrl(&mut app, 'x');
    assert_eq!(list(&mut app), ["notes  in use  one"]);
    assert_eq!(
        app.alert().as_deref(),
        Some("another client uses this draft")
    );
}

#[test]
fn a_delete_of_a_draft_that_another_client_changed() {
    let mut rows = Rows::with(&[(ARIA, "notes", "one")]);
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    rows.row("one").text = "two".to_owned();
    ctrl(&mut app, 'x');
    enter(&mut app, &mut rows);
    assert_eq!(
        app.alert().as_deref(),
        Some("another client changed this draft")
    );
    assert_eq!(list(&mut app), ["notes  1000 d ago  two"]);
    assert_eq!(rows.only(), Some("two"));
}

#[test]
fn the_selection_stays_near_a_deleted_row() {
    let texts = ["t0", "t1", "t2", "t3"];
    let drafts = texts.map(|text| (ARIA, "notes", text));
    let mut rows = Rows::with(&drafts);
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    let selected = |app: &Client| {
        let list = app.modal().and_then(Modal::draft_list);
        list.expect("the list").selected()
    };
    select(&mut app, "t1");
    ctrl(&mut app, 'x');
    enter(&mut app, &mut rows);
    // The row of `t2` is now at the place of `t1`.
    assert_eq!(selected(&app), Some(1));
    key(&mut app, KeyCode::Down);
    ctrl(&mut app, 'x');
    enter(&mut app, &mut rows);
    assert_eq!(selected(&app), Some(1));
    assert_eq!(rows.sorted(), ["t0", "t2"]);
}

/// A client on the world of Aria. The editor of Bryn holds the saved draft `two`.
fn with_two_in_bryn(rows: &mut Rows) -> Client {
    let mut app = client(rows);
    go(&mut app, rows, BRYN);
    type_text(&mut app, "two");
    save(&mut app, rows);
    go(&mut app, rows, ARIA);
    app
}

fn delete_two(app: &mut Client, rows: &mut Rows) {
    select(app, "two");
    ctrl(app, 'x');
    enter(app, rows);
}

#[tokio::test]
async fn a_delete_of_a_draft_of_another_editor() {
    let mut rows = Rows::default();
    let mut app = with_two_in_bryn(&mut rows);
    open(&mut app, &mut rows, Some(BRYN));
    delete_two(&mut app, &mut rows);
    go(&mut app, &mut rows, BRYN);
    assert_eq!(text(&app, "editor"), "");
    assert_eq!(rows.quit(&mut app).await, None);
    let mut app = restart(&mut rows);
    go(&mut app, &mut rows, BRYN);
    assert_eq!((text(&app, "editor"), rows.only()), (String::new(), None));
}

/// The list of the drafts of Bryn, whose editor then changes to `three` and `two` through a refused
/// text. The client saves that text if `is_saved`.
fn a_text_comes_back(rows: &mut Rows, is_saved: bool) -> (Client, String) {
    let mut app = client(rows);
    go(&mut app, rows, BRYN);
    let sent = send(&mut app, "three");
    type_text(&mut app, "two");
    save(&mut app, rows);
    go(&mut app, rows, ARIA);
    open(&mut app, rows, Some(BRYN));
    refuse(&mut app, &sent);
    if is_saved {
        save(&mut app, rows);
    }
    let live = text_in(&app, Some(id(BRYN)), "editor");
    assert!(live.contains("three"), "{live}");
    (app, live)
}

#[test]
fn a_text_that_came_back() {
    for is_saved in [false, true] {
        let mut rows = Rows::default();
        let (mut app, live) = a_text_comes_back(&mut rows, is_saved);
        delete_two(&mut app, &mut rows);
        assert_eq!(text_in(&app, Some(id(BRYN)), "editor"), live, "{is_saved}");
        save(&mut app, &mut rows);
        assert_eq!(rows.only(), Some(live.as_str()), "{is_saved}");
    }
}

#[tokio::test]
async fn a_quit_during_a_delete_keeps_a_text_that_came_back() {
    let mut rows = Rows::default();
    let (mut app, live) = a_text_comes_back(&mut rows, true);
    select(&mut app, "two");
    ctrl(&mut app, 'x');
    key(&mut app, KeyCode::Enter);
    assert_eq!(rows.quit(&mut app).await, None);
    assert_eq!(rows.only(), Some(live.as_str()));
}

#[test]
fn a_second_enter_before_the_answer() {
    let mut rows = Rows::with(&[(ARIA, "notes", "one"), (ARIA, "notes", "two")]);
    let mut app = client(&mut rows);
    open(&mut app, &mut rows, None);
    ctrl(&mut app, 'x');
    key(&mut app, KeyCode::Enter);
    key(&mut app, KeyCode::Enter);
    rows.run(&mut app);
    // A second step would get the answer that the draft is gone.
    assert_eq!(app.alert(), None);
    assert_eq!(
        (rows.only(), text(&app, "editor")),
        (Some("one"), String::new())
    );
}

#[test]
fn a_delete_that_fails() {
    let mut rows = Rows::default();
    let mut app = with_two_in_bryn(&mut rows);
    open(&mut app, &mut rows, Some(BRYN));
    rows.fails = true;
    delete_two(&mut app, &mut rows);
    assert_eq!(text_in(&app, Some(id(BRYN)), "editor"), "two");
    assert_eq!(
        app.alert().as_deref(),
        Some("the draft is not deleted: the disk is full")
    );
    assert_eq!(list(&mut app), ["editor  now  two"]);
}
