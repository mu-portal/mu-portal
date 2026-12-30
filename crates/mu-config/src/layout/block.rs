//! The catalog of the blocks of a layout.

use std::fmt;

use super::step::Dir;
use crate::names::by_name;
use crate::stream::MAIN;

/// One part of the screen.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum BlockKind {
    /// The row of world tabs.
    Tabs,
    /// Lines of text.
    Output,
    /// Typed text.
    Editor,
    /// One row of segments about the current world.
    Statusline,
}

/// How a block gets its size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SizeRule {
    /// Always one row. A line gives it no size.
    OneRow,
    /// The rows of its text, up to a `max`. In a split of columns, a line can also give it a width.
    Editor,
    /// A percent, a count of cells, or a share of the rest.
    Free,
}

impl SizeRule {
    /// Whether a block with this rule takes the size of a part in a split in the direction `dir`.
    /// The text of an editor sets its rows, so an editor takes only a width.
    #[must_use]
    pub const fn takes_part(self, dir: Dir) -> bool {
        match self {
            Self::OneRow => false,
            Self::Editor => matches!(dir, Dir::Columns),
            Self::Free => true,
        }
    }
}

/// One row of the catalog.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BlockRow {
    /// The block.
    pub kind: BlockKind,
    /// The word of the block in a sentence.
    pub word: &'static str,
    /// The name of a block whose line has no `as`.
    pub default_name: &'static str,
    /// The fewest times a layout holds the block.
    pub min: usize,
    /// The most times a layout holds the block.
    pub max: usize,
    /// How the block gets its size.
    pub size: SizeRule,
    /// Whether the block shares a pane with other blocks as a stack, and shows a title row.
    pub stacks: bool,
}

/// Every block, in the order of the catalog.
pub const BLOCKS: &[BlockRow] = &[
    BlockRow {
        kind: BlockKind::Tabs,
        word: "tabs",
        default_name: "tabs",
        min: 0,
        max: 1,
        size: SizeRule::OneRow,
        stacks: false,
    },
    BlockRow {
        kind: BlockKind::Output,
        word: "output",
        default_name: MAIN,
        min: 1,
        max: 8,
        size: SizeRule::Free,
        stacks: true,
    },
    BlockRow {
        kind: BlockKind::Editor,
        word: "editor",
        default_name: "editor",
        min: 1,
        max: 4,
        size: SizeRule::Editor,
        stacks: false,
    },
    BlockRow {
        kind: BlockKind::Statusline,
        word: "statusline",
        default_name: "statusline",
        min: 0,
        max: 1,
        size: SizeRule::OneRow,
        stacks: false,
    },
];

impl BlockKind {
    /// The row of the block in [`BLOCKS`].
    #[must_use]
    pub fn row(self) -> &'static BlockRow {
        let index = match self {
            Self::Tabs => 0,
            Self::Output => 1,
            Self::Editor => 2,
            Self::Statusline => 3,
        };
        &BLOCKS[index]
    }

    /// The word of the kind in a sentence.
    #[must_use]
    pub fn word(self) -> &'static str {
        self.row().word
    }

    /// The name of a block of this kind whose line has no `as`.
    #[must_use]
    pub fn default_name(self) -> &'static str {
        self.row().default_name
    }

    /// The kind with the word `word`.
    #[must_use]
    pub fn from_word(word: &str) -> Option<Self> {
        by_name(BLOCKS, |row| row.word, word).map(|row| row.kind)
    }
}

impl fmt::Display for BlockKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.word())
    }
}
