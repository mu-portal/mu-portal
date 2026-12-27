//! The readers of the configurations of other clients.

pub mod beipmu;

use std::fmt;

use fancy_regex::Regex;

use crate::rules::compile_folded;

/// The flag of a pattern of a [`Filter`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// When a pattern of this side is given, a world is taken only when one of them matches its
    /// name, and no exclude pattern does.
    Include,
    /// A world is not taken when a pattern of this side matches its name.
    Exclude,
}

impl fmt::Display for Side {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Include => "include",
            Self::Exclude => "exclude",
        })
    }
}

/// A pattern of a [`Filter`] that does not compile.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{pattern:?} does not compile: {error}")]
pub struct FilterError {
    /// The side of the pattern.
    pub side: Side,
    /// The pattern.
    pub pattern: String,
    /// The error of the regex.
    pub error: String,
}

/// The patterns that choose the worlds of an import by their name. A pattern matches anywhere in
/// the name, with no regard to case.
#[derive(Debug, Default)]
pub struct Filter {
    patterns: Vec<(Side, String, Regex)>,
}

/// What a [`Filter`] did to a list of worlds.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Filtered {
    /// The count of the worlds that the filter left out.
    pub left_out: usize,
    /// The patterns that matched no world, apart from the ones in `failed`.
    pub unmatched: Vec<(Side, String)>,
    /// The patterns whose match failed at run time, each with the error of its first failure.
    /// A failed include pattern counts as no match and a failed exclude pattern as a match, so a
    /// failure takes no world that the other patterns would not take.
    pub failed: Vec<(Side, String, String)>,
}

impl Filter {
    /// The filter of the `include` and `exclude` patterns.
    ///
    /// # Errors
    ///
    /// A [`FilterError`] for the first pattern that does not compile.
    pub fn new(include: &[String], exclude: &[String]) -> Result<Self, FilterError> {
        let sides = include
            .iter()
            .map(|text| (Side::Include, text))
            .chain(exclude.iter().map(|text| (Side::Exclude, text)));
        let patterns = sides
            .map(|(side, text)| {
                compile_folded(text)
                    .map(|regex| (side, text.clone(), regex))
                    .map_err(|error| FilterError {
                        side,
                        pattern: text.clone(),
                        error: error.to_string(),
                    })
            })
            .collect::<Result<_, _>>()?;
        Ok(Self { patterns })
    }

    /// Keeps each item whose name the filter takes, in order.
    pub fn retain<T>(&self, items: &mut Vec<T>, name: impl Fn(&T) -> String) -> Filtered {
        let mut matched = vec![false; self.patterns.len()];
        let mut failed: Vec<Option<String>> = vec![None; self.patterns.len()];
        let before = items.len();
        items.retain(|item| self.takes(&name(item), &mut matched, &mut failed));
        let unmatched = self
            .patterns
            .iter()
            .zip(matched.iter().zip(&failed))
            .filter(|(_, (matched, failed))| !**matched && failed.is_none())
            .map(|((side, text, _), _)| (*side, text.clone()))
            .collect();
        let failed = self
            .patterns
            .iter()
            .zip(failed)
            .filter_map(|((side, text, _), error)| error.map(|error| (*side, text.clone(), error)))
            .collect();
        Filtered {
            left_out: before - items.len(),
            unmatched,
            failed,
        }
    }

    /// Whether the filter takes `name`. It marks each pattern that matches, and each pattern whose
    /// match fails.
    fn takes(&self, name: &str, matched: &mut [bool], failed: &mut [Option<String>]) -> bool {
        let mut included = !self
            .patterns
            .iter()
            .any(|(side, ..)| *side == Side::Include);
        let mut excluded = false;
        for (index, (side, _, regex)) in self.patterns.iter().enumerate() {
            let hit = match regex.is_match(name) {
                Ok(hit) => {
                    matched[index] |= hit;
                    hit
                }
                Err(error) => {
                    failed[index].get_or_insert_with(|| error.to_string());
                    *side == Side::Exclude
                }
            };
            match side {
                Side::Include => included |= hit,
                Side::Exclude => excluded |= hit,
            }
        }
        included && !excluded
    }
}
