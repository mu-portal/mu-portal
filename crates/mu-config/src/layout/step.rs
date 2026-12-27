//! One line of a plan: the block, its name, its place and its size.

use std::fmt;

use super::block::BlockKind;
use crate::stream::{NOTICES, PLAYER_NAMES, SENT};

/// Whether `byte` can be in a name after its first letter: a to z, 0 to 9, `-` or `_`.
pub(crate) fn is_name_byte(byte: u8) -> bool {
    matches!(byte, b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_')
}

/// The bytes that [`is_name_byte`] takes, as the text of an error.
macro_rules! name_chars {
    () => {
        "a to z, 0 to 9, - and _"
    };
}
pub(crate) use name_chars;

/// The number of [`NAME_MAX`], which an error text also holds.
macro_rules! name_max {
    () => {
        64
    };
}

/// The longest name of a block, in characters.
pub const NAME_MAX: usize = name_max!();

/// The words of a sentence. No name is one of them.
pub const WORDS: &[&str] = &[
    "as", "above", "below", "left", "right", "of", "at", "top", "bottom", "with", "and", "max",
];

/// The name of a block: 1 to [`NAME_MAX`] characters from `a` to `z`, `0` to `9`, `-` and `_`. It
/// starts with a letter, and is no word of [`WORDS`]. It is always lower case. The name of the
/// internal stream of mu is the one exception.
#[derive(Clone, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct BlockName(String);

impl BlockName {
    /// Checks `name`, after it turns each upper-case letter to lower case.
    ///
    /// # Errors
    ///
    /// The reason that `name` is no name.
    pub fn new(name: &str) -> Result<Self, &'static str> {
        let name = name.to_ascii_lowercase();
        let mut bytes = name.bytes();
        if !bytes.next().is_some_and(|first| first.is_ascii_lowercase()) {
            return Err("a name starts with a letter from a to z");
        }
        if !bytes.all(is_name_byte) {
            return Err(concat!("a name holds only ", name_chars!()));
        }
        if name.len() > NAME_MAX {
            return Err(concat!("a name has at most ", name_max!(), " characters"));
        }
        if WORDS.contains(&name.as_str()) {
            return Err("a name is not a word of the sentences");
        }
        Ok(Self(name))
    }

    /// The name of a block of `kind` whose line has no `as`.
    #[must_use]
    pub fn of(kind: BlockKind) -> Self {
        Self(kind.default_name().to_owned())
    }

    /// The name [`NOTICES`].
    pub(crate) fn notices() -> Self {
        Self(NOTICES.to_owned())
    }

    /// The name [`SENT`].
    pub(crate) fn sent() -> Self {
        Self(SENT.to_owned())
    }

    /// The name [`PLAYER_NAMES`], which only a stream name holds.
    pub(crate) fn player_names() -> Self {
        Self(PLAYER_NAMES.to_owned())
    }

    /// The name.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for BlockName {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for BlockName {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// The side of an anchor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    /// Above the anchor.
    Above,
    /// Below the anchor.
    Below,
    /// Left of the anchor.
    Left,
    /// Right of the anchor.
    Right,
}

impl Side {
    /// Every side.
    pub const ALL: [Self; 4] = [Self::Above, Self::Below, Self::Left, Self::Right];

    /// The words of the side in a sentence.
    #[must_use]
    pub const fn words(self) -> &'static str {
        match self {
            Self::Above => "above",
            Self::Below => "below",
            Self::Left => "left of",
            Self::Right => "right of",
        }
    }

    /// The direction of a split on this side.
    #[must_use]
    pub const fn dir(self) -> Dir {
        match self {
            Self::Above | Self::Below => Dir::Rows,
            Self::Left | Self::Right => Dir::Columns,
        }
    }

    /// Whether the new block comes before the anchor in the split.
    #[must_use]
    pub const fn before(self) -> bool {
        matches!(self, Self::Above | Self::Left)
    }
}

/// An edge of the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Edge {
    /// The top edge.
    Top,
    /// The bottom edge.
    Bottom,
    /// The left edge.
    Left,
    /// The right edge.
    Right,
}

impl Edge {
    /// Every edge.
    pub const ALL: [Self; 4] = [Self::Top, Self::Bottom, Self::Left, Self::Right];

