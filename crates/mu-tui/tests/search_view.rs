//! The search view: the lines of one world, the find of its search text, its keys and its box.

use std::collections::VecDeque;

use jiff::tz::TimeZone;
use mu_client::{ClientEvent, ResetCause, StreamsVersion};
use mu_config::KeyContext;
use mu_config::ansi::plain;
use mu_config::matching::Query;
use mu_model::{SearchFrom, SearchKinds};
use mu_proto::{
    Event, EventKind, GetClientConfigResponse, QuoteValues, SearchLinesResponse, Source, World,
    WorldState,
};
use mu_tui::EntryId;
use mu_tui::modal::Modal;
use mu_tui::search_view::SearchView;
use mu_tui::view;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::{Buffer, Cell};
use ratatui::layout::Rect;
use ratatui::style::Modifier;
use termina::Event as TermEvent;
use termina::event::{KeyCode, Modifiers};

use support::{
    Client, Effect, Msg, bind_keys, game_line, press, sends_of, type_lines, type_text, update,
    world_of, xterm,
};

mod support;

const ARIA: &str = "alpha/aria";
const BRYN: &str = "beta/bryn";

/// The time `hour`:`minute` UTC of the day `year`-`month`-`day`, in milliseconds since the Unix
/// epoch.
fn utc(year: i16, month: i8, day: i8, hour: i8, minute: i8) -> i64 {
    let time = jiff::civil::date(year, month, day).at(hour, minute, 0, 0);
    let time = time.to_zoned_datetime(TimeZone::UTC).expect("a time");
    time.timestamp().as_millisecond()
}

/// The journal of a test: its events, the oldest first. The event at the place `n` has the
/// number `n + 1`.
#[derive(Debug, Default)]
struct Journal {
    events: Vec<Event>,
}

impl Journal {
    fn add(mut self, world: &str, kind: EventKind, source: Source, text: &str) -> Self {
        let seq = self.events.len() as u64 + 1;
        self.events.push(Event {
            seq,
            world: world.to_owned(),
            kind: kind.into(),
            source: source.into(),
            text: text.to_owned(),
            time_ms: i64::try_from(seq).expect("a small number") * 1000,
            ..Default::default()
        });
        self
    }

    /// This journal and then the line `text` of the game of `world`.
    fn game(self, world: &str, text: &str) -> Self {
        self.add(world, EventKind::EVENT_KIND_LINE, Source::SOURCE_GAME, text)
    }

    /// This journal and then the line `text` of the game of `world`, which a rule of the server
    /// put into the stream `stream`. So it is no IC line.
    fn game_in(self, world: &str, stream: &str, text: &str) -> Self {
        let mut journal = self.game(world, text);
        let event = journal.events.last_mut().expect("an event");
        event.streams = vec![stream.to_owned()];
        journal
    }

    /// This journal and then the text `text` that the player sent to `world`.
    fn sent(self, world: &str, text: &str) -> Self {
        let kind = EventKind::EVENT_KIND_INPUT;
        self.add(world, kind, Source::SOURCE_PLAYER, text)
    }

    /// This journal with `time_ms` as the time of its newest event.
    fn at(mut self, time_ms: i64) -> Self {
        self.events.last_mut().expect("an event").time_ms = time_ms;
        self
    }

    /// The lines `t<first>` to `t<last>` of the game of `alpha/aria`.
    fn numbered(first: u64, last: u64) -> Self {
        (first..=last).fold(Self::default(), |journal, at| {
            journal.game(ARIA, &format!("t{at}"))
        })
    }

    /// The answer of the server to the call `call`.
    fn answer(&self, call: &Effect) -> SearchLinesResponse {
        let Effect::SearchLines {
            world,
            query,
            kinds,
            from,
            limit,
        } = call
        else {
            panic!("no call of a search: {call:?}");
        };
        let query = Query::new(query);
        let fits = |event: &Event| {
            let sent = event.kind.as_known() == Some(EventKind::EVENT_KIND_INPUT);
            let main = event.streams.is_empty() || event.streams.iter().any(|it| it == "main");
            let kind = match kinds {
                SearchKinds::All => true,
                SearchKinds::Game => !sent,
                SearchKinds::Ic => !sent && main,
                SearchKinds::Sent => sent,
            };
            let world = world.as_ref().is_none_or(|world| *world == event.world);
            kind && world && query.find(&plain(&event.text)).is_some()
        };
        let read: Vec<&Event> = match from {
            SearchFrom::Newest => self.events.iter().rev().collect(),
            SearchFrom::Before(seq) => {
                let older = self.events.iter().rev();
                older.filter(|event| event.seq < *seq).collect()
            }
            SearchFrom::After(seq) => {
                let newer = self.events.iter();
                newer.filter(|event| event.seq > *seq).collect()
            }
        };
        let mut answer = SearchLinesResponse {
            journal_id: "j".to_owned(),
            ..Default::default()
        };
        for event in read {
            if answer.events.len() == *limit as usize {
                // The call stopped at its limit, with lines left to read.
                answer.next = answer.events.last().map_or(0, |last| last.seq);
                answer.reached_time_ms = answer.events.last().map_or(0, |last| last.time_ms);
                return answer;
            }
            answer.reached_time_ms = event.time_ms;
            if fits(event) {
                answer.events.push(event.clone());
            }
        }
        answer
    }
}

/// Answers each call of a search in `effects` from `journal`, and each call that an answer
/// starts. Gives the other effects.
fn serve(app: &mut Client, journal: &Journal, effects: Vec<Effect>) -> Vec<Effect> {
    let mut rest = Vec::new();
    let mut waiting: VecDeque<Effect> = effects.into();
    while let Some(effect) = waiting.pop_front() {
        if matches!(effect, Effect::SearchLines { .. }) {
            let answer = Box::new(journal.answer(&effect));
            waiting.extend(update(app, Msg::Searched(Ok(answer))));
        } else {
            rest.push(effect);
        }
    }
    rest
}

/// `app` on a screen of `width` by `height`, after a draw.
fn draw_at(app: &mut Client, width: u16, height: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| view(app, frame)).unwrap();
    terminal.backend().buffer().clone()
}

fn draw(app: &mut Client) -> Buffer {
    draw_at(app, 80, 24)
}

/// The model of `worlds` on a screen of 80 by 24, with the times in `zone`.
fn client_in(zone: TimeZone, worlds: &[&str]) -> Client {
    let app = Client::new(worlds.iter().map(ToString::to_string)).with_time_zone(zone);
    let mut app = support::clocked(app);
    draw(&mut app);
    app
}

/// The warning of a call that failed because the server is gone.
const FAILED: &str = "the search failed: the server is gone";

/// The model of `worlds` on a screen of 80 by 24.
fn client_of(worlds: &[&str]) -> Client {
    client_in(TimeZone::UTC, worlds)
}

/// The model of the world `alpha/aria` on a screen of 80 by 24.
fn client() -> Client {
    client_of(&[ARIA])
}

/// The model of the world `alpha/aria`, whose line break is `%r`.
fn with_a_line_break() -> Client {
    let mut app = client();
    let world = World {
        line_break: Some("%r".to_owned()),
        ..world_of(ARIA)
    };
    update(&mut app, Msg::Listed(Ok(vec![world])));
    app
}

/// Presses `code` with `modifiers`, with the answers of `journal`. A key can only ask for the
/// pause before the ghost text.
fn chord(app: &mut Client, journal: &Journal, code: KeyCode, modifiers: Modifiers) {
    let effects = press(app, code, modifiers);
    let rest = serve(app, journal, effects);
    assert!(rest.iter().all(support::is_ghost_wait), "{rest:?}");
}

fn key(app: &mut Client, journal: &Journal, code: KeyCode) {
    chord(app, journal, code, Modifiers::NONE);
}

fn ctrl(app: &mut Client, journal: &Journal, c: char) {
    chord(app, journal, KeyCode::Char(c), Modifiers::CONTROL);
}

/// Types each character of `text`, with the answers of `journal`.
fn typed(app: &mut Client, journal: &Journal, text: &str) {
    for c in text.chars() {
        key(app, journal, KeyCode::Char(c));
    }
}

/// Pastes `text`, with the answers of `journal`.
fn paste(app: &mut Client, journal: &Journal, text: &str) {
    let effects = update(app, Msg::Terminal(TermEvent::Paste(text.to_owned())));
    let rest = serve(app, journal, effects);
    assert!(rest.iter().all(support::is_ghost_wait), "{rest:?}");
}

/// The open search view.
fn found(app: &Client) -> &SearchView {
    let view = app.modal().and_then(Modal::search_view);
    view.expect("an open search view")
}

/// The text of the selected line of the open search view.
fn selected(app: &Client) -> Option<&str> {
    found(app).selected_line().map(|line| line.text.as_str())
}

/// The title of the open modal.
fn title(app: &Client) -> Option<&str> {
    app.modal().map(Modal::title)
}

/// The model of `alpha/aria` with the search view open on `journal`.
fn opened(journal: &Journal) -> Client {
    let mut app = client();
    ctrl(&mut app, journal, 'f');
    assert_eq!(title(&app), Some("Search"));
    app
}

/// The model of `alpha/aria` with the search view open on `journal`, with the search text
/// `text`.
fn searched(journal: &Journal, text: &str) -> Client {
    let mut app = opened(journal);
    typed(&mut app, journal, text);
    app
}

/// The area of the open modal on `buffer`.
fn box_of(app: &Client, buffer: &Buffer) -> Rect {
    app.modal().expect("a modal").area(buffer.area)
}

/// The rows of the box of the open modal on `buffer`.
fn box_rows(app: &Client, buffer: &Buffer) -> Vec<String> {
    let area = box_of(app, buffer);
    (area.y..area.bottom())
        .map(|y| support::row_of(buffer, y, area.x..area.right()))
        .collect()
}

/// The top row of the frame of the open modal of `app`.
fn top_row(app: &mut Client) -> String {
    let buffer = draw(app);
    box_rows(app, &buffer).remove(0)
}

/// The rows inside the box on `buffer` from the top, less `below` rows at the bottom, with no
/// frame, no padding and no empty row.
fn inner_rows(app: &Client, buffer: &Buffer, below: u16) -> Vec<String> {
    let area = box_of(app, buffer);
    (area.y + 1..area.bottom() - 1 - below)
        .map(|y| support::row_of(buffer, y, area.x + 2..area.right() - 2))
        .filter(|row| !row.is_empty())
        .collect()
}

/// The rows of the lines of the search view of `app`, with no search row.
fn list_rows(app: &mut Client) -> Vec<String> {
    let buffer = draw(app);
    inner_rows(app, &buffer, 1)
}

/// The bottom row of the frame of the open modal of `app`.
fn bottom_row(app: &mut Client) -> String {
    let buffer = draw(app);
    box_rows(app, &buffer).pop().expect("the bottom row")
}

/// Whether each cell of `text` in the first row of `buffer` that holds it has the color and the
/// bold of `modal-match` of the built-in theme.
fn matched(buffer: &Buffer, text: &str) -> Vec<bool> {
    let y = row_with(buffer, text);
    columns_of(buffer, y, text)
        .map(|x| {
            let cell = &buffer[(x, y)];
            cell.fg == xterm(0x61, 0xaf, 0xef) && cell.modifier.contains(Modifier::BOLD)
        })
        .collect()
}

/// The journal with the lines `a dragon`, `two`, `a drake` and `four` of the game of
/// `alpha/aria`.
fn dragon_and_drake() -> Journal {
    Journal::default()
        .game(ARIA, "a dragon")
        .game(ARIA, "two")
        .game(ARIA, "a drake")
        .game(ARIA, "four")
}

/// The journal with the lines `Bob waves.` and `Bob pages: hi` of the game of `alpha/aria`, and
/// then the sent line `wave bob`. The line `Bob pages: hi` is in the stream `pages`.
fn bob() -> Journal {
    Journal::default()
        .game(ARIA, "Bob waves.")
        .game_in(ARIA, "pages", "Bob pages: hi")
        .sent(ARIA, "wave bob")
}

/// The rows of the pane `main` of `app` that are warning lines.
fn warnings(app: &mut Client) -> Vec<String> {
    let rows = support::block_rows(app, "main");
    rows.into_iter()
        .filter(|row| support::is_warning(row))
        .collect()
}

