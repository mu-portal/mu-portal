//! The input history of one world, and a walk through it with Up and Down.

use std::collections::VecDeque;

/// The most entries of one history. A push past it drops the oldest entry.
pub const HISTORY_LIMIT: usize = 1000;

/// The texts that the player sent to one world, the oldest first, and the walk through them.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct History {
    entries: VecDeque<String>,
    walk: Option<Walk>,
}

impl History {
    /// Adds `text` as the newest entry, unless it is empty or equal to the newest entry. Past
    /// [`HISTORY_LIMIT`] entries, it drops the oldest. An open walk ends first, and its draft is
    /// dropped: [`Self::end_walk`] gives the draft to a caller that keeps it. True if the history
    /// kept `text`.
    pub fn push(&mut self, text: &str) -> bool {
        self.walk = None;
        if text.is_empty() || self.entries.back().is_some_and(|newest| newest == text) {
            return false;
        }
        if self.entries.len() == HISTORY_LIMIT {
            self.entries.pop_front();
        }
        self.entries.push_back(text.to_owned());
        true
    }

    /// Adds `text` as the newest entry by the rule of [`Self::push`], but keeps an open walk on
    /// its entry. If the limit drops the oldest entry, the walk moves with its entry, or to the
    /// new oldest entry if it was on the dropped one, and keeps its draft. True if the history
    /// kept `text`.
    pub fn arrive(&mut self, text: &str) -> bool {
        if text.is_empty() || self.entries.back().is_some_and(|newest| newest == text) {
            return false;
        }
        if self.entries.len() == HISTORY_LIMIT {
            self.entries.pop_front();
            if let Some(walk) = &mut self.walk {
                walk.place = walk.place.saturating_sub(1);
            }
        }
        self.entries.push_back(text.to_owned());
        true
    }

    /// Puts `texts`, the oldest first, before the oldest entry. Past [`HISTORY_LIMIT`] entries, it
    /// drops the oldest of `texts`. An open walk stays on its entry. Gives the count of texts
    /// that it added.
    pub fn prepend(&mut self, texts: Vec<String>) -> usize {
        let room = HISTORY_LIMIT - self.entries.len();
        let skip = texts.len().saturating_sub(room);
        let added = texts.len() - skip;
        for text in texts.into_iter().skip(skip).rev() {
            self.entries.push_front(text);
        }
        if let Some(walk) = &mut self.walk {
            walk.place += added;
        }
        added
    }

    /// Drops each entry and the open walk.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.walk = None;
    }

    /// The number of entries.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True if the history has no entry.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The entry at `place`, from 0 for the oldest.
    #[must_use]
    pub fn get(&self, place: usize) -> Option<&str> {
        self.entries.get(place).map(String::as_str)
    }

    /// The entries, the oldest first.
    pub fn iter(&self) -> impl Iterator<Item = &str> {
        self.entries.iter().map(String::as_str)
    }

    /// The entry before the one of the open walk, or the newest entry if no walk is open. The
    /// first step opens a walk with the text of `draft`. With no such entry, nothing changes.
    pub fn older(&mut self, draft: impl FnOnce() -> String) -> Option<&str> {
        let place = match &self.walk {
            Some(walk) => walk.place.checked_sub(1)?,
            None => self.entries.len().checked_sub(1)?,
        };
        match &mut self.walk {
            Some(walk) => walk.place = place,
            None => {
                self.walk = Some(Walk {
                    place,
                    draft: draft(),
                });
            }
        }
        self.get(place)
    }

    /// The entry after the one of the open walk, or after the newest entry the draft, which ends
    /// the walk. `None` if no walk is open.
    pub fn newer(&mut self) -> Option<String> {
        let walk = self.walk.as_mut()?;
        if walk.place + 1 < self.entries.len() {
            walk.place += 1;
            let place = walk.place;
            self.get(place).map(str::to_owned)
        } else {
            self.end_walk()
        }
    }

    /// Moves the walk to the entry at `place`, and gives that entry. With no open walk, it opens
    /// one with the text of `draft`. An open walk keeps its draft. With no entry at `place`,
    /// nothing changes.
    pub fn walk_to(&mut self, place: usize, draft: impl FnOnce() -> String) -> Option<&str> {
        let entry = self.entries.get(place)?;
        match &mut self.walk {
            Some(walk) => walk.place = place,
            None => {
                self.walk = Some(Walk {
                    place,
                    draft: draft(),
                });
            }
        }
        Some(entry)
    }

    /// Ends the open walk, and gives its draft.
    pub fn end_walk(&mut self) -> Option<String> {
        self.walk.take().map(|walk| walk.draft)
    }

    /// The place of the entry of the open walk, from 0 for the oldest.
    #[must_use]
    pub fn walk_place(&self) -> Option<usize> {
        self.walk.as_ref().map(|walk| walk.place)
    }
}

/// A walk through a history: the place of the entry in the editor, and the text that the editor
/// held before the first Up or before the history search. Its place is always the place of an
/// entry, because each change of the entries either ends the walk or moves its place.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Walk {
    place: usize,
    draft: String,
}
