//! The match rule of mu. A text matches a search text if it holds each word of the search text as
//! one piece, in the order of the search text. The search of the journal and each list of a client
//! use this one rule.

use std::borrow::Cow;
use std::cmp::Reverse;

use unicode_segmentation::UnicodeSegmentation;

/// A search text: words with white space between them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Query {
    /// The search text in the case of the match.
    text: String,
    /// Whether the match reads the case: the search text holds an uppercase letter.
    reads_case: bool,
}

/// The graphemes of a text that the words of a [`Query`] took.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Places {
    /// The places of the graphemes that the words took, in order and each one time. A place counts
    /// the graphemes of the text in the case of the match.
    pub marked: Vec<u32>,
    /// The sum of the starts of the words. The start of a word is 2 at the start of the text or
    /// after white space, 1 after another character that is no letter and no digit, and 0 after a
    /// letter or a digit.
    pub score: u32,
}

impl Query {
    /// The query of `text`. White space only separates the words, and no character is special.
    #[must_use]
    pub fn new(text: &str) -> Self {
        let reads_case = text.chars().any(char::is_uppercase);
        let text = if reads_case {
            text.to_owned()
        } else {
            fold(text)
        };
        Self { text, reads_case }
    }

    /// The search text in the case of the match.
    #[must_use]
    pub fn text(&self) -> &str {
        &self.text
    }

    /// Whether the search text has no word. Such a query matches each text.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.words().next().is_none()
    }

    /// `text` in the case of the match: as it is if the match reads the case, else in lowercase.
    #[must_use]
    pub fn cased<'a>(&self, text: &'a str) -> Cow<'a, str> {
        if self.reads_case {
            text.into()
        } else {
            fold(text).into()
        }
    }

    /// The places of the words in `text`, or `None` if `text` does not hold each word as one
    /// piece, in the order of the search text, with no grapheme in two pieces. A word takes the
    /// first place with the best start, among its places after the word before it that leave room
    /// for each later word.
    #[must_use]
    pub fn find(&self, text: &str) -> Option<Places> {
        let text = self.cased(text);
        // The test of the bytes is much faster than the split, and most texts fail it.
        if !self.words().all(|word| text.contains(word)) {
            return None;
        }
        let graphemes: Vec<&str> = text.graphemes(true).collect();
        let words: Vec<Vec<&str>> = self
            .words()
            .map(|word| word.graphemes(true).collect())
            .collect();
        let starts = starts(&graphemes, &words)?;
        let mut places = Places::default();
        for (&start, word) in starts.iter().zip(&words) {
            places.score += start_score(&graphemes, start);
            places.marked.extend(
                (0..)
                    .zip(&graphemes)
                    .skip(start)
                    .take(word.len())
                    .map(|(at, _)| at),
            );
        }
        Some(places)
    }

    /// The words in lowercase, whatever the case of the match. A text in lowercase that holds no
    /// piece of these does not match.
    #[must_use]
    pub fn pieces(&self) -> Vec<String> {
        self.words().map(fold).collect()
    }

    /// The words of the search text.
    fn words(&self) -> impl Iterator<Item = &str> {
        self.text.split_whitespace()
    }
}

/// `text` in lowercase. Each character folds alone, so a text and a search text fold the same way.
#[must_use]
pub fn fold(text: &str) -> String {
    text.chars().flat_map(char::to_lowercase).collect()
}

/// The start of each word of `words` in `text`, or `None` if `text` does not hold the words in
/// order with no grapheme in two of them.
fn starts(text: &[&str], words: &[Vec<&str>]) -> Option<Vec<usize>> {
    // The last start of each word that leaves room for the later words.
    let mut latest = vec![0; words.len()];
    let mut end = text.len();
    for (word, latest) in words.iter().zip(&mut latest).rev() {
        let last = end.checked_sub(word.len())?;
        *latest = (0..=last).rev().find(|&at| holds(text, at, word))?;
        end = *latest;
    }
    let mut starts = Vec::with_capacity(words.len());
    let mut from = 0;
    for (word, &latest) in words.iter().zip(&latest) {
        let (_, Reverse(start)) = (from..=latest)
            .filter(|&at| holds(text, at, word))
            .map(|at| (start_score(text, at), Reverse(at)))
            .max()?;
        starts.push(start);
        from = start + word.len();
    }
    Some(starts)
}