/// The journal with the lines `one`, `two` and `three` of the game of `alpha/aria`.
fn one_two_three() -> Journal {
    Journal::default()
        .game(ARIA, "one")
        .game(ARIA, "two")
        .game(ARIA, "three")
}

/// Presses `code` until the selection of the search view does not move.
fn to_the_end(app: &mut Client, journal: &Journal, code: KeyCode) {
    loop {
        let before = selected(app).map(str::to_owned);
        key(app, journal, code);
        if selected(app).map(str::to_owned) == before {
            return;
        }
    }
}

/// The search row of the search view of `app`, with no frame and no padding.
fn search_row(app: &mut Client) -> String {
    let buffer = draw(app);
    let area = box_of(app, &buffer);
    support::row_of(&buffer, area.bottom() - 2, area.x + 2..area.right() - 2)
}

/// The columns of the first `text` in the row `y` of `buffer`, for a text with one cell for each
/// character, after cells of that kind.
fn columns_of(buffer: &Buffer, y: u16, text: &str) -> std::ops::Range<u16> {
    let row = support::row_of(buffer, y, 0..buffer.area.width);
    let start = row
        .find(text)
        .unwrap_or_else(|| panic!("no {text} in {row}"));
    let start = u16::try_from(row[..start].chars().count()).expect("a column");
    start..start + u16::try_from(text.chars().count()).expect("a width")
}

/// The first row of `buffer` that holds `text`.
fn row_with(buffer: &Buffer, text: &str) -> u16 {
    let rows = 0..buffer.area.height;
    let holds = |y: &u16| support::row_of(buffer, *y, 0..buffer.area.width).contains(text);
    rows.into_iter()
        .find(holds)
        .unwrap_or_else(|| panic!("no row with {text}"))
}

// How the view opens.

#[test]
fn ctrl_f_opens_the_view() {
    let mut app = opened(&Journal::default());
    assert_eq!(search_row(&mut app), "> type to find");
}

#[test]
fn another_key_opens_the_view() {
    let mut app = client();
    bind_keys(
        &mut app,
        &[(KeyContext::Panes, &[("alt+s", "search-open")])],
    );
    let journal = Journal::default();
    chord(&mut app, &journal, KeyCode::Char('s'), Modifiers::ALT);
    assert_eq!(title(&app), Some("Search"));
}

#[test]
fn the_list_of_commands_opens_the_view() {
    let journal = Journal::default();
    let mut app = client();
    let modifiers = Modifiers::CONTROL.union(Modifiers::SHIFT);
    chord(&mut app, &journal, KeyCode::Char('p'), modifiers);
    assert_eq!(title(&app), Some("Commands"));
    typed(&mut app, &journal, "search-open");
    key(&mut app, &journal, KeyCode::Enter);
    key(&mut app, &journal, KeyCode::Enter);
    assert_eq!(title(&app), Some("Search"));
    assert_eq!(search_row(&mut app), "> type to find");
}

#[test]
fn the_text_of_the_editor_stays() {
    let journal = Journal::default();
    let mut app = client();
    type_text(&mut app, "draft");
    ctrl(&mut app, &journal, 'f');
    typed(&mut app, &journal, "x");
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!((title(&app), app.input()), (None, "draft".to_owned()));
}

#[test]
fn no_current_world() {
    let mut app = client_of(&[]);
    ctrl(&mut app, &Journal::default(), 'f');
    assert_eq!(title(&app), None);
    let warning = support::warning("there is no current world, so search-open opens no search");
    assert!(warnings(&mut app).contains(&warning));
}

#[test]
fn the_command_gives_the_text() {
    let journal = Journal::default()
        .game(ARIA, "The dragon enters the cave.")
        .game(ARIA, "two");
    let mut app = client();
    let effects = support::run_command(&mut app, "/search-open drag cav");
    let rest = serve(&mut app, &journal, effects);
    assert_eq!(sends_of(&rest), []);
    assert_eq!(search_row(&mut app), "> drag cav");
    assert_eq!(selected(&app), Some("The dragon enters the cave."));
    assert_eq!(app.input(), "");
}

// The entry `search-quote-open`.

#[test]
fn the_command_opens_the_view() {
    let journal = Journal::default()
        .game_in(ARIA, "pages", "Bob pages: hi")
        .game(ARIA, "Bob waves.");
    let mut app = client();
    let effects = support::run_command(&mut app, "/search-quote-open");
    assert_eq!(serve(&mut app, &journal, effects), []);
    assert_eq!(title(&app), Some("Search"));
    let top = top_row(&mut app);
    assert!(top.contains("alpha/aria, IC lines"), "{top}");
    assert_eq!(list_rows(&mut app), ["Bob waves."]);
}

#[test]
fn the_quote_command_gives_the_text() {
    let journal = Journal::default()
        .game(ARIA, "a dragon")
        .game(ARIA, "a cave");
    let mut app = client();
    let effects = support::run_command(&mut app, "/search-quote-open dragon");
    assert_eq!(serve(&mut app, &journal, effects), []);
    assert_eq!(search_row(&mut app), "> dragon");
    assert_eq!(selected(&app), Some("a dragon"));
    assert_eq!(list_rows(&mut app), ["a dragon", "a cave"]);
}

#[test]
fn no_current_world_for_a_quote() {
    let mut app = client_of(&[]);
    assert_eq!(support::run_command(&mut app, "/search-quote-open"), []);
    assert_eq!(title(&app), None);
    let warning =
        support::warning("there is no current world, so search-quote-open opens no search");
    assert!(warnings(&mut app).contains(&warning));
}

// The lines of the view.

#[test]
fn the_lines_between_two_matches() {
    let journal = Journal::default()
        .game(ARIA, "a dragon")
        .game(ARIA, "two")
        .game(ARIA, "a drake");
    let mut app = searched(&journal, "dra");
    assert_eq!(list_rows(&mut app), ["a dragon", "two", "a drake"]);
}

#[test]
fn the_colors_of_the_game() {
    let red = "\x1b[31ma dragon\x1b[0m";
    let journal = Journal::default().game(ARIA, red);
    let mut app = client();
    update(&mut app, game_line(ARIA, red, &[]));
    let colors = |buffer: &Buffer| -> Vec<_> {
        let y = row_with(buffer, "a dragon");
        columns_of(buffer, y, "a dragon")
            .map(|x| buffer[(x, y)].fg)
            .collect()
    };
    let of_the_pane = colors(&draw(&mut app));

    ctrl(&mut app, &journal, 'f');
    assert_eq!(list_rows(&mut app), ["a dragon"]);
    assert_eq!(colors(&draw(&mut app)), of_the_pane);
    // The red of the game is not the color of the text of a modal.
    let mut plain = opened(&Journal::default().game(ARIA, "a dragon"));
    assert_ne!(colors(&draw(&mut plain)), of_the_pane);
}

#[test]
fn a_long_line_wraps() {
    let journal = Journal::default().game(ARIA, &format!("{} lantern", "a".repeat(100)));
    let mut app = opened(&journal);
    let rows = list_rows(&mut app);
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(rows[1].ends_with(" lantern"), "{rows:?}");
    let buffer = draw(&mut app);
    let all = box_rows(&app, &buffer);
    assert!(!all.iter().any(|row| row.contains('…')), "{all:?}");
}

#[test]
fn the_sent_lines_show_with_the_game_lines() {
    let journal = Journal::default()
        .game(ARIA, "one")
        .sent(ARIA, "look")
        .game(ARIA, "two");
    let mut app = opened(&journal);
    assert_eq!(list_rows(&mut app), ["one", "> look", "two"]);
}

#[test]
fn the_pane_stays() {
    let journal = Journal::numbered(1, 300);
    let mut app = client();
    for event in &journal.events {
        update(&mut app, game_line(ARIA, &event.text, &[]));
    }
    let before = support::block_rows(&mut app, "main");
    ctrl(&mut app, &journal, 'f');
    key(&mut app, &journal, KeyCode::Home);
    assert_eq!(selected(&app), Some("t201"));
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!(title(&app), None);
    assert_eq!(support::block_rows(&mut app, "main"), before);
}

#[test]
fn an_empty_search_text() {
    let mut app = opened(&one_two_three());
    let buffer = draw(&mut app);
    let area = box_of(&app, &buffer);
    // The rows above the search row.
    let rows: Vec<String> = (area.bottom() - 5..area.bottom() - 2)
        .map(|y| support::row_of(&buffer, y, area.x + 2..area.right() - 2))
        .collect();
    assert_eq!(rows, ["one", "two", "three"]);
    assert_eq!(selected(&app), Some("three"));
    let reversed = |y: u16| {
        buffer[(area.x + 2, y)]
            .modifier
            .contains(Modifier::REVERSED)
    };
    let (two, three) = (area.bottom() - 4, area.bottom() - 3);
    assert_eq!((reversed(two), reversed(three)), (false, true));
}

#[test]
fn a_read_that_still_runs() {
    let mut app = client();
    let effects = press(&mut app, KeyCode::Char('f'), Modifiers::CONTROL);
    assert!(
        matches!(effects.as_slice(), [Effect::SearchLines { .. }]),
        "{effects:?}"
    );
    assert_eq!(list_rows(&mut app), ["loading"]);
    assert_eq!(selected(&app), None);
}

#[test]
fn a_failed_first_read_is_not_no_line() {
    let mut app = client();
    press(&mut app, KeyCode::Char('f'), Modifiers::CONTROL);
    let failed = Msg::Searched(Err("the server is gone".to_owned()));
    assert_eq!(update(&mut app, failed), []);
    assert_eq!(list_rows(&mut app), [FAILED]);
}

#[test]
fn a_world_with_no_sent_line() {
    let journal = Journal::default().game(ARIA, "one");
    let mut app = opened(&journal);
    for _ in 0..3 {
        key(&mut app, &journal, KeyCode::Tab);
    }
    let top = top_row(&mut app);
    assert!(top.contains("sent lines"), "{top}");
    assert_eq!(list_rows(&mut app), ["no line"]);
}

// The find of the search text.

/// The journal with the lines `a dragon`, `a drake` and `three` of the game of `alpha/aria`.
fn dragon_drake_three() -> Journal {
    Journal::default()
        .game(ARIA, "a dragon")
        .game(ARIA, "a drake")
        .game(ARIA, "three")
}

#[test]
fn each_character_moves_the_selection() {
    let journal = dragon_drake_three();
    let mut app = searched(&journal, "dra");
    let first = selected(&app).map(str::to_owned);
    typed(&mut app, &journal, "g");
    assert_eq!(
        (first.as_deref(), selected(&app)),
        (Some("a drake"), Some("a dragon"))
    );
    assert_eq!(list_rows(&mut app), ["a dragon", "a drake", "three"]);
}

#[test]
fn backspace_keeps_the_selection() {
    let journal = dragon_drake_three();
    let mut app = searched(&journal, "drag");
    key(&mut app, &journal, KeyCode::Backspace);
    assert_eq!(search_row(&mut app), "> dra");
    assert_eq!(selected(&app), Some("a dragon"));
}

#[test]
fn no_line_matches() {
    let journal = Journal::default().game(ARIA, "one").game(ARIA, "two");
    let mut app = searched(&journal, "zzzz");
    assert_eq!(selected(&app), Some("two"));
    let bottom = bottom_row(&mut app);
    assert!(bottom.contains("no older match"), "{bottom}");
}

#[test]
fn a_match_far_before_the_loaded_lines() {
    let journal = (1..=500).fold(Journal::default().game(ARIA, "a dragon"), |journal, at| {
        journal.game(ARIA, &format!("t{at}"))
    });
    let mut app = searched(&journal, "dragon");
    assert_eq!(selected(&app), Some("a dragon"));
    let rows = list_rows(&mut app);
    assert_eq!(rows[..2], ["a dragon", "t1"], "{rows:?}");
}

#[test]
fn the_selected_line_matches() {
    let journal = Journal::default()
        .game(ARIA, "a dragon")
        .game(ARIA, "two dragons");
    let app = searched(&journal, "dragon");
    assert_eq!(selected(&app), Some("two dragons"));
}

