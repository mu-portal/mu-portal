//! The names of the streams of a line, and the lists of them that an event carries.

use std::fmt;

use crate::layout::{BlockName, NAME_MAX, WORDS, is_name_byte, name_chars};

/// The stream of each line that no rule sends elsewhere. It is also the name of an `output` whose
/// line has no `as`.
pub const MAIN: &str = "main";

/// The stream of the notices of the client.
pub const NOTICES: &str = "notices";

/// The stream of the echo of each line that the player sends.
pub const SENT: &str = "sent";

/// The stream of the reply of a list of players that mu asked for.
pub const PLAYER_NAMES: &str = "__player_names";

/// The start of the name of each internal stream. Only mu writes such a stream.
const INTERNAL_PREFIX: &str = "__";

/// The most names of one list of streams.
pub const STREAMS_MAX: usize = 8;

/// The name of a stream. It follows the rule of a block name, so it is always lower case. An
/// internal stream is the one exception: its name starts with `__`.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct StreamName(BlockName);

impl StreamName {
    /// Checks `name`, after it turns each upper-case letter to lower case.
    ///
    /// # Errors
    ///
    /// The reason that `name` is no stream name.
    pub fn new(name: &str) -> Result<Self, &'static str> {
        BlockName::new(name).map(Self)
    }

    /// The stream [`MAIN`].
    #[must_use]
    pub fn main() -> Self {
        Self(BlockName::of(crate::layout::BlockKind::Output))
    }

    /// The stream [`NOTICES`].
    #[must_use]
    pub fn notices() -> Self {
        Self(BlockName::notices())
    }

    /// The stream [`SENT`].
    #[must_use]
    pub fn sent() -> Self {
        Self(BlockName::sent())
    }

    /// The stream [`PLAYER_NAMES`].
    #[must_use]
    pub fn player_names() -> Self {
        Self(BlockName::player_names())
    }

    /// A name as the wire or the journal holds it: a name of [`StreamName::new`], or the name of
    /// an internal stream of mu.
    ///
    /// # Errors
    ///
    /// The reason that `name` is no stream name.
    pub fn stored(name: &str) -> Result<Self, &'static str> {
        if name == PLAYER_NAMES {
            return Ok(Self::player_names());
        }
        Self::new(name)
    }

    /// Whether only mu writes the stream.
    #[must_use]
    pub fn is_internal(&self) -> bool {
        self.as_str().starts_with(INTERNAL_PREFIX)
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        self.0.as_str()
    }
}

impl From<BlockName> for StreamName {
    fn from(block: BlockName) -> Self {
        Self(block)
    }
}

impl AsRef<str> for StreamName {
    fn as_ref(&self) -> &str {
        self.as_str()
    }
}

impl fmt::Display for StreamName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// The streams of one line: 1 to [`STREAMS_MAX`] names, no name twice, in the order given.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Streams(Vec<StreamName>);

impl Streams {
    /// The list of `names`, with each name after its first time dropped.
    ///
    /// # Errors
    ///
    /// The reason when the list holds no name, or more than [`STREAMS_MAX`] names.
    pub fn new(names: impl IntoIterator<Item = StreamName>) -> Result<Self, String> {
        let mut kept: Vec<StreamName> = Vec::new();
        for name in names {
            if !kept.contains(&name) {
                kept.push(name);
            }
        }
        if kept.is_empty() {
            return Err("a list of streams holds at least 1 name".to_owned());
        }
        if kept.len() > STREAMS_MAX {
            return Err(format!(
                "a list of streams holds at most {STREAMS_MAX} names"
            ));
        }
        Ok(Self(kept))
    }

    /// The list of the one stream [`MAIN`].
    #[must_use]
    pub fn main() -> Self {
        Self(vec![StreamName::main()])
    }

    /// The list of the one stream [`SENT`].
    #[must_use]
    pub fn sent() -> Self {
        Self(vec![StreamName::sent()])
    }

    /// The list of the one stream [`PLAYER_NAMES`].
    #[must_use]
    pub fn player_names() -> Self {
        Self(vec![StreamName::player_names()])
    }

    /// The streams of an event as the wire gives them. A list that is empty, too long, or holds a
    /// bad name gives [`Streams::main`].
    #[must_use]
    pub fn from_wire<S: AsRef<str>>(names: &[S]) -> Self {
        names
            .iter()
            .map(|name| StreamName::stored(name.as_ref()))
            .collect::<Result<Vec<_>, _>>()
            .ok()
            .and_then(|names| Self::new(names).ok())
            .unwrap_or_else(Self::main)
    }

    /// The names, in order.
    #[must_use]
    pub fn names(&self) -> &[StreamName] {
        &self.0
    }

    /// The names as text, in order, as the wire carries them.
    #[must_use]
    pub fn to_wire(&self) -> Vec<String> {
        self.0.iter().map(|name| name.as_str().to_owned()).collect()
    }
}

