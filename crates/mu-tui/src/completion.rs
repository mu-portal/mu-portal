//! Completion of a command and of the name of a player: the matches of the word under the cursor,
//! and the edit that puts a match in place of the word.

use std::collections::HashSet;
use std::ops::Range;
use std::time::Duration;

use mu_config::{NameList, is_name_space};
use ratatui_textarea::CursorMove;

use crate::command::{self, WordKind};
use crate::entry_view::rank_words;
use crate::modal::ModalMove;
use crate::model::Model;
use crate::registry::{EntryId, candidates};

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
        let text = matches.texts.get(self.shown)?;
        let ghost = text
            .strip_prefix(matches.word.as_str())
            .map_or_else(|| format!(" \u{2192} {text}"), str::to_owned);
        (!ghost.is_empty()).then_some(ghost)
    }

    /// The held matches, if they are of `text` with its cursor at the end of the word.
    fn held(&self, text: &str, cursor: usize) -> Option<&Matches> {
        self.matches
            .as_ref()
            .filter(|found| found.fits(text) && cursor == found.range.end)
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
            && !matches.texts.is_empty()
        {
            self.shown = (self.shown + 1) % matches.texts.len();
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

/// What the word under the cursor is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum MatchKind {
    /// The name or the argument of a command.
    Command(WordKind),
    /// The name of a player in a list of names. With `splits`, only spaces split the list, so a
    /// comma goes after a name with a space.
    Player { splits: bool },
}

/// The ranked matches of the word under the cursor of a command or of a list of names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matches {
    kind: MatchKind,
    /// The bytes of the word in the text.
    range: Range<usize>,
    /// The text of the word.
    word: String,
    /// Whether text follows the word.
    followed: bool,
    /// The matches, best first.
    texts: Vec<String>,
}

impl Matches {
    /// The matches, best first.
    #[must_use]
    pub fn texts(&self) -> &[String] {
        &self.texts
    }

    /// Whether the word of these matches is still at its bytes in `text`.
    fn fits(&self, text: &str) -> bool {
        text.get(self.range.clone()) == Some(self.word.as_str())
    }

    /// The text that replaces the word with match `index`. A name whose entry takes an argument,
    /// with no text after the word, gets one space after it. The name of a player with a space
    /// gets a comma after it in a list that only spaces split.
    #[must_use]
    pub fn replacement(&self, index: usize) -> Option<String> {
        let text = self.texts.get(index)?;
        let end = match self.kind {
            MatchKind::Command(WordKind::Name)
                if !self.followed
                    && EntryId::named(text).is_some_and(|id| id.entry().arg.is_some()) =>
            {
                " "
            }
            MatchKind::Player { splits: true } if text.contains(' ') => ",",
            _ => "",
        };
        Some(format!("{text}{end}"))
    }
}

/// The entries that run as a command, in the order of the registry: no editing entry and no
/// modal entry.
pub fn command_entries() -> impl Iterator<Item = EntryId> {
    EntryId::all().filter(|id| {
        let entry = id.entry();
        !entry.edits && entry.runs_in(mu_config::KeyContext::Panes)
    })
}

/// The matches of the word under the byte `cursor` of `text`. A name matches the entries that run
/// as a command. An argument matches the values of the argument of the named entry. An empty
/// argument matches each value, in the order of the values. A text that is no command gives the
/// matches of `players`. `None` if the name of the command is empty, or if `players` gives none.
#[must_use]
pub fn matches(model: &Model, text: &str, cursor: usize) -> Option<Matches> {
    let Some(word) = command::word(text, cursor) else {
        return players(model, text, cursor);
    };
    if word.name.is_empty() {
        return None;
    }
    let values: Vec<String> = match word.kind {
        WordKind::Name => command_entries()
            .map(|id| id.entry().name.to_owned())
            .collect(),
        WordKind::Arg => command_entries()
            .find(|id| id.entry().name == word.name)
            .and_then(|id| id.entry().arg)
            .map_or_else(Vec::new, |arg| candidates(model, arg.kind)),
    };
    let texts = if word.text.is_empty() {
        values
    } else {
        let refs: Vec<&str> = values.iter().map(String::as_str).collect();
        rank_words(word.text, &refs)
            .into_iter()
            .map(|(place, _)| values[place].clone())
            .collect()
    };
    Some(Matches {
        kind: MatchKind::Command(word.kind),
        followed: word.range.end < text.len(),
        range: word.range,
        word: word.text.to_owned(),
        texts,
    })
}

