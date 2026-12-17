//! The types that the interface of the core carries. Each one holds only owned values, and no
//! type of the API or of the API client.

use mu_config::layout::{BlockId, BlockKind};
use mu_config::theme::Color;

/// Who a pane or a line belongs to.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Owner {
    /// One world, by its id.
    World(String),
    /// No world.
    Client,
    /// Every world: the pane of an output of all worlds.
    All,
}

impl Owner {
    /// The owner `World` of `world`, or `Client` for no world.
    #[must_use]
    pub fn of(world: Option<&str>) -> Self {
        world.map_or(Self::Client, |id| Self::World(id.to_owned()))
    }

    /// The owner of the pane of an output in the layout of `world`: `All` for an output of
    /// all worlds, and the owner of `world` for each other output. This is the one
    /// rule of the owner of an output pane.
    #[must_use]
    pub fn of_output(all_worlds: bool, world: Option<&str>) -> Self {
        if all_worlds {
            Self::All
        } else {
            Self::of(world)
        }
    }

    /// The world of the owner `World`, and none for each other owner.
    #[must_use]
    pub fn world(&self) -> Option<&str> {
        match self {
            Self::World(id) => Some(id),
            Self::Client | Self::All => None,
        }
    }
}

/// The name of an output pane or an editor: its owner and the id of its block.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PaneKey {
    /// The owner.
    pub owner: Owner,
    /// The id of the block.
    pub id: BlockId,
}

impl PaneKey {
    /// The key of the block `id` of `owner`.
    #[must_use]
    pub const fn new(owner: Owner, id: BlockId) -> Self {
        Self { owner, id }
    }

    /// The key of the output `main` of `world`, or of no world.
    #[must_use]
    pub fn main(world: Option<&str>) -> Self {
        Self::new(Owner::of(world), BlockId::of(BlockKind::Output))
    }
}

/// The id of an output pane. It names one pane while the core lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PaneId(u32);

impl PaneId {
    /// The id of the first pane.
    pub(crate) const FIRST: Self = Self(0);

    /// The id of the pane at `index` of the list of the panes.
    pub(crate) fn at(index: usize) -> Self {
        Self(u32::try_from(index).unwrap_or(u32::MAX))
    }

    /// The index of the pane in the list of the panes.
    pub(crate) fn index(self) -> usize {
        usize::try_from(self.0).unwrap_or(usize::MAX)
    }
}

/// The level of a notice of the client.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Level {
    /// A fact that the user can read or skip.
    Info,
    /// The client or the server refused what the user asked, or a result does not show.
    Warning,
    /// A call to the server failed, the server sent bad data, or the event stream ended.
    Error,
}

/// Who sent the line that an echo shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sender {
    /// The player.
    Player,
    /// The server, with an anti-idle line.
    System,
}

/// What a line is. A view adds the leader and the style of its theme for the kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    /// A line of a game.
    Game,
    /// A line that went to a game.
    Echo(Sender),
    /// An event of the system or a credential.
    System,
    /// A notice of the client.
    Notice(Level),
}

/// The style that a text has of its own: two colors and the attributes.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each attribute is on or off, and no two exclude each other"
)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TextStyle {
    /// The foreground color.
    pub fg: Color,
    /// The background color.
    pub bg: Color,
    /// Bold text.
    pub bold: bool,
    /// Dim text.
    pub dim: bool,
    /// Italic text.
    pub italic: bool,
    /// Underlined text.
    pub underline: bool,
    /// The two colors change places.
    pub reverse: bool,
    /// Text that blinks slowly.
    pub slow_blink: bool,
    /// Text that blinks fast.
    pub rapid_blink: bool,
    /// Text that does not show.
    pub hidden: bool,
    /// Text with a line through it.
    pub crossed_out: bool,
}

/// A part of a text with one style. The text between two runs has the default style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StyleRun {
    /// The byte of the text where the run starts.
    pub start: u32,
    /// The byte of the text after the run.
    pub end: u32,
    /// The style.
    pub style: TextStyle,
}

/// A text with its styles.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StyledText {
    /// The text, with no control character.
    pub text: String,
    /// The runs of the text with a style, in order.
    pub runs: Vec<StyleRun>,
}

impl From<&str> for StyledText {
    /// Text with no style.
    fn from(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            runs: Vec::new(),
        }
    }
}

/// One line of a pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// The number of the line in its pane.
    pub number: u64,
    /// The world of the line, in a pane of all worlds.
    pub owner: Option<String>,
    /// What the line is.
    pub kind: LineKind,
    /// The text, with no control character.
    pub text: String,
    /// The runs of the text with a style, in order.
    pub runs: Vec<StyleRun>,
}

/// Some lines of a pane, oldest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Page {
    /// The lines. Their numbers have no gap.
    pub lines: Vec<Line>,
    /// The unfinished line of the pane, such as a prompt, if this is the page of the newest
    /// lines.
    pub unfinished: Option<StyledText>,
}
