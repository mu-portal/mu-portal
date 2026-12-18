//! The rank of the texts that match a filter. Completion, the palette and the history search use
//! one rank.

use std::cmp::Reverse;
use std::collections::HashSet;

use mu_config::matching::Query;

/// The places of `texts` that match `filter` by the match rule of mu, with their matched places.
/// A text equal to the filter comes first, then the texts that start with it, then the others.
/// Inside a part the starts of the words order the texts, and the order of `texts` breaks a tie.
/// The palette ranks the names of the entries and the values of an argument with it, and so do
/// completion and the history search.
#[must_use]
pub fn rank_words(filter: &str, texts: &[&str]) -> Vec<(usize, Vec<u32>)> {
    let query = Query::new(filter);
    let mut found = Vec::new();
    for (place, text) in texts.iter().enumerate() {
        let Some(places) = query.find(text) else {
            continue;
        };
        let text = query.cased(text);
        let part = if text == query.text() {
            0
        } else if text.starts_with(query.text()) {
            1
        } else {
            2
        };
        found.push((place, (part, Reverse(places.score)), places.marked));
    }
    found.sort_by_key(|(_, rank, _)| *rank);
    found
        .into_iter()
        .map(|(place, _, marked)| (place, marked))
        .collect()
}

/// Adds the matches of `tier` after `ranked`, without the texts that `ranked` holds.
pub fn add_tier(ranked: &mut Vec<(usize, Vec<u32>)>, tier: Vec<(usize, Vec<u32>)>) {
    let taken: HashSet<usize> = ranked.iter().map(|(place, _)| *place).collect();
    ranked.extend(tier.into_iter().filter(|(place, _)| !taken.contains(place)));
}