/// The players of the world in focus for the word before the byte `cursor` of `text`, or `None` if
/// the cursor is in no list of names, or the list holds a double quote. The word starts after the
/// last comma before the cursor, or after the last space in a list with no comma. A match starts
/// with the word in any case, and the list does not hold it yet. In a list that only spaces split,
/// a name with a space is no match after another name, or before two or more names. The rest of the
/// word after the cursor counts as a name.
fn players(model: &Model, text: &str, cursor: usize) -> Option<Matches> {
    let focused = model.session.focused()?;
    let list = NameList::parse(text, focused.name_commands())?;
    let range = list.range();
    if text.contains('\n') || list.has_quote() || !(range.start..=range.end).contains(&cursor) {
        return None;
    }
    let is_space = |c: char| u8::try_from(c).is_ok_and(is_name_space);
    let splits = !list.has_comma();
    let before = &text[range.start..cursor];
    let start = if splits {
        before.rfind(is_space)
    } else {
        before.rfind(',')
    }
    .map_or(0, |at| at + 1);
    let word = before[start..].trim_start_matches(is_space);
    let start = cursor - word.len();
    let mut held = HashSet::new();
    let (mut earlier, mut later) = (0, 0);
    for part in list.parts() {
        if part.end < start {
            earlier += 1;
        } else if part.end > cursor {
            later += 1;
        }
        if part.end < start || part.start >= cursor {
            held.insert(text[part].to_lowercase());
        }
    }
    let joins = splits && (earlier > 0 || later > 1);
    let texts = focused
        .names()
        .starting_with(word)
        .filter(|(name, key)| !(held.contains(*key) || joins && name.contains(' ')))
        .map(|(name, _)| name.to_owned())
        .collect();
    Some(Matches {
        kind: MatchKind::Player { splits },
        followed: cursor < text.len(),
        range: start..cursor,
        word: word.to_owned(),
        texts,
    })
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
    matches_at_end(model, GHOST_WORD).is_some_and(|found| !found.texts.is_empty())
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
    if !found.fits(text) {
        return;
    }
    let area = model.pose().textarea();
    area.cancel_selection();
    let column = |byte: usize| text[..byte].chars().count();
    let steps = match replacement.strip_prefix(found.word.as_str()) {
        Some(rest) if cursor == found.range.end => {
            area.insert_str(rest);
            usize::from(!rest.is_empty())
        }
        _ => {
            area.move_cursor(CursorMove::Jump(0, to_u16(column(found.range.start))));
            area.start_selection();
            area.move_cursor(CursorMove::Jump(0, to_u16(column(found.range.end))));
            area.insert_str(&replacement);
            usize::from(!found.range.is_empty()) + usize::from(!replacement.is_empty())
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
        matches.texts.truncate(MENU_ROWS);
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
    #[must_use]
    pub fn rows(&self) -> &[String] {
        &self.matches.texts
    }

    /// The place of the selected row, or `None` with no match.
    #[must_use]
    pub const fn selected(&self) -> Option<usize> {
        if self.matches.texts.is_empty() {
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
            .matches
            .texts
            .iter()
            .map(|text| text.width())
            .chain(self.matches.texts.is_empty().then(|| NO_MATCH.width()))
            .chain([self.title.width()])
            .max()
            .unwrap_or(0);
        (widest, self.matches.texts.len().max(1))
    }

    /// Moves the selection by `step`. A line move past an end goes to the other end. A page move
    /// stops at the end.
    pub(crate) fn move_selection(&mut self, step: ModalMove, rows: usize) {
        let count = self.matches.texts.len();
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

/// The title of the menu of `found`: `command` for commands, the word of the argument kind for
/// values, and `name` for players.
fn menu_title(found: &Matches, text: &str, cursor: usize) -> String {
    match found.kind {
        MatchKind::Command(WordKind::Name) => return "command".to_owned(),
        MatchKind::Command(WordKind::Arg) => {}
        MatchKind::Player { .. } => return "name".to_owned(),
    }
    command::word(text, cursor)
        .and_then(|word| command_entries().find(|id| id.entry().name == word.name))
        .and_then(|id| id.entry().arg)
        .map_or_else(|| "value".to_owned(), |arg| arg.kind.word().to_owned())
}

/// The menu of the word under the cursor of the editor with the input focus, next to the
/// editor at `anchor`. `None` if [`matches`] gives none.
pub(crate) fn open_menu(model: &mut Model, anchor: Anchor) -> Option<Menu> {
    let (text, cursor) = command_text(model)?;
    let found = matches(model, &text, cursor)?;
    let title = menu_title(&found, &text, cursor);
    Some(Menu::new(found, &title, anchor))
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
