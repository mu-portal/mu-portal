//! The history search: the ranking of the texts, the list, its keys and its box.

use mu_client::ClientEvent;
use mu_client::Send;
use mu_config::KeyContext;
use mu_model::history::{HISTORY_LIMIT, History};
use mu_model::rank::rank_words;
use mu_proto::{Event, EventKind, GetClientConfigResponse, SearchLinesResponse, Source};
use mu_tui::completion::Anchor;
use mu_tui::entry_view::Styles;
use mu_tui::history_search::Search;
use mu_tui::modal::{Modal, ModalMove};
use mu_tui::probe::Outcome;
use mu_tui::view;
use mu_tui::width::Profile;
use proptest::prelude::*;
use ratatui::Terminal;
use ratatui::backend::{Backend, TestBackend};
use ratatui::buffer::{Buffer, Cell};
use ratatui::layout::Rect;
use ratatui::style::{Modifier, Style};
use termina::Event as TermEvent;
use termina::event::{KeyCode, Modifiers, MouseEvent, MouseEventKind};
use unicode_segmentation::UnicodeSegmentation;

use support::{
    Client, Effect, Msg, bind_keys, press, refused, reset_to, send_of, sends_of, taken, type_lines,
    type_text, update, world_of, xterm,
};

mod support;

/// The texts that match `filter`, best first.
fn ranked<'a>(filter: &str, texts: &[&'a str]) -> Vec<&'a str> {
    rank_words(filter, texts)
        .into_iter()
        .map(|(place, _)| texts[place])
        .collect()
}

/// The matched places of `text`.
fn places(filter: &str, text: &str) -> Option<Vec<u32>> {
    rank_words(filter, &[text]).pop().map(|(_, places)| places)
}

/// `start`, then spaces, so that the text takes `bytes` bytes.
fn padded(start: &str, bytes: usize) -> String {
    format!(
        "{start:<width$}",
        width = start.chars().count() + bytes - start.len()
    )
}

#[test]
fn a_word_at_the_end_of_a_text() {
    assert_eq!(places("at", "meet at"), Some(vec![5, 6]));
    assert_eq!(places("wave", "é wave"), Some(vec![2, 3, 4, 5]));
    let long = format!("{}é lantern", "x ".repeat(2044));
    assert_eq!(ranked("lantern", &[&long]), [long.as_str()]);
}

#[test]
fn a_word_that_starts_with_digits() {
    let texts = ["meet at 10pm", "meet at 10PM", "meet at 11pm"];
    assert_eq!(ranked("10pm", &texts), texts[..2]);
    // A long text matches by the same rule.
    let long = texts.map(|text| format!("{}{text}", "x ".repeat(200)));
    let long: Vec<&str> = long.iter().map(String::as_str).collect();
    assert_eq!(ranked("10pm", &long), long[..2]);
}

#[test]
fn an_uppercase_letter_in_one_word() {
    let texts = ["Bob waves", "Bob Waves", "bob waves"];
    assert_eq!(ranked("Bob waves", &texts), ["Bob waves"]);
    assert_eq!(ranked("bob waves", &texts), texts);
}

#[test]
fn an_accent_in_a_text() {
    let texts = ["café", "cafe"];
    assert_eq!(ranked("cafe", &texts), ["cafe"]);
    assert_eq!(ranked("café", &texts), ["café"]);
}

#[test]
fn a_capital_letter_with_an_accent() {
    for text in ["page Šarka", "ŁÓDŹ", "ẾCH"] {
        let long = format!("{}{text}", "x ".repeat(200));
        let filter = text.to_lowercase();
        assert_eq!(ranked(&filter, &[text, &long]), [text, &long], "{filter}");
    }
}

#[test]
fn an_exclamation_mark_in_the_search_text() {
    let texts = ["page bob", "look", "say hi!bob"];
    assert_eq!(ranked("!bob", &texts), ["say hi!bob"]);
    for filter in ["!zzzz", "^page", "bob$", "'look"] {
        assert_eq!(ranked(filter, &texts), [""; 0], "{filter}");
    }
}

#[test]
fn spaces_in_the_search_text() {
    let texts = ["page bob", "look"];
    for filter in ["page ", "page  bob", " page"] {
        assert_eq!(ranked(filter, &texts), ["page bob"], "{filter:?}");
    }
    assert_eq!(ranked(" ", &texts), texts);
}

#[test]
fn a_text_that_starts_with_two_words() {
    let texts = ["page ann, bob", "page bob"];
    assert_eq!(ranked("page b", &texts), ["page bob", "page ann, bob"]);
}

#[test]
fn a_backslash_before_a_space() {
    let texts = ["think a b", r"think a\ b"];
    assert_eq!(ranked(r"think a\ b", &texts)[0], r"think a\ b");
}

#[test]
fn the_limit_of_a_loose_match() {
    let (short, long) = (padded("page bob", 256), padded("page bob", 257));
    assert_eq!((short.len(), long.len()), (256, 257));
    let texts = [short.as_str(), &long];
    assert_eq!(ranked("pgb", &texts), [""; 0]);
    assert_eq!(ranked("page b", &texts), texts);
}

#[test]
fn a_word_start_before_the_middle_of_a_word() {
    let texts = ["kabob", "a-bob", "say bob"];
    assert_eq!(ranked("bob", &texts), ["say bob", "a-bob", "kabob"]);
    assert_eq!(places("bob", "kabob bob"), Some(vec![6, 7, 8]));
}

#[test]
fn the_words_in_another_order() {
    let mut app = opened(&["page bob=hi"]);
    type_text(&mut app, "bob page");
    let buffer = draw(&mut app);
    assert_eq!(list_rows(&app, &buffer), ["no match"]);
    for _ in "bob page".chars() {
        key(&mut app, KeyCode::Backspace);
    }
    type_text(&mut app, "page bob");
    assert_eq!(listed(&app), ["page bob=hi"]);
}

/// Graphemes of several scripts. No join of two of them makes another grapheme.
const GRAPHEMES: [&str; 16] = [
    "a",
    "b",
    "B",
    "é",
    "e\u{301}",
    "Š",
    "ṣ",
    "漢",
    "👩\u{200d}🚀",
    "1",
    "-",
    "!",
    "\\",
    "\n",
    " ",
    " ",
];

proptest! {
    #[test]
    fn a_text_that_holds_each_word_matches(
        text in proptest::collection::vec(proptest::sample::select(&GRAPHEMES[..]), 1..400),
        picks in proptest::collection::vec((any::<proptest::sample::Index>(), 1usize..12), 1..5),
        lowercase in any::<bool>(),
    ) {
        // The words are in the order of the text, and no two of them share a place.
        let mut starts: Vec<(usize, usize)> = picks
            .iter()
            .map(|(start, len)| (start.index(text.len()), *len))
            .collect();
        starts.sort_unstable();
        let mut from = 0;
        let mut words: Vec<String> = Vec::new();
        for (start, len) in starts {
            let parts: Vec<&str> = text[start.max(from)..]
                .iter()
                .take(len)
                .take_while(|part| !part.trim().is_empty())
                .copied()
                .collect();
            if !parts.is_empty() {
                from = start.max(from) + parts.len();
                words.push(parts.concat());
            }
        }
        let mut filter = words.join(" ");
        if lowercase {
            filter = filter.to_lowercase();
        }
        let reads_case = filter.chars().any(char::is_uppercase);
        let fold = |part: &str| if reads_case { part.to_owned() } else { part.to_lowercase() };
        let whole: Vec<String> = text.iter().map(|part| fold(part)).collect();

        let matched = places(&filter, &text.concat());
        prop_assert!(matched.is_some(), "{filter:?}");
        let matched: Vec<usize> = matched.unwrap().into_iter().map(|at| at as usize).collect();
        prop_assert!(matched.is_sorted_by(|a, b| a < b), "{matched:?}");
        let held = words.iter().map(|word| word.graphemes(true).count()).sum::<usize>();
        prop_assert_eq!(matched.len(), held);
        // Each word took one run of places, in the order of the search text.
        let mut rest = matched.as_slice();
        for word in filter.split_whitespace() {
            let word: Vec<&str> = word.graphemes(true).collect();
            let (run, later) = rest.split_at(word.len());
            prop_assert!(run.windows(2).all(|pair| pair[1] == pair[0] + 1), "{run:?}");
            prop_assert!(
                run.iter().map(|at| whole[*at].as_str()).eq(word.iter().copied()),
                "{word:?} at {run:?}"
            );
            rest = later;
        }
    }
}

