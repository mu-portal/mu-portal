//! The matches of the word under the cursor: of a command, or of a list of player names.

use std::collections::HashSet;
use std::ops::Range;

use mu_config::{NameList, is_name_space};

use crate::command::{self, Word, WordKind};
use crate::commands::{SHARED_ENTRIES, SharedEntry};
use crate::convert::offset;
use crate::edge::{Arg, Match, Matches};
use crate::rank::rank_words;
use crate::state::State;

impl Matches {
    /// The text that replaces the word with match `index`.
    #[must_use]
    pub fn replacement(&self, index: usize) -> Option<String> {
        let found = self.found.get(index)?;
        Some(format!("{}{}", found.text, found.after))
    }

    /// The bytes of the word in the text.
    #[must_use]
    pub fn range(&self) -> Range<usize> {
        let place = |byte: u32| usize::try_from(byte).unwrap_or(usize::MAX);
        place(self.start)..place(self.end)
    }
}

/// The matches `found` of the word `word` at the bytes `range`.
fn matches_of(range: &Range<usize>, word: &str, found: Vec<Match>) -> Matches {
    Matches {
        start: offset(range.start),
        end: offset(range.end),
        word: word.to_owned(),
        found,
    }
}

impl State {
    /// The matches of the word under the byte `cursor` of `text`. A name matches the entries that
    /// run as a command. An argument matches the values of the argument of the named entry. An
    /// empty argument matches each value, in the order of the values. A text that is no command
    /// gives the matches of the players. None if the name of the command is empty, if the cursor
    /// is in no list of names, or if no character starts at the cursor.
    pub(crate) fn matches(&self, text: &str, cursor: usize) -> Option<Matches> {
        if !text.is_char_boundary(cursor) {
            return None;
        }
        match command::word(text, cursor) {
            None => self.players(text, cursor),
            Some(word) if word.name.is_empty() => None,
            Some(word) => Some(self.command_matches(text, &word)),
        }
    }

    fn command_matches(&self, text: &str, word: &Word<'_>) -> Matches {
        let entries = self.command_entries();
        let values: Vec<String> = match word.kind {
            WordKind::Name => entries.iter().map(|(name, _)| (*name).to_owned()).collect(),
            WordKind::Arg => entries
                .iter()
                .find(|(name, _)| *name == word.name)
                .and_then(|(_, arg)| *arg)
                .map_or_else(Vec::new, |arg| self.candidates(arg.kind)),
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
        // A name whose entry takes an argument gets a space after it, unless text follows.
        let spaced = word.kind == WordKind::Name && word.range.end == text.len();
        let found = texts
            .into_iter()
            .map(|text| {
                let takes = entries
                    .iter()
                    .any(|(name, arg)| *name == text && arg.is_some());
                let after = if spaced && takes { " " } else { "" };
                Match {
                    text,
                    after: after.to_owned(),
                }
            })
            .collect();
        matches_of(&word.range, word.text, found)
    }

    /// The name and the argument of each entry that runs as a command. The entries of the client
    /// come in their order, and a shared entry that the client names stands at that place. The
    /// other shared entries come after them.
    fn command_entries(&self) -> Vec<(&str, Option<Arg>)> {
        let own = self
            .entries
            .iter()
            .filter(|entry| entry.no_command.is_none())
            .map(|entry| {
                let shared = SharedEntry::named(&entry.name);
                (
                    entry.name.as_str(),
                    shared.map_or(entry.arg, |shared| shared.arg),
                )
            });
        let named = |name: &str| self.entries.iter().any(|entry| entry.name == name);
        let shared = SHARED_ENTRIES
            .iter()
            .filter(|entry| !named(entry.name))
            .map(|entry| (entry.name, entry.arg));
        own.chain(shared).collect()
    }

    /// The players of the world in focus for the word before the byte `cursor` of `text`, or `None` if
    /// the cursor is in no list of names, or the list holds a double quote. The word starts after the
    /// last comma before the cursor, or after the last space in a list with no comma. A match starts
    /// with the word in any case, and the list does not hold it yet. In a list that only spaces split,
    /// a name with a space is no match after another name, or before two or more names. The rest of the
    /// word after the cursor counts as a name.
    fn players(&self, text: &str, cursor: usize) -> Option<Matches> {
        let focused = self.session.focused()?;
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
        let found = focused
            .names()
            .starting_with(word)
            .filter(|(name, key)| !(held.contains(*key) || joins && name.contains(' ')))
            .map(|(name, _)| Match {
                text: name.to_owned(),
                // Only spaces split this list, so a comma ends a name with a space.
                after: if splits && name.contains(' ') {
                    ","
                } else {
                    ""
                }
                .to_owned(),
            })
            .collect();
        Some(matches_of(&(start..cursor), word, found))
    }
}
