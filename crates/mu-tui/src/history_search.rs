//! The history search: the content of the modal that lists the input history of the current
//! world, narrows it with typed text, and gives the selected text back to the editor.

use std::collections::HashSet;

use ratatui::text::Line;

use crate::completion::Anchor;
use crate::entry_view::{Styles, erase_last};
use crate::modal::ModalMove;
use crate::text_row::{one_line, text_row};
use crate::width::Profile;
use mu_model::rank::rank_words;

/// The title of the history search, on the top row of its frame.
pub(crate) const TITLE: &str = "History";

/// A text of the history, at its newest place.
#[derive(Clone, Debug)]
struct Entry {
    text: String,
    place: usize,
}

/// A row of the list.
#[derive(Clone, Debug)]
struct Row {
    /// The index of the entry.
    entry: usize,
    /// The places of the matched graphemes, in order.
    matched: Vec<u32>,
}

/// The state of the history search.
#[derive(Clone, Debug)]
pub struct Search {
    /// The search text.
    filter: String,
    /// Each different text of the history, the newest first.
    entries: Vec<Entry>,
    /// The entries that match, in the order of the screen: the best match last.
    rows: Vec<Row>,
    selected: Option<usize>,
    anchor: Anchor,
}

impl Search {
    /// The search of `history`, the oldest text first, with the search text `filter`, which holds
    /// no line break, next to the editor at `anchor`. The last row is selected.
    #[must_use]
    pub fn new(history: &[String], filter: &str, anchor: Anchor) -> Self {
        let mut search = Self {
            filter: one_line(filter),
            entries: entries_of(history),
            rows: Vec::new(),
            selected: None,
            anchor,
        };
        search.build();
        search
    }

    /// The search text.
    #[must_use]
    pub fn filter(&self) -> &str {
        &self.filter
    }

    /// The count of the different texts of the history.
    #[must_use]
    pub(crate) const fn text_count(&self) -> usize {
        self.entries.len()
    }

    /// The count of the rows.
    #[must_use]
    pub(crate) const fn row_count(&self) -> usize {
        self.rows.len()
    }

    /// The text of each row, from the first row to the last.
    pub fn texts(&self) -> impl Iterator<Item = &str> {
        self.rows
            .iter()
            .map(|row| self.entries[row.entry].text.as_str())
    }

    /// The place of the selected row, or `None` with no match.
    #[must_use]
    pub const fn selected(&self) -> Option<usize> {
        self.selected
    }

    /// The place of the selected text in the history, or `None` with no match.
    #[must_use]
    pub fn selected_place(&self) -> Option<usize> {
        self.selected_entry().map(|entry| entry.place)
    }

    /// The selected text, or `None` with no match.
    #[must_use]
    pub fn selected_text(&self) -> Option<&str> {
        self.selected_entry().map(|entry| entry.text.as_str())
    }

    fn selected_entry(&self) -> Option<&Entry> {
        let row = self.rows.get(self.selected?)?;
        self.entries.get(row.entry)
    }

    /// Where the search can sit next to its editor.
    #[must_use]
    pub const fn anchor(&self) -> Anchor {
        self.anchor
    }

    /// Puts the search next to the editor at `anchor`.
    pub(crate) const fn set_anchor(&mut self, anchor: Anchor) {
        self.anchor = anchor;
    }

    /// Adds `text`, which holds no line break, to the end of the search text, with one space for
    /// each tab.
    pub(crate) fn type_text(&mut self, text: &str) {
        if text.is_empty() {
            return;
        }
        self.filter.push_str(&one_line(text));
        self.build();
    }

    /// Removes the last character of the search text. With an empty search text, nothing
    /// changes.
    pub(crate) fn erase(&mut self) {
        if erase_last(&mut self.filter) {
            self.build();
        }
    }

    /// Reads `history` again. The selected text stays selected if it still has a row. Otherwise
    /// the last row is selected.
    pub fn set_history(&mut self, history: &[String]) {
        let selected = self.selected_text().map(str::to_owned);
        self.entries = entries_of(history);
        self.build();
        let place = selected.and_then(|text| self.texts().position(|each| each == text));
        if place.is_some() {
            self.selected = place;
        }
    }

    /// Moves the selection by `step`, with `rows` rows in view.
    pub fn move_selection(&mut self, step: ModalMove, rows: usize) {
        self.selected = step.target(self.selected, self.rows.len(), rows);
    }

    /// The line of the row `at` in a list `width` cells wide: its text with a sign for each line
    /// break, and with `…` at the end if it does not fit. The widths come from `profile`.
    #[must_use]
    pub fn line(
        &self,
        at: usize,
        styles: &Styles,
        width: usize,
        profile: &Profile,
    ) -> Line<'static> {
        let Some(row) = self.rows.get(at) else {
            return Line::default();
        };
        let text = self.entries[row.entry].text.as_str();
        Line::from(text_row(text, &row.matched, styles, width, profile))
    }

    /// Ranks the entries again, and selects the last row.
    fn build(&mut self) {
        let texts: Vec<&str> = self
            .entries
            .iter()
            .map(|entry| entry.text.as_str())
            .collect();
        self.rows = rank_words(&self.filter, &texts)
            .into_iter()
            .rev()
            .map(|(entry, matched)| Row { entry, matched })
            .collect();
        self.selected = self.rows.len().checked_sub(1);
    }
}

/// Each different text of `history` at its newest place, the newest first.
fn entries_of(history: &[String]) -> Vec<Entry> {
    let mut seen = HashSet::new();
    history
        .iter()
        .enumerate()
        .rev()
        .filter(|(_, text)| seen.insert(*text))
        .map(|(place, text)| Entry {
            text: text.clone(),
            place,
        })
        .collect()
}