#[test]
fn enter_goes_to_the_older_match() {
    let journal = dragon_and_drake();
    let mut app = searched(&journal, "dra");
    assert_eq!(selected(&app), Some("a drake"));
    key(&mut app, &journal, KeyCode::Enter);
    assert_eq!(selected(&app), Some("a dragon"));
}

#[test]
fn ctrl_p_and_ctrl_n() {
    let journal = dragon_and_drake();
    let mut app = searched(&journal, "dra");
    ctrl(&mut app, &journal, 'p');
    let older = selected(&app).map(str::to_owned);
    ctrl(&mut app, &journal, 'n');
    assert_eq!(
        (older.as_deref(), selected(&app)),
        (Some("a dragon"), Some("a drake"))
    );
}

#[test]
fn enter_with_an_empty_search_text() {
    let journal = dragon_and_drake();
    let mut app = opened(&journal);
    let calls = [
        press(&mut app, KeyCode::Enter, Modifiers::NONE),
        press(&mut app, KeyCode::Char('p'), Modifiers::CONTROL),
        press(&mut app, KeyCode::Char('n'), Modifiers::CONTROL),
    ];
    assert_eq!(calls, [vec![], vec![], vec![]]);
    assert_eq!(selected(&app), Some("four"));
    let bottom = bottom_row(&mut app);
    assert!(!bottom.contains("match"), "{bottom}");
}

#[test]
fn enter_with_a_search_text_of_one_space() {
    let journal = dragon_and_drake();
    let mut app = searched(&journal, " ");
    let at_the_text = selected(&app).map(str::to_owned);
    key(&mut app, &journal, KeyCode::Enter);
    assert_eq!(
        (at_the_text.as_deref(), selected(&app)),
        (Some("four"), Some("a drake"))
    );
}

// The bottom row of the frame.

#[test]
fn a_find_that_still_runs() {
    let journal = dragon_and_drake();
    let mut app = searched(&journal, "dr");
    let effects = press(&mut app, KeyCode::Char('a'), Modifiers::NONE);
    assert!(
        matches!(effects.as_slice(), [Effect::SearchLines { .. }]),
        "{effects:?}"
    );
    let bottom = bottom_row(&mut app);
    assert!(bottom.contains("searching"), "{bottom}");
}

#[test]
fn no_older_match() {
    let journal = dragon_and_drake();
    let mut app = searched(&journal, "dra");
    key(&mut app, &journal, KeyCode::Enter);
    key(&mut app, &journal, KeyCode::Enter);
    assert_eq!(selected(&app), Some("a dragon"));
    let bottom = bottom_row(&mut app);
    assert!(bottom.contains("no older match"), "{bottom}");
}

#[test]
fn no_newer_match() {
    let journal = dragon_and_drake();
    let mut app = searched(&journal, "dra");
    ctrl(&mut app, &journal, 'n');
    assert_eq!(selected(&app), Some("a drake"));
    let bottom = bottom_row(&mut app);
    assert!(bottom.contains("no newer match"), "{bottom}");
}

#[test]
fn a_move_clears_the_note() {
    let journal = dragon_and_drake();
    let mut app = searched(&journal, "dra");
    ctrl(&mut app, &journal, 'n');
    key(&mut app, &journal, KeyCode::Down);
    let bottom = bottom_row(&mut app);
    assert!(!bottom.contains("match"), "{bottom}");
}

// The matched characters.

#[test]
fn the_matched_characters() {
    let journal = Journal::default().game(ARIA, "The dragon enters the cave.");
    let mut app = searched(&journal, "drag cav");
    let buffer = draw(&mut app);
    assert_eq!(matched(&buffer, "drag"), [true; 4]);
    assert_eq!(matched(&buffer, "cav"), [true; 3]);
    assert_eq!(matched(&buffer, "on enters the "), [false; 14]);
}

#[test]
fn a_match_in_a_line_that_is_not_selected() {
    let journal = Journal::default()
        .game(ARIA, "a dragon")
        .game(ARIA, "two dragons");
    let mut app = searched(&journal, "dragon");
    let buffer = draw(&mut app);
    assert_eq!(matched(&buffer, "a dragon")[2..], [true; 6]);
    assert_eq!(matched(&buffer, "two dragon")[4..], [true; 6]);
}

#[test]
fn an_erased_search_text() {
    let journal = Journal::default().game(ARIA, "a dragon");
    let mut app = searched(&journal, "dragon");
    for _ in 0..6 {
        key(&mut app, &journal, KeyCode::Backspace);
    }
    assert_eq!(search_row(&mut app), "> type to find");
    let buffer = draw(&mut app);
    assert_eq!(matched(&buffer, "a dragon"), [false; 8]);
}

#[test]
fn a_match_in_a_sent_text_of_two_lines() {
    let journal = Journal::default().sent(ARIA, "look%rwave dragon");
    let mut app = with_a_line_break();
    ctrl(&mut app, &journal, 'f');
    typed(&mut app, &journal, "dragon");
    assert_eq!(list_rows(&mut app), ["> look", "  wave dragon"]);
    let buffer = draw(&mut app);
    assert_eq!(matched(&buffer, "wave dragon")[5..], [true; 6]);
}

// The kinds of line.

#[test]
fn three_steps() {
    let journal = bob();
    let mut app = opened(&journal);
    assert_eq!(selected(&app), Some("wave bob"));
    key(&mut app, &journal, KeyCode::Tab);
    let first = (top_row(&mut app), list_rows(&mut app));
    assert!(first.0.contains("game lines"), "{first:?}");
    assert_eq!(first.1, ["Bob waves.", "Bob pages: hi"]);
    assert_eq!(selected(&app), Some("Bob pages: hi"));
    key(&mut app, &journal, KeyCode::Tab);
    let second = (top_row(&mut app), list_rows(&mut app));
    assert!(second.0.contains("IC lines"), "{second:?}");
    assert_eq!(second.1, ["Bob waves."]);
    key(&mut app, &journal, KeyCode::Tab);
    let third = (top_row(&mut app), list_rows(&mut app));
    assert!(third.0.contains("sent lines"), "{third:?}");
    assert_eq!(third.1, ["> wave bob"]);
    assert_eq!(selected(&app), Some("wave bob"));
}

#[test]
fn the_fourth_step() {
    let journal = bob();
    let mut app = opened(&journal);
    for _ in 0..4 {
        key(&mut app, &journal, KeyCode::Tab);
    }
    let top = top_row(&mut app);
    assert!(top.contains("all lines"), "{top}");
    assert_eq!(
        list_rows(&mut app),
        ["Bob waves.", "Bob pages: hi", "> wave bob"]
    );
}

#[test]
fn the_place_stays() {
    let journal = Journal::numbered(1, 500);
    let mut app = searched(&journal, "t20");
    // The lines `t209` to `t200` match too.
    for _ in 0..10 {
        key(&mut app, &journal, KeyCode::Enter);
    }
    assert_eq!(selected(&app), Some("t20"));
    key(&mut app, &journal, KeyCode::Tab);
    let top = top_row(&mut app);
    assert!(top.contains("game lines"), "{top}");
    assert_eq!(selected(&app), Some("t20"));
}

#[test]
fn the_search_text_stays() {
    let journal = bob();
    let mut app = searched(&journal, "bob");
    key(&mut app, &journal, KeyCode::Tab);
    assert_eq!(search_row(&mut app), "> bob");
}

// The search row.

#[test]
fn a_paste_goes_to_the_search_text() {
    let journal = Journal::default();
    let mut app = opened(&journal);
    paste(&mut app, &journal, "dragon\nx");
    assert_eq!(search_row(&mut app), "> dragon");
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!((title(&app), app.input()), (None, String::new()));
}

#[test]
fn a_wide_character_at_the_limit() {
    let journal = Journal::default();
    let mut app = opened(&journal);
    paste(&mut app, &journal, &"a".repeat(1023));
    typed(&mut app, &journal, "éb");
    assert_eq!(found(&app).text(), format!("{}b", "a".repeat(1023)));
}

#[test]
fn a_paste_past_the_limit() {
    let journal = Journal::default();
    let mut app = opened(&journal);
    paste(&mut app, &journal, &"a".repeat(1100));
    assert_eq!(found(&app).text(), "a".repeat(1024));
}

#[test]
fn a_long_text_of_the_command() {
    let journal = Journal::default();
    let mut app = client();
    paste(
        &mut app,
        &journal,
        &format!("/search-open {}", "a".repeat(1100)),
    );
    key(&mut app, &journal, KeyCode::Enter);
    assert_eq!(found(&app).text(), "a".repeat(1024));
}

#[test]
fn a_search_text_at_the_limit() {
    let journal = Journal::default();
    let mut app = opened(&journal);
    paste(&mut app, &journal, &"a".repeat(1024));
    typed(&mut app, &journal, "b");
    assert_eq!(found(&app).text(), "a".repeat(1024));
}

// The top row of the frame.

#[test]
fn the_world_and_the_kinds() {
    let mut app = opened(&Journal::default());
    let top = top_row(&mut app);
    assert!(top.contains("Search: alpha/aria, all lines"), "{top}");
}

#[test]
fn the_time_of_a_line() {
    let journal = Journal::default()
        .game(ARIA, "a dragon")
        .at(utc(2026, 11, 30, 2, 14));
    let mut app = client_in(TimeZone::fixed(jiff::tz::offset(-5)), &[ARIA]);
    ctrl(&mut app, &journal, 'f');
    let top = top_row(&mut app);
    assert!(top.contains("2026-11-29 21:14"), "{top}");
}

#[test]
fn the_date_follows_the_selection() {
    let journal = Journal::default()
        .game(ARIA, "one")
        .at(utc(2026, 11, 28, 9, 30))
        .game(ARIA, "two")
        .at(utc(2026, 11, 29, 21, 14));
    let mut app = opened(&journal);
    let first = top_row(&mut app);
    key(&mut app, &journal, KeyCode::Up);
    let second = top_row(&mut app);
    assert!(first.contains("2026-11-29 21:14"), "{first}");
    assert!(second.contains("2026-11-28 09:30"), "{second}");
}

#[test]
fn a_view_with_no_line_has_no_date() {
    let mut app = opened(&Journal::default());
    let top = top_row(&mut app);
    assert!(top.contains("all lines─"), "{top}");
}

// The moves of the selection.

#[test]
fn up_and_down() {
    let journal = one_two_three();
    let mut app = opened(&journal);
    key(&mut app, &journal, KeyCode::Up);
    key(&mut app, &journal, KeyCode::Up);
    key(&mut app, &journal, KeyCode::Down);
    assert_eq!(selected(&app), Some("two"));
}

#[test]
fn a_line_of_two_rows() {
    let journal = Journal::default()
        .game(ARIA, "one")
        .game(ARIA, &"a".repeat(100));
    let mut app = opened(&journal);
    // The draw wraps the long line, so it takes two rows of the view.
    let rows = list_rows(&mut app);
    assert_eq!(rows.len(), 3, "{rows:?}");
    key(&mut app, &journal, KeyCode::Up);
    assert_eq!(selected(&app), Some("one"));
}

#[test]
fn older_lines() {
    let journal = Journal::numbered(1, 300);
    let mut app = opened(&journal);
    let effects = press(&mut app, KeyCode::Home, Modifiers::NONE);
    assert_eq!(selected(&app), Some("t201"));
    assert_eq!(serve(&mut app, &journal, effects), []);
    assert_eq!(selected(&app), Some("t201"));
    key(&mut app, &journal, KeyCode::Home);
    assert_eq!(selected(&app), Some("t101"));
}

#[test]
fn a_find_on_the_oldest_loaded_line() {
    let journal = Journal::numbered(1, 300);
    let mut app = opened(&journal);
    typed(&mut app, &journal, "t201");
    assert_eq!(selected(&app), Some("t201"));
    key(&mut app, &journal, KeyCode::Up);
    assert_eq!(selected(&app), Some("t200"));
}

#[test]
fn newer_lines_than_the_search() {
    let mut app = opened(&Journal::numbered(1, 1));
    assert_eq!(list_rows(&mut app), ["t1"]);
    key(&mut app, &Journal::numbered(1, 2), KeyCode::Down);
    assert_eq!(list_rows(&mut app), ["t1", "t2"]);
}