impl fmt::Display for Streams {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, name) in self.0.iter().enumerate() {
            if index > 0 {
                f.write_str(",")?;
            }
            f.write_str(name.as_str())?;
        }
        Ok(())
    }
}

/// The number up to which the person read an event with the streams `names`: the highest
/// position of one of them, or 0 for none. `position` gives the position of a stream.
#[must_use]
pub fn read_up_to(names: &[StreamName], position: impl Fn(&StreamName) -> Option<u64>) -> u64 {
    names.iter().filter_map(position).max().unwrap_or(0)
}

/// The most patterns of one list.
pub const PATTERNS_MAX: usize = 32;

/// The parts of a list that a player types: the texts between spaces and commas.
#[must_use]
pub fn split_list(text: &str) -> Vec<&str> {
    text.split(|c: char| c == ',' || c.is_whitespace())
        .filter(|part| !part.is_empty())
        .collect()
}

/// One pattern of a list: a glob with `*` and `?`.
#[derive(Clone, Debug)]
pub struct Pattern {
    text: String,
    glob: wildmatch::WildMatch,
}

impl PartialEq for Pattern {
    fn eq(&self, other: &Self) -> bool {
        self.text == other.text
    }
}

impl Eq for Pattern {}

impl Pattern {
    /// Reads a pattern, after it turns each upper-case letter to lower case.
    ///
    /// # Errors
    ///
    /// The reason that `text` is no pattern.
    pub fn new(text: &str) -> Result<Self, &'static str> {
        if text.starts_with("re:") || text.starts_with('/') {
            return Err("a pattern that starts with `re:` or `/` is kept for a later syntax");
        }
        if text.starts_with('!') {
            return Err("`!` is no part of a pattern: put the pattern in `omit`");
        }
        let glob = text.to_ascii_lowercase();
        if glob.is_empty() {
            return Err("a pattern is not empty");
        }
        if !glob
            .bytes()
            .all(|byte| is_name_byte(byte) || byte == b'*' || byte == b'?')
        {
            return Err(concat!(
                "a pattern holds only *, ? and the characters of a name (",
                name_chars!(),
                ")"
            ));
        }
        if glob.len() > NAME_MAX {
            return Err("a pattern has at most 64 characters");
        }
        if glob.starts_with(|c: char| c.is_ascii_digit()) || WORDS.contains(&glob.as_str()) {
            return Err(
                "a pattern starts with no digit and is no word of the sentences, as a stream name",
            );
        }
        Ok(Self {
            glob: wildmatch::WildMatch::new(&glob),
            text: glob,
        })
    }

    /// The pattern as text.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    /// Whether the glob matches `name`. Only its exact name matches an internal stream.
    #[must_use]
    pub fn matches(&self, name: &StreamName) -> bool {
        if name.is_internal() {
            return self.text == name.as_str();
        }
        self.glob.matches(name.as_str())
    }
}

impl fmt::Display for Pattern {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

/// A list of at most [`PATTERNS_MAX`] patterns, which can be empty. It matches a name if one of
/// its patterns does.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Patterns(Vec<Pattern>);

impl Patterns {
    /// The list of the patterns `texts`, in order.
    ///
    /// # Errors
    ///
    /// The text that is wrong, which is empty for a list that is too long, and the reason.
    pub fn new<S: AsRef<str>>(texts: &[S]) -> Result<Self, (String, &'static str)> {
        if texts.len() > PATTERNS_MAX {
            return Err((String::new(), "a list holds at most 32 patterns"));
        }
        texts
            .iter()
            .map(|text| {
                let text = text.as_ref();
                Pattern::new(text).map_err(|reason| (text.to_owned(), reason))
            })
            .collect::<Result<_, _>>()
            .map(Self)
    }

    /// The list that a player types: patterns with spaces or commas between them. Nothing, or
    /// `-`, is the empty list.
    ///
    /// # Errors
    ///
    /// As [`Patterns::new`].
    pub fn read(text: &str) -> Result<Self, (String, &'static str)> {
        let texts = split_list(text);
        if texts == ["-"] {
            return Ok(Self::default());
        }
        Self::new(&texts)
    }

    /// The patterns, in order.
    #[must_use]
    pub fn as_slice(&self) -> &[Pattern] {
        &self.0
    }

    /// Whether the list holds no pattern.
    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }

    /// The patterns as text, in order.
    #[must_use]
    pub fn to_texts(&self) -> Vec<String> {
        self.0.iter().map(|pattern| pattern.text.clone()).collect()
    }

    /// Whether one pattern matches `name`.
    #[must_use]
    pub fn matches(&self, name: &StreamName) -> bool {
        self.0.iter().any(|pattern| pattern.matches(name))
    }
}

impl fmt::Display for Patterns {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (index, pattern) in self.0.iter().enumerate() {
            if index > 0 {
                f.write_str(", ")?;
            }
            write!(f, "{pattern}")?;
        }
        Ok(())
    }
}