/// A text of up to 8192 bytes, of ASCII or of several scripts.
fn long_text() -> impl Strategy<Value = String> {
    prop_oneof![
        proptest::collection::vec(proptest::char::range(' ', '~'), 0..8192)
            .prop_map(String::from_iter),
        proptest::collection::vec(any::<char>(), 0..2048).prop_map(String::from_iter),
        (1usize..8192).prop_map(|count| "w".repeat(count)),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    #[test]
    fn long_texts_and_long_words_do_not_panic(
        texts in proptest::collection::vec(long_text(), 1..4),
        filter in long_text(),
        own in any::<bool>(),
    ) {
        let filter = if own { texts[0].clone() } else { filter };
        let refs: Vec<&str> = texts.iter().map(String::as_str).collect();
        for (place, matched) in rank_words(&filter, &refs) {
            let count = refs[place].graphemes(true).count();
            prop_assert!(matched.iter().all(|at| (*at as usize) < count));
        }
    }
}

/// The entries of the history that holds `texts`, the oldest first.
fn history_of(texts: &[impl AsRef<str>]) -> Vec<String> {
    let mut history = History::default();
    for text in texts {
        history.push(None, text.as_ref());
    }
    history.iter(None).map(str::to_owned).collect()
}

/// The search of `texts`, the oldest first, with the search text `filter`.
fn search_of(texts: &[impl AsRef<str>], filter: &str) -> Search {
    Search::new(&history_of(texts), filter, Anchor::default())
}

/// The texts of the rows of the search of `texts` for `filter`, from top to bottom.
fn found(texts: &[impl AsRef<str>], filter: &str) -> Vec<String> {
    search_of(texts, filter)
        .texts()
        .map(str::to_owned)
        .collect()
}

#[test]
fn the_rows_are_newest_last() {
    let search = search_of(&["one", "two", "three"], "");
    assert_eq!(search.texts().collect::<Vec<_>>(), ["one", "two", "three"]);
    assert_eq!(search.selected_text(), Some("three"));
}

#[test]
fn a_repeated_text_shows_at_its_newest_place() {
    let search = search_of(&["one", "two", "one"], "");
    assert_eq!(search.texts().collect::<Vec<_>>(), ["two", "one"]);
    assert_eq!(search.selected_place(), Some(2));
}

#[test]
fn the_newer_of_two_equal_matches() {
    let texts = ["wave ann", "wave bob", "look"];
    assert_eq!(found(&texts, "wave"), ["wave ann", "wave bob"]);
    assert_eq!(search_of(&texts, "wave").selected_text(), Some("wave bob"));
}

#[test]
fn an_equal_text_before_a_newer_text() {
    assert_eq!(found(&["look", "look bob"], "look"), ["look bob", "look"]);
}

#[test]
fn a_loose_match() {
    let mut app = opened(&["page bob"]);
    type_text(&mut app, "pgb");
    let buffer = draw(&mut app);
    assert_eq!(list_rows(&app, &buffer), ["no match"]);
}

#[test]
fn case_in_the_search_text() {
    let texts = ["wave Bob", "wave bob"];
    assert_eq!(found(&texts, "Bob"), ["wave Bob"]);
    assert_eq!(found(&texts, "bob"), texts);
}

#[test]
fn a_word_on_the_second_line() {
    let pose = "Aria waves.\nShe sits down.";
    assert_eq!(found(&[pose, "look"], "sits"), [pose]);
}

#[test]
fn two_words_on_two_lines() {
    let pose = "Aria waves.\nShe sits down.";
    assert_eq!(found(&[pose, "look"], "waves sits"), [pose]);
}

#[test]
fn a_word_at_the_end_of_a_long_pose() {
    let end = " lantern";
    let plain = format!("{}{end}", "x".repeat(4096 - end.len()));
    let accent = format!("é{}{end}", "y".repeat(4095 - end.len()));
    assert_eq!(
        (plain.chars().count(), accent.chars().count()),
        (4096, 4096)
    );
    let texts = [plain.as_str(), "look", &accent];
    assert_eq!(found(&texts, "lantern"), [plain.as_str(), &accent]);
}

#[test]
fn the_selected_text_stays_after_a_new_history() {
    let mut search = search_of(&["one", "two", "three"], "");
    search.move_selection(ModalMove::Lines(-1), 10);
    assert_eq!(search.selected_text(), Some("two"));
    search.set_history(&history_of(&["two", "three", "four"]));
    assert_eq!(search.selected_text(), Some("two"));
    assert_eq!(search.selected_place(), Some(0));
    search.set_history(&history_of(&["three", "four"]));
    assert_eq!(search.selected_text(), Some("four"));
}

proptest! {
    #[test]
    fn each_text_shows_once(texts in proptest::collection::vec("[a-c]{1,2}", 0..40)) {
        let history = history_of(&texts);
        let held: Vec<&str> = history.iter().map(String::as_str).collect();
        // Each text that no later entry repeats, in the order of the history.
        let expected: Vec<&str> = held
            .iter()
            .enumerate()
            .filter(|(place, text)| !held[place + 1..].contains(text))
            .map(|(_, text)| *text)
            .collect();
        let search = Search::new(&history, "", Anchor::default());
        prop_assert_eq!(search.texts().collect::<Vec<_>>(), expected);
    }
}

/// Styles that tell a matched character and a sign from the other text.
fn styles() -> Styles {
    Styles {
        matched: Style::new().add_modifier(Modifier::BOLD),
        filter: Style::new().add_modifier(Modifier::DIM),
        ..Styles::default()
    }
}

/// The only row of the search of `text` for `filter`, `width` cells wide, as `(text, modifier)`
/// for each part.
fn parts(text: &str, filter: &str, width: usize, profile: &Profile) -> Vec<(String, Modifier)> {
    search_of(&[text], filter)
        .line(0, &styles(), width, profile)
        .spans
        .into_iter()
        .map(|span| (span.content.into_owned(), span.style.add_modifier))
        .collect()
}

/// The text of the only row of the search of `text`, `width` cells wide.
fn row(text: &str, width: usize, profile: &Profile) -> String {
    parts(text, "", width, profile)
        .into_iter()
        .map(|(text, _)| text)
        .collect()
}

/// The profile of a terminal that gives `…` 2 cells.
fn wide_ellipsis() -> Profile {
    let profile = Profile::learn(&[("…", 2)]);
    assert_eq!(profile.width("…"), 2);
    profile
}

const PLAIN: Modifier = Modifier::empty();

#[test]
fn a_text_of_several_lines_in_one_row() {
    assert_eq!(
        parts("a\nb", "", 76, &Profile::default()),
        [
            ("a".to_owned(), PLAIN),
            ("⏎".to_owned(), Modifier::DIM),
            ("b".to_owned(), PLAIN)
        ]
    );
}

#[test]
fn a_tab_is_one_space() {
    assert_eq!(row("say a\tb", 76, &Profile::default()), "say a b");
}

#[test]
fn a_long_text_ends_with_an_ellipsis() {
    let text = "0123456789".repeat(20);
    let expected = format!("{}…", &text[..75]);
    assert_eq!(row(&text, 76, &Profile::default()), expected);
}

#[test]
fn a_text_as_wide_as_the_row() {
    let fits = "x".repeat(76);
    assert_eq!(row(&fits, 76, &Profile::default()), fits);
    let longer = "x".repeat(77);
    let expected = format!("{}…", "x".repeat(75));
    assert_eq!(row(&longer, 76, &Profile::default()), expected);
}

#[test]
fn a_wide_character_at_the_cut() {
    let text = format!("{}漢漢", "x".repeat(74));
    let expected = format!("{}…", "x".repeat(74));
    assert_eq!(row(&text, 76, &Profile::default()), expected);
}

#[test]
fn a_wide_ellipsis() {
    let text = "x".repeat(77);
    let expected = format!("{}…", "x".repeat(74));
    assert_eq!(row(&text, 76, &wide_ellipsis()), expected);
}

#[test]
fn the_mark_after_a_line_break() {
    assert_eq!(
        parts("a\nbob", "bob", 76, &Profile::default()),
        [
            ("a".to_owned(), PLAIN),
            ("⏎".to_owned(), Modifier::DIM),
            ("bob".to_owned(), Modifier::BOLD)
        ]
    );
}

#[test]
fn the_mark_after_a_combining_character() {
    let parts = parts("a\n\u{301}x bob", "bob", 76, &Profile::default());
    assert_eq!(parts.last(), Some(&("bob".to_owned(), Modifier::BOLD)));
}

proptest! {
    #[test]
    fn a_row_is_never_wider_than_its_width(
        pieces in proptest::collection::vec(
            proptest::sample::select(&["a", "bc", "\n", "\t", "漢", "\u{301}", "👩\u{200d}🚀", " "][..]),
            1..150,
        ),
        width in 36usize..=120,
        wide in any::<bool>(),
    ) {
        let profile = if wide { wide_ellipsis() } else { Profile::default() };
        let text = pieces.concat();
        let cells = |text: &str| -> usize {
            text.graphemes(true)
                .map(|part| match part {
                    "\n" => profile.width("⏎"),
                    "\t" => 1,
                    _ => profile.width(part),
                })
                .sum()
        };
        let parts = parts(&text, "", width, &profile);
        let used: usize = parts.iter().map(|(part, _)| cells(part)).sum();
        prop_assert!(used <= width, "{used} cells in {width}");
        let cut = parts.last().is_some_and(|(part, _)| part == "…");
        prop_assert_eq!(cut, cells(&text) > width);
    }
}

// The search in the client: how it opens, its keys and how it ends.

/// The current world in each test of the client.
const ARIA: &str = "alpha/aria";

/// `app` on a screen of `width` by `height`, after a draw.
fn draw_at(app: &mut Client, width: u16, height: u16) -> Buffer {
    let mut terminal = Terminal::new(TestBackend::new(width, height)).unwrap();
    terminal.draw(|frame| view(app, frame)).unwrap();
    terminal.backend().buffer().clone()
}

fn draw(app: &mut Client) -> Buffer {
    draw_at(app, 80, 24)
}

/// The model of `worlds` on a screen of 80 by 24.
fn client_of(worlds: &[&str]) -> Client {
    let mut app = support::clocked(Client::new(worlds.iter().map(ToString::to_string)));
    draw(&mut app);
    app
}

/// The model of one world that took `texts`, on a screen of 80 by 24.
fn client(texts: &[impl AsRef<str>]) -> Client {
    let mut app = client_of(&[ARIA]);
    for text in texts {
        send(&mut app, text.as_ref());
    }
    app
}

/// Pastes `text`.
fn paste(app: &mut Client, text: &str) -> Vec<Effect> {
    update(app, Msg::Terminal(TermEvent::Paste(text.to_owned())))
}

/// Presses `code` with no modifier. It can only ask for the pause before the ghost text.
fn key(app: &mut Client, code: KeyCode) {
    let effects = press(app, code, Modifiers::NONE);
    assert!(effects.iter().all(support::is_ghost_wait), "{effects:?}");
}

fn ctrl(app: &mut Client, c: char) {
    assert_eq!(press(app, KeyCode::Char(c), Modifiers::CONTROL), []);
}

fn alt(app: &mut Client, code: KeyCode) {
    assert_eq!(press(app, code, Modifiers::ALT), []);
}

/// Turns the wheel one step.
fn wheel(app: &mut Client, kind: MouseEventKind) -> Vec<Effect> {
    let mouse = MouseEvent {
        kind,
        column: 10,
        row: 10,
        modifiers: Modifiers::NONE,
    };
    update(app, Msg::Terminal(TermEvent::Mouse(mouse)))
}

/// Sends `text` from the empty editor, and the server takes it.
fn send(app: &mut Client, text: &str) {
    assert_eq!(app.input(), "");
    paste(app, text);
    let effects = press(app, KeyCode::Enter, Modifiers::NONE);
    let send = send_of(&effects);
    assert_eq!(update(app, Msg::Reply(taken(&send))), []);
}

/// The open history search.
fn search(app: &Client) -> Option<&Search> {
    app.modal().and_then(Modal::search)
}

/// The texts of the rows of the open search, from top to bottom.
fn listed(app: &Client) -> Vec<String> {
    let search = search(app).expect("an open search");
    search.texts().map(str::to_owned).collect()
}

/// `texts` as owned strings.
fn strings(texts: &[&str]) -> Vec<String> {
    texts.iter().map(|text| (*text).to_owned()).collect()
}

/// The selected text of the open search.
fn selected(app: &Client) -> Option<&str> {
    search(app).expect("an open search").selected_text()
}

/// The search text of the open search.
fn filter(app: &Client) -> &str {
    search(app).expect("an open search").filter()
}

/// The title of the open modal.
fn title(app: &Client) -> Option<&str> {
    app.modal().map(Modal::title)
}

/// The model of one world that took `texts`, with the search open.
fn opened(texts: &[impl AsRef<str>]) -> Client {
    let mut app = client(texts);
    ctrl(&mut app, 'r');
    assert!(search(&app).is_some());
    app
}

#[test]
fn ctrl_r_opens_the_search() {
    let app = opened(&["one", "two"]);
    assert_eq!(title(&app), Some("History"));
    assert_eq!(listed(&app), ["one", "two"]);
}

/// The `typed` event `seq` of `alpha/aria` with `text`.
fn typed(seq: u64, text: &str) -> Event {
    Event {
        seq,
        world: ARIA.to_owned(),
        kind: EventKind::EVENT_KIND_TYPED.into(),
        source: Source::SOURCE_PLAYER.into(),
        text: text.to_owned(),
        ..Default::default()
    }
}

/// A client that took a Reset to a journal with the events 1 to `last` and the list of
/// `alpha/aria`. Gives the effects of the list that ends the first list.
fn listed_after_a_reset(last: u64) -> (Client, Vec<Effect>) {
    let mut app = support::clocked(Client::starting());
    update(&mut app, Msg::Client(reset_to(1, last)));
    // The first reply can be older than the Reset, so the client asks again.
    let listed = || Msg::Listed(Ok(vec![world_of(ARIA)]));
    assert_eq!(update(&mut app, listed()), [Effect::ListWorlds]);
    let effects = update(&mut app, listed());
    draw(&mut app);
    (app, effects)
}

#[test]
fn the_fill_lands_while_the_search_is_open() {
    let (mut app, effects) = listed_after_a_reset(2);
    assert!(
        effects
            .iter()
            .any(|effect| matches!(effect, Effect::FillStep { .. })),
        "{effects:?}"
    );
    for seq in 1..=2 {
        update(
            &mut app,
            Msg::Client(ClientEvent::Event(typed(seq, "replayed"))),
        );
    }
    send(&mut app, "new");
    app.answer_record(ARIA, Ok(3));
    ctrl(&mut app, 'r');
    assert_eq!(listed(&app), ["new"]);
    let answer = SearchLinesResponse {
        journal_id: "i".to_owned(),
        events: vec![typed(2, "two"), typed(1, "one")],
        ..Default::default()
    };
    update(&mut app, Msg::Searched(Ok(Box::new(answer))));
    assert_eq!(
        (listed(&app), selected(&app)),
        (strings(&["one", "two", "new"]), Some("new"))
    );
}

#[test]
fn a_text_of_another_client_while_the_search_is_open() {
    let (mut app, _) = listed_after_a_reset(0);
    update(&mut app, Msg::Client(ClientEvent::Event(typed(1, "one"))));
    ctrl(&mut app, 'r');
    assert_eq!(selected(&app), Some("one"));
    update(&mut app, Msg::Client(ClientEvent::Event(typed(2, "+who"))));
    assert_eq!(
        (listed(&app), selected(&app)),
        (strings(&["one", "+who"]), Some("one"))
    );
}

#[test]
fn a_text_of_another_client_whose_change_is_dropped() {
    let (mut app, _) = listed_after_a_reset(0);
    ctrl(&mut app, 'r');
    app.drop_changes_of(ClientEvent::Event(typed(1, "+who")));
    assert_eq!(listed(&app), ["+who"]);
}

#[test]
fn only_the_world_in_focus() {
    let mut app = client_of(&[ARIA, "beta/bryn"]);
    send(&mut app, "one");
    alt(&mut app, KeyCode::Right);
    send(&mut app, "two");
    alt(&mut app, KeyCode::Left);
    ctrl(&mut app, 'r');
    assert_eq!(listed(&app), ["one"]);
}

#[test]
fn the_list_of_commands_opens_the_search() {
    let mut app = client(&["one"]);
    let modifiers = Modifiers::CONTROL.union(Modifiers::SHIFT);
    press(&mut app, KeyCode::Char('p'), modifiers);
    assert_eq!(title(&app), Some("Commands"));
    type_text(&mut app, "history-search");
    key(&mut app, KeyCode::Enter);
    assert_eq!(title(&app), Some("History"));
    assert_eq!(listed(&app), ["one"]);
}

#[test]
fn the_search_is_no_command() {
    let mut app = client(&["one"]);
    assert_eq!(support::run_command(&mut app, "/history-search"), []);
    assert!(app.modal().is_none());
    assert_eq!(app.input(), "/history-search");
    let rows = support::block_rows(&mut app, "main");
    assert!(rows.iter().any(|row| support::is_warning(row)), "{rows:?}");
}

#[test]
fn no_search_with_no_world() {
    let mut app = client_of(&[]);
    ctrl(&mut app, 'r');
    assert!(app.modal().is_none());
}

#[test]
fn ctrl_r_in_the_completion_menu() {
    let mut app = client_of(&[ARIA, "beta/bryn"]);
    assert_eq!(
        support::run_command(&mut app, "/world-switch beta/bryn"),
        []
    );
    alt(&mut app, KeyCode::Left);
    type_text(&mut app, "/world-s");
    ctrl(&mut app, ' ');
    assert!(app.modal().and_then(Modal::menu).is_some());
    ctrl(&mut app, 'r');
    assert_eq!(filter(&app), "/world-s");
    assert_eq!(listed(&app), ["/world-switch beta/bryn"]);
}

#[test]
fn one_line_starts_the_search() {
    let mut app = client(&["page bob=hi", "wave"]);
    type_text(&mut app, "page");
    ctrl(&mut app, 'r');
    assert_eq!(filter(&app), "page");
    assert_eq!(listed(&app), ["page bob=hi"]);
    assert_eq!(app.input(), "page");
}

#[test]
fn several_lines_start_an_empty_search() {
    let mut app = client(&["wave"]);
    type_lines(&mut app, &["a", "b"]);
    ctrl(&mut app, 'r');
    assert_eq!((filter(&app), listed(&app)), ("", vec!["wave".to_owned()]));
    assert_eq!(app.input(), "a\nb");
}

#[test]
fn a_tab_in_the_editor() {
    let mut app = client(&["say a\tb"]);
    paste(&mut app, "say a\tb");
    ctrl(&mut app, 'r');
    assert_eq!(filter(&app), "say a b");
    assert_eq!(listed(&app), ["say a\tb"]);
    assert_eq!(app.input(), "say a\tb");
}

#[test]
fn each_character_narrows_the_list() {
    let mut app = opened(&["wave", "wink", "page bob"]);
    type_text(&mut app, "w");
    assert_eq!(listed(&app), ["wave", "wink"]);
    type_text(&mut app, "i");
    assert_eq!(listed(&app), ["wink"]);
}

#[test]
fn backspace_widens_the_list() {
    let mut app = opened(&["wave", "wink"]);
    type_text(&mut app, "wi");
    assert_eq!(listed(&app), ["wink"]);
    key(&mut app, KeyCode::Backspace);
    assert_eq!(filter(&app), "w");
    assert_eq!(listed(&app), ["wave", "wink"]);
}

#[test]
fn backspace_on_an_empty_search_text() {
    let mut app = opened(&["one", "two"]);
    key(&mut app, KeyCode::Up);
    key(&mut app, KeyCode::Backspace);
    assert_eq!(selected(&app), Some("one"));
    assert_eq!(paste(&mut app, "\nx"), []);
    assert_eq!((filter(&app), selected(&app)), ("", Some("one")));
}

#[test]
fn a_paste_goes_to_the_search() {
    let mut app = opened(&["wave"]);
    assert_eq!(paste(&mut app, "wave\nx"), []);
    assert_eq!(filter(&app), "wave");
    key(&mut app, KeyCode::Escape);
    assert_eq!((app.modal().is_none(), app.input()), (true, String::new()));
}

#[test]
fn a_paste_with_a_tab() {
    let mut app = opened(&["say a\tb"]);
    paste(&mut app, "say a\tb");
    assert_eq!(filter(&app), "say a b");
    assert_eq!(listed(&app), ["say a\tb"]);
}

#[test]
fn a_key_with_no_binding_does_nothing() {
    let mut app = client(&["one"]);
    type_text(&mut app, "draft");
    ctrl(&mut app, 'r');
    key(&mut app, KeyCode::Left);
    key(&mut app, KeyCode::Delete);
    ctrl(&mut app, 'u');
    assert_eq!(filter(&app), "draft");
    key(&mut app, KeyCode::Escape);
    assert_eq!(app.input(), "draft");
}

#[test]
fn ctrl_r_again_moves_up() {
    let mut app = opened(&["one", "two", "three"]);
    ctrl(&mut app, 'r');
    assert_eq!(selected(&app), Some("two"));
}

#[test]
fn another_key_moves_the_selection() {
    let mut app = client(&["one", "two"]);
    bind_keys(
        &mut app,
        &[(KeyContext::Panes, &[("alt+h", "history-search")])],
    );
    for _ in 0..2 {
        assert_eq!(press(&mut app, KeyCode::Char('h'), Modifiers::ALT), []);
    }
    assert_eq!(selected(&app), Some("one"));
}

#[test]
fn a_key_of_the_search_view_under_the_key_of_the_search() {
    let mut app = client(&["one", "two"]);
    bind_keys(
        &mut app,
        &[(KeyContext::Panes, &[("ctrl+t", "history-search")])],
    );
    for _ in 0..2 {
        assert_eq!(press(&mut app, KeyCode::Char('t'), Modifiers::CONTROL), []);
    }
    assert_eq!(selected(&app), Some("one"));
}

#[test]
fn a_key_of_the_draft_list_under_the_key_of_the_search() {
    let mut app = client(&["one", "two"]);
    bind_keys(
        &mut app,
        &[(KeyContext::Panes, &[("ctrl+x", "history-search")])],
    );
    ctrl(&mut app, 'x');
    ctrl(&mut app, 'x');
    assert_eq!(selected(&app), Some("one"));
}

#[test]
fn a_move_with_no_match() {
    let mut no_match = opened(&["one"]);
    type_text(&mut no_match, "zzzz");
    for mut app in [opened(&[""; 0]), no_match] {
        for code in [
            KeyCode::Up,
            KeyCode::Down,
            KeyCode::PageUp,
            KeyCode::PageDown,
            KeyCode::Home,
            KeyCode::End,
        ] {
            key(&mut app, code);
        }
        wheel(&mut app, MouseEventKind::ScrollUp);
        wheel(&mut app, MouseEventKind::ScrollDown);
        let place = search(&app).and_then(Search::selected);
        assert_eq!((listed(&app).len(), place), (0, None));
    }
}

#[test]
fn the_key_of_the_search_wins_over_a_plain_letter() {
    let mut app = client(&["one", "two"]);
    bind_keys(&mut app, &[(KeyContext::Modal, &[("r", "modal-down")])]);
    ctrl(&mut app, 'r');
    ctrl(&mut app, 'r');
    assert_eq!(selected(&app), Some("one"));
}

#[test]
fn a_printable_key_types_its_character() {
    let mut app = client(&["one"]);
    bind_keys(&mut app, &[(KeyContext::Panes, &[("~", "history-search")])]);
    key(&mut app, KeyCode::Char('~'));
    key(&mut app, KeyCode::Char('~'));
    assert_eq!(filter(&app), "~");
}

#[test]
fn a_letter_of_an_entry_of_another_modal_does_nothing() {
    let mut app = client(&["one"]);
    bind_keys(&mut app, &[(KeyContext::Modal, &[("x", "draft-delete")])]);
    ctrl(&mut app, 'r');
    type_text(&mut app, "xo");
    assert_eq!(filter(&app), "o");
}

#[test]
fn the_modal_table_wins_over_the_key_of_the_search() {
    let mut app = client(&["one", "two"]);
    bind_keys(&mut app, &[(KeyContext::Modal, &[("ctrl+r", "none")])]);
    ctrl(&mut app, 'r');
    ctrl(&mut app, 'r');
    assert_eq!(selected(&app), Some("two"));
}

#[test]
fn ctrl_r_does_nothing_in_the_list_of_commands() {
    let mut app = client(&["one"]);
    let modifiers = Modifiers::CONTROL.union(Modifiers::SHIFT);
    press(&mut app, KeyCode::Char('p'), modifiers);
    key(&mut app, KeyCode::Down);
    let row = |app: &Client| {
        let view = app.modal().and_then(Modal::view).expect("the list");
        (view.title(), view.selected())
    };
    let before = row(&app);
    ctrl(&mut app, 'r');
    assert_eq!((before.0, row(&app)), ("Commands", before));
}

#[test]
fn up_and_down() {
    let mut app = opened(&["one", "two", "three"]);
    key(&mut app, KeyCode::Up);
    key(&mut app, KeyCode::Up);
    key(&mut app, KeyCode::Down);
    assert_eq!(selected(&app), Some("two"));
}

#[test]
fn a_move_stops_at_each_end() {
    let mut app = opened(&["one", "two"]);
    key(&mut app, KeyCode::Down);
    assert_eq!(selected(&app), Some("two"));
    for _ in 0..3 {
        key(&mut app, KeyCode::Up);
    }
    assert_eq!(selected(&app), Some("one"));
}

#[test]
fn the_wheel_moves_the_search() {
    let mut app = opened(&["one", "two"]);
    assert_eq!(wheel(&mut app, MouseEventKind::ScrollUp), []);
    assert_eq!(selected(&app), Some("one"));
}

#[test]
fn f1_replaces_the_search() {
    let mut app = client(&["one"]);
    type_text(&mut app, "draft");
    ctrl(&mut app, 'r');
    key(&mut app, KeyCode::Function(1));
    assert_eq!(title(&app), Some("Help"));
    let view = app.modal().and_then(Modal::view).expect("the help");
    assert_eq!(view.filter(), "");
    key(&mut app, KeyCode::Escape);
    assert_eq!((title(&app), app.input()), (None, "draft".to_owned()));
}

#[test]
fn ctrl_c_closes_the_search() {
    let mut app = client(&["one"]);
    type_text(&mut app, "draft");
    ctrl(&mut app, 'r');
    let effects = press(&mut app, KeyCode::Char('c'), Modifiers::CONTROL);
    assert!(!effects.contains(&Effect::Quit), "{effects:?}");
    assert!(app.modal().is_none());
    let asks = |app: &mut Client| {
        let rows = support::block_rows(app, "main");
        rows.iter().any(|row| row.contains("leave the client?"))
    };
    assert!(asks(&mut app));
    key(&mut app, KeyCode::Escape);
    assert!(!asks(&mut app));
    assert_eq!((title(&app), app.input()), (None, "draft".to_owned()));
}

/// Presses Enter in the open search. The search closes, and the key sends nothing.
fn accept(app: &mut Client) {
    let effects = press(app, KeyCode::Enter, Modifiers::NONE);
    assert!(sends_of(&effects).is_empty(), "{effects:?}");
    assert!(app.modal().is_none());
}

#[test]
fn enter_puts_the_text_in_the_editor() {
    let mut app = opened(&["one", "two"]);
    key(&mut app, KeyCode::Up);
    accept(&mut app);
    type_text(&mut app, "!");
    assert_eq!(app.input(), "one!");
}

#[test]
fn enter_on_a_pose() {
    let mut app = opened(&["a\nb"]);
    accept(&mut app);
    type_text(&mut app, "!");
    assert_eq!(app.input(), "a\nb!");
}

#[test]
fn enter_with_no_match() {
    let mut app = client(&["one"]);
    type_text(&mut app, "zzzz");
    ctrl(&mut app, 'r');
    key(&mut app, KeyCode::Enter);
    assert!(search(&app).is_some());
    key(&mut app, KeyCode::Escape);
    assert_eq!(app.input(), "zzzz");
}

/// Selects the row `text` of the open search with Up, and presses Enter.
fn pick(app: &mut Client, text: &str) {
    while selected(app) != Some(text) {
        let before = search(app).and_then(Search::selected);
        key(app, KeyCode::Up);
        assert_ne!(search(app).and_then(Search::selected), before, "no {text}");
    }
    accept(app);
    assert_eq!(app.input(), text);
}

#[test]
fn down_goes_on_from_the_text() {
    let mut app = opened(&["one", "two", "three"]);
    pick(&mut app, "one");
    key(&mut app, KeyCode::Down);
    assert_eq!(app.input(), "two");
}

#[test]
fn a_walk_from_a_repeated_text() {
    let mut app = opened(&["one", "two", "one", "three"]);
    pick(&mut app, "one");
    key(&mut app, KeyCode::Down);
    assert_eq!(app.input(), "three");
}

#[test]
fn back_to_the_text_of_the_editor() {
    let mut app = client(&["page bob=hi"]);
    type_text(&mut app, "page");
    ctrl(&mut app, 'r');
    accept(&mut app);
    assert_eq!(app.input(), "page bob=hi");
    key(&mut app, KeyCode::Down);
    assert_eq!(app.input(), "page");
}

#[test]
fn a_search_during_a_walk() {
    let mut app = client(&["one", "two"]);
    type_text(&mut app, "draft");
    key(&mut app, KeyCode::Up);
    assert_eq!(app.input(), "two");
    ctrl(&mut app, 'r');
    accept(&mut app);
    key(&mut app, KeyCode::Down);
    assert_eq!(app.input(), "draft");
}

#[test]
fn esc_keeps_the_text_and_the_cursor() {
    let mut app = client(&["one"]);
    type_text(&mut app, "draft");
    key(&mut app, KeyCode::Left);
    key(&mut app, KeyCode::Left);
    ctrl(&mut app, 'r');
    type_text(&mut app, "x");
    key(&mut app, KeyCode::Escape);
    type_text(&mut app, "-");
    assert_eq!(app.input(), "dra-ft");
}

#[test]
fn esc_during_a_walk() {
    let mut app = client(&["one", "two"]);
    key(&mut app, KeyCode::Up);
    ctrl(&mut app, 'r');
    key(&mut app, KeyCode::Escape);
    key(&mut app, KeyCode::Up);
    assert_eq!(app.input(), "one");
}

/// Something that a user can do while the search is open, other than Enter.
#[derive(Clone, Debug)]
enum Act {
    Key(KeyCode, Modifiers),
    Paste(String),
    Wheel(bool),
}

fn act() -> impl Strategy<Value = Act> {
    let code = proptest::sample::select(
        &[
            KeyCode::Escape,
            KeyCode::Up,
            KeyCode::Down,
            KeyCode::PageUp,
            KeyCode::PageDown,
            KeyCode::Home,
            KeyCode::End,
            KeyCode::Backspace,
            KeyCode::Delete,
            KeyCode::Left,
            KeyCode::Tab,
            KeyCode::Function(1),
        ][..],
    );
    let modifiers = proptest::sample::select(
        &[
            Modifiers::NONE,
            Modifiers::SHIFT,
            Modifiers::CONTROL,
            Modifiers::ALT,
        ][..],
    );
    prop_oneof![
        (code, modifiers.clone()).prop_map(|(code, held)| Act::Key(code, held)),
        ("[a-z ]", modifiers).prop_map(|(c, held)| {
            Act::Key(KeyCode::Char(c.chars().next().unwrap_or('a')), held)
        }),
        "[a-c\t\n]{0,6}".prop_map(Act::Paste),
        any::<bool>().prop_map(Act::Wheel),
    ]
}

proptest! {
    #[test]
    fn the_search_changes_no_editor(
        texts in proptest::collection::vec("[a-c]{1,3}", 0..5),
        draft in "[a-c]{0,3}",
        walk in any::<bool>(),
        acts in proptest::collection::vec(act(), 0..30),
    ) {
        let mut app = client(&texts);
        type_text(&mut app, &draft);
        if walk {
            key(&mut app, KeyCode::Up);
        }
        let before = (app.input(), app.walk(ARIA));
        for act in acts {
            if search(&app).is_none() {
                // Esc closes another modal or the question of a quit.
                key(&mut app, KeyCode::Escape);
                press(&mut app, KeyCode::Char('r'), Modifiers::CONTROL);
                prop_assert!(search(&app).is_some());
            }
            let effects = match &act {
                Act::Key(code, held) => press(&mut app, *code, *held),
                Act::Paste(text) => paste(&mut app, text),
                Act::Wheel(up) => wheel(
                    &mut app,
                    if *up { MouseEventKind::ScrollUp } else { MouseEventKind::ScrollDown },
                ),
            };
            prop_assert!(sends_of(&effects).is_empty(), "{effects:?}");
            prop_assert_eq!(&(app.input(), app.walk(ARIA)), &before, "{:?}", act);
        }
    }
}

/// Types `lines` and presses Alt+Enter, so the first line is with the server and the others wait
/// behind it. Gives the send of the first line.
fn send_lines(app: &mut Client, lines: &[&str]) -> Send {
    type_lines(app, lines);
    let effects = press(app, KeyCode::Enter, Modifiers::ALT);
    send_of(&effects)
}

/// The server refuses `send`, because the world is not connected.
fn refuse(app: &mut Client, send: &Send) {
    let reason = format!("{} is not connected", send.world().name());
    update(app, Msg::Reply(refused(send, &reason)));
}

#[test]
fn a_refused_text_while_the_search_is_open() {
    let mut app = client(&["old"]);
    let first = send_lines(&mut app, &["one", "two"]);
    ctrl(&mut app, 'r');
    key(&mut app, KeyCode::Up);
    assert_eq!(selected(&app), Some("old"));
    refuse(&mut app, &first);
    assert_eq!(listed(&app), ["old", "one\ntwo", "two"]);
    assert_eq!(selected(&app), Some("old"));
}

/// The model of a world with a full history: `t1` up to the limit less 1, then a text of two
/// lines. The first line is with the server, and the second waits. The search is open.
fn opened_at_the_limit() -> (Client, Send) {
    let texts: Vec<String> = (1..HISTORY_LIMIT).map(|at| format!("t{at}")).collect();
    let mut app = client(&texts);
    let first = send_lines(&mut app, &["one", "two"]);
    assert_eq!(
        app.history(ARIA).map(|texts| texts.len()),
        Some(HISTORY_LIMIT)
    );
    ctrl(&mut app, 'r');
    (app, first)
}

#[test]
fn a_refused_text_at_the_limit_of_the_history() {
    let (mut app, first) = opened_at_the_limit();
    for _ in 0..500 {
        key(&mut app, KeyCode::Up);
    }
    assert_eq!(selected(&app), Some("t500"));
    refuse(&mut app, &first);
    assert_eq!(selected(&app), Some("t500"));
    accept(&mut app);
    assert_eq!(app.input(), "t500");
    key(&mut app, KeyCode::Down);
    assert_eq!(app.input(), "t501");

    // The push of the refused text drops the oldest text.
    let (mut app, first) = opened_at_the_limit();
    key(&mut app, KeyCode::Home);
    assert_eq!(selected(&app), Some("t1"));
    refuse(&mut app, &first);
    assert_eq!(selected(&app), Some("two"));
}

#[test]
fn the_search_closes_when_its_world_leaves_the_list() {
    let mut app = client_of(&[ARIA, "beta/bryn"]);
    ctrl(&mut app, 'r');
    assert!(search(&app).is_some());
    update(&mut app, Msg::Listed(Ok(vec![world_of("beta/bryn")])));
    assert_eq!((title(&app), app.focused()), (None, Some("beta/bryn")));

    ctrl(&mut app, 'r');
    assert!(search(&app).is_some());
    update(&mut app, Msg::Listed(Ok(Vec::new())));
    assert_eq!((title(&app), app.focused()), (None, None));
}

// The box of the search, and what it draws.

/// Gives `app` the layout `lines`, and each part of `theme` in place of the same part of the
/// built-in theme.
fn configure(app: &mut Client, lines: &[&str], theme: &[(&str, &str)]) {
    let mut reply = GetClientConfigResponse {
        revision: format!("{lines:?}{theme:?}"),
        echo: "dim".to_owned(),
        layout_name: "test".to_owned(),
        layout: support::plan(lines).into(),
        theme: support::builtin_theme(),
        ..Default::default()
    };
    for (part, value) in theme {
        reply.theme.insert((*part).to_owned(), (*value).to_owned());
    }
    app.apply_config(reply);
}

/// A layout whose first block is the editor: a rule under it, then the output.
const EDITOR_FIRST: &[&str] = &["output", "editor above main"];

/// A layout with the editor between the output and the statusline, and no tabs.
const EDITOR_MIDDLE: &[&str] = &["output", "editor below main", "statusline below editor"];

/// A layout whose last block is the editor.
const EDITOR_LAST: &[&str] = &["output", "editor below main"];

/// The area of the editor on a screen of `width` by `height`.
fn editor_area(app: &Client, width: u16, height: u16) -> Rect {
    let solved = mu_tui::solved(app, width, height);
    let area = solved.pane_of(&app.input_block()).expect("the editor").area;
    Rect::new(area.x, area.y, area.width, area.height)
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

/// The rows inside the box on `buffer`, less the search row, with no frame and no padding.
fn list_rows(app: &Client, buffer: &Buffer) -> Vec<String> {
    let area = box_of(app, buffer);
    (area.y + 1..area.bottom() - 2)
        .map(|y| support::row_of(buffer, y, area.x + 2..area.right() - 2))
        .collect()
}

/// The search row on `buffer`, with no frame and no padding.
fn search_row(app: &Client, buffer: &Buffer) -> String {
    let area = box_of(app, buffer);
    support::row_of(buffer, area.bottom() - 2, area.x + 2..area.right() - 2)
}

/// The cells of the last row of the list on `buffer`, with no frame and no padding.
fn last_cells(app: &Client, buffer: &Buffer) -> Vec<Cell> {
    let area = box_of(app, buffer);
    (area.x + 2..area.right() - 2)
        .map(|x| buffer[(x, area.bottom() - 3)].clone())
        .collect()
}

/// `t1` to `t20`.
fn twenty() -> Vec<String> {
    (1..=20).map(|at| format!("t{at}")).collect()
}

#[test]
fn the_search_sits_above_the_editor() {
    let mut app = opened(&["one", "two"]);
    let buffer = draw(&mut app);
    let area = box_of(&app, &buffer);
    assert_eq!((area.x, area.width, area.height), (0, 80, 5));
    let editor = editor_area(&app, 80, 24);
    assert_eq!(area.bottom() + 1, editor.y);
    assert_eq!(buffer[(0, area.bottom())].symbol(), "─");
    assert_eq!(list_rows(&app, &buffer), ["one", "two"]);
    assert_eq!(search_row(&app, &buffer), "> type to filter");
}

#[test]
fn the_box_keeps_its_height() {
    let mut app = opened(&["one", "two", "three"]);
    let buffer = draw(&mut app);
    let before = box_of(&app, &buffer);
    type_text(&mut app, "two");
    let buffer = draw(&mut app);
    assert_eq!(box_of(&app, &buffer), before);
    assert_eq!(list_rows(&app, &buffer), ["", "", "two"]);
    let reversed: Vec<bool> = (before.y + 1..before.bottom() - 1)
        .map(|y| buffer[(2, y)].modifier.contains(Modifier::REVERSED))
        .collect();
    assert_eq!(reversed, [false, false, true, false]);
}

#[test]
fn a_page_and_the_ends_of_the_list() {
    let mut app = opened(&twenty());
    draw(&mut app);
    let mut after = |code| {
        key(&mut app, code);
        let buffer = draw(&mut app);
        let bottom = box_rows(&app, &buffer).pop().expect("the bottom row");
        (selected(&app).map(str::to_owned), bottom)
    };
    for (code, text, range) in [
        (KeyCode::PageUp, "t11", "11-20/20"),
        (KeyCode::Up, "t10", "10-19/20"),
        (KeyCode::Home, "t1", "1-10/20"),
        (KeyCode::End, "t20", "11-20/20"),
    ] {
        let (selected, bottom) = after(code);
        assert_eq!(selected.as_deref(), Some(text));
        assert!(bottom.ends_with(&format!("─{range}╯")), "{bottom}");
    }
}

#[test]
fn a_short_screen() {
    let mut app = client(&twenty());
    draw_at(&mut app, 80, 12);
    ctrl(&mut app, 'r');
    let buffer = draw_at(&mut app, 80, 12);
    let area = box_of(&app, &buffer);
    assert_eq!(
        (area.y, area.bottom() + 1),
        (0, editor_area(&app, 80, 12).y)
    );
    assert_eq!(list_rows(&app, &buffer).pop().as_deref(), Some("t20"));
}

#[test]
fn the_search_below_an_editor_at_the_top() {
    let mut app = client(&["one"]);
    configure(&mut app, EDITOR_FIRST, &[]);
    draw(&mut app);
    ctrl(&mut app, 'r');
    let buffer = draw(&mut app);
    let editor = editor_area(&app, 80, 24);
    assert_eq!(buffer[(0, editor.bottom())].symbol(), "─");
    assert_eq!(box_of(&app, &buffer).y, editor.bottom() + 1);
    assert_eq!(list_rows(&app, &buffer), ["one"]);
    assert_eq!(search_row(&app, &buffer), "> type to filter");
}

/// The model with the layout [`EDITOR_MIDDLE`] and the lines `a` and `b` in the editor, on a
/// screen of 80 by `height`.
fn two_lines_on(height: u16) -> Client {
    let mut app = client(&["one"]);
    configure(&mut app, EDITOR_MIDDLE, &[]);
    type_lines(&mut app, &["a", "b"]);
    draw_at(&mut app, 80, height);
    app
}

#[test]
fn no_room_next_to_the_editor() {
    let mut app = two_lines_on(8);
    ctrl(&mut app, 'r');
    assert_eq!((title(&app), app.input()), (None, "a\nb".to_owned()));
}

#[test]
fn room_for_one_row() {
    let mut app = client(&["one", "two"]);
    draw_at(&mut app, 80, 8);
    ctrl(&mut app, 'r');
    let buffer = draw_at(&mut app, 80, 8);
    assert_eq!(list_rows(&app, &buffer), ["two"]);
    let bottom = box_rows(&app, &buffer).pop().expect("the bottom row");
    assert!(bottom.ends_with("─2-2/2╯"), "{bottom}");
}

#[test]
fn a_resize_closes_the_search() {
    let mut app = two_lines_on(24);
    ctrl(&mut app, 'r');
    assert!(search(&app).is_some());
    draw_at(&mut app, 80, 8);
    draw_at(&mut app, 80, 24);
    assert_eq!((title(&app), app.input()), (None, "a\nb".to_owned()));
}

#[test]
fn a_refused_text_closes_the_search() {
    let mut app = client(&["one"]);
    configure(&mut app, EDITOR_MIDDLE, &[]);
    type_lines(&mut app, &["a", "b"]);
    let sent = send_of(&press(&mut app, KeyCode::Enter, Modifiers::NONE));
    draw_at(&mut app, 80, 8);
    ctrl(&mut app, 'r');
    draw_at(&mut app, 80, 8);
    assert!(search(&app).is_some());
    refuse(&mut app, &sent);
    draw_at(&mut app, 80, 8);
    assert_eq!((title(&app), app.input()), (None, "a\nb".to_owned()));
}

#[test]
fn a_very_long_word_in_the_editor() {
    let word = "w".repeat(5000);
    let mut app = client(&[&word]);
    paste(&mut app, &word);
    draw(&mut app);
    ctrl(&mut app, 'r');
    let buffer = draw(&mut app);
    assert_eq!(list_rows(&app, &buffer), [format!("{}…", "w".repeat(75))]);
    key(&mut app, KeyCode::Escape);
    assert_eq!(app.input(), word);
}

#[test]
fn the_search_has_no_backdrop() {
    let mut app = client(&["one"]);
    configure(&mut app, EDITOR_LAST, &[("modal-backdrop.dim", "true")]);
    draw(&mut app);
    ctrl(&mut app, 'r');
    let buffer = draw(&mut app);
    let area = box_of(&app, &buffer);
    let dim = buffer
        .area
        .positions()
        .any(|at| !area.contains(at) && buffer[at].modifier.contains(Modifier::DIM));
    assert!(!dim);
}

#[test]
fn the_search_opens_at_its_last_line() {
    let mut app = opened(&twenty());
    let buffer = draw(&mut app);
    assert_eq!(list_rows(&app, &buffer), twenty()[10..]);
    let bottom = box_rows(&app, &buffer).pop().expect("the bottom row");
    assert!(bottom.ends_with("─11-20/20╯"), "{bottom}");
}

#[test]
fn a_long_search_text_shows_its_end() {
    for (count, shown, column) in [(72, 72, 76), (73, 73, 77), (74, 73, 77), (200, 73, 77)] {
        let text: String = ('a'..='z')
            .cycle()
            .take(count - 3)
            .chain("end".chars())
            .collect();
        let mut app = client(&["one"]);
        paste(&mut app, &text);
        draw(&mut app);
        ctrl(&mut app, 'r');
        let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
        terminal.draw(|frame| view(&mut app, frame)).unwrap();
        let buffer = terminal.backend().buffer().clone();
        let expected = format!("> {}", &text[count - shown..]);
        assert_eq!(search_row(&app, &buffer), expected, "{count}");
        let cursor = terminal.backend_mut().get_cursor_position().unwrap();
        let row = box_of(&app, &buffer).bottom() - 2;
        assert_eq!((cursor.x, cursor.y), (column, row), "{count}");
    }
}

#[test]
fn a_terminal_with_its_own_widths() {
    let heart = "❤\u{fe0f}";
    let mut app = client(&[heart.repeat(40)]);
    let outcome = Outcome {
        profile: Profile::learn(&[(heart, 1)]),
        ..Outcome::default()
    };
    update(&mut app, Msg::Probe(outcome));
    paste(&mut app, &format!("{heart}bob"));
    ctrl(&mut app, 'r');
    key(&mut app, KeyCode::Backspace);
    key(&mut app, KeyCode::Backspace);
    let mut terminal = Terminal::new(TestBackend::new(80, 24)).unwrap();
    terminal.draw(|frame| view(&mut app, frame)).unwrap();
    let buffer = terminal.backend().buffer().clone();
    let bottom = box_of(&app, &buffer).bottom();
    let symbols = |y: u16, columns: std::ops::Range<u16>| -> Vec<String> {
        columns
            .map(|x| buffer[(x, y)].symbol().to_owned())
            .collect()
    };
    assert_eq!(symbols(bottom - 2, 2..7), [">", " ", heart, "b", " "]);
    let cursor = terminal.backend_mut().get_cursor_position().unwrap();
    assert_eq!((cursor.x, cursor.y), (6, bottom - 2));

    key(&mut app, KeyCode::Backspace);
    let buffer = draw(&mut app);
    let hearts: Vec<String> = last_cells(&app, &buffer)
        .iter()
        .map(|cell| cell.symbol().to_owned())
        .collect();
    assert_eq!(hearts[..40], vec![heart; 40]);
    assert_eq!(hearts[40], " ");
}

#[test]
fn the_line_break_is_dim() {
    let mut app = opened(&["a\nb"]);
    let buffer = draw(&mut app);
    let cells = last_cells(&app, &buffer);
    let filter = xterm(0x5c, 0x63, 0x70);
    assert_eq!((cells[1].symbol(), cells[1].fg), ("⏎", filter));
    assert_ne!(cells[0].fg, filter);
}

#[test]
fn the_matched_characters_have_their_style() {
    let mut app = opened(&["a\nbob"]);
    type_text(&mut app, "bob");
    let buffer = draw(&mut app);
    let cells = last_cells(&app, &buffer);
    let matched: Vec<bool> = cells
        .iter()
        .map(|cell| cell.fg == xterm(0x61, 0xaf, 0xef) && cell.modifier.contains(Modifier::BOLD))
        .collect();
    assert_eq!(matched[..6], [false, false, true, true, true, false]);
}

/// Whether each cell of the last row of the list of `app` has the style of a matched character.
fn marked_cells(app: &mut Client) -> Vec<bool> {
    let buffer = draw(app);
    last_cells(app, &buffer)
        .iter()
        .map(|cell| cell.fg == xterm(0x61, 0xaf, 0xef) && cell.modifier.contains(Modifier::BOLD))
        .collect()
}

#[test]
fn a_place_at_the_start_of_a_word() {
    let mut app = opened(&["kabob bob"]);
    type_text(&mut app, "bob");
    let mut expected = [false; 10];
    expected[6..9].fill(true);
    assert_eq!(marked_cells(&mut app)[..10], expected);
}

#[test]
fn a_place_that_leaves_room_for_the_next_word() {
    let mut app = opened(&["cab ab"]);
    type_text(&mut app, "ab b");
    assert_eq!(
        marked_cells(&mut app)[..7],
        [false, true, true, false, false, true, false]
    );
}

#[test]
fn an_empty_history() {
    let mut app = opened(&[""; 0]);
    let buffer = draw(&mut app);
    assert_eq!(list_rows(&app, &buffer), ["no match"]);
    let cells = last_cells(&app, &buffer);
    assert!(!cells[0].modifier.contains(Modifier::REVERSED));
}

#[test]
fn the_look_of_the_history_search() {
    let mut app = client(&[
        "look",
        "page bob=Are you there?",
        "Aria waves to Bob.\nShe sits down.",
        &format!("say {}bob", "well, ".repeat(20)),
        "page bob=hi",
    ]);
    type_text(&mut app, "bob");
    ctrl(&mut app, 'r');
    let buffer = draw(&mut app);
    let rows: Vec<String> = (0..24)
        .map(|y| support::row_of(&buffer, y, 0..80))
        .collect();
    insta::assert_snapshot!(rows.join("\n"));
}

/// Whether the box of the open search of `app` is right on a screen of `width` by `height`: on the
/// screen, next to the editor, and as high as it can be. With no search open, whether no 4 rows
/// are free above or below the editor.
fn check_box(app: &Client, texts: usize, width: u16, height: u16) -> Result<(), TestCaseError> {
    let editor = editor_area(app, width, height);
    // One rule is between the editor and each block next to it.
    let above = editor.y.saturating_sub(1);
    let below = (height - editor.bottom()).saturating_sub(1);
    let room = if above >= 4 { above } else { below };
    prop_assert_eq!(search(app).is_some(), room >= 4, "{:?}", editor);
    if search(app).is_some() {
        let screen = Rect::new(0, 0, width, height);
        let area = app.modal().expect("the search").area(screen);
        let wanted = 3 + u16::try_from(texts.clamp(1, 10)).unwrap();
        prop_assert_eq!((area.width, area.height), (width, wanted.min(room)));
        prop_assert_eq!(area.intersection(screen), area);
        prop_assert!(
            area.intersection(editor).is_empty(),
            "{:?} {:?}",
            area,
            editor
        );
    }
    Ok(())
}

proptest! {
    #[test]
    fn the_search_never_covers_the_editor(
        first in (40u16..=120, 8u16..=40),
        second in (40u16..=120, 8u16..=40),
        layout in proptest::sample::select(&[EDITOR_FIRST, EDITOR_MIDDLE, EDITOR_LAST][..]),
        lines in 1usize..=12,
        texts in 0usize..=12,
    ) {
        let history: Vec<String> = (0..texts).map(|at| format!("t{at}")).collect();
        let mut app = client(&history);
        configure(&mut app, layout, &[]);
        type_lines(&mut app, &vec!["x"; lines]);
        draw_at(&mut app, first.0, first.1);
        ctrl(&mut app, 'r');
        check_box(&app, texts, first.0, first.1)?;
        draw_at(&mut app, first.0, first.1);
        check_box(&app, texts, first.0, first.1)?;
        if search(&app).is_some() {
            draw_at(&mut app, second.0, second.1);
            check_box(&app, texts, second.0, second.1)?;
        }
    }
}