#[test]
fn back_to_the_newest_line() {
    let journal = Journal::numbered(1, 1500);
    let mut app = opened(&journal);
    to_the_end(&mut app, &journal, KeyCode::Home);
    assert_eq!(selected(&app), Some("t1"));
    to_the_end(&mut app, &journal, KeyCode::End);
    assert_eq!(selected(&app), Some("t1500"));
}

// How the view closes.

#[test]
fn one_esc() {
    let journal = Journal::numbered(1, 3);
    let mut app = client();
    type_text(&mut app, "draft");
    ctrl(&mut app, &journal, 'f');
    typed(&mut app, &journal, "t");
    key(&mut app, &journal, KeyCode::Enter);
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!((title(&app), app.input()), (None, "draft".to_owned()));
}

#[test]
fn a_new_search_starts_empty() {
    let journal = Journal::default().game(ARIA, "a dragon");
    let mut app = searched(&journal, "dragon");
    key(&mut app, &journal, KeyCode::Tab);
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!(title(&app), None);
    ctrl(&mut app, &journal, 'f');
    assert_eq!(search_row(&mut app), "> type to find");
    let top = top_row(&mut app);
    assert!(top.contains("all lines"), "{top}");
}

#[test]
fn the_view_closes_the_lines_of_the_core() {
    let journal = one_two_three();
    let mut app = opened(&journal);
    assert!(app.core.snapshot().around.is_some());
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!(app.core.snapshot().around, None);
}

// The keys of the view.

#[test]
fn typed_text_does_not_reach_the_editor() {
    let journal = Journal::default();
    let mut app = opened(&journal);
    typed(&mut app, &journal, "abc");
    assert_eq!(found(&app).text(), "abc");
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!((title(&app), app.input()), (None, String::new()));
}

#[test]
fn ctrl_f_in_the_view() {
    let journal = Journal::default().game(ARIA, "a dragon");
    let mut app = searched(&journal, "dragon");
    ctrl(&mut app, &journal, 'f');
    assert_eq!(search_row(&mut app), "> dragon");
}

#[test]
fn a_key_of_search_with_a_modal_key_under_it() {
    // Alt+Up has no modal entry, so without the rule of the view it would run Up.
    let journal = Journal::default()
        .game(ARIA, "a dragon")
        .game(ARIA, "a cave");
    let mut app = client();
    bind_keys(
        &mut app,
        &[(KeyContext::Panes, &[("alt+up", "search-open")])],
    );
    ctrl(&mut app, &journal, 'f');
    assert_eq!(selected(&app), Some("a cave"));
    assert_eq!(press(&mut app, KeyCode::Up, Modifiers::ALT), []);
    assert_eq!(selected(&app), Some("a cave"));
}

#[test]
fn the_modal_table_wins_over_the_key_of_the_view() {
    let journal = Journal::default();
    let mut app = client();
    bind_keys(
        &mut app,
        &[(KeyContext::Modal, &[("ctrl+f", "modal-close")])],
    );
    ctrl(&mut app, &journal, 'f');
    assert_eq!(title(&app), Some("Search"));
    ctrl(&mut app, &journal, 'f');
    assert_eq!(title(&app), None);
}

#[test]
fn tab_in_the_list_of_commands() {
    let journal = Journal::default();
    let mut app = client();
    let modifiers = Modifiers::CONTROL.union(Modifiers::SHIFT);
    chord(&mut app, &journal, KeyCode::Char('p'), modifiers);
    let before = draw(&mut app);
    key(&mut app, &journal, KeyCode::Tab);
    assert_eq!(title(&app), Some("Commands"));
    assert_eq!(draw(&mut app), before);
}

#[test]
fn another_key_for_the_kinds() {
    let journal = Journal::default();
    let mut app = client();
    bind_keys(
        &mut app,
        &[(KeyContext::Modal, &[("f2", "search-kind-next")])],
    );
    ctrl(&mut app, &journal, 'f');
    key(&mut app, &journal, KeyCode::Function(2));
    let top = top_row(&mut app);
    assert!(top.contains("game lines"), "{top}");
}

#[test]
fn a_modal_entry_is_no_command() {
    let mut app = client();
    assert_eq!(support::run_command(&mut app, "/search-kind-next"), []);
    assert!(app.modal().is_none());
    assert_eq!(app.input(), "/search-kind-next");
    let rows = support::block_rows(&mut app, "main");
    assert!(rows.iter().any(|row| support::is_warning(row)), "{rows:?}");
}

#[test]
fn another_key_for_the_older_match() {
    let journal = dragon_and_drake();
    let mut app = client();
    bind_keys(&mut app, &[(KeyContext::Modal, &[("f5", "search-older")])]);
    ctrl(&mut app, &journal, 'f');
    typed(&mut app, &journal, "dra");
    assert_eq!(selected(&app), Some("a drake"));
    key(&mut app, &journal, KeyCode::Function(5));
    assert_eq!(selected(&app), Some("a dragon"));
}

#[test]
fn the_find_keys_in_the_list_of_commands() {
    let journal = Journal::default();
    let mut app = client();
    let modifiers = Modifiers::CONTROL.union(Modifiers::SHIFT);
    chord(&mut app, &journal, KeyCode::Char('p'), modifiers);
    let before = draw(&mut app);
    ctrl(&mut app, &journal, 'p');
    ctrl(&mut app, &journal, 'n');
    assert_eq!(title(&app), Some("Commands"));
    assert_eq!(draw(&mut app), before);
}

#[test]
fn a_key_of_the_panes_in_the_view() {
    let journal = Journal::default().game(ARIA, "one");
    let mut app = client_of(&[ARIA, BRYN]);
    ctrl(&mut app, &journal, 'f');
    ctrl(&mut app, &journal, 'n');
    assert_eq!(title(&app), Some("Search"));
    let top = top_row(&mut app);
    assert!(top.contains("alpha/aria"), "{top}");
}

#[test]
fn a_layer_that_binds_the_entry() {
    let journal = Journal::default();
    let mut app = client();
    let keys: &[(&str, &str)] = &[("ctrl+a", "none"), ("f2", "search-kind-next")];
    bind_keys(&mut app, &[(KeyContext::Modal, keys)]);
    ctrl(&mut app, &journal, 'f');
    ctrl(&mut app, &journal, 'a');
    let first = top_row(&mut app);
    assert!(first.contains("alpha/aria, all lines"), "{first}");
    key(&mut app, &journal, KeyCode::Function(2));
    let second = top_row(&mut app);
    assert!(second.contains("game lines"), "{second}");
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!(warnings(&mut app), [] as [&str; 0]);
}

#[test]
fn ctrl_a_with_the_built_in_keys() {
    let journal = Journal::default().game(ARIA, "a dragon");
    let mut app = searched(&journal, "dra");
    assert_eq!(press(&mut app, KeyCode::Char('a'), Modifiers::CONTROL), []);
    let top = top_row(&mut app);
    assert!(top.contains("alpha/aria"), "{top}");
    assert_eq!(search_row(&mut app), "> dra");
}

// The box of the view.

/// Gives `app` the layout `lines`.
fn configure(app: &mut Client, lines: &[&str]) {
    app.apply_config(GetClientConfigResponse {
        revision: format!("{lines:?}"),
        echo: "dim".to_owned(),
        layout_name: "test".to_owned(),
        layout: support::plan(lines).into(),
        theme: support::builtin_theme(),
        ..Default::default()
    });
}

/// The model of `alpha/aria` with the editor between the output and the statusline, on a screen
/// of 80 by `height`. The editor holds the lines `a` and `b`.
fn two_lines_on(height: u16) -> Client {
    let mut app = client();
    configure(
        &mut app,
        &["output", "editor below main", "statusline below editor"],
    );
    type_lines(&mut app, &["a", "b"]);
    draw_at(&mut app, 80, height);
    app
}

#[test]
fn the_view_has_no_backdrop() {
    let mut app = client();
    let mut reply = GetClientConfigResponse {
        revision: "dim".to_owned(),
        echo: "dim".to_owned(),
        layout_name: "test".to_owned(),
        layout: support::plan(&["output", "editor below main"]).into(),
        theme: support::builtin_theme(),
        ..Default::default()
    };
    reply
        .theme
        .insert("modal-backdrop.dim".to_owned(), "true".to_owned());
    app.apply_config(reply);
    draw(&mut app);
    ctrl(&mut app, &Journal::default(), 'f');
    let buffer = draw(&mut app);
    let area = box_of(&app, &buffer);
    let dim = buffer
        .area
        .positions()
        .any(|at| !area.contains(at) && buffer[at].modifier.contains(Modifier::DIM));
    assert!(!dim);
}

#[test]
fn above_the_editor() {
    let mut app = opened(&Journal::default());
    let buffer = draw(&mut app);
    let area = box_of(&app, &buffer);
    assert_eq!((area.x, area.y, area.width), (0, 0, 80));
    let solved = mu_tui::solved(&app, 80, 24);
    let editor = solved.pane_of(&app.input_block()).expect("the editor").area;
    assert_eq!(area.bottom() + 1, editor.y);
    assert_eq!(buffer[(0, area.bottom())].symbol(), "─");
    assert_eq!(buffer[(0, 0)].symbol(), "╭");
    assert_eq!(buffer[(79, area.bottom() - 1)].symbol(), "╯");
}

#[test]
fn no_room() {
    let mut app = two_lines_on(8);
    ctrl(&mut app, &Journal::default(), 'f');
    assert_eq!((title(&app), app.input()), (None, "a\nb".to_owned()));
}

#[test]
fn a_resize_closes_the_view() {
    let mut app = two_lines_on(24);
    ctrl(&mut app, &Journal::default(), 'f');
    assert_eq!(title(&app), Some("Search"));
    draw_at(&mut app, 80, 8);
    draw_at(&mut app, 80, 24);
    assert_eq!((title(&app), app.input()), (None, "a\nb".to_owned()));
}

// The world and the journal of the view.

#[test]
fn a_new_line_does_not_come_into_the_view() {
    let journal = Journal::default().game(ARIA, "one").game(ARIA, "two");
    let mut app = opened(&journal);
    assert_eq!(update(&mut app, game_line(ARIA, "three", &[])), []);
    assert_eq!(list_rows(&mut app), ["one", "two"]);
}

#[test]
fn the_world_leaves_the_list() {
    let journal = Journal::default();
    let mut app = client_of(&[ARIA, BRYN]);
    ctrl(&mut app, &journal, 'f');
    assert_eq!(title(&app), Some("Search"));
    update(&mut app, Msg::Listed(Ok(vec![world_of(BRYN)])));
    assert_eq!((title(&app), app.focused()), (None, Some(BRYN)));
    assert_eq!(app.core.snapshot().around, None);
}

#[test]
fn the_focus_moves_to_another_world() {
    let journal = Journal::default();
    let mut app = client_of(&[ARIA, BRYN]);
    ctrl(&mut app, &journal, 'f');
    let next = Msg::Run {
        entry: EntryId::named("world-next").expect("an entry"),
        arg: None,
    };
    update(&mut app, next);
    assert_eq!((title(&app), app.focused()), (None, Some(BRYN)));
    assert_eq!(app.core.snapshot().around, None);
}

#[test]
fn a_new_journal() {
    let journal = Journal::default().game(ARIA, "a dragon");
    let mut app = opened(&journal);
    let reset = ClientEvent::Reset {
        cause: ResetCause::Journal,
        streams_version: StreamsVersion::default(),
        journal_id: "another".to_owned().into(),
        first_seq: 1,
        last_seq: 0,
    };
    update(&mut app, Msg::Client(reset));
    assert_eq!(title(&app), None);
}

#[test]
fn a_change_of_the_streams() {
    let journal = Journal::default().game(ARIA, "a dragon");
    let mut app = opened(&journal);
    let before = title(&app).map(str::to_owned);
    assert!(before.is_some());
    let changed = ClientEvent::Reset {
        cause: ResetCause::Streams,
        streams_version: StreamsVersion::default(),
        journal_id: "i".to_owned().into(),
        first_seq: 1,
        last_seq: 1,
    };
    update(&mut app, Msg::Client(changed));
    update(&mut app, Msg::Client(support::numbered(ARIA, 1)));
    assert_eq!(title(&app), before.as_deref());
}

