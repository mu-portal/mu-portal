//! The search view: the list of the lines that match, the lines around a line, its keys and its
//! box.

use std::collections::VecDeque;

use jiff::tz::TimeZone;
use mu_client::ClientEvent;
use mu_config::KeyContext;
use mu_config::ansi::plain;
use mu_config::matching::Query;
use mu_model::{SearchFrom, SearchKinds};
use mu_proto::{Event, EventKind, GetClientConfigResponse, SearchLinesResponse, Source, World};
use mu_tui::EntryId;
use mu_tui::entry_view::Styles;
use mu_tui::modal::Modal;
use mu_tui::search_view::SearchView;
use mu_tui::view;
use mu_tui::width::Profile;
use proptest::prelude::*;
use ratatui::Terminal;
use ratatui::backend::TestBackend;
use ratatui::buffer::Buffer;
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use termina::Event as TermEvent;
use termina::event::{KeyCode, Modifiers};
use unicode_segmentation::UnicodeSegmentation;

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
            let kind = match kinds {
                SearchKinds::All => true,
                SearchKinds::Game | SearchKinds::Ic => !sent,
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

/// The texts of the lines of the open search view, the newest last.
fn texts(app: &Client) -> Vec<&str> {
    let lines = found(app).lines().iter();
    lines.map(|line| line.text.as_str()).collect()
}

/// The text of the selected line of the list of the open search view.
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

/// The model of `alpha/aria` that shows the lines around the newest line of `journal` that
/// matches `text`.
fn around(journal: &Journal, text: &str) -> Client {
    let mut app = searched(journal, text);
    key(&mut app, journal, KeyCode::Enter);
    assert!(found(&app).shows_around());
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

/// The bottom row of the frame of the open modal of `app`.
fn bottom_row(app: &mut Client) -> String {
    let buffer = draw(app);
    box_rows(app, &buffer).pop().expect("the bottom row")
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

/// The rows of the list of the search view of `app`, with no search row.
fn list_rows(app: &mut Client) -> Vec<String> {
    let buffer = draw(app);
    inner_rows(app, &buffer, 1)
}

/// The rows of the lines around a line that the search view of `app` shows.
fn around_rows(app: &mut Client) -> Vec<String> {
    let buffer = draw(app);
    inner_rows(app, &buffer, 0)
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
    assert_eq!(search_row(&mut app), "> type to filter");
}

#[test]
fn the_command_gives_the_text() {
    let journal = Journal::default().game(ARIA, "The dragon enters the cave.");
    let mut app = client();
    let effects = support::run_command(&mut app, "/search drag cav");
    let rest = serve(&mut app, &journal, effects);
    assert_eq!(sends_of(&rest), []);
    assert_eq!(search_row(&mut app), "> drag cav");
    let rows = list_rows(&mut app);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(rows[0].ends_with("The dragon enters the cave."), "{rows:?}");
    assert_eq!(app.input(), "");
}

#[test]
fn another_key_opens_the_view() {
    let mut app = client();
    bind_keys(&mut app, &[(KeyContext::Panes, &[("alt+s", "search")])]);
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
    typed(&mut app, &journal, "search");
    key(&mut app, &journal, KeyCode::Enter);
    key(&mut app, &journal, KeyCode::Enter);
    assert_eq!(title(&app), Some("Search"));
    assert_eq!(search_row(&mut app), "> type to filter");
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
fn no_world_in_focus() {
    let mut app = client_of(&[]);
    ctrl(&mut app, &Journal::default(), 'f');
    let top = top_row(&mut app);
    assert!(top.contains("all worlds"), "{top}");
}

// The list of the lines that match.

#[test]
fn an_empty_search_text() {
    let journal = Journal::default()
        .game(ARIA, "one")
        .game(ARIA, "two")
        .game(ARIA, "three");
    let mut app = opened(&journal);
    let buffer = draw(&mut app);
    let rows = inner_rows(&app, &buffer, 1);
    let ends: Vec<&str> = rows.iter().map(|row| &row[18..]).collect();
    assert_eq!(ends, ["one", "two", "three"]);
    assert_eq!(selected(&app), Some("three"));
    let area = box_of(&app, &buffer);
    let reversed = |y: u16| {
        buffer[(area.x + 2, y)]
            .modifier
            .contains(Modifier::REVERSED)
    };
    let (two, three) = (area.bottom() - 4, area.bottom() - 3);
    assert_eq!((reversed(two), reversed(three)), (false, true));
}

#[test]
fn no_match() {
    let journal = Journal::default().game(ARIA, "one");
    let mut app = searched(&journal, "zzzz");
    assert_eq!(list_rows(&mut app), ["no match"]);
    key(&mut app, &journal, KeyCode::Enter);
    assert_eq!(list_rows(&mut app), ["no match"]);
    assert!(!found(&app).shows_around());
}

#[test]
fn a_search_that_still_runs() {
    let mut app = client();
    let effects = press(&mut app, KeyCode::Char('f'), Modifiers::CONTROL);
    assert!(
        matches!(effects.as_slice(), [Effect::SearchLines { .. }]),
        "{effects:?}"
    );
    assert_eq!(list_rows(&mut app), ["searching"]);
    assert_eq!(selected(&app), None);
}

#[test]
fn a_paste_goes_to_the_search_text() {
    let journal = Journal::default();
    let mut app = opened(&journal);
    paste(&mut app, &journal, "dragon\nx");
    assert_eq!(search_row(&mut app), "> dragon");
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!((title(&app), app.input()), (None, String::new()));
}

// The limit of the search text.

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
    paste(&mut app, &journal, &format!("/search {}", "a".repeat(1100)));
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

// The search while the user types.

fn two_dragons() -> Journal {
    Journal::default()
        .game(ARIA, "a dragon")
        .game(ARIA, "a drake")
}

#[test]
fn each_character_narrows_the_list() {
    let journal = two_dragons();
    let mut app = searched(&journal, "dra");
    assert_eq!(texts(&app), ["a dragon", "a drake"]);
    let effects = press(&mut app, KeyCode::Char('g'), Modifiers::NONE);
    // The list keeps its rows until the first lines of the new text come.
    assert_eq!(texts(&app), ["a dragon", "a drake"]);
    assert_eq!(serve(&mut app, &journal, effects), []);
    assert_eq!(texts(&app), ["a dragon"]);
}

#[test]
fn the_rows_stay_while_a_call_finds_no_line() {
    let journal = two_dragons();
    let mut app = searched(&journal, "dra");
    press(&mut app, KeyCode::Char('g'), Modifiers::NONE);
    // The first call for `drag` stopped before the event 2, and it found no line.
    let answer = SearchLinesResponse {
        journal_id: "j".to_owned(),
        next: 2,
        reached_time_ms: 2000,
        ..Default::default()
    };
    let second = update(&mut app, Msg::Searched(Ok(Box::new(answer))));
    let kept: Vec<String> = texts(&app).into_iter().map(str::to_owned).collect();
    assert_eq!(serve(&mut app, &journal, second), []);
    assert_eq!(
        (kept, texts(&app), selected(&app)),
        (
            vec!["a dragon".to_owned(), "a drake".to_owned()],
            vec!["a dragon"],
            Some("a dragon")
        )
    );
}

#[test]
fn backspace_widens_the_list() {
    let journal = two_dragons();
    let mut app = searched(&journal, "drag");
    key(&mut app, &journal, KeyCode::Backspace);
    assert_eq!(search_row(&mut app), "> dra");
    assert_eq!(texts(&app), ["a dragon", "a drake"]);
}

// What a row shows.

#[test]
fn the_time_of_a_line() {
    let journal = Journal::default()
        .game(ARIA, "a dragon")
        .at(utc(2026, 11, 30, 2, 14));
    let mut app = client_in(TimeZone::fixed(jiff::tz::offset(-5)), &[ARIA]);
    ctrl(&mut app, &journal, 'f');
    assert_eq!(list_rows(&mut app), ["2026-11-29 21:14  a dragon"]);
}

#[test]
fn a_sent_line() {
    let journal = Journal::default()
        .sent(ARIA, "look")
        .at(utc(2026, 12, 17, 20, 3));
    let mut app = client_in(TimeZone::UTC, &[ARIA]);
    ctrl(&mut app, &journal, 'f');
    assert_eq!(list_rows(&mut app), ["2026-12-17 20:03  > look"]);
}

#[test]
fn the_matched_characters() {
    let journal = Journal::default().game(ARIA, "The dragon enters the cave.");
    let mut app = searched(&journal, "drag cav");
    let buffer = draw(&mut app);
    let y = box_of(&app, &buffer).bottom() - 3;
    let marked = |text: &str| -> Vec<bool> {
        columns_of(&buffer, y, text)
            .map(|x| {
                let cell = &buffer[(x, y)];
                cell.fg == xterm(0x61, 0xaf, 0xef) && cell.modifier.contains(Modifier::BOLD)
            })
            .collect()
    };
    assert_eq!(marked("drag"), [true; 4]);
    assert_eq!(marked("cav"), [true; 3]);
    assert_eq!(marked("on enters the "), [false; 14]);
}

#[test]
fn a_match_at_the_end_of_a_long_line() {
    let journal = Journal::default().game(ARIA, &format!("{} lantern", "a".repeat(300)));
    let mut app = searched(&journal, "lantern");
    let rows = list_rows(&mut app);
    let [row] = rows.as_slice() else {
        panic!("more than one row: {rows:?}");
    };
    let text = row.split_once("  ").expect("a time").1;
    assert!(text.starts_with('…'), "{row}");
    assert!(text.contains("lantern"), "{row}");
}

#[test]
fn a_sent_text_of_two_lines() {
    let journal = Journal::default().sent(ARIA, "Aria waves.%rShe sits down.");
    let mut app = with_a_line_break();
    ctrl(&mut app, &journal, 'f');
    typed(&mut app, &journal, "sits");
    let rows = list_rows(&mut app);
    assert!(
        rows[0].ends_with("  > Aria waves.⏎She sits down."),
        "{rows:?}"
    );
}

proptest! {
    #[test]
    fn a_row_is_never_wider_than_its_width(
        pieces in proptest::collection::vec(
            proptest::sample::select(&["a", "bc", "漢", "\u{301}", "👩\u{200d}🚀", " "][..]),
            0..150,
        ),
        at in any::<proptest::sample::Index>(),
        width in 30usize..=120,
        wide in any::<bool>(),
    ) {
        let profile = if wide { Profile::learn(&[("…", 2)]) } else { Profile::default() };
        let at = at.index(pieces.len() + 1);
        // The space keeps a combining character out of the grapheme of `z`.
        let text = format!("{}z {}", pieces[..at].concat(), pieces[at..].concat());
        let journal = Journal::default().game(ARIA, &text);
        let app = searched(&journal, "z");
        let styles = Styles {
            matched: Style::new().add_modifier(Modifier::BOLD),
            ..Styles::default()
        };
        let row = found(&app).row(0, &styles, width, &profile);
        let cells = |text: &str| -> usize {
            text.graphemes(true).map(|part| profile.width(part)).sum()
        };
        let used: usize = row.spans.iter().map(|span| cells(&span.content)).sum();
        prop_assert!(used <= width, "{used} cells in {width}");
        // The row shows the matched character.
        let marked: Vec<&str> = row
            .spans
            .iter()
            .filter(|span| span.style.add_modifier.contains(Modifier::BOLD))
            .map(|span| span.content.as_ref())
            .collect();
        prop_assert_eq!(marked, ["z"]);
        let shown: String = row.spans.iter().skip(1).map(|span| span.content.as_ref()).collect();
        let whole = cells(&text) + 18 <= width;
        prop_assert_eq!(shown == text, whole, "{:?}", shown);
    }
}

// The frame.

#[test]
fn the_scope_and_the_kinds() {
    let mut app = opened(&Journal::default());
    let top = top_row(&mut app);
    for part in ["Search", ARIA, "all lines"] {
        assert!(top.contains(part), "{top}");
    }
}

#[test]
fn a_search_that_reached_the_oldest_line() {
    let journal = Journal::numbered(1, 3);
    let mut app = opened(&journal);
    let bottom = bottom_row(&mut app);
    assert!(bottom.contains("1-3/3"), "{bottom}");
    assert!(
        !bottom.contains('+') && !bottom.contains("back to"),
        "{bottom}"
    );
}

#[test]
fn older_lines_can_match() {
    let mut journal = Journal::numbered(1, 150);
    journal.events[50].time_ms = utc(2026, 11, 12, 8, 0);
    let mut app = client_in(TimeZone::UTC, &[ARIA]);
    ctrl(&mut app, &journal, 'f');
    let bottom = bottom_row(&mut app);
    assert!(bottom.contains("/100+"), "{bottom}");
    assert!(bottom.contains("back to 2026-11-12"), "{bottom}");
}

// The pages of the list.

#[test]
fn the_next_100_lines() {
    let journal = Journal::numbered(1, 150);
    let mut app = opened(&journal);
    let effects = press(&mut app, KeyCode::Home, Modifiers::NONE);
    assert_eq!(selected(&app), Some("t51"));
    assert_eq!(serve(&mut app, &journal, effects), []);
    assert_eq!((texts(&app).len(), selected(&app)), (150, Some("t51")));
    key(&mut app, &journal, KeyCode::Home);
    assert_eq!(selected(&app), Some("t1"));
}

#[test]
fn the_limit_of_the_loaded_lines() {
    let journal = Journal::numbered(1, 1200);
    let mut app = opened(&journal);
    let mut before = None;
    while before != selected(&app).map(str::to_owned) {
        before = selected(&app).map(str::to_owned);
        key(&mut app, &journal, KeyCode::Home);
    }
    assert_eq!(before.as_deref(), Some("t201"));
    let bottom = bottom_row(&mut app);
    assert!(bottom.contains("/1000"), "{bottom}");
    assert!(bottom.contains("narrow the search"), "{bottom}");
}

// The kinds and the scope.

#[test]
fn three_steps() {
    let journal = Journal::default()
        .game(ARIA, "Bob waves.")
        .sent(ARIA, "wave bob");
    let mut app = searched(&journal, "bob");
    key(&mut app, &journal, KeyCode::Tab);
    assert!(top_row(&mut app).contains("game lines"));
    assert_eq!(texts(&app), ["Bob waves."]);
    key(&mut app, &journal, KeyCode::Tab);
    assert!(top_row(&mut app).contains("sent lines"));
    let rows = list_rows(&mut app);
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert!(rows[0].ends_with("  > wave bob"), "{rows:?}");
    key(&mut app, &journal, KeyCode::Tab);
    assert!(top_row(&mut app).contains("all lines"));
    assert_eq!(texts(&app), ["Bob waves.", "wave bob"]);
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

fn two_worlds() -> Journal {
    Journal::default()
        .game(ARIA, "a dragon")
        .at(utc(2026, 12, 17, 20, 3))
        .game(BRYN, "two dragons")
        .at(utc(2026, 12, 17, 20, 3))
}

/// The model of `alpha/aria`, which has the focus, and `beta/bryn`, with the search view open on
/// `journal` with the search text `text`.
fn searched_in_two(journal: &Journal, text: &str) -> Client {
    let mut app = client_in(TimeZone::UTC, &[ARIA, BRYN]);
    assert_eq!(app.focused(), Some(ARIA));
    ctrl(&mut app, journal, 'f');
    typed(&mut app, journal, text);
    app
}

#[test]
fn all_worlds_and_back() {
    let journal = two_worlds();
    let mut app = searched_in_two(&journal, "dragon");
    ctrl(&mut app, &journal, 'a');
    assert!(top_row(&mut app).contains("all worlds"));
    assert_eq!(texts(&app), ["a dragon", "two dragons"]);
    ctrl(&mut app, &journal, 'a');
    assert!(top_row(&mut app).contains(ARIA));
    assert_eq!(texts(&app), ["a dragon"]);
}

#[test]
fn the_rows_of_two_worlds() {
    let journal = two_worlds();
    let mut app = searched_in_two(&journal, "dragon");
    ctrl(&mut app, &journal, 'a');
    assert_eq!(
        list_rows(&mut app),
        [
            "2026-12-17 20:03  alpha/aria  a dragon",
            "2026-12-17 20:03  beta/bryn  two dragons"
        ]
    );
}

#[test]
fn the_scope_with_no_world_in_focus() {
    let journal = Journal::default()
        .game(ARIA, "a dragon")
        .game(ARIA, "a cave");
    let mut app = client_of(&[]);
    ctrl(&mut app, &journal, 'f');
    key(&mut app, &journal, KeyCode::Up);
    assert_eq!(selected(&app), Some("a dragon"));
    // The key starts no search, and the selection stays.
    assert_eq!(press(&mut app, KeyCode::Char('a'), Modifiers::CONTROL), []);
    assert_eq!(selected(&app), Some("a dragon"));
    assert!(top_row(&mut app).contains("all worlds"));
}

// The lines around a line.

fn three_lines() -> Journal {
    Journal::default()
        .game(ARIA, "one")
        .at(utc(2026, 11, 28, 9, 30))
        .game(ARIA, "a dragon")
        .at(utc(2026, 11, 29, 21, 14))
        .game(ARIA, "three")
}

#[test]
fn the_lines_around_a_line() {
    let journal = three_lines();
    let mut app = client_in(TimeZone::UTC, &[ARIA]);
    ctrl(&mut app, &journal, 'f');
    typed(&mut app, &journal, "dragon");
    key(&mut app, &journal, KeyCode::Enter);
    let buffer = draw(&mut app);
    assert_eq!(inner_rows(&app, &buffer, 0), ["one", "a dragon", "three"]);
    assert_eq!(found(&app).selected_event(), Some(2));
    let area = box_of(&app, &buffer);
    let reversed: Vec<bool> = (1..=3)
        .map(|row| buffer[(area.x + 2, area.y + row)].modifier)
        .map(|modifier| modifier.contains(Modifier::REVERSED))
        .collect();
    assert_eq!(reversed, [false, true, false]);
    let top = box_rows(&app, &buffer).remove(0);
    assert!(
        top.contains(ARIA) && top.contains("2026-11-29 21:14"),
        "{top}"
    );
}

#[test]
fn a_line_of_another_world() {
    let journal = Journal::default()
        .game(BRYN, "two dragons")
        .game(BRYN, "a cave");
    let mut app = searched_in_two(&journal, "");
    ctrl(&mut app, &journal, 'a');
    key(&mut app, &journal, KeyCode::Up);
    assert_eq!(selected(&app), Some("two dragons"));
    key(&mut app, &journal, KeyCode::Enter);
    assert_eq!(around_rows(&mut app), ["two dragons", "a cave"]);
    let top = top_row(&mut app);
    assert!(top.contains(BRYN), "{top}");
}

#[test]
fn a_line_of_a_world_that_the_server_no_longer_has() {
    let journal = Journal::default()
        .game(BRYN, "two dragons")
        .game(BRYN, "a cave");
    let mut app = searched_in_two(&journal, "");
    ctrl(&mut app, &journal, 'a');
    update(&mut app, Msg::Listed(Ok(vec![world_of(ARIA)])));
    key(&mut app, &journal, KeyCode::Up);
    assert_eq!(selected(&app), Some("two dragons"));
    assert_eq!(press(&mut app, KeyCode::Enter, Modifiers::NONE), []);
    assert!(!found(&app).shows_around());
    assert_eq!(list_rows(&mut app).len(), 2);
}

#[test]
fn the_pane_stays() {
    // The pane holds more lines than it has rows, so a scroll to the line `t7` changes its rows.
    let journal = Journal::numbered(1, 60);
    let mut app = client();
    for event in &journal.events {
        update(&mut app, game_line(ARIA, &event.text, &[]));
    }
    let before = support::block_rows(&mut app, "main");
    // A row holds its line and the scrollbar of the pane.
    let line = |row: &String| row.split_whitespace().next().map(str::to_owned);
    let lines: Vec<_> = before.iter().filter_map(line).collect();
    assert_eq!(lines.last().map(String::as_str), Some("t60"));
    assert!(!lines.iter().any(|line| line == "t7"), "{lines:?}");
    ctrl(&mut app, &journal, 'f');
    typed(&mut app, &journal, "t7");
    assert_eq!(selected(&app), Some("t7"));
    key(&mut app, &journal, KeyCode::Enter);
    assert!(found(&app).shows_around());
    key(&mut app, &journal, KeyCode::Escape);
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!(title(&app), None);
    assert_eq!(support::block_rows(&mut app, "main"), before);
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
    typed(&mut app, &journal, "dragon");
    key(&mut app, &journal, KeyCode::Enter);
    let buffer = draw(&mut app);
    assert_eq!(around_rows(&mut app), ["a dragon"]);
    assert_eq!(colors(&buffer), of_the_pane);
    // The red of the game is not the color of the text of a modal.
    let journal = Journal::default().game(ARIA, "a dragon");
    let mut plain = around(&journal, "dragon");
    assert_ne!(colors(&draw(&mut plain)), of_the_pane);
}

#[test]
fn the_date_follows_the_selection() {
    let journal = three_lines();
    let mut app = client_in(TimeZone::UTC, &[ARIA]);
    ctrl(&mut app, &journal, 'f');
    typed(&mut app, &journal, "dragon");
    key(&mut app, &journal, KeyCode::Enter);
    key(&mut app, &journal, KeyCode::Up);
    let top = top_row(&mut app);
    assert!(top.contains("2026-11-28 09:30"), "{top}");
}

#[test]
fn a_long_line_wraps() {
    let journal = Journal::default().game(ARIA, &format!("{} lantern", "a".repeat(100)));
    let mut app = around(&journal, "lantern");
    let buffer = draw(&mut app);
    let rows = inner_rows(&app, &buffer, 0);
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert!(rows[1].ends_with(" lantern"), "{rows:?}");
    let all = box_rows(&app, &buffer);
    assert!(!all.iter().any(|row| row.contains('…')), "{all:?}");
    assert!(
        !all.iter().any(|row| row.contains("type to filter")),
        "{all:?}"
    );
}

#[test]
fn a_sent_text_in_the_lines() {
    let journal = Journal::default()
        .game(ARIA, "one")
        .sent(ARIA, "Aria waves.%rShe sits down.");
    let mut app = with_a_line_break();
    ctrl(&mut app, &journal, 'f');
    key(&mut app, &journal, KeyCode::Enter);
    assert_eq!(
        around_rows(&mut app),
        ["one", "> Aria waves.", "  She sits down."]
    );
    let buffer = draw(&mut app);
    let area = box_of(&app, &buffer);
    let reversed: Vec<bool> = (1..=3)
        .map(|row| buffer[(area.x + 2, area.y + row)].modifier)
        .map(|modifier| modifier.contains(Modifier::REVERSED))
        .collect();
    assert_eq!(reversed, [false, true, true]);
}

#[test]
fn up_and_down_in_the_lines() {
    let journal = three_lines();
    let mut app = around(&journal, "dragon");
    key(&mut app, &journal, KeyCode::Up);
    assert_eq!(found(&app).selected_event(), Some(1));
    key(&mut app, &journal, KeyCode::Down);
    key(&mut app, &journal, KeyCode::Down);
    assert_eq!(found(&app).selected_event(), Some(3));
}

#[test]
fn typed_text_and_enter() {
    let journal = three_lines();
    let mut app = around(&journal, "dragon");
    let before = draw(&mut app);
    typed(&mut app, &journal, "x");
    key(&mut app, &journal, KeyCode::Enter);
    assert_eq!(draw(&mut app), before);
    assert_eq!(found(&app).selected_event(), Some(2));
    key(&mut app, &journal, KeyCode::Escape);
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!((title(&app), app.input()), (None, String::new()));
}

#[test]
fn the_kinds_and_the_scope_in_the_lines() {
    let journal = three_lines();
    let mut app = around(&journal, "dragon");
    let before = draw(&mut app);
    key(&mut app, &journal, KeyCode::Tab);
    ctrl(&mut app, &journal, 'a');
    assert_eq!(draw(&mut app), before);
    key(&mut app, &journal, KeyCode::Escape);
    let top = top_row(&mut app);
    assert!(top.contains(ARIA) && top.contains("all lines"), "{top}");
}

#[test]
fn older_lines() {
    let journal = Journal::numbered(1, 300);
    let mut app = around(&journal, "t250");
    let effects = press(&mut app, KeyCode::Home, Modifiers::NONE);
    assert_eq!(found(&app).selected_event(), Some(151));
    assert_eq!(serve(&mut app, &journal, effects), []);
    assert_eq!(found(&app).selected_event(), Some(151));
    key(&mut app, &journal, KeyCode::Home);
    assert_eq!(found(&app).selected_event(), Some(51));
}

#[test]
fn older_lines_while_the_newer_side_reads() {
    let journal = Journal::numbered(1, 300);
    let mut app = searched(&journal, "t250");
    let older = press(&mut app, KeyCode::Enter, Modifiers::NONE);
    let [older] = older.as_slice() else {
        panic!("one call for the older side: {older:?}");
    };
    let answer = Box::new(journal.answer(older));
    let newer = update(&mut app, Msg::Searched(Ok(answer)));
    // The call for the newer side runs, so the request for older lines waits behind it.
    let during = press(&mut app, KeyCode::Home, Modifiers::NONE);
    assert_eq!(serve(&mut app, &journal, newer), []);
    press(&mut app, KeyCode::Home, Modifiers::NONE);
    assert_eq!(
        (during, found(&app).selected_event()),
        (Vec::new(), Some(51))
    );
}

#[test]
fn newer_lines_than_the_search() {
    let journal = Journal::numbered(1, 1);
    let mut app = around(&journal, "t1");
    assert_eq!(around_rows(&mut app), ["t1"]);
    let journal = Journal::numbered(1, 2);
    key(&mut app, &journal, KeyCode::Down);
    assert_eq!(around_rows(&mut app), ["t1", "t2"]);
}

// How the view goes back and closes.

#[test]
fn back_to_the_list() {
    let journal = Journal::numbered(1, 3);
    let mut app = searched(&journal, "t");
    key(&mut app, &journal, KeyCode::Up);
    assert_eq!(selected(&app), Some("t2"));
    key(&mut app, &journal, KeyCode::Enter);
    assert!(found(&app).shows_around());
    key(&mut app, &journal, KeyCode::Escape);
    assert!(!found(&app).shows_around());
    assert_eq!(search_row(&mut app), "> t");
    assert_eq!(
        (texts(&app), selected(&app)),
        (vec!["t1", "t2", "t3"], Some("t2"))
    );
}

#[test]
fn a_second_esc() {
    let journal = Journal::numbered(1, 3);
    let mut app = client();
    type_text(&mut app, "draft");
    ctrl(&mut app, &journal, 'f');
    typed(&mut app, &journal, "t");
    key(&mut app, &journal, KeyCode::Enter);
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!(title(&app), Some("Search"));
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
    assert_eq!(search_row(&mut app), "> type to filter");
    let top = top_row(&mut app);
    assert!(top.contains("all lines"), "{top}");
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
    bind_keys(&mut app, &[(KeyContext::Panes, &[("alt+up", "search")])]);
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
fn up_and_down() {
    let journal = Journal::default()
        .game(ARIA, "one")
        .game(ARIA, "two")
        .game(ARIA, "three");
    let mut app = opened(&journal);
    key(&mut app, &journal, KeyCode::Up);
    key(&mut app, &journal, KeyCode::Up);
    key(&mut app, &journal, KeyCode::Down);
    assert_eq!(selected(&app), Some("two"));
}

#[test]
fn another_key_for_the_kinds() {
    let journal = Journal::default();
    let mut app = client();
    bind_keys(&mut app, &[(KeyContext::Modal, &[("f2", "search-kinds")])]);
    ctrl(&mut app, &journal, 'f');
    key(&mut app, &journal, KeyCode::Function(2));
    let top = top_row(&mut app);
    assert!(top.contains("game lines"), "{top}");
}

#[test]
fn a_modal_entry_is_no_command() {
    let mut app = client();
    assert_eq!(support::run_command(&mut app, "/search-kinds"), []);
    assert!(app.modal().is_none());
    assert_eq!(app.input(), "/search-kinds");
    let rows = support::block_rows(&mut app, "main");
    assert!(rows.iter().any(|row| support::is_warning(row)), "{rows:?}");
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
fn above_the_editor() {
    let mut app = opened(&Journal::default());
    let buffer = draw(&mut app);
    let area = box_of(&app, &buffer);
    assert_eq!((area.x, area.y, area.width), (0, 0, 80));
    let solved = mu_tui::solved(&app, 80, 24);
    let editor = solved.pane_of(&app.input_id()).expect("the editor").area;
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
fn a_new_line_does_not_come_into_the_list() {
    let journal = Journal::default().game(ARIA, "a dragon");
    let mut app = searched(&journal, "dragon");
    assert_eq!(update(&mut app, game_line(ARIA, "two dragons", &[])), []);
    assert_eq!(texts(&app), ["a dragon"]);
}

#[test]
fn the_world_leaves_the_list() {
    let journal = Journal::default();
    let mut app = client_of(&[ARIA, BRYN]);
    ctrl(&mut app, &journal, 'f');
    assert_eq!(title(&app), Some("Search"));
    update(&mut app, Msg::Listed(Ok(vec![world_of(BRYN)])));
    assert_eq!((title(&app), app.focused()), (None, Some(BRYN)));
    assert_eq!(app.core.snapshot().search, None);
}

#[test]
fn the_focus_moves_to_another_world() {
    let journal = Journal::default();
    let mut app = client_of(&[ARIA, BRYN]);
    ctrl(&mut app, &journal, 'f');
    let next = Msg::Run {
        entry: EntryId::named("focus-next").expect("an entry"),
        arg: None,
    };
    update(&mut app, next);
    assert_eq!((title(&app), app.focused()), (None, Some(BRYN)));
    assert_eq!(app.core.snapshot().search, None);
}

#[test]
fn the_world_of_the_lines_leaves_the_list() {
    let journal = Journal::default().game(BRYN, "two dragons");
    let mut app = searched_in_two(&journal, "");
    ctrl(&mut app, &journal, 'a');
    key(&mut app, &journal, KeyCode::Enter);
    assert!(found(&app).shows_around());
    update(&mut app, Msg::Listed(Ok(vec![world_of(ARIA)])));
    assert!(!found(&app).shows_around());
    assert_eq!(texts(&app), ["two dragons"]);
}

#[test]
fn a_new_journal() {
    let journal = Journal::default().game(ARIA, "a dragon");
    let mut app = searched(&journal, "dragon");
    let reset = ClientEvent::Reset {
        journal_id: "another".to_owned().into(),
        first_seq: 1,
        last_seq: 0,
    };
    update(&mut app, Msg::Client(reset));
    assert_eq!(title(&app), None);
}

#[test]
fn the_view_closes_the_search_of_the_core() {
    let journal = three_lines();
    let mut app = around(&journal, "dragon");
    let seen = app.core.snapshot();
    assert!(seen.search.is_some() && seen.around.is_some());
    key(&mut app, &journal, KeyCode::Escape);
    let seen = app.core.snapshot();
    assert!(seen.search.is_some() && seen.around.is_none());
    key(&mut app, &journal, KeyCode::Escape);
    assert_eq!(app.core.snapshot().search, None);
}

#[test]
fn the_server_is_gone() {
    let journal = Journal::default().game(ARIA, "a dragon");
    let mut app = searched(&journal, "dragon");
    let effects = press(&mut app, KeyCode::Char('s'), Modifiers::NONE);
    assert!(
        matches!(effects.as_slice(), [Effect::SearchLines { .. }]),
        "{effects:?}"
    );
    let failed = Msg::Searched(Err("the server is gone".to_owned()));
    assert_eq!(update(&mut app, failed), []);
    assert_eq!(texts(&app), ["a dragon"]);
    let rows = list_rows(&mut app);
    assert!(rows[0].ends_with("a dragon"), "{rows:?}");
    // The view covers the warning line, so its bottom row holds the warning too.
    let bottom = bottom_row(&mut app);
    assert!(bottom.contains(FAILED), "{bottom}");

    // The next change of the search text searches again.
    key(&mut app, &journal, KeyCode::Backspace);
    assert_eq!(texts(&app), ["a dragon"]);
    let bottom = bottom_row(&mut app);
    assert!(!bottom.contains(FAILED), "{bottom}");
    key(&mut app, &journal, KeyCode::Escape);
    let rows = support::block_rows(&mut app, "main");
    let warning = support::warning("the search failed: the server is gone");
    assert!(rows.contains(&warning), "{rows:?}");
}

#[test]
fn a_failed_first_search_is_not_no_match() {
    let mut app = client();
    let effects = press(&mut app, KeyCode::Char('f'), Modifiers::CONTROL);
    assert!(
        matches!(effects.as_slice(), [Effect::SearchLines { .. }]),
        "{effects:?}"
    );
    assert_eq!(list_rows(&mut app), ["searching"]);
    let failed = Msg::Searched(Err("the server is gone".to_owned()));
    assert_eq!(update(&mut app, failed), []);
    assert_eq!(list_rows(&mut app), [FAILED]);
}

#[test]
fn a_failed_read_of_the_lines_around_a_line() {
    let journal = Journal::default().game(ARIA, "a dragon");
    let mut app = searched(&journal, "dragon");
    let effects = press(&mut app, KeyCode::Enter, Modifiers::NONE);
    assert!(
        matches!(effects.as_slice(), [Effect::SearchLines { .. }]),
        "{effects:?}"
    );
    let failed = Msg::Searched(Err("the server is gone".to_owned()));
    assert_eq!(update(&mut app, failed), []);
    assert_eq!(around_rows(&mut app), [FAILED]);

    // The list of the search has no warning of that read.
    key(&mut app, &journal, KeyCode::Escape);
    let bottom = bottom_row(&mut app);
    assert!(!bottom.contains(FAILED), "{bottom}");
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
