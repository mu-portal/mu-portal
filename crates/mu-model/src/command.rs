//! The parse of a client command: a text of one line that starts with `/` and not with `//`.

use std::ops::Range;

/// Where the cursor is in a command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorAt {
    /// In the name, or on the `/` before it.
    Name,
    /// In the argument, or in the spaces between the name and the argument.
    Arg,
    /// Past the end of the argument.
    Past,
}

/// A command, split into its name and its argument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Parse<'a> {
    /// The text between the `/` and the first space.
    pub name: &'a str,
    /// The text after the first run of spaces, with no space at either end, or `None` if that
    /// text is empty.
    pub arg: Option<&'a str>,
    /// Where the cursor is.
    pub cursor: CursorAt,
    /// The bytes of the name in the text, after the `/`.
    pub name_range: Range<usize>,
    /// The bytes of the argument in the text. If the argument is empty, the range is empty and
    /// starts after the spaces that follow the name.
    pub arg_range: Range<usize>,
}

/// The command in `text` with the cursor at the byte `cursor`, or `None` if `text` is no
/// command: it has a line break, does not start with `/`, or starts with `//`.
#[must_use]
pub fn parse(text: &str, cursor: usize) -> Option<Parse<'_>> {
    let body = text.strip_prefix('/')?;
    if body.starts_with('/') || text.contains('\n') {
        return None;
    }
    let (name, rest) = body.split_once(' ').unwrap_or((body, ""));
    let name_end = 1 + name.len();
    let arg_start = text.len() - rest.trim_start_matches(' ').len();
    let trimmed = rest.trim_matches(' ');
    let arg_end = arg_start + trimmed.len();
    let cursor = if cursor <= name_end {
        CursorAt::Name
    } else if cursor <= arg_end || trimmed.is_empty() && cursor <= arg_start {
        CursorAt::Arg
    } else {
        CursorAt::Past
    };
    Some(Parse {
        name,
        arg: (!trimmed.is_empty()).then_some(trimmed),
        cursor,
        name_range: 1..name_end,
        arg_range: arg_start..arg_end,
    })
}

/// The kind of the word under the cursor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WordKind {
    /// The name of the command.
    Name,
    /// The argument of the command.
    Arg,
}

/// The word under the cursor of a command: the text that a completion replaces.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Word<'a> {
    /// The name or the argument.
    pub kind: WordKind,
    /// The bytes of the word in the text.
    pub range: Range<usize>,
    /// The text of the word.
    pub text: &'a str,
    /// The name of the command.
    pub name: &'a str,
}

/// The word under the cursor at the byte `cursor` of `text`, or `None` if `text` is no command.
/// In the name, the word is the name. Else it is the argument: past its end too. With a name and
/// no space after it, the cursor is in the name.
#[must_use]
pub fn word(text: &str, cursor: usize) -> Option<Word<'_>> {
    let parse = parse(text, cursor)?;
    let (kind, range) = match parse.cursor {
        CursorAt::Name => (WordKind::Name, parse.name_range),
        CursorAt::Arg | CursorAt::Past => (WordKind::Arg, parse.arg_range),
    };
    Some(Word {
        kind,
        text: &text[range.clone()],
        range,
        name: parse.name,
    })
}
