//! Completion of a command and of the name of a player: the ghost text and the menu of the matches
//! that the core gives, and the edit that puts a match in place of the word.

use std::time::Duration;

use ratatui_textarea::CursorMove;

use crate::modal::ModalMove;
use crate::model::Model;
use crate::registry::EntryId;
use mu_model::Matches;
use mu_model::command::{self, WordKind};

/// The pause after the last change of the editor before the ghost text shows.
pub const GHOST_DELAY: Duration = Duration::from_millis(250);

/// The least count of characters in the word that the ghost text needs.
const GHOST_WORD: usize = 2;

/// The completion state of the editor with the input focus.
#[derive(Clone, Debug, Default)]
pub struct Completion {
    /// A count that goes up each time the ghost text resets. A ghost wait of an older count shows
    /// nothing.
    generation: u64,
    /// The ranked matches that the ghost text shows.
    matches: Option<Matches>,
    /// The index of the match that the ghost text shows.
    shown: usize,
    /// The count of the history steps of the last completion, which one undo takes back.
    steps: usize,
    /// The count of the history steps that one redo puts back.
    redo: usize,
}

impl Completion {
    /// The ghost text of `text` with its cursor at the byte `cursor`: the rest of the shown match
    /// if it starts with the word, else an arrow and the match. `None` with no match, with an
    /// empty rest, or with matches of another text or another cursor.
    #[must_use]
    pub fn ghost(&self, text: &str, cursor: usize) -> Option<String> {
        let matches = self.held(text, cursor)?;
        let text = &matches.found.get(self.shown)?.text;
        let ghost = text
            .strip_prefix(matches.word.as_str())
            .map_or_else(|| format!(" \u{2192} {text}"), str::to_owned);
        (!ghost.is_empty()).then_some(ghost)
    }

    /// The held matches, if they are of `text` with its cursor at the end of the word.
    fn held(&self, text: &str, cursor: usize) -> Option<&Matches> {
        self.matches
            .as_ref()
            .filter(|found| fits(found, text) && cursor == found.range().end)
    }

    /// The count that a ghost wait which starts now gives to [`show_ghost`].
    pub(crate) const fn generation(&self) -> u64 {
        self.generation
    }

    /// Hides the ghost text and ends a cycle, and keeps the undo steps.
    pub(crate) fn forget(&mut self) {
        self.generation += 1;
        self.matches = None;
        self.shown = 0;
    }

    /// Records a change of the text or of the cursor by the player, or a move of the input focus
    /// to another editor: forgets the matches, the cycle and the undo steps.
    pub(crate) fn edited(&mut self) {
        self.completed(0);
    }

    /// Records a completion that took `steps` steps of the history of the editor. It hides the
    /// ghost text and ends the cycle.
    fn completed(&mut self, steps: usize) {
        self.forget();
        self.steps = steps;
        self.redo = 0;
    }

    /// The count of the history steps that one undo takes back: each step of the last completion,
    /// or one step. One redo then puts the same steps back. It hides the ghost text and ends a
    /// cycle.
    pub(crate) fn undo_steps(&mut self) -> usize {
        self.forget();
        self.redo = std::mem::take(&mut self.steps);
        self.redo.max(1)
    }

    /// The count of the history steps that one redo puts back, as [`Self::undo_steps`] gives it.
    pub(crate) fn redo_steps(&mut self) -> usize {
        self.forget();
        self.steps = std::mem::take(&mut self.redo);
        self.steps.max(1)
    }

    /// Shows the best match of `found` as the ghost text.
    fn show(&mut self, found: Option<Matches>) {
        self.matches = found;
        self.shown = 0;
    }

    /// Shows the next match, and after the last match the first. A ghost wait that started
    /// before it shows nothing, so the cycle stays.
    fn next(&mut self) {
        self.generation += 1;
        if let Some(matches) = &self.matches
            && !matches.found.is_empty()
        {
            self.shown = (self.shown + 1) % matches.found.len();
        }
    }

    /// Takes the matches and the index of the shown one, if they are of `text` with its cursor at
    /// the byte `cursor`. No match shows after it.
    fn take_held(&mut self, text: &str, cursor: usize) -> Option<(Matches, usize)> {
        let held = self.held(text, cursor).is_some();
        let found = self.matches.take();
        let shown = std::mem::take(&mut self.shown);
        found.filter(|_| held).map(|found| (found, shown))
    }
}

/// Whether the word of `found` is still at its bytes in `text`.
fn fits(found: &Matches, text: &str) -> bool {
    text.get(found.range()) == Some(found.word.as_str())
}

/// The entries that run as a command, in the order of the registry: no editing entry and no
/// modal entry.
pub fn command_entries() -> impl Iterator<Item = EntryId> {
    EntryId::all().filter(|id| id.entry().no_command().is_none())
}