#[test]
fn f1_in_the_search_view() {
    let journal = Journal::default();
    let mut app = client();
    type_text(&mut app, "draft");
    ctrl(&mut app, &journal, 'f');
    key(&mut app, &journal, KeyCode::Function(1));
    assert_eq!(title(&app), Some("Help"));
    let view = app.modal().and_then(Modal::view).expect("the help");
    assert_eq!(view.filter(), "");
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!((title(&app), app.input()), (None, "draft".to_owned()));
}

// The marks and the range.

/// The warning of a change that gives more than 1000 marked lines.
const TOO_MANY: &str = "a quote holds at most 1000 lines";

/// The count before `marked` in the bottom row of the frame of the search view.
fn marked(app: &mut Client) -> Option<usize> {
    let bottom = bottom_row(app);
    let (before, _) = bottom.split_once(" marked")?;
    let digits = before.rsplit(|c: char| !c.is_ascii_digit()).next()?;
    digits.parse().ok()
}

/// Whether `cell` has the color and the bold of `modal-marked` of the built-in theme.
fn has_mark(cell: &ratatui::buffer::Cell) -> bool {
    cell.fg == xterm(0xe5, 0xc0, 0x7b) && cell.modifier.contains(Modifier::BOLD)
}

/// The rows of the lines of the search view that have the style of `modal-marked`.
fn marked_rows(app: &mut Client) -> Vec<String> {
    let buffer = draw(app);
    let area = box_of(app, &buffer);
    (area.y + 1..area.bottom() - 2)
        .filter(|y| has_mark(&buffer[(area.x + 2, *y)]))
        .map(|y| support::row_of(&buffer, y, area.x + 2..area.right() - 2))
        .collect()
}

/// Presses `code` `times` times.
fn keys(app: &mut Client, journal: &Journal, code: KeyCode, times: usize) {
    for _ in 0..times {
        key(app, journal, code);
    }
}

/// Presses Home until the line `text` is selected.
fn home_to(app: &mut Client, journal: &Journal, text: &str) {
    for _ in 0..20 {
        if selected(app) == Some(text) {
            return;
        }
        key(app, journal, KeyCode::Home);
    }
    panic!("{text} is not selected, but {:?}", selected(app));
}

/// The model with the search view on the lines `t1` to `t9`, with an open range from `t9` to
/// the line that is `up` lines older.
fn ranged(up: usize) -> (Client, Journal) {
    let journal = Journal::numbered(1, 9);
    let mut app = opened(&journal);
    ctrl(&mut app, &journal, 'r');
    keys(&mut app, &journal, KeyCode::Up, up);
    (app, journal)
}

/// The model with the marks of `t1001` to `t1600` of the lines `t1` to `t1600`, and an open
/// range from `t1000` to `t501`.
fn past_the_limit() -> (Client, Journal) {
    let journal = Journal::numbered(1, 1600);
    let mut app = opened(&journal);
    ctrl(&mut app, &journal, 'r');
    home_to(&mut app, &journal, "t1001");
    ctrl(&mut app, &journal, 'r');
    assert_eq!(marked(&mut app), Some(600));
    key(&mut app, &journal, KeyCode::Up);
    ctrl(&mut app, &journal, 'r');
    home_to(&mut app, &journal, "t501");
    assert_eq!(marked(&mut app), Some(1100));
    (app, journal)
}

/// Closes the search view of `app` and gives whether the pane holds the warning `text`.
fn warned_after_close(app: &mut Client, journal: &Journal, text: &str) -> bool {
    key(app, journal, KeyCode::Escape);
    assert_eq!(title(app), None);
    warnings(app).contains(&support::warning(text))
}

#[test]
fn a_mark_and_its_removal() {
    let journal = one_two_three();
    let mut app = opened(&journal);
    ctrl(&mut app, &journal, 't');
    key(&mut app, &journal, KeyCode::Up);
    ctrl(&mut app, &journal, 't');
    let second = marked(&mut app);
    ctrl(&mut app, &journal, 't');
    assert_eq!((second, marked(&mut app)), (Some(2), Some(1)));
}

#[test]
fn a_mark_on_a_sent_line() {
    let journal = Journal::default().sent(ARIA, "wave bob");
    let mut app = opened(&journal);
    assert_eq!(list_rows(&mut app), ["> wave bob"]);
    ctrl(&mut app, &journal, 't');
    let bottom = bottom_row(&mut app);
    assert!(!bottom.contains("marked"), "{bottom}");
    let text = "only a game line can be marked";
    assert!(warned_after_close(&mut app, &journal, text));
}

#[test]
fn a_range_that_grows_and_shrinks() {
    let (mut app, journal) = ranged(4);
    let grown = (marked(&mut app), marked_rows(&mut app));
    key(&mut app, &journal, KeyCode::Down);
    assert_eq!(
        grown,
        (
            Some(5),
            ["t5", "t6", "t7", "t8", "t9"].map(str::to_owned).to_vec()
        )
    );
    assert_eq!(marked(&mut app), Some(4));
    assert_eq!(marked_rows(&mut app), ["t6", "t7", "t8", "t9"]);
}

#[test]
fn a_range_upward_and_downward_of_its_start() {
    let journal = Journal::numbered(1, 9);
    let mut app = opened(&journal);
    keys(&mut app, &journal, KeyCode::Up, 4);
    ctrl(&mut app, &journal, 'r');
    keys(&mut app, &journal, KeyCode::Down, 2);
    assert_eq!(marked(&mut app), Some(3));
    assert_eq!(marked_rows(&mut app), ["t5", "t6", "t7"]);
}

#[test]
fn a_kept_range() {
    let (mut app, journal) = ranged(4);
    ctrl(&mut app, &journal, 'r');
    keys(&mut app, &journal, KeyCode::Up, 2);
    ctrl(&mut app, &journal, 't');
    assert_eq!(marked(&mut app), Some(6));
    assert_eq!(marked_rows(&mut app), ["t3", "t5", "t6", "t7", "t8", "t9"]);
}

#[test]
fn a_range_over_sent_lines() {
    let journal = Journal::default()
        .game(ARIA, "one")
        .sent(ARIA, "look")
        .game(ARIA, "two");
    let mut app = opened(&journal);
    assert_eq!(list_rows(&mut app), ["one", "> look", "two"]);
    ctrl(&mut app, &journal, 'r');
    keys(&mut app, &journal, KeyCode::Up, 2);
    assert_eq!(marked(&mut app), Some(2));
    assert_eq!(marked_rows(&mut app), ["one", "two"]);
}

#[test]
fn a_mark_key_in_an_open_range() {
    let (mut app, journal) = ranged(1);
    ctrl(&mut app, &journal, 't');
    assert_eq!(marked(&mut app), Some(2));
    assert_eq!(marked_rows(&mut app), ["t8", "t9"]);
    // A mark of a key outside the range would stay.
    key(&mut app, &journal, KeyCode::Down);
    assert_eq!(marked(&mut app), Some(1));
    assert_eq!(marked_rows(&mut app), ["t9"]);
}

#[test]
fn a_find_key_with_no_search_text_during_a_range() {
    let (mut app, journal) = ranged(2);
    key(&mut app, &journal, KeyCode::Enter);
    ctrl(&mut app, &journal, 'p');
    ctrl(&mut app, &journal, 'n');
    assert_eq!(marked(&mut app), Some(3));
    // The range is still open, so the next line joins it.
    key(&mut app, &journal, KeyCode::Up);
    assert_eq!(marked(&mut app), Some(4));
}

#[test]
fn typed_text_during_a_range() {
    let (mut app, journal) = ranged(2);
    let mut counts = Vec::new();
    for code in [
        KeyCode::Char('t'),
        KeyCode::Char('2'),
        KeyCode::Backspace,
        KeyCode::Up,
    ] {
        key(&mut app, &journal, code);
        counts.push(marked(&mut app));
    }
    assert_eq!(counts, [Some(3); 4]);
    assert_eq!(marked_rows(&mut app), ["t7", "t8", "t9"]);
}

#[test]
fn a_find_key_during_a_range() {
    let journal = Journal::numbered(1, 9);
    let mut app = searched(&journal, "t1");
    key(&mut app, &journal, KeyCode::End);
    ctrl(&mut app, &journal, 'r');
    keys(&mut app, &journal, KeyCode::Up, 2);
    assert_eq!(selected(&app), Some("t7"));
    key(&mut app, &journal, KeyCode::Enter);
    let count = marked(&mut app);
    assert_eq!((selected(&app), count), (Some("t1"), Some(3)));
}

#[test]
fn a_range_that_opens_before_the_answer_to_a_find() {
    let journal = (2..=600).fold(Journal::default().game(ARIA, "needle"), |journal, at| {
        journal.game(ARIA, &format!("t{at}"))
    });
    let mut app = opened(&journal);
    let find = press(&mut app, KeyCode::Char('n'), Modifiers::NONE);
    let _ = press(&mut app, KeyCode::Char('r'), Modifiers::CONTROL);
    let _ = serve(&mut app, &journal, find);
    let at = selected(&app).map(str::to_owned);
    alt_enter(&mut app, &journal);
    let quoted: Vec<u64> = found(&app).lines().map(|line| line.seq).collect();
    assert_eq!((at.as_deref(), quoted), (Some("needle"), vec![600]));
}

#[test]
fn a_range_that_opens_before_the_answer_to_a_find_in_the_held_lines() {
    let journal = Journal::numbered(1, 9);
    let mut app = opened(&journal);
    let find = press(&mut app, KeyCode::Char('1'), Modifiers::NONE);
    let _ = press(&mut app, KeyCode::Char('r'), Modifiers::CONTROL);
    let _ = serve(&mut app, &journal, find);
    let count = marked(&mut app);
    assert_eq!((selected(&app), count), (Some("t1"), Some(1)));
}

#[test]
fn a_range_that_opens_before_the_answer_to_a_read() {
    let journal = Journal::numbered(1, 1200);
    let mut app = opened(&journal);
    keys(&mut app, &journal, KeyCode::Home, 9);
    // The view holds 1000 lines, and the read of the 100 lines before them is on its way.
    let read = press(&mut app, KeyCode::Home, Modifiers::NONE);
    let _ = press(&mut app, KeyCode::PageDown, Modifiers::NONE);
    let _ = press(&mut app, KeyCode::End, Modifiers::NONE);
    let at = selected(&app).map(str::to_owned);
    let _ = press(&mut app, KeyCode::Char('r'), Modifiers::CONTROL);
    let _ = serve(&mut app, &journal, read);
    alt_enter(&mut app, &journal);
    let quoted: Vec<u64> = found(&app).lines().map(|line| line.seq).collect();
    assert_eq!((at.as_deref(), quoted), (Some("t1200"), vec![1200]));
}

#[test]
fn tab_during_a_range() {
    let (mut app, journal) = ranged(2);
    key(&mut app, &journal, KeyCode::Tab);
    let top = top_row(&mut app);
    assert!(top.contains("game lines"), "{top}");
    assert_eq!(marked(&mut app), Some(3));
    // The range is closed: a move adds no line to the marks.
    key(&mut app, &journal, KeyCode::Up);
    assert_eq!(marked(&mut app), Some(3));
}

#[test]
fn typed_text_with_a_range_past_1000_lines() {
    let (mut app, journal) = past_the_limit();
    typed(&mut app, &journal, "x");
    assert_eq!(search_row(&mut app), "> type to find");
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!(marked(&mut app), Some(600));
    assert!(warned_after_close(&mut app, &journal, TOO_MANY));
}

#[test]
fn another_kind_and_back() {
    let journal = Journal::default().game(ARIA, "a cave").sent(ARIA, "look");
    let mut app = opened(&journal);
    key(&mut app, &journal, KeyCode::Up);
    ctrl(&mut app, &journal, 't');
    keys(&mut app, &journal, KeyCode::Tab, 3);
    let top = top_row(&mut app);
    assert!(top.contains("sent lines"), "{top}");
    assert_eq!(list_rows(&mut app), ["> look"]);
    assert_eq!(marked(&mut app), Some(1));
    key(&mut app, &journal, KeyCode::Tab);
    assert_eq!(marked_rows(&mut app), ["a cave"]);
}