/// Whether `text` holds `word` at `at`.
fn holds(text: &[&str], at: usize, word: &[&str]) -> bool {
    text.get(at..at + word.len()) == Some(word)
}

/// How well a word starts at `place` of `text`: 2 at the start of the text or after white space,
/// 1 after another character that is no letter and no digit, and 0 after a letter or a digit.
fn start_score(text: &[&str], place: usize) -> u32 {
    let before = place
        .checked_sub(1)
        .and_then(|before| text.get(before))
        .and_then(|grapheme| grapheme.chars().next());
    match before {
        Some(c) if c.is_alphanumeric() => 0,
        Some(c) if !c.is_whitespace() => 1,
        _ => 2,
    }
}

#[cfg(test)]
mod tests {
    use proptest::prelude::*;

    use super::*;

    fn marked(query: &str, text: &str) -> Option<Vec<u32>> {
        Query::new(query).find(text).map(|places| places.marked)
    }

    fn matches(query: &str, text: &str) -> bool {
        Query::new(query).find(text).is_some()
    }

    #[test]
    fn the_words_in_the_order_of_the_search_text_match() {
        assert!(matches("drag cav", "The dragon enters the cave."));
    }

    #[test]
    fn the_words_in_another_order_do_not_match() {
        assert!(!matches("drag cav", "In the cave sleeps a dragon."));
    }

    #[test]
    fn a_word_is_one_piece() {
        assert_eq!(
            [matches("drag", "a dark rage"), matches("drag", "a dragon")],
            [false, true]
        );
    }

    #[test]
    fn a_piece_can_be_in_the_middle_of_a_word() {
        assert_eq!(marked("bob", "a kabob"), Some(vec![4, 5, 6]));
    }

    #[test]
    fn two_pieces_share_no_character() {
        assert_eq!(
            [matches("nan ana", "nana"), matches("nan ana", "nanana")],
            [false, true]
        );
    }

    #[test]
    fn the_same_word_two_times_needs_two_pieces() {
        assert_eq!(
            [
                matches("the the", "the cat"),
                matches("the the", "the cat and the dog")
            ],
            [false, true]
        );
    }

    #[test]
    fn white_space_only_separates_the_words() {
        assert_eq!(
            [
                matches("  page   bob ", "page bob"),
                matches("  page   bob ", "look")
            ],
            [true, false]
        );
    }

    #[test]
    fn a_search_text_with_no_word_matches_each_text() {
        assert_eq!(
            [Query::new(" ").find("look"), Query::new("").find("")],
            [Some(Places::default()), Some(Places::default())]
        );
    }

    #[test]
    fn a_search_text_in_lowercase_ignores_the_case() {
        assert_eq!(
            [matches("bob", "wave Bob"), matches("bob", "wave bob")],
            [true, true]
        );
    }

    #[test]
    fn an_uppercase_letter_makes_the_match_read_the_case() {
        assert_eq!(
            [matches("Bob", "wave Bob"), matches("Bob", "wave bob")],
            [true, false]
        );
    }

    #[test]
    fn an_uppercase_letter_in_one_word_holds_for_each_word() {
        assert_eq!(
            [
                matches("Bob waves", "Bob waves"),
                matches("Bob waves", "Bob Waves")
            ],
            [true, false]
        );
    }

    #[test]
    fn a_capital_letter_with_an_accent_folds() {
        assert!(matches("šarka", "page Šarka"));
    }