/// The matches of the word under the byte `cursor` of `text`, from the core.
fn matches(model: &Model, text: &str, cursor: usize) -> Option<Matches> {
    let cursor = u32::try_from(cursor).ok()?;
    model.core().matches(text.to_owned(), cursor)
}

/// The text of the editor with the input focus and the byte of its cursor, if the text has one
/// line.
pub(crate) fn command_text(model: &mut Model) -> Option<(String, usize)> {
    let area = model.pose().textarea();
    let [line] = area.lines() else {
        return None;
    };
    let line = line.clone();
    let column = area.cursor().1;
    let cursor = line
        .char_indices()
        .nth(column)
        .map_or(line.len(), |(at, _)| at);
    Some((line, cursor))
}

/// The matches of the editor with the input focus, with its cursor at the end of a text of one
/// line and at least `least` characters in the word.
fn matches_at_end(model: &mut Model, least: usize) -> Option<Matches> {
    let (text, cursor) = command_text(model)?;
    if cursor != text.len() {
        return None;
    }
    matches(model, &text, cursor).filter(|found| found.word.chars().count() >= least)
}

/// Whether a ghost wait can show a match: a text of one line with the cursor at its end and
/// a word of at least `GHOST_WORD` characters.
pub(crate) fn wants_ghost(model: &mut Model) -> bool {
    matches_at_end(model, GHOST_WORD).is_some_and(|found| !found.found.is_empty())
}

/// Shows the best match as the ghost text, if the editor did not change since the wait of
/// `generation` started.
pub(crate) fn show_ghost(model: &mut Model, generation: u64) {
    if model.editors.completion().generation() != generation {
        return;
    }
    let found = matches_at_end(model, GHOST_WORD);
    model.editors.completion_mut().show(found);
}

/// Shows the next match as the ghost text, at once. With no match held, ranks the word first,
/// with no least length, so the first press shows the second match. After the last match, shows
/// the first again.
pub(crate) fn show_next(model: &mut Model) {
    let held = command_text(model).is_some_and(|(text, cursor)| {
        let completion = model.editors.completion();
        completion.held(&text, cursor).is_some()
    });
    if !held {
        let found = matches_at_end(model, 0);
        model.editors.completion_mut().show(found);
    }
    model.editors.completion_mut().next();
}

/// Puts the shown match, or else the best match, in place of the word under the cursor. Returns
/// `false` if [`matches`] gives none, so the key goes to the editor.
pub(crate) fn complete(model: &mut Model) -> bool {
    let Some((text, cursor)) = command_text(model) else {
        return false;
    };
    let held = model.editors.completion_mut().take_held(&text, cursor);
    let Some((found, index)) =
        held.or_else(|| matches(model, &text, cursor).map(|found| (found, 0)))
    else {
        return false;
    };
    replace(model, &found, index, &text, cursor);
    true
}

/// Puts match `index` of `found` in place of its word in `text`, with the cursor at the byte
/// `cursor`, and records the undo steps of the edit. A match that starts with the word, with the
/// cursor at its end, inserts the rest. Another match deletes the word and inserts the match.
/// Each delete and each insert that changes the text is one step. It does nothing if the word of
/// `found` is not at its bytes in `text`.
pub(crate) fn replace(model: &mut Model, found: &Matches, index: usize, text: &str, cursor: usize) {
    let Some(replacement) = found.replacement(index) else {
        return;
    };
    if !fits(found, text) {
        return;
    }
    let area = model.pose().textarea();
    area.cancel_selection();
    let column = |byte: usize| text[..byte].chars().count();
    let steps = match replacement.strip_prefix(found.word.as_str()) {
        Some(rest) if cursor == found.range().end => {
            area.insert_str(rest);
            usize::from(!rest.is_empty())
        }
        _ => {
            area.move_cursor(CursorMove::Jump(0, to_u16(column(found.range().start))));
            area.start_selection();
            area.move_cursor(CursorMove::Jump(0, to_u16(column(found.range().end))));
            area.insert_str(&replacement);
            usize::from(!found.range().is_empty()) + usize::from(!replacement.is_empty())
        }
    };
    model.editors.completion_mut().completed(steps);
}

/// The most rows that the completion menu shows.
pub const MENU_ROWS: usize = 8;

/// The text of the one row of a completion menu or a history search with no match.
pub const NO_MATCH: &str = "no match";

/// Where the completion menu or the history search can sit next to the editor with the input focus.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Anchor {
    /// The column of the left edge of the menu. The history search does not use it.
    pub x: u16,
    /// The row under the bottom row of the frame of a modal above the editor: the rule above the
    /// editor, or else the first row of the editor.
    pub above: u16,
    /// The top row of the frame of a modal below the editor: the row under the editor, or under
    /// the rule under it if a rule is there.
    pub below: u16,
}