#[test]
fn a_mark_far_from_the_selection() {
    let journal = Journal::numbered(1, 1500);
    let mut app = opened(&journal);
    ctrl(&mut app, &journal, 't');
    for code in [KeyCode::Home, KeyCode::End] {
        loop {
            let before = selected(&app).map(str::to_owned);
            key(&mut app, &journal, code);
            assert_eq!(marked(&mut app), Some(1));
            if selected(&app).map(str::to_owned) == before {
                break;
            }
        }
    }
    assert_eq!(selected(&app), Some("t1500"));
    assert_eq!(marked_rows(&mut app), ["t1500"]);
}

#[test]
fn a_new_view_has_no_mark() {
    let journal = one_two_three();
    let mut app = opened(&journal);
    ctrl(&mut app, &journal, 't');
    assert_eq!(marked(&mut app), Some(1));
    key(&mut app, &journal, KeyCode::Escape);
    ctrl(&mut app, &journal, 'f');
    let bottom = bottom_row(&mut app);
    assert!(!bottom.contains("marked"), "{bottom}");
    assert_eq!(marked_rows(&mut app), [] as [&str; 0]);
}

#[test]
fn a_marked_line_in_a_range() {
    let journal = Journal::numbered(1, 9);
    let mut app = opened(&journal);
    key(&mut app, &journal, KeyCode::Up);
    ctrl(&mut app, &journal, 't');
    key(&mut app, &journal, KeyCode::Down);
    ctrl(&mut app, &journal, 'r');
    keys(&mut app, &journal, KeyCode::Up, 2);
    assert_eq!(marked(&mut app), Some(3));
}

#[test]
fn the_line_1001() {
    let journal = Journal::numbered(1, 1200);
    let mut app = opened(&journal);
    ctrl(&mut app, &journal, 'r');
    to_the_end(&mut app, &journal, KeyCode::Home);
    ctrl(&mut app, &journal, 'r');
    assert_eq!(marked(&mut app), Some(1000));
    // With no open range, the view reads older lines again.
    home_to(&mut app, &journal, "t101");
    ctrl(&mut app, &journal, 't');
    assert_eq!(marked(&mut app), Some(1000));
    assert!(warned_after_close(&mut app, &journal, TOO_MANY));
}

#[test]
fn a_range_past_1000_lines() {
    let (mut app, journal) = past_the_limit();
    ctrl(&mut app, &journal, 'r');
    // The range is still open.
    assert_eq!(marked(&mut app), Some(1100));
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!(marked(&mut app), Some(600));
    assert!(warned_after_close(&mut app, &journal, TOO_MANY));
}

#[test]
fn a_range_of_the_size_of_the_view() {
    let journal = Journal::numbered(1, 1200);
    let mut app = opened(&journal);
    ctrl(&mut app, &journal, 'r');
    to_the_end(&mut app, &journal, KeyCode::Home);
    let count = marked(&mut app);
    assert_eq!((selected(&app), count), (Some("t201"), Some(1000)));
}

#[test]
fn a_range_of_the_size_of_the_view_toward_newer_lines() {
    let journal = Journal::numbered(1, 1200);
    let mut app = opened(&journal);
    to_the_end(&mut app, &journal, KeyCode::Home);
    assert_eq!(selected(&app), Some("t1"));
    ctrl(&mut app, &journal, 'r');
    to_the_end(&mut app, &journal, KeyCode::End);
    let count = marked(&mut app);
    assert_eq!((selected(&app), count), (Some("t1000"), Some(1000)));
}

// The style of a marked row.

/// The cells of the first `text` on the screen of `app`.
fn cells_of(app: &mut Client, text: &str) -> Vec<ratatui::buffer::Cell> {
    let buffer = draw(app);
    let y = row_with(&buffer, text);
    columns_of(&buffer, y, text)
        .map(|x| buffer[(x, y)].clone())
        .collect()
}

#[test]
fn a_marked_row_and_the_selected_row() {
    let journal = one_two_three();
    let mut app = opened(&journal);
    ctrl(&mut app, &journal, 't');
    key(&mut app, &journal, KeyCode::Up);
    let three = cells_of(&mut app, "three");
    let marked = |cell: &ratatui::buffer::Cell| {
        has_mark(cell) && !cell.modifier.contains(Modifier::REVERSED)
    };
    assert!(three.iter().all(marked), "{three:?}");
    let two = cells_of(&mut app, "two");
    let only_selected = |cell: &ratatui::buffer::Cell| {
        cell.modifier.contains(Modifier::REVERSED) && !cell.modifier.contains(Modifier::BOLD)
    };
    assert!(two.iter().all(only_selected), "{two:?}");
}

#[test]
fn a_marked_row_that_is_selected() {
    let journal = one_two_three();
    let mut app = opened(&journal);
    ctrl(&mut app, &journal, 't');
    let three = cells_of(&mut app, "three");
    let both =
        |cell: &ratatui::buffer::Cell| has_mark(cell) && cell.modifier.contains(Modifier::REVERSED);
    assert!(three.iter().all(both), "{three:?}");
}

#[test]
fn a_layer_sets_the_part() {
    let journal = one_two_three();
    let mut app = client();
    let mut reply = GetClientConfigResponse {
        revision: "a layer".to_owned(),
        echo: "dim".to_owned(),
        theme: support::builtin_theme(),
        ..Default::default()
    };
    for (field, value) in [("bold", "false"), ("underline", "true")] {
        let key = format!("modal-marked.{field}");
        reply.theme.insert(key, value.to_owned());
    }
    app.apply_config(reply);
    ctrl(&mut app, &journal, 'f');
    ctrl(&mut app, &journal, 't');
    key(&mut app, &journal, KeyCode::Up);
    let three = cells_of(&mut app, "three");
    let styled = |cell: &ratatui::buffer::Cell| {
        cell.modifier.contains(Modifier::UNDERLINED) && !cell.modifier.contains(Modifier::BOLD)
    };
    assert!(three.iter().all(styled), "{three:?}");
}

// The review step.

/// Gives `app` the world `alpha/aria` in the state `connected`, with the line break `%r` and
/// these quote values.
fn quote_values(app: &mut Client, prefix: &str, max_bytes: u32, wait_ms: u32) {
    list_quote(app, values(prefix, max_bytes, wait_ms));
}

fn values(prefix: &str, max_bytes: u32, wait_ms: u32) -> QuoteValues {
    QuoteValues {
        prefix: prefix.to_owned(),
        max_bytes,
        wait_ms,
        ..Default::default()
    }
}

/// Quote values with this header and this footer, and no wait.
fn ends(header: &str, footer: &str) -> QuoteValues {
    QuoteValues {
        header: header.to_owned(),
        footer: footer.to_owned(),
        ..Default::default()
    }
}

/// Gives `app` a list of the worlds with the connected world `alpha/aria` and its quote values
/// `quote`.
fn list_quote(app: &mut Client, quote: QuoteValues) {
    let world = World {
        state: WorldState::WORLD_STATE_CONNECTED.into(),
        line_break: Some("%r".to_owned()),
        quote: Some(quote).into(),
        ..world_of(ARIA)
    };
    update(app, Msg::Listed(Ok(vec![world])));
}

/// Alt+Enter, the key of the review step.
fn alt_enter(app: &mut Client, journal: &Journal) {
    chord(app, journal, KeyCode::Enter, Modifiers::ALT);
}

/// The model of `alpha/aria` with these quote values, and the review step of a quote of each
/// line of `texts`, which are the lines of the game.
fn reviewed(texts: &[&str], prefix: &str, max_bytes: u32, wait_ms: u32) -> (Client, Journal) {
    reviewed_with(texts, values(prefix, max_bytes, wait_ms))
}

/// As [`reviewed`], with the quote values `quote`.
fn reviewed_with(texts: &[&str], quote: QuoteValues) -> (Client, Journal) {
    let journal = texts
        .iter()
        .fold(Journal::default(), |journal, text| journal.game(ARIA, text));
    let mut app = client();
    list_quote(&mut app, quote);
    ctrl(&mut app, &journal, 'f');
    ctrl(&mut app, &journal, 'r');
    keys(&mut app, &journal, KeyCode::Up, texts.len() - 1);
    alt_enter(&mut app, &journal);
    assert_eq!(title(&app), Some("Quote"));
    (app, journal)
}

/// Presses Enter in the review step. The server takes each text, and each wait ends at once.
/// Gives the texts that went to `alpha/aria`, in order.
fn sent_texts(app: &mut Client) -> Vec<String> {
    let mut texts = Vec::new();
    let mut effects = press(app, KeyCode::Enter, Modifiers::NONE);
    while let [(world, text)] = sends_of(&effects)[..] {
        assert_eq!(world, ARIA);
        texts.push(text.to_owned());
        let send = support::send_of(&effects);
        effects = update(app, Msg::Reply(support::taken(&send)));
        if let Some(Effect::PacedWait { world, run, .. }) = effects.first() {
            let waited = Msg::PacedWait {
                world: *world,
                run: *run,
            };
            effects = update(app, waited);
        }
    }
    texts
}

/// The rows of the view with the style of the selection.
fn selected_rows(app: &mut Client) -> Vec<String> {
    let buffer = draw(app);
    let area = box_of(app, &buffer);
    (area.y + 1..area.bottom() - 2)
        .filter(|y| {
            let cell = &buffer[(area.x + 2, *y)];
            cell.modifier.contains(Modifier::REVERSED)
        })
        .map(|y| support::row_of(&buffer, y, area.x + 2..area.right() - 2))
        .collect()
}

/// Whether each cell of `text` has the color of `modal-filter` of the built-in theme.
fn has_filter(app: &mut Client, text: &str) -> bool {
    let cells = cells_of(app, text);
    cells.iter().all(|cell| cell.fg == xterm(0x5c, 0x63, 0x70))
}

/// Asserts that the top row of the frame holds each text of `parts`.
fn assert_top(app: &mut Client, parts: &[&str]) {
    let top = top_row(app);
    for part in parts {
        assert!(top.contains(part), "{part}: {top}");
    }
}

#[test]
fn the_review_key_with_a_range_past_1000_lines() {
    let (mut app, journal) = past_the_limit();
    alt_enter(&mut app, &journal);
    assert_eq!(
        (title(&app), selected(&app)),
        (Some("Search"), Some("t501"))
    );
    assert!(list_rows(&mut app).contains(&"t501".to_owned()));
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!(marked(&mut app), Some(600));
    assert!(warned_after_close(&mut app, &journal, TOO_MANY));
}

#[test]
fn a_range_in_the_ic_lines() {
    let journal = Journal::default()
        .game(ARIA, "one")
        .game_in(ARIA, "pages", "Bob pages: hi")
        .game(ARIA, "two")
        .sent(ARIA, "look");
    let mut app = client();
    let effects = support::run_command(&mut app, "/search-quote-open");
    assert_eq!(serve(&mut app, &journal, effects), []);
    ctrl(&mut app, &journal, 'r');
    key(&mut app, &journal, KeyCode::Up);
    alt_enter(&mut app, &journal);
    assert_eq!(title(&app), Some("Quote"));
    assert_eq!(list_rows(&mut app), ["one", "two"]);
}

#[test]
fn the_marked_lines_in_the_order_of_the_journal() {
    let journal = one_two_three();
    let mut app = opened(&journal);
    ctrl(&mut app, &journal, 't');
    keys(&mut app, &journal, KeyCode::Up, 2);
    ctrl(&mut app, &journal, 't');
    alt_enter(&mut app, &journal);
    assert_eq!(list_rows(&mut app), ["one", "three"]);
    // The oldest line is selected.
    assert_eq!(selected(&app), Some("one"));
}

