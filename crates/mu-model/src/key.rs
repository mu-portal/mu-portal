//! Functions of the types of [`edge`](crate::edge) that take or give borrowed values. They are for
//! callers in Rust, so they are apart from the types that a generated binding can carry.

use mu_config::WorldPatterns;
use mu_config::layout::{Block, BlockKind, BlockName, Layout};

use crate::WorldId;
use crate::layouts::collect_stacks;

use crate::edge::{
    ArgKind, LayoutInfo, LineKind, Owner, PaneId, PaneKey, Seen, Sender, ShownTab, Snapshot,
    StyledText, TabKey, WorldInfo, WorldStatus,
};

impl Owner {
    /// The owner `World` of `world`, or `Client` for no world.
    #[must_use]
    pub fn of(world: Option<WorldId>) -> Self {
        world.map_or(Self::Client, Self::World)
    }

    /// The owner of the pane of an output in the layout of `world`: `Worlds` with the list of
    /// an output with `worlds`, and the owner of `world` for each other output. This is the one
    /// rule of the owner of an output pane.
    #[must_use]
    pub fn of_output(worlds: Option<&WorldPatterns>, world: Option<WorldId>) -> Self {
        match worlds {
            Some(worlds) => Self::Worlds(worlds.to_texts()),
            None => Self::of(world),
        }
    }

    /// Whether the owner is `Worlds`: the pane of an output with `worlds`, which more than one
    /// world can share.
    #[must_use]
    pub const fn is_shared(&self) -> bool {
        matches!(self, Self::Worlds(_))
    }

    /// The world of the owner `World`, and none for each other owner.
    #[must_use]
    pub const fn world(&self) -> Option<WorldId> {
        match self {
            Self::World(id) => Some(*id),
            Self::Client | Self::Worlds(_) => None,
        }
    }
}

impl PaneKey {
    /// The key of the block `block` of `owner`.
    #[must_use]
    pub const fn new(owner: Owner, block: BlockName) -> Self {
        Self {
            owner,
            block,
            tab: None,
        }
    }

    /// The key of the output `main` of `world`, or of no world.
    #[must_use]
    pub fn main(world: Option<WorldId>) -> Self {
        Self::new(Owner::of(world), BlockName::of(BlockKind::Output))
    }
}

impl LineKind {
    /// Whether a line of this kind ends the unfinished line of its pane. A line of `mu` leaves it,
    /// because the prompt of the game still waits. A line that goes from the player to the game
    /// answers it.
    #[must_use]
    pub const fn ends_unfinished(self) -> bool {
        match self {
            Self::Game | Self::Image { .. } | Self::Echo(Sender::Player) => true,
            Self::System | Self::Notice(_) | Self::Echo(Sender::System) => false,
        }
    }
}

impl From<&str> for StyledText {
    /// Text with no style.
    fn from(text: &str) -> Self {
        Self {
            text: text.to_owned(),
            ..Self::default()
        }
    }
}

/// The key of the pane of the `output` `block` in `layout`, the layout of `world`, by
/// [`Owner::of_output`].
pub(crate) fn key_of(layout: &Layout, world: Option<WorldId>, block: &BlockName) -> PaneKey {
    let table = layout.table(block);
    PaneKey::new(
        Owner::of_output(table.worlds.as_ref(), world),
        block.clone(),
    )
}

/// The key that names what `key` named before the world `from` moved to the id `to`, or none for
/// a key that does not name `from`: its owner, or the world of its tab in a shared pane.
pub(crate) fn moved_key(key: &PaneKey, from: WorldId, to: WorldId) -> Option<PaneKey> {
    let owns = key.owner == Owner::World(from);
    let in_tab = key.tab.as_ref().is_some_and(|tab| tab.world == Some(from));
    (owns || in_tab).then(|| PaneKey {
        owner: if owns {
            Owner::World(to)
        } else {
            key.owner.clone()
        },
        block: key.block.clone(),
        tab: key.tab.clone().map(|tab| moved_tab(tab, from, to)),
    })
}

/// The key of a tab after the world `from` moved to the id `to`.
pub(crate) fn moved_tab(tab: TabKey, from: WorldId, to: WorldId) -> TabKey {
    TabKey {
        world: tab
            .world
            .map(|world| if world == from { to } else { world }),
        part: tab.part,
    }
}

/// The key of the pane of the tab `tab` of the pane `key`.
pub(crate) fn tab_key_of(key: &PaneKey, tab: TabKey) -> PaneKey {
    PaneKey {
        tab: Some(tab),
        ..key.clone()
    }
}

