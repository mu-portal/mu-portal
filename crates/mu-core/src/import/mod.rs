//! The readers of the configurations of other clients.

pub mod beipmu;

use std::fmt;

use fancy_regex::Regex;

use crate::rules::compile_folded;

/// The flag of a pattern of a [`Filter`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// A world is taken when a pattern of this side matches its id.
    Include,
    /// A world is not taken when a pattern of this side matches its id.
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
#[error("the {side} pattern {pattern:?} does not compile: {error}")]
pub struct FilterError {
    /// The side of the pattern.
    pub side: Side,
    /// The pattern.
    pub pattern: String,
    /// The error of the regex.
    pub error: String,
}

/// The patterns that choose the worlds of an import by their id. A pattern matches anywhere in
/// the id, with no regard to case.
#[derive(Debug, Default)]
pub struct Filter {
    patterns: Vec<(Side, String, Regex)>,
}

/// What a [`Filter`] did to a list of worlds.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct Filtered {
    /// The count of the worlds that the filter left out.
    pub left_out: usize,
    /// The patterns that matched no world.
    pub unmatched: Vec<(Side, String)>,
    /// The patterns whose match failed at run time. Each world of such a match is left out.
    pub failed: Vec<(Side, String)>,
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

    /// Keeps each item whose id the filter takes, in order.
    pub fn retain<T>(&self, items: &mut Vec<T>, id: impl Fn(&T) -> String) -> Filtered {
        let mut matched = vec![false; self.patterns.len()];
        let mut failed = vec![false; self.patterns.len()];
        let before = items.len();
        items.retain(|item| self.takes(&id(item), &mut matched, &mut failed));
        let pick = |flags: &[bool]| {
            self.patterns
                .iter()
                .zip(flags)
                .filter(|(_, flag)| **flag)
                .map(|((side, text, _), _)| (*side, text.clone()))
                .collect()
        };
        let unmatched = matched.iter().map(|flag| !flag).collect::<Vec<_>>();
        Filtered {
            left_out: before - items.len(),
            unmatched: pick(&unmatched),
            failed: pick(&failed),
        }
    }

    /// Whether the filter takes `id`. It marks each pattern that matches, and each pattern whose
    /// match fails.
    fn takes(&self, id: &str, matched: &mut [bool], failed: &mut [bool]) -> bool {
        let mut included = !self
            .patterns
            .iter()
            .any(|(side, ..)| *side == Side::Include);
        let mut excluded = false;
        let mut broken = false;
        for (index, (side, _, regex)) in self.patterns.iter().enumerate() {
            match regex.is_match(id) {
                Ok(true) => {
                    matched[index] = true;
                    match side {
                        Side::Include => included = true,
                        Side::Exclude => excluded = true,
                    }
                }
                Ok(false) => {}
                Err(_) => {
                    failed[index] = true;
                    broken = true;
                }
            }
        }
        included && !excluded && !broken
    }
}