    /// The word of the edge in a sentence.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Left => "left",
            Self::Right => "right",
        }
    }

    /// The side of the old screen that the new block takes.
    #[must_use]
    pub const fn side(self) -> Side {
        match self {
            Self::Top => Side::Above,
            Self::Bottom => Side::Below,
            Self::Left => Side::Left,
            Self::Right => Side::Right,
        }
    }
}

/// The direction of a split.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dir {
    /// The parts are one above the other.
    Rows,
    /// The parts are side by side.
    Columns,
}

/// Where a line puts its block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Place {
    /// The first line: the whole screen.
    First,
    /// On one side of one or more anchors.
    Beside {
        /// The side.
        side: Side,
        /// The anchors, one or more.
        anchors: Vec<BlockName>,
    },
    /// Along a whole edge of the screen.
    At(Edge),
    /// In the pane of an anchor, as a stack.
    With(BlockName),
}

impl Place {
    /// The direction of the split that a block here adds a part to. The first line and a stack
    /// add none.
    #[must_use]
    pub const fn dir(&self) -> Option<Dir> {
        match self {
            Self::Beside { side, .. } => Some(side.dir()),
            Self::At(edge) => Some(edge.side().dir()),
            Self::First | Self::With(_) => None,
        }
    }
}

/// The size of one part of a split.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PartSize {
    /// A percent of the split, from [`PERCENT_MIN`] to [`PERCENT_MAX`].
    Percent(u8),
    /// A count of cells, from 1.
    Cells(u16),
}

impl fmt::Display for PartSize {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Percent(percent) => write!(f, "{percent}%"),
            Self::Cells(cells) => write!(f, "{cells}"),
        }
    }
}

/// One size that a change sets on a line. A line holds at most one of each variant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Size {
    /// The size of the part of the block.
    Part(PartSize),
    /// The most rows of an editor, from 1 to [`EDITOR_MAX`].
    Max(u16),
}

/// The smallest percent of a size.
pub const PERCENT_MIN: u8 = 10;
/// The largest percent of a size.
pub const PERCENT_MAX: u8 = 90;
/// The largest `max` of an editor.
pub const EDITOR_MAX: u16 = 100;
/// The `max` of an editor whose line gives none.
pub const EDITOR_MAX_DEFAULT: u16 = 8;

impl fmt::Display for Size {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Part(size) => size.fmt(f),
            Self::Max(rows) => write!(f, "max {rows}"),
        }
    }
}

/// One line of a plan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Step {
    /// The block.
    pub kind: BlockKind,
    /// The name of the block: the default name of its kind, or the word after `as`.
    pub name: BlockName,
    /// Where the block goes.
    pub place: Place,
    /// The size of the part that the line makes.
    pub size: Option<PartSize>,
    /// The `max` of an editor.
    pub max: Option<u16>,
}

impl Step {
    /// The step of a block of `kind` with the name `block` and no size.
    #[must_use]
    pub fn new(kind: BlockKind, block: BlockName, place: Place) -> Self {
        Self {
            kind,
            name: block,
            place,
            size: None,
            max: None,
        }
    }

    /// Whether the line can give its block the size of a part.
    #[must_use]
    pub fn takes_size(&self) -> bool {
        self.place
            .dir()
            .is_some_and(|dir| self.kind.row().size.takes_part(dir))
    }
}

impl fmt::Display for Step {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.kind.name())?;
        if self.name.as_str() != self.kind.default_name() {
            write!(f, " as {}", self.name)?;
        }
        match &self.place {
            Place::First => {}
            Place::Beside { side, anchors } => {
                write!(f, " {}", side.words())?;
                for (index, anchor) in anchors.iter().enumerate() {
                    let join = if index == 0 { " " } else { " and " };
                    write!(f, "{join}{anchor}")?;
                }
            }
            Place::At(edge) => write!(f, " at {}", edge.word())?,
            Place::With(anchor) => write!(f, " with {anchor}")?,
        }
        if let Some(size) = self.size {
            write!(f, ", {size}")?;
        }
        if let Some(rows) = self.max {
            write!(f, ", {}", Size::Max(rows))?;
        }
        Ok(())
    }
}
