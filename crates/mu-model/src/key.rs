//! How the crate makes the values of [`edge`](crate::edge) from borrowed text. These functions are
//! for callers in Rust, so they are apart from the types that a generated binding can carry.

use mu_config::layout::{BlockId, BlockKind};

use crate::edge::{Owner, PaneKey, StyledText};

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

impl From<&str> for StyledText {
    /// Text with no style.
    fn from(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            runs: Vec::new(),
        }
    }
}
