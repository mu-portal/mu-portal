//! The rank of the texts that match a filter. Completion, the palette and the history search use
//! one rank.

use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::HashSet;

use nucleo_matcher::pattern::{AtomKind, CaseMatching, Normalization, Pattern};
use nucleo_matcher::{Config, Matcher, Utf32Str};
use unicode_segmentation::UnicodeSegmentation;

/// The places of `texts` that match `filter`, with their matched places, in two tiers: the
/// text holds each word of the filter, then the text is a fuzzy match. In the first tier a text
/// equal to the filter comes first, then the texts that start with it, then the others. A text is
/// in its first tier only. Inside a part the score of the match orders the texts, and the order of
/// `texts` breaks a tie. The palette ranks the names of the entries and the values of an argument
/// with it, and so do completion and the history search.
#[must_use]
pub fn rank_words(filter: &str, texts: &[&str]) -> Vec<(usize, Vec<u32>)> {
    let mut ranked = ranked_by_words(filter, texts);
    add_tier(
        &mut ranked,
        ranked_by(&fuzzy(filter), texts.iter().copied()),
    );
    ranked
}

/// Adds the matches of `tier` after `ranked`, without the texts that `ranked` holds.
pub fn add_tier(ranked: &mut Vec<(usize, Vec<u32>)>, tier: Vec<(usize, Vec<u32>)>) {
    let taken: HashSet<usize> = ranked.iter().map(|(place, _)| *place).collect();
    ranked.extend(tier.into_iter().filter(|(place, _)| !taken.contains(place)));
}

/// The pattern of the fuzzy tier: each word of `filter`. No character is special, but a backslash
/// before a space joins two words.
fn fuzzy(filter: &str) -> Pattern {
    let case = if reads_case(filter) {
        CaseMatching::Respect
    } else {
        CaseMatching::Ignore
    };
    Pattern::new(filter, case, Normalization::Never, AtomKind::Fuzzy)
}

/// Whether a match of `filter` reads the case: the filter holds an uppercase letter.
fn reads_case(filter: &str) -> bool {
    filter.chars().any(char::is_uppercase)
}

/// `text` with the case of the match: as it is if the match reads the case, else in lowercase.
/// Each character folds alone, so a text and a filter fold the same way.
fn folded(text: &str, reads_case: bool) -> Cow<'_, str> {
    if reads_case {
        text.into()
    } else {
        text.chars()
            .flat_map(char::to_lowercase)
            .collect::<String>()
            .into()
    }
}

/// The first tier of [`rank_words`]: the texts that hold each word of `filter`, at any length.
/// A filter with no word matches each text. The substring match of nucleo-matcher 0.3.1 misses
/// words at the end of some texts and reads a backslash before a space as part of the word, so mu
/// compares the graphemes itself.
fn ranked_by_words(filter: &str, texts: &[&str]) -> Vec<(usize, Vec<u32>)> {
    let reads_case = reads_case(filter);
    let filter = folded(filter, reads_case);
    let words: Vec<Vec<&str>> = filter
        .split_whitespace()
        .map(|word| word.graphemes(true).collect())
        .collect();
    let mut found = Vec::new();
    for (place, text) in texts.iter().enumerate() {
        let text = folded(text, reads_case);
        // The test of the bytes is much faster than the split, and most texts fail it.
        if !filter.split_whitespace().all(|word| text.contains(word)) {
            continue;
        }
        let graphemes: Vec<&str> = text.graphemes(true).collect();
        let Some((score, matched)) = word_places(&graphemes, &words) else {
            continue;
        };
        let part = if text == filter {
            0
        } else if text.starts_with(&*filter) {
            1
        } else {
            2
        };
        found.push((place, (part, Reverse(score)), matched));
    }
    found.sort_by_key(|(_, rank, _)| *rank);
    found
        .into_iter()
        .map(|(place, _, matched)| (place, matched))
        .collect()
}

/// The score of `words` in `text` and the places of their graphemes, in order and each one time.
/// A word takes its best place: the first one at the start of a word, else the first one after a
/// character that is no letter and no digit, else the first one. `None` if `text` does not hold
/// each word.
fn word_places(text: &[&str], words: &[Vec<&str>]) -> Option<(u32, Vec<u32>)> {
    let mut score = 0;
    let mut matched = Vec::new();
    for word in words {
        let (start, Reverse(place)) = (0..)
            .zip(text.windows(word.len()))
            .filter(|(_, part)| part == word)
            .map(|(place, _)| (start_score(text, place), Reverse(place)))
            .max()?;
        score += start;
        matched.extend(
            (0..)
                .zip(text)
                .skip(place)
                .take(word.len())
                .map(|(at, _)| at),
        );
    }
    matched.sort_unstable();
    matched.dedup();
    Some((score, matched))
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

/// The longest text, in bytes, that nucleo-matcher matches. The matrix of nucleo-matcher 0.3.1
/// takes a slice past its allocation for a long text, so mu keeps its texts well below that
/// size. Every entry and every name of mu is shorter. A longer text of the input history matches
/// only if it holds each word of the filter.
const LONGEST_MATCH: usize = 256;

/// `text` as nucleo-matcher reads it, with one place for each grapheme. `Utf32Str::new` can
/// count bytes for a text with combining marks, so mu builds the places itself.
fn haystack<'a>(text: &'a str, buf: &'a mut Vec<char>) -> Utf32Str<'a> {
    if text.is_ascii() {
        return Utf32Str::Ascii(text.as_bytes());
    }
    buf.clear();
    buf.extend(
        text.graphemes(true)
            .filter_map(|grapheme| grapheme.chars().next()),
    );
    Utf32Str::Unicode(buf)
}

/// The places of `texts` that `pattern` matches, best first, each with its matched places in
/// order. Places with the same score keep their order.
fn ranked_by<'a>(
    pattern: &Pattern,
    texts: impl IntoIterator<Item = &'a str>,
) -> Vec<(usize, Vec<u32>)> {
    let mut matcher = Matcher::new(Config::DEFAULT);
    let mut buf = Vec::new();
    let mut found: Vec<(usize, u32, Vec<u32>)> = Vec::new();
    for (place, text) in texts.into_iter().enumerate() {
        if text.len() > LONGEST_MATCH {
            continue;
        }
        let mut indices = Vec::new();
        if let Some(score) = pattern.indices(haystack(text, &mut buf), &mut matcher, &mut indices) {
            indices.sort_unstable();
            indices.dedup();
            found.push((place, score, indices));
        }
    }
    found.sort_by_key(|(_, score, _)| Reverse(*score));
    found
        .into_iter()
        .map(|(place, _, indices)| (place, indices))
        .collect()
}