/// The completion menu: at most `MENU_ROWS` matches of the word under the cursor, with a selection.
#[derive(Clone, Debug)]
pub struct Menu {
    matches: Matches,
    title: String,
    selected: usize,
    anchor: Anchor,
}

impl Menu {
    /// The menu of `matches` with the title `title` and the first row selected.
    #[must_use]
    pub fn new(mut matches: Matches, title: &str, anchor: Anchor) -> Self {
        matches.found.truncate(MENU_ROWS);
        Self {
            matches,
            title: title.to_owned(),
            selected: 0,
            anchor,
        }
    }

    /// The title, on the top row of the frame.
    #[must_use]
    pub fn title(&self) -> &str {
        &self.title
    }

    /// The matches in the rows, best first.
    pub fn rows(&self) -> impl ExactSizeIterator<Item = &str> {
        self.matches.found.iter().map(|found| found.text.as_str())
    }

    /// The place of the selected row, or `None` with no match.
    #[must_use]
    pub const fn selected(&self) -> Option<usize> {
        if self.matches.found.is_empty() {
            None
        } else {
            Some(self.selected)
        }
    }

    /// The matches and the word that they replace.
    #[must_use]
    pub const fn matches(&self) -> &Matches {
        &self.matches
    }

    /// Where the menu can sit next to its editor.
    #[must_use]
    pub const fn anchor(&self) -> Anchor {
        self.anchor
    }

    /// Puts the menu next to the editor at `anchor`.
    pub(crate) const fn set_anchor(&mut self, anchor: Anchor) {
        self.anchor = anchor;
    }

    /// The columns and the rows of the content: the longest of the rows and the title, or of
    /// `no match` and the title with no rows, and the count of the rows.
    #[must_use]
    pub fn size(&self) -> (usize, usize) {
        use unicode_width::UnicodeWidthStr;
        let widest = self
            .rows()
            .map(UnicodeWidthStr::width)
            .chain(self.matches.found.is_empty().then(|| NO_MATCH.width()))
            .chain([self.title.width()])
            .max()
            .unwrap_or(0);
        (widest, self.matches.found.len().max(1))
    }

    /// Moves the selection by `step`. A line move past an end goes to the other end. A page move
    /// stops at the end.
    pub(crate) fn move_selection(&mut self, step: ModalMove, rows: usize) {
        let count = self.matches.found.len();
        if count == 0 {
            return;
        }
        let last = count - 1;
        let page = i64::try_from(rows.saturating_sub(1).max(1)).unwrap_or(1);
        let at = i64::try_from(self.selected).unwrap_or(0);
        let count = i64::try_from(count).unwrap_or(1);
        self.selected = match step {
            ModalMove::Lines(lines) => {
                usize::try_from((at + i64::from(lines)).rem_euclid(count)).unwrap_or(0)
            }
            ModalMove::Pages(pages) => {
                usize::try_from((at + i64::from(pages) * page).clamp(0, count - 1)).unwrap_or(0)
            }
            ModalMove::Top => 0,
            ModalMove::Bottom => last,
        };
    }
}

/// The title of the menu of the word under the byte `cursor` of `text`: `command` for commands, the
/// word of the argument kind for values, and `name` for players.
fn menu_title(text: &str, cursor: usize) -> &'static str {
    let Some(word) = command::word(text, cursor) else {
        return "name";
    };
    if word.kind == WordKind::Name {
        return "command";
    }
    command_entries()
        .find(|id| id.entry().name == word.name)
        .and_then(|id| id.entry().arg)
        .map_or("value", |arg| arg.kind.word())
}

/// The menu of the word under the cursor of the editor with the input focus, next to the
/// editor at `anchor`. `None` if [`matches`] gives none.
pub(crate) fn open_menu(model: &mut Model, anchor: Anchor) -> Option<Menu> {
    let (text, cursor) = command_text(model)?;
    let found = matches(model, &text, cursor)?;
    Some(Menu::new(found, menu_title(&text, cursor), anchor))
}

/// `value` as a `u16`, or the largest `u16`.
fn to_u16(value: usize) -> u16 {
    u16::try_from(value).unwrap_or(u16::MAX)
}

/// The argument hint of the editor with the input focus: the byte after the name, and the text
/// of the argument and the description of the named entry. `None` unless the text is one line
/// with a whole name of an entry that runs as a command, no argument, and the cursor at the end.
#[must_use]
pub fn hint(text: &str, cursor: usize) -> Option<(usize, String)> {
    if cursor != text.len() {
        return None;
    }
    let word = command::word(text, cursor)?;
    if word.kind == WordKind::Arg && !word.text.is_empty() {
        return None;
    }
    let id = command_entries().find(|id| id.entry().name == word.name)?;
    let entry = id.entry();
    Some((
        1 + word.name.len(),
        format!("{}  {}", crate::entry_view::arg_text(id), entry.description),
    ))
}