#[test]
fn a_long_line_with_a_color() {
    let text = format!("\x1b[31m{} lantern\x1b[0m", "a".repeat(100));
    let journal = Journal::default().game(ARIA, &text);
    let mut app = opened(&journal);
    let colors = |app: &mut Client| -> Vec<_> {
        let buffer = draw(app);
        let y = row_with(&buffer, "aaaa");
        columns_of(&buffer, y, "aaaa")
            .map(|x| buffer[(x, y)].fg)
            .collect()
    };
    // The red of the game, before the mark gives the row its own color.
    let red = colors(&mut app);
    ctrl(&mut app, &journal, 't');
    alt_enter(&mut app, &journal);
    let rows = list_rows(&mut app);
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(rows[1].ends_with(" lantern"), "{rows:?}");
    assert!(!rows.iter().any(|row| row.contains('…')), "{rows:?}");
    let plain = colors(&mut app);
    assert!(plain.iter().zip(&red).all(|(now, then)| now != then));
}

#[test]
fn no_marked_line() {
    let journal = one_two_three();
    let mut app = opened(&journal);
    let before = draw(&mut app);
    alt_enter(&mut app, &journal);
    assert_eq!(title(&app), Some("Search"));
    assert_eq!(draw(&mut app), before);
    assert!(warned_after_close(&mut app, &journal, "no line is marked"));
}

#[test]
fn two_groups() {
    let (mut app, _) = reviewed(&["aaaa", "bbbb", "cccc"], "@emit ", 20, 500);
    let top = top_row(&mut app);
    for part in ["Quote", "alpha/aria", "3 lines", "2 sends", "wait 500 ms"] {
        assert!(top.contains(part), "{part}: {top}");
    }
}

#[test]
fn one_line() {
    let journal = Journal::default().game(ARIA, "one");
    let mut app = opened(&journal);
    ctrl(&mut app, &journal, 't');
    alt_enter(&mut app, &journal);
    let top = top_row(&mut app);
    for part in ["1 line,", "1 send,", "wait 1000 ms"] {
        assert!(top.contains(part), "{part}: {top}");
    }
}

#[test]
fn the_prefix_of_the_world() {
    let (mut app, _) = reviewed(&["one"], "@emit ", 0, 0);
    assert_eq!(search_row(&mut app), "> @emit");
}

#[test]
fn an_empty_prefix() {
    let journal = Journal::default().game(ARIA, "one");
    let mut app = opened(&journal);
    ctrl(&mut app, &journal, 't');
    alt_enter(&mut app, &journal);
    assert_eq!(search_row(&mut app), "> no prefix");
}

#[test]
fn a_typed_prefix_changes_the_counts() {
    let (mut app, journal) = reviewed(&["aaaa", "bbbb"], "", 10, 0);
    let before = top_row(&mut app);
    assert!(before.contains("1 send,"), "{before}");
    typed(&mut app, &journal, "say ");
    assert_eq!(search_row(&mut app), "> say");
    let top = top_row(&mut app);
    assert!(top.contains("2 sends"), "{top}");
}

#[test]
fn the_limit_of_the_prefix() {
    let (mut app, journal) = reviewed(&["one"], "", 0, 0);
    typed(&mut app, &journal, &"a".repeat(70));
    assert_eq!(search_row(&mut app), format!("> {}", "a".repeat(64)));
}

#[test]
fn the_prefix_stays_after_a_step_back() {
    let (mut app, journal) = reviewed(&["one"], "", 0, 0);
    typed(&mut app, &journal, "say ");
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!(title(&app), Some("Search"));
    alt_enter(&mut app, &journal);
    assert_eq!(search_row(&mut app), "> say");
}

#[test]
fn a_quote_of_two_lines() {
    let journal = Journal::default().game(ARIA, "one").game(ARIA, "two");
    let mut app = client();
    quote_values(&mut app, "@emit ", 0, 500);
    type_text(&mut app, "draft");
    ctrl(&mut app, &journal, 'f');
    ctrl(&mut app, &journal, 'r');
    key(&mut app, &journal, KeyCode::Up);
    alt_enter(&mut app, &journal);
    let effects = press(&mut app, KeyCode::Enter, Modifiers::NONE);
    assert_eq!((title(&app), app.input()), (None, "draft".to_owned()));
    assert_eq!(sends_of(&effects), [(ARIA, "@emit one")]);

    // The second text goes after the answer of the server and the wait.
    let first = support::send_of(&effects);
    let effects = update(&mut app, Msg::Reply(support::taken(&first)));
    let Some(Effect::PacedWait { world, run, .. }) = effects.first() else {
        panic!("no wait of the paced send: {effects:?}");
    };
    let waited = Msg::PacedWait {
        world: *world,
        run: *run,
    };
    assert_eq!(sends_of(&update(&mut app, waited)), [(ARIA, "@emit two")]);
}

#[test]
fn a_world_with_a_running_send() {
    let (mut app, journal) = reviewed(&["one", "two"], "", 0, 500);
    let effects = press(&mut app, KeyCode::Enter, Modifiers::NONE);
    assert_eq!(sends_of(&effects), [(ARIA, "one")]);
    // The server did not answer the first text yet.
    ctrl(&mut app, &journal, 'f');
    ctrl(&mut app, &journal, 't');
    alt_enter(&mut app, &journal);
    assert_eq!(press(&mut app, KeyCode::Enter, Modifiers::NONE), []);
    assert_eq!(title(&app), Some("Quote"));
    assert_eq!(list_rows(&mut app), ["two"]);
    key(&mut app, &journal, KeyCode::Escape);
    let text = "a send to alpha/aria still runs";
    assert!(warned_after_close(&mut app, &journal, text));
}

#[test]
fn the_keys_of_the_marks_in_the_review_step() {
    // The marks `one` and `two`, the search text `o`, and the selection on `three`. Without the
    // rule, each key below changes a mark, the kinds, the selection or the lines behind the
    // review step.
    let journal = ["one", "two", "three", "four"]
        .iter()
        .fold(Journal::default(), |journal, text| journal.game(ARIA, text));
    let mut app = opened(&journal);
    keys(&mut app, &journal, KeyCode::Up, 2);
    ctrl(&mut app, &journal, 't');
    key(&mut app, &journal, KeyCode::Up);
    ctrl(&mut app, &journal, 't');
    typed(&mut app, &journal, "o");
    keys(&mut app, &journal, KeyCode::Down, 2);
    assert_eq!(selected(&app), Some("three"));
    let view = draw(&mut app);
    alt_enter(&mut app, &journal);
    assert_eq!(list_rows(&mut app), ["one", "two"]);
    let review = draw(&mut app);
    ctrl(&mut app, &journal, 'r');
    key(&mut app, &journal, KeyCode::Tab);
    ctrl(&mut app, &journal, 'p');
    ctrl(&mut app, &journal, 'n');
    alt_enter(&mut app, &journal);
    assert_eq!(draw(&mut app), review);

    // The view is as it was before the review step: its lines, its marks, its kinds, its search
    // text and its selection.
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!(list_rows(&mut app), ["one", "two", "three", "four"]);
    assert_eq!(selected(&app), Some("three"));
    assert_eq!(draw(&mut app), view);
    // No range is open, so a move marks no other line.
    key(&mut app, &journal, KeyCode::Down);
    assert_eq!(marked_rows(&mut app), ["one", "two"]);
}

#[test]
fn down_and_up() {
    let (mut app, journal) = reviewed(&["one", "two", "three"], "", 0, 0);
    keys(&mut app, &journal, KeyCode::Down, 2);
    key(&mut app, &journal, KeyCode::Up);
    assert_eq!(selected(&app), Some("two"));
}

#[test]
fn esc_drops_an_open_range() {
    let journal = Journal::numbered(1, 9);
    let mut app = opened(&journal);
    key(&mut app, &journal, KeyCode::Home);
    ctrl(&mut app, &journal, 't');
    key(&mut app, &journal, KeyCode::End);
    ctrl(&mut app, &journal, 'r');
    keys(&mut app, &journal, KeyCode::Up, 2);
    assert_eq!(marked(&mut app), Some(4));
    key(&mut app, &journal, KeyCode::Escape);
    let count = marked(&mut app);
    assert_eq!(
        (title(&app), selected(&app), count),
        (Some("Search"), Some("t7"), Some(1))
    );
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!(title(&app), None);
}

#[test]
fn esc_in_the_review_step() {
    let journal = Journal::default().game(ARIA, "one").game(ARIA, "a dragon");
    let mut app = searched(&journal, "dragon");
    ctrl(&mut app, &journal, 't');
    alt_enter(&mut app, &journal);
    assert_eq!(list_rows(&mut app), ["a dragon"]);
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!(list_rows(&mut app), ["one", "a dragon"]);
    assert_eq!(selected(&app), Some("a dragon"));
    assert_eq!(search_row(&mut app), "> dragon");
    assert_eq!(marked(&mut app), Some(1));
}

// A drop in the review step.

#[test]
fn a_line_in_the_middle() {
    let (mut app, journal) = reviewed(&["one", "two", "three"], "", 0, 0);
    key(&mut app, &journal, KeyCode::Down);
    ctrl(&mut app, &journal, 't');
    assert_eq!(list_rows(&mut app), ["one", "three"]);
    assert_top(&mut app, &["2 lines"]);
    // The next newer line.
    assert_eq!(selected(&app), Some("three"));

    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!(marked(&mut app), Some(2));
    key(&mut app, &journal, KeyCode::End);
    assert_eq!(marked_rows(&mut app), ["one", "three"]);
}

#[test]
fn the_dropped_line_does_not_go() {
    let (mut app, journal) = reviewed(&["one", "two"], "", 0, 0);
    ctrl(&mut app, &journal, 't');
    assert_eq!(sent_texts(&mut app), ["two"]);
}

#[test]
fn a_typed_prefix_stays_after_a_drop() {
    let (mut app, journal) = reviewed(&["one", "two"], "", 0, 0);
    typed(&mut app, &journal, "say ");
    ctrl(&mut app, &journal, 't');
    assert_eq!(search_row(&mut app), "> say");
}

#[test]
fn another_key_for_the_drop() {
    let (mut app, journal) = reviewed(&["one", "two"], "", 0, 0);
    bind_keys(&mut app, &[(KeyContext::Modal, &[("f3", "search-mark")])]);
    key(&mut app, &journal, KeyCode::Function(3));
    assert_eq!(list_rows(&mut app), ["two"]);
}

#[test]
fn the_newest_line() {
    let (mut app, journal) = reviewed(&["one", "two"], "", 0, 0);
    key(&mut app, &journal, KeyCode::Down);
    ctrl(&mut app, &journal, 't');
    assert_eq!(list_rows(&mut app), ["one"]);
    assert_eq!(selected_rows(&mut app), ["one"]);
}

#[test]
fn the_newest_line_with_a_footer() {
    let (mut app, journal) = reviewed_with(&["one", "two"], ends("", "replay ends"));
    key(&mut app, &journal, KeyCode::Down);
    ctrl(&mut app, &journal, 't');
    assert_eq!(list_rows(&mut app), ["one", "replay ends"]);
    assert_eq!(selected_rows(&mut app), ["one"]);
}

#[test]
fn a_drop_of_the_header_and_of_the_footer() {
    let quote = ends("replay starts", "replay ends");
    let (mut app, journal) = reviewed_with(&["one", "two"], quote);
    key(&mut app, &journal, KeyCode::Up);
    ctrl(&mut app, &journal, 't');
    assert_eq!(selected_rows(&mut app), ["one"]);
    keys(&mut app, &journal, KeyCode::Down, 2);
    ctrl(&mut app, &journal, 't');
    assert_eq!(selected_rows(&mut app), ["two"]);
    assert_eq!(list_rows(&mut app), ["one", "two"]);
}

#[test]
fn each_drop_selects_a_marked_line_or_closes_the_review_step() {
    let texts = ["one", "two", "three"];
    for (header, footer) in [("", ""), ("head", ""), ("", "foot"), ("head", "foot")] {
        let rows = texts.len() + usize::from(!header.is_empty()) + usize::from(!footer.is_empty());
        for start in 0..rows {
            let (mut app, journal) = reviewed_with(&texts, ends(header, footer));
            key(&mut app, &journal, KeyCode::Home);
            keys(&mut app, &journal, KeyCode::Down, start);
            while title(&app) == Some("Quote") {
                let before = list_rows(&mut app).len();
                ctrl(&mut app, &journal, 't');
                let case = format!("{header:?} {footer:?} from {start}");
                assert!(selected(&app).is_some(), "{case}");
                if title(&app) == Some("Quote") {
                    assert_eq!(list_rows(&mut app).len(), before - 1, "{case}");
                }
            }
            assert_eq!(marked(&mut app), None);
        }
    }
}