/// The block of the pane of a world in `layout`: `main` when the plan places it, even behind
/// another output of its stack. Else the output of the lowest-numbered output line, or, when that
/// output shares a pane, the output in front of that pane. `front_of` gives the block in front of
/// a stack. Each place that needs the pane of a world uses this function.
pub(crate) fn world_block(
    layout: &Layout,
    front_of: impl Fn(&[Block]) -> Option<&Block>,
) -> BlockName {
    let main = BlockName::of(BlockKind::Output);
    let mut outputs = layout
        .steps()
        .iter()
        .filter(|step| step.kind == BlockKind::Output)
        .map(|step| &step.name);
    if outputs.clone().any(|name| *name == main) {
        return main;
    }
    // The layout check refuses a layout with no output, so this return only guards a bad one.
    let Some(first) = outputs.next() else {
        return main;
    };
    let mut stacks = Vec::new();
    collect_stacks(layout.tree(), &mut stacks);
    stacks
        .iter()
        .find(|stack| stack.iter().any(|block| block.name == *first))
        .and_then(|stack| front_of(stack))
        .map_or_else(|| first.clone(), |block| block.name.clone())
}

impl Snapshot {
    /// What a client that shows this snapshot gives with a command. It has none in
    /// [`Seen::scroll`] and [`Seen::editor`], because the snapshot does not know the scroll keys
    /// and the input focus of the client.
    #[must_use]
    pub fn seen(&self) -> Seen {
        Seen {
            focus: self.focus,
            worlds: self.worlds.iter().map(|world| world.id).collect(),
            alert: self.alert.as_ref().map(|alert| alert.id),
            layout: self.layout_id,
            tabs: self
                .panes
                .iter()
                // A shared pane of the layout of another world is not on the screen.
                .filter(|pane| self.pane_of(&pane.key.block) == Some(pane.id))
                .filter_map(|pane| {
                    let front = pane.tabs.iter().find(|tab| tab.front)?;
                    Some(ShownTab {
                        block: pane.key.block.clone(),
                        tab: front.id,
                    })
                })
                .collect(),
            scroll: None,
            editor: None,
            bound: self.targets.keys().cloned().collect(),
        }
    }

    /// The pane of the `output` `block` of the layout on the screen, or none for a pane that does
    /// not exist yet.
    #[must_use]
    pub fn pane_of(&self, block: &BlockName) -> Option<PaneId> {
        self.pane(&key_of(&self.layout.layout, self.focus, block))
    }

    /// The pane of the current world, or of no world: the pane of [`Self::world_block`].
    #[must_use]
    pub fn world_pane(&self) -> Option<PaneId> {
        self.pane_of(&self.world_block)
    }

    /// The pane of `key`, or none for a pane that does not exist yet.
    #[must_use]
    pub fn pane(&self, key: &PaneKey) -> Option<PaneId> {
        self.panes
            .iter()
            .find(|pane| pane.key == *key)
            .map(|pane| pane.id)
    }

    /// The world `name`, or none for a world that does not show.
    #[must_use]
    pub fn world(&self, name: &str) -> Option<&WorldInfo> {
        self.worlds.iter().find(|world| world.name == name)
    }

    /// The world of `id`, or none for a world that does not show.
    #[must_use]
    pub fn world_of(&self, id: WorldId) -> Option<&WorldInfo> {
        self.worlds.iter().find(|world| world.id == id)
    }

    /// The current world.
    #[must_use]
    pub fn focused(&self) -> Option<&WorldInfo> {
        self.world_of(self.focus?)
    }
}

impl LayoutInfo {
    /// The block of `blocks`, the blocks of one pane, that shows: the one in front of the stack.
    #[must_use]
    pub fn front_of<'a>(&self, blocks: &'a [Block]) -> Option<&'a Block> {
        let first = blocks.first()?;
        let front = self.fronts.iter().find(|front| front.stack == first.name);
        blocks
            .iter()
            .find(|block| front.is_some_and(|front| front.shown == block.name))
            .or(Some(first))
    }
}

impl WorldStatus {
    /// The state as a statusline shows it, or none for a state that is not known.
    #[must_use]
    pub const fn name(self) -> Option<&'static str> {
        match self {
            Self::Unknown => None,
            Self::Connecting => Some("connecting"),
            Self::Connected => Some("connected"),
            Self::Disconnected => Some("disconnected"),
            Self::Reconnecting => Some("reconnecting"),
        }
    }
}

impl ArgKind {
    /// The word for a value of this kind in help and in hints, such as `world`.
    #[must_use]
    pub const fn word(self) -> &'static str {
        match self {
            Self::World | Self::WorldOrPlace | Self::WorldOrAll => "world",
            Self::Text => "text",
            Self::Block => "block name",
            Self::Layout => "layout name",
        }
    }
}
