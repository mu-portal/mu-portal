//! The history search: the ranking of the texts, the list, its keys and its box.

use mu_tui::completion::Anchor;
use mu_tui::entry_view::{Styles, rank_words};
use mu_tui::history::History;
use mu_tui::history_search::Search;
use mu_tui::modal::ModalMove;
use mu_tui::width::Profile;
use proptest::prelude::*;
use ratatui::style::{Modifier, Style};
use unicode_segmentation::UnicodeSegmentation;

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
    // No loose match helps a long text.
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
fn a_loose_match_stops_at_256_bytes() {
    let (short, long) = (padded("page bob", 256), padded("page bob", 257));
    assert_eq!((short.len(), long.len()), (256, 257));
    let texts = [short.as_str(), &long];
    assert_eq!(ranked("pgb", &texts), [short.as_str()]);
    assert_eq!(ranked("bob", &texts), texts);
}

#[test]
fn a_word_start_before_the_middle_of_a_word() {
    let texts = ["kabob", "a-bob", "say bob"];
    assert_eq!(ranked("bob", &texts), ["say bob", "a-bob", "kabob"]);
    assert_eq!(places("bob", "kabob bob"), Some(vec![6, 7, 8]));
}

#[test]
fn the_words_in_another_order() {
    assert_eq!(
        places("bob page", "page bob"),
        Some(vec![0, 1, 2, 3, 5, 6, 7])
    );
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
        let words: Vec<String> = picks
            .iter()
            .map(|(start, len)| {
                text[start.index(text.len())..]
                    .iter()
                    .take(*len)
                    .take_while(|part| !part.trim().is_empty())
                    .copied()
                    .collect::<String>()
            })
            .filter(|word| !word.is_empty())
            .collect();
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
        for word in filter.split_whitespace() {
            let word: Vec<&str> = word.graphemes(true).collect();
            let found = (0..whole.len()).any(|at| {
                whole[at..].iter().take(word.len()).eq(word.iter())
                    && (at..at + word.len()).all(|place| matched.contains(&place))
            });
            prop_assert!(found, "{word:?} in {matched:?}");
        }
        let held = words.iter().map(|word| word.graphemes(true).count()).sum::<usize>();
        prop_assert!(matched.len() <= held);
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

/// The history that holds `texts`, the oldest first.
fn history_of(texts: &[impl AsRef<str>]) -> History {
    let mut history = History::default();
    for text in texts {
        history.push(text.as_ref());
    }
    history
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
    assert_eq!(found(&["page bob", "look"], "pgb"), ["page bob"]);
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
        let held: Vec<&str> = history.iter().collect();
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
