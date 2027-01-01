//! The one walk of game text: the printable characters and the SGR sequences, with every other
//! escape sequence dropped. The client draws from it, and the rules match on it.

use std::borrow::Cow;

use vte::{Params, Parser, Perform};

use crate::ControlMap;

/// The char of the kitty image placeholder. Only the pane of the client draws it, for an image
/// line.
pub const PLACEHOLDER: char = '\u{10EEEE}';

/// The characters as the screen shows them: a space for a tab, and U+FFFD for each other control
/// character and for [`PLACEHOLDER`]. A hidden character stays, and the client leaves it out later.
pub const SCREEN: ControlMap = ControlMap {
    keep: &[('\t', ' ')],
    also: &[PLACEHOLDER],
};

/// What [`walk`] gives.
pub trait Sink {
    /// One character of the text, after the map of the walk.
    fn char(&mut self, c: char);

    /// One character that the map of the walk writes as U+FFFD, such as a control character. A
    /// U+FFFD of the text itself goes to [`Self::char`].
    fn control(&mut self) {
        self.char(char::REPLACEMENT_CHARACTER);
    }

    /// The parameter groups of one SGR sequence. A group holds the values that colons join.
    fn sgr(&mut self, groups: &[&[u16]]);
}

struct Walker<'a, S> {
    map: &'a ControlMap,
    sink: &'a mut S,
}

impl<S: Sink> Walker<'_, S> {
    fn give(&mut self, c: char) {
        match self.map.map(c) {
            char::REPLACEMENT_CHARACTER if c != char::REPLACEMENT_CHARACTER => self.sink.control(),
            out => self.sink.char(out),
        }
    }
}

impl<S: Sink> Perform for Walker<'_, S> {
    fn print(&mut self, c: char) {
        self.give(c);
    }

    fn execute(&mut self, byte: u8) {
        self.give(char::from(byte));
    }

    fn csi_dispatch(&mut self, params: &Params, intermediates: &[u8], ignore: bool, action: char) {
        if action == 'm' && intermediates.is_empty() && !ignore {
            let groups: Vec<&[u16]> = params.iter().collect();
            self.sink.sgr(&groups);
        }
    }
}

/// Walks `text` from a new parser in its ground state, and gives `sink` each character after
/// `map` and each SGR sequence.
pub fn walk(text: &str, map: &ControlMap, sink: &mut impl Sink) {
    let mut walker = Walker { map, sink };
    Parser::new().advance(&mut walker, text.as_bytes());
}

struct Plain(String);

impl Sink for Plain {
    fn char(&mut self, c: char) {
        self.0.push(c);
    }

    fn sgr(&mut self, _groups: &[&[u16]]) {}
}

/// The text of `line` with the characters of [`SCREEN`] and without its colors. A line that this
/// does not change comes back borrowed. The rules of a world and each search match on this text. It
/// keeps each hidden character, which the client leaves out of the screen.
#[must_use]
pub fn plain(line: &str) -> Cow<'_, str> {
    if SCREEN.keeps(line) {
        return Cow::Borrowed(line);
    }
    let mut sink = Plain(String::with_capacity(line.len()));
    walk(line, &SCREEN, &mut sink);
    Cow::Owned(sink.0)
}

/// Whether [`plain`] gives a character of `text` that is not white space. A control character
/// counts, because the screen shows a sign for it. A tab does not, because the screen shows a space
/// for it. A hidden character counts, so a caller that asks about the screen removes it first.
///
/// The journal holds no prompt of a game for which this gives false. So a change of this rule
/// needs a new format of the journal, whose move removes the prompts that the new rule drops.
#[must_use]
pub fn has_visible_text(text: &str) -> bool {
    !plain(text).trim().is_empty()
}
