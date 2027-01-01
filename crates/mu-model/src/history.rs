//! The input history of one world, and the walks through it with Up and Down.

use std::collections::VecDeque;

use crate::edge::TabKey;

/// The most entries of one history. A push past it drops the oldest entry.
pub const HISTORY_LIMIT: usize = 1000;

/// The texts that the player sent to one world, the oldest first, and the walks through them. Each
/// entry has a part: none for the editors with no binding, or the tab key of the target of a bound
/// editor. A call with a part sees only its entries, and each part has its own walk. The parts
/// share the limit.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct History {
    entries: VecDeque<Entry>,
    walks: Vec<(Option<TabKey>, Walk)>,
}

impl History {
    /// Adds `text` as the newest entry of `tab`, unless it is empty or equal to the newest entry
    /// of `tab`. Past [`HISTORY_LIMIT`] entries, it drops the oldest. An open walk of `tab` ends
    /// first, and its draft is dropped: [`Self::end_walk`] gives the draft to a caller that keeps
    /// it. True if the history kept `text`.
    pub fn push(&mut self, tab: Option<&TabKey>, text: &str) -> bool {
        self.end_walk(tab);
        self.arrive(tab, text)
    }

    /// Adds `text` as the newest entry by the rule of [`Self::push`], but keeps each open walk on
    /// its entry. If the limit drops the entry of a walk, the walk moves to the new oldest entry
    /// of its part, and keeps its draft. If that part has no other entry, the walk stays open and
    /// [`Self::walk_place`] gives none. True if the history kept `text`.
    pub fn arrive(&mut self, tab: Option<&TabKey>, text: &str) -> bool {
        let newest = self.part(tab).next_back();
        if text.is_empty() || newest.is_some_and(|entry| entry.text == text) {
            return false;
        }
        let number = self.entries.back().map_or(0, |entry| entry.number + 1);
        if self.entries.len() == HISTORY_LIMIT {
            self.drop_oldest();
        }
        self.entries.push_back(Entry {
            number,
            tab: tab.cloned(),
            text: text.to_owned(),
        });
        true
    }

    /// Puts `texts`, each with its part, the oldest first, before the oldest entry. Past
    /// [`HISTORY_LIMIT`] entries, it drops the oldest of `texts`. An open walk stays on its entry.
    /// Gives the count of texts that it added.
    pub fn prepend(&mut self, texts: Vec<(Option<TabKey>, String)>) -> usize {
        let room = HISTORY_LIMIT - self.entries.len();
        let skip = texts.len().saturating_sub(room);
        let added = texts.len() - skip;
        for (tab, text) in texts.into_iter().skip(skip).rev() {
            let number = self.entries.front().map_or(0, |entry| entry.number - 1);
            self.entries.push_front(Entry { number, tab, text });
        }
        added
    }

    /// Drops each entry and each open walk.
    pub fn clear(&mut self) {
        self.entries.clear();
        self.walks.clear();
    }

    /// The number of entries of all parts.
    #[must_use]
    pub fn len(&self) -> usize {
        self.entries.len()
    }

    /// True if the history has no entry.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    /// The entry of `tab` at `place`, from 0 for the oldest.
    #[must_use]
    pub fn get(&self, tab: Option<&TabKey>, place: usize) -> Option<&str> {
        self.part(tab).nth(place).map(|entry| entry.text.as_str())
    }

    /// The entries of `tab`, the oldest first.
    pub fn iter(&self, tab: Option<&TabKey>) -> impl Iterator<Item = &str> {
        self.part(tab).map(|entry| entry.text.as_str())
    }

    /// The entry before the one of the open walk of `tab`, or the newest entry if no walk is open.
    /// The first step opens a walk with the text of `draft`. With no such entry, nothing changes.
    pub fn older(&mut self, tab: Option<&TabKey>, draft: impl FnOnce() -> String) -> Option<&str> {
        let at = self.walk(tab).map_or(i64::MAX, |walk| walk.number);
        let number = self.part(tab).rfind(|entry| entry.number < at)?.number;
        Some(self.stand(tab, number, draft))
    }

    /// The entry after the one of the open walk of `tab`, or after the newest entry the draft,
    /// which ends the walk. `None` if no walk is open.
    pub fn newer(&mut self, tab: Option<&TabKey>) -> Option<String> {
        let at = self.walk(tab)?.number;
        let next = self.part(tab).find(|entry| entry.number > at);
        match next.map(|entry| entry.number) {
            Some(number) => Some(self.stand(tab, number, String::new).to_owned()),
            None => self.end_walk(tab),
        }
    }

    /// Moves the walk of `tab` to the entry at `place`, and gives that entry. With no open walk,
    /// it opens one with the text of `draft`. An open walk keeps its draft. With no entry at
    /// `place`, nothing changes.
    pub fn walk_to(
        &mut self,
        tab: Option<&TabKey>,
        place: usize,
        draft: impl FnOnce() -> String,
    ) -> Option<&str> {
        let number = self.part(tab).nth(place)?.number;
        Some(self.stand(tab, number, draft))
    }

    /// Ends the open walk of `tab`, and gives its draft.
    pub fn end_walk(&mut self, tab: Option<&TabKey>) -> Option<String> {
        let at = self.walks.iter().position(|(of, _)| of.as_ref() == tab)?;
        Some(self.walks.swap_remove(at).1.draft)
    }

    /// The place of the entry of the open walk of `tab`, from 0 for the oldest.
    #[must_use]
    pub fn walk_place(&self, tab: Option<&TabKey>) -> Option<usize> {
        let at = self.walk(tab)?.number;
        self.part(tab).position(|entry| entry.number == at)
    }

    fn part(&self, tab: Option<&TabKey>) -> impl DoubleEndedIterator<Item = &Entry> {
        let entries = self.entries.iter();
        entries.filter(move |entry| entry.tab.as_ref() == tab)
    }

    fn walk(&self, tab: Option<&TabKey>) -> Option<&Walk> {
        let mut walks = self.walks.iter();
        walks.find_map(|(of, walk)| (of.as_ref() == tab).then_some(walk))
    }

    /// Puts the walk of `tab` on the entry with `number`, which the history holds, and opens it
    /// with the text of `draft` if it is not open.
    fn stand(&mut self, tab: Option<&TabKey>, number: i64, draft: impl FnOnce() -> String) -> &str {
        if let Some((_, walk)) = self.walks.iter_mut().find(|(of, _)| of.as_ref() == tab) {
            walk.number = number;
        } else {
            let walk = Walk {
                number,
                draft: draft(),
            };
            self.walks.push((tab.cloned(), walk));
        }
        let entry = self.entries.iter().find(|entry| entry.number == number);
        entry.map_or("", |entry| entry.text.as_str())
    }

    fn drop_oldest(&mut self) {
        let Some(dropped) = self.entries.pop_front() else {
            return;
        };
        let next = self.part(dropped.tab.as_ref()).next();
        let Some(next) = next.map(|entry| entry.number) else {
            return;
        };
        let walks = self.walks.iter_mut();
        for (_, walk) in walks.filter(|(of, _)| *of == dropped.tab) {
            if walk.number == dropped.number {
                walk.number = next;
            }
        }
    }
}

/// One text of a history.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Entry {
    /// The place in the order of the entries. It rises from the oldest to the newest, and stays
    /// while the history holds the entry.
    number: i64,
    tab: Option<TabKey>,
    text: String,
}

/// A walk through one part of a history: the entry in the editor, and the text that the editor
/// held before the first Up or before the history search.
#[derive(Clone, Debug, PartialEq, Eq)]
struct Walk {
    number: i64,
    draft: String,
}