    #[test]
    fn a_letter_does_not_match_the_letter_with_an_accent() {
        assert_eq!(
            [matches("cafe", "one café"), matches("café", "one cafe")],
            [false, false]
        );
    }

    #[test]
    fn an_accent_as_a_character_of_its_own_is_part_of_its_letter() {
        assert!(!matches("cafe", "cafe\u{301}"));
    }

    #[test]
    fn no_character_is_special() {
        assert_eq!(
            [
                matches("100%", "100% sure"),
                matches("100%", "100 sure"),
                matches("a_b", "axb"),
                matches("a*b", "a*b"),
                matches("a*b", "axxb"),
                matches("\"now\"", "Bob says \"now\""),
                matches("!bob", "page bob"),
                matches("a\\ b", "a b"),
            ],
            [true, false, false, true, false, true, false, false]
        );
    }

    #[test]
    fn a_word_takes_the_place_with_the_best_start() {
        assert_eq!(marked("bob", "kabob bob"), Some(vec![6, 7, 8]));
    }

    #[test]
    fn a_place_after_a_mark_is_better_than_the_middle_of_a_word() {
        assert_eq!(marked("bob", "kabob -bob"), Some(vec![7, 8, 9]));
    }

    #[test]
    fn a_word_takes_a_place_that_leaves_room_for_the_next_word() {
        assert_eq!(marked("ab b", "cab ab"), Some(vec![1, 2, 5]));
    }

    #[test]
    fn the_score_is_the_sum_of_the_starts() {
        let places = Query::new("drag -c ab").find("dragon -cab").unwrap();
        assert_eq!(places.score, 2 + 2);
    }

    #[test]
    fn the_pieces_are_the_words_in_lowercase() {
        assert_eq!(Query::new(" Bob  Waves ").pieces(), ["bob", "waves"]);
    }

    /// The texts and the words of the property tests: two letters, an uppercase letter, a letter
    /// with an accent, an accent of its own, a mark and a space.
    fn letters(max: usize) -> impl Strategy<Value = String> {
        proptest::collection::vec(
            prop::sample::select(vec!["a", "b", "B", "é", "\u{301}", "-", " "]),
            0..=max,
        )
        .prop_map(|parts| parts.concat())
    }

    /// Whether `text` holds `words` in order, with no grapheme in two of them, by a search of each
    /// place.
    fn holds_in_order(text: &[&str], words: &[Vec<&str>]) -> bool {
        let Some((word, rest)) = words.split_first() else {
            return true;
        };
        (0..text.len())
            .any(|at| holds(text, at, word) && holds_in_order(&text[at + word.len()..], rest))
    }

    proptest! {
        #[test]
        fn the_places_hold_the_words_in_order(text in letters(12), query in letters(6)) {
            let query = Query::new(&query);
            let cased = query.cased(&text);
            let graphemes: Vec<&str> = cased.graphemes(true).collect();
            let words: Vec<Vec<&str>> = query
                .words()
                .map(|word| word.graphemes(true).collect())
                .collect();
            let found = starts(&graphemes, &words);
            prop_assert_eq!(found.is_some(), holds_in_order(&graphemes, &words));
            prop_assert_eq!(found.is_some(), query.find(&text).is_some());
            let mut from = 0;
            for (start, word) in found.iter().flatten().zip(&words) {
                prop_assert!(*start >= from);
                prop_assert!(holds(&graphemes, *start, word));
                from = start + word.len();
            }
        }

        #[test]
        fn the_marked_places_are_the_graphemes_of_the_words(
            text in letters(12),
            query in letters(6),
        ) {
            let query = Query::new(&query);
            if let Some(places) = query.find(&text) {
                let count: usize = query.words().map(|word| word.graphemes(true).count()).sum();
                prop_assert_eq!(places.marked.len(), count);
                prop_assert!(places.marked.is_sorted_by(|a, b| a < b));
            }
        }
    }
}
