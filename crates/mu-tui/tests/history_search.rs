//! The history search: the ranking of the texts, the list, its keys and its box.

use mu_tui::entry_view::rank_words;
use proptest::prelude::*;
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