#[test]
fn the_last_line() {
    let journal = Journal::default().game(ARIA, "one").game(ARIA, "two");
    let mut app = opened(&journal);
    ctrl(&mut app, &journal, 't');
    alt_enter(&mut app, &journal);
    ctrl(&mut app, &journal, 't');
    assert_eq!((title(&app), selected(&app)), (Some("Search"), Some("two")));
    assert_eq!(list_rows(&mut app), ["one", "two"]);
    assert_eq!(marked(&mut app), None);
}

#[test]
fn only_an_empty_line_is_left() {
    let (mut app, journal) = reviewed_with(&["one", ""], ends("replay starts", ""));
    ctrl(&mut app, &journal, 't');
    assert_top(&mut app, &["Quote", "0 lines", "0 sends"]);
    assert_eq!(sent_texts(&mut app), [] as [&str; 0]);
    key(&mut app, &journal, KeyCode::Escape);
    assert!(warned_after_close(&mut app, &journal, "no line to send"));
}

#[test]
fn the_last_line_with_a_header_and_a_footer() {
    let (mut app, journal) = reviewed_with(&["one"], ends("replay starts", "replay ends"));
    ctrl(&mut app, &journal, 't');
    assert_eq!(title(&app), Some("Search"));
    assert_eq!(marked(&mut app), None);
}

// The header and the footer in the review step.

#[test]
fn a_header_and_a_footer() {
    let quote = ends("replay starts", "replay ends");
    let (mut app, journal) = reviewed_with(&["one", "two"], quote);
    assert_eq!(
        list_rows(&mut app),
        ["replay starts", "one", "two", "replay ends"]
    );
    assert!(has_filter(&mut app, "replay starts"));
    assert!(has_filter(&mut app, "replay ends"));
    assert!(!has_filter(&mut app, "two"));
    assert_top(&mut app, &["4 lines", "4 sends"]);

    // The oldest line is selected, and the header is above it.
    assert_eq!(selected_rows(&mut app), ["one"]);
    key(&mut app, &journal, KeyCode::Up);
    assert_eq!(selected_rows(&mut app), ["replay starts"]);
}

/// A server that is not honest can give any text. The terminal must not get its control characters.
#[test]
fn a_control_character_from_the_server_shows_as_a_sign() {
    let quote = QuoteValues {
        prefix: "p\u{1b}q".to_owned(),
        ..ends("a\u{1b}]0;x\u{7}b", "c\u{9b}d")
    };
    let (mut app, _) = reviewed_with(&["one"], quote);
    let buffer = draw(&mut app);
    let raw: Vec<&str> = buffer
        .content()
        .iter()
        .map(Cell::symbol)
        .filter(|symbol| symbol.contains(char::is_control))
        .collect();
    assert_eq!(raw, Vec::<&str>::new());
    assert_eq!(
        list_rows(&mut app),
        ["a\u{fffd}]0;x\u{fffd}b", "one", "c\u{fffd}d"]
    );
}

#[test]
fn a_long_header() {
    let header = "h".repeat(256);
    let (mut app, _) = reviewed_with(&["one"], ends(&header, ""));
    let rows = list_rows(&mut app);
    let (line, above) = rows.split_last().expect("the row of `one`");
    assert_eq!((line.as_str(), above.concat()), ("one", header));
    let buffer = draw(&mut app);
    let first = row_with(&buffer, "hhh");
    for (y, row) in (first..).zip(above) {
        let styled = |x: u16| buffer[(x, y)].fg == xterm(0x5c, 0x63, 0x70);
        assert!(columns_of(&buffer, y, row).all(styled), "{row}");
    }
    assert_eq!(selected_rows(&mut app), ["one"]);
}

#[test]
fn only_a_footer() {
    let (mut app, _) = reviewed_with(&["one"], ends("", "replay ends"));
    assert_eq!(list_rows(&mut app), ["one", "replay ends"]);
}

#[test]
fn a_quote_with_a_header_and_a_footer() {
    let quote = QuoteValues {
        prefix: "@emit ".to_owned(),
        ..ends("replay starts", "replay ends")
    };
    let (mut app, _) = reviewed_with(&["one"], quote);
    assert_eq!(
        sent_texts(&mut app),
        ["@emit replay starts", "@emit one", "@emit replay ends"]
    );
}

#[test]
fn a_quote_with_no_header() {
    let (mut app, journal) = reviewed_with(&["one"], ends("replay starts", ""));
    key(&mut app, &journal, KeyCode::Up);
    ctrl(&mut app, &journal, 't');
    assert_eq!(sent_texts(&mut app), ["one"]);
}

#[test]
fn a_dropped_header_comes_back() {
    let (mut app, journal) = reviewed_with(&["one"], ends("replay starts", ""));
    key(&mut app, &journal, KeyCode::Up);
    ctrl(&mut app, &journal, 't');
    assert_eq!(list_rows(&mut app), ["one"]);
    key(&mut app, &journal, KeyCode::Escape);
    alt_enter(&mut app, &journal);
    assert_eq!(list_rows(&mut app), ["replay starts", "one"]);
}

#[test]
fn the_configuration_changes_during_the_review_step() {
    let (mut app, _) = reviewed_with(&["one"], ends("replay starts", ""));
    list_quote(&mut app, ends("other text", "other text"));
    assert_eq!(sent_texts(&mut app), ["replay starts", "one"]);
}

#[test]
fn another_key_for_the_mark() {
    let journal = one_two_three();
    let mut app = client();
    bind_keys(&mut app, &[(KeyContext::Modal, &[("f3", "search-mark")])]);
    ctrl(&mut app, &journal, 'f');
    key(&mut app, &journal, KeyCode::Function(3));
    assert_eq!(marked(&mut app), Some(1));
}

#[test]
fn the_keys_in_the_list_of_commands() {
    let journal = Journal::default();
    let mut app = client();
    let modifiers = Modifiers::CONTROL.union(Modifiers::SHIFT);
    chord(&mut app, &journal, KeyCode::Char('p'), modifiers);
    let before = draw(&mut app);
    ctrl(&mut app, &journal, 't');
    ctrl(&mut app, &journal, 'r');
    alt_enter(&mut app, &journal);
    assert_eq!(title(&app), Some("Commands"));
    assert_eq!(draw(&mut app), before);
}

#[test]
fn no_selected_line() {
    let journal = Journal::default();
    let mut app = opened(&journal);
    assert_eq!(list_rows(&mut app), ["no line"]);
    ctrl(&mut app, &journal, 't');
    ctrl(&mut app, &journal, 'r');
    let bottom = bottom_row(&mut app);
    assert!(!bottom.contains("marked"), "{bottom}");
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!(warnings(&mut app), [] as [&str; 0]);
}

#[test]
fn a_mark_entry_is_no_command() {
    let mut app = client();
    assert_eq!(support::run_command(&mut app, "/search-mark"), []);
    assert!(app.modal().is_none());
    assert_eq!(app.input(), "/search-mark");
    let rows = support::block_rows(&mut app, "main");
    assert!(rows.iter().any(|row| support::is_warning(row)), "{rows:?}");
}

// A failed call.

#[test]
fn the_server_is_gone() {
    let journal = (1..=500).fold(Journal::default().game(ARIA, "a dragon"), |journal, at| {
        journal.game(ARIA, &format!("t{at}"))
    });
    let mut app = opened(&journal);
    let effects = press(&mut app, KeyCode::Char('d'), Modifiers::NONE);
    assert!(
        matches!(effects.as_slice(), [Effect::SearchLines { .. }]),
        "{effects:?}"
    );
    let failed = Msg::Searched(Err("the server is gone".to_owned()));
    assert_eq!(update(&mut app, failed), []);
    assert_eq!(selected(&app), Some("t500"));
    // The view covers the warning line, so its bottom row holds the warning too.
    let bottom = bottom_row(&mut app);
    assert!(bottom.contains(FAILED), "{bottom}");

    // The next find calls again.
    typed(&mut app, &journal, "r");
    assert_eq!(selected(&app), Some("a dragon"));
    let bottom = bottom_row(&mut app);
    assert!(!bottom.contains(FAILED), "{bottom}");
    key(&mut app, &journal, KeyCode::Escape);
    assert!(warnings(&mut app).contains(&support::warning(FAILED)));
}

// The status column.

/// The rows of the lines of the view: the cell of the status column, and the text of the line.
fn status_rows(app: &mut Client) -> Vec<(String, String)> {
    let buffer = draw(app);
    let area = box_of(app, &buffer);
    (area.y + 1..area.bottom() - 2)
        .map(|y| {
            let status = buffer[(area.x + 1, y)].symbol().to_owned();
            let text = support::row_of(&buffer, y, area.x + 2..area.right() - 2);
            (status, text)
        })
        .filter(|(status, text)| status != " " || !text.is_empty())
        .collect()
}

/// `status` and `text` as [`status_rows`] gives them.
fn status_row(status: &str, text: impl Into<String>) -> (String, String) {
    (status.to_owned(), text.into())
}

#[test]
fn a_sent_line_and_a_copy_of_it() {
    let journal = Journal::default().sent(ARIA, "look").game(ARIA, "> look");
    let mut app = opened(&journal);
    assert_eq!(
        status_rows(&mut app),
        [status_row("▎", "> look"), status_row(" ", "> look")]
    );
}

#[test]
fn a_sent_line_with_a_color_code() {
    let journal = Journal::default().sent(ARIA, "a\x1b[31m\u{202e}b");
    let mut app = opened(&journal);
    assert_eq!(status_rows(&mut app), [status_row("▎", "> ab")]);
}

#[test]
fn a_sent_line_of_two_rows_has_the_bar() {
    // The lines are 76 columns wide.
    let text = format!("{} lantern", "a".repeat(70));
    let mut app = opened(&Journal::default().sent(ARIA, &text));
    let rows = status_rows(&mut app);
    let bars: Vec<&str> = rows.iter().map(|(status, _)| status.as_str()).collect();
    assert_eq!(bars, ["▎", "▎"], "{rows:?}");
    assert!(rows[1].1.ends_with("lantern"), "{rows:?}");
}

#[test]
fn a_line_with_a_hidden_character_has_the_sign() {
    let journal = Journal::default().game(ARIA, "g\u{202e}old");
    let mut app = opened(&journal);
    assert_eq!(status_rows(&mut app), [status_row("\u{fffd}", "gold")]);
}

#[test]
fn the_matches_of_a_line_with_a_hidden_character() {
    let journal = Journal::default().game(ARIA, "g\u{202e}old coin");
    let mut app = searched(&journal, "coin");
    let buffer = draw(&mut app);
    assert_eq!(status_rows(&mut app), [status_row("\u{fffd}", "gold coin")]);
    assert_eq!(matched(&buffer, "gold coin")[..5], [false; 5]);
    assert_eq!(matched(&buffer, "gold coin")[5..], [true; 4]);
}

#[test]
fn a_selected_sent_line_keeps_the_bar() {
    let journal = Journal::default().game(ARIA, "one").sent(ARIA, "look");
    let mut app = opened(&journal);
    let buffer = draw(&mut app);
    let x = box_of(&app, &buffer).x + 1;
    let cell = &buffer[(x, row_with(&buffer, "> look"))];
    assert_eq!(selected(&app), Some("look"));
    assert_eq!(cell.symbol(), "▎");
    assert!(cell.modifier.contains(Modifier::REVERSED), "{cell:?}");
}

#[test]
fn a_line_of_76_letters_takes_one_row() {
    let text = "a".repeat(76);
    let mut app = opened(&Journal::default().game(ARIA, &text));
    assert_eq!(status_rows(&mut app), [status_row(" ", text)]);
}

#[test]
fn the_header_and_the_footer_have_no_bar() {
    let quote = ends("replay starts", "replay ends");
    let (mut app, _) = reviewed_with(&["g\u{202e}old"], quote);
    assert_eq!(
        status_rows(&mut app),
        [
            status_row(" ", "replay starts"),
            status_row("\u{fffd}", "gold"),
            status_row(" ", "replay ends"),
        ]
    );
}
