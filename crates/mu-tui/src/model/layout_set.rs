//! The layouts of the client: the layout of the configuration, the layout of each entry of
//! `[world-layouts]`, and the blocks in front of the stacks. It names no terminal and
//! does not know the focus, so a method about the layout of one world takes that world as an
//! argument.

use std::collections::{BTreeMap, HashMap};

use mu_config::layout::{BUILT_IN, Block, BlockId, BuiltIn, DEFAULT_LAYOUT, Layout, LayoutFile};
use mu_config::{Choice, WorldId, layout_for};

/// The plan of the default layout if the built-in default does not build. Its quiet stream is
/// `sent`.
pub const FALLBACK_LAYOUT: &[&str] = &["output", "editor below main"];

/// The layout of a client whose configuration names none.
fn default_layout() -> Layout {
    let fallback = || LayoutFile {
        place: FALLBACK_LAYOUT.iter().map(ToString::to_string).collect(),
        quiet: vec!["sent".to_owned()],
        ..LayoutFile::default()
    };
    BuiltIn::named(DEFAULT_LAYOUT)
        .and_then(|each| each.layout().ok())
        .map_or_else(|| Layout::from_file(&fallback()), Ok)
        .unwrap_or_else(|error| unreachable!("the fallback plan is good: {error}"))
}

/// The name and the layout of each entry of `[world-layouts]`, by the key of the entry.
pub(crate) type WorldLayouts = BTreeMap<String, (String, Layout)>;

/// The layouts and their names, with the layouts that the last configuration gave.
#[derive(Debug)]
pub(crate) struct LayoutSet {
    /// The layouts in use. A change that the server did not take yet is in them too.
    used: Layouts,
    /// The layouts that the last configuration gave, which a save that failed puts back.
    served: Option<Layouts>,
    /// The block that shows in each stack of blocks, by the first block of the stack.
    fronts: HashMap<BlockId, BlockId>,
    /// The names of the layouts that the server knows, or the built-in names before the first
    /// list of them.
    names: Vec<String>,
}

/// The layout of the field `layout`, and the layouts of the entries of `[world-layouts]`.
#[derive(Clone, Debug)]
struct Layouts {
    /// The name of the layout of the field `layout`.
    name: String,
    /// The layout of the field `layout`.
    layout: Layout,
    worlds: WorldLayouts,
}

impl Default for Layouts {
    fn default() -> Self {
        Self {
            name: DEFAULT_LAYOUT.to_owned(),
            layout: default_layout(),
            worlds: WorldLayouts::new(),
        }
    }
}

impl Layouts {
    /// The name and the layout of `world`: those of its entry of `[world-layouts]`, then of the
    /// entry of its game, then of the field `layout`.
    fn of(&self, world: Option<&str>) -> (&str, &Layout) {
        let entry = match self.choice(world) {
            Choice::Entry(key) => self.worlds.get(key.as_str()),
            Choice::Default => None,
        };
        entry.map_or((&self.name, &self.layout), |(name, layout)| (name, layout))
    }

    fn choice(&self, world: Option<&str>) -> Choice {
        let world = world.and_then(|id| id.parse::<WorldId>().ok());
        layout_for(world.as_ref(), &self.worlds)
    }
}

impl LayoutSet {
    /// The default layout, with no layout of a world.
    pub(crate) fn new() -> Self {
        Self {
            used: Layouts::default(),
            served: None,
            fronts: HashMap::new(),
            names: BUILT_IN.iter().map(|each| each.name.to_owned()).collect(),
        }
    }

    /// The layout of `world`: the layout of its entry of `[world-layouts]`, then of the entry
    /// of its game, then of the field `layout`.
    pub(crate) fn of(&self, world: Option<&str>) -> &Layout {
        self.used.of(world).1
    }

    /// The name of the layout of `world`.
    pub(crate) fn name_of(&self, world: Option<&str>) -> &str {
        self.used.of(world).0
    }

    /// The entry or the field that gives the layout of `world`.
    pub(crate) fn choice(&self, world: Option<&str>) -> Choice {
        self.used.choice(world)
    }

    /// Puts `layout` in place of the layout of `world`, under the name that it has.
    pub(crate) fn show(&mut self, world: Option<&str>, layout: Layout) {
        let name = self.name_of(world).to_owned();
        self.show_as(world, name, layout);
    }

    /// Puts `layout` in place of the layout of `world`, under the name `name`.
    pub(crate) fn show_as(&mut self, world: Option<&str>, name: String, layout: Layout) {
        match self.choice(world) {
            Choice::Entry(key) => {
                self.used
                    .worlds
                    .insert(key.as_str().to_owned(), (name, layout));
            }
            Choice::Default => {
                self.used.name = name;
                self.used.layout = layout;
            }
        }
    }

    /// Gives the saved `layout` to the field `layout` and to each entry that has its name.
    pub(crate) fn show_saved(&mut self, name: &str, layout: &Layout) {
        if self.used.name == name {
            self.used.layout = layout.clone();
        }
        for (held, kept) in self.used.worlds.values_mut() {
            if held == name {
                *kept = layout.clone();
            }
        }
    }

    /// Takes the layout of the field `layout` of a configuration. [`Self::serve`] then ends the
    /// same configuration. A notice about a bad layout of a world comes between the two, and goes
    /// to the panes of the new layout.
    pub(crate) fn serve_default(&mut self, name: &str, layout: Layout) {
        self.used.layout = layout;
        name.clone_into(&mut self.used.name);
    }

    /// Takes the layouts of the worlds of a configuration, the last part of it.
    /// [`Self::restore`] then puts back this layout of the field `layout` and these layouts.
    pub(crate) fn serve(&mut self, worlds: WorldLayouts) {
        self.used.worlds = worlds;
        self.served = Some(self.used.clone());
    }

    /// Puts back the layouts that the last configuration gave. With no configuration yet, that is
    /// the default layout and no layout of a world.
    pub(crate) fn restore(&mut self) {
        self.used = self.served.clone().unwrap_or_default();
    }

    /// The block of `blocks`, the blocks of one pane, that shows: the one in front of the stack.
    pub(crate) fn front_of<'a>(&self, blocks: &'a [Block]) -> Option<&'a Block> {
        let first = blocks.first()?;
        let wanted = self.fronts.get(&first.id);
        blocks
            .iter()
            .find(|block| Some(&block.id) == wanted)
            .or(Some(first))
    }

    /// Makes `block` the block that shows in the stack whose first block is `first`.
    pub(crate) fn bring_to_front(&mut self, first: BlockId, block: BlockId) {
        self.fronts.insert(first, block);
    }

    /// The names of the layouts that the server knows.
    pub(crate) fn names(&self) -> &[String] {
        &self.names
    }

    /// Takes the names of the layouts that the server knows.
    pub(crate) fn learn_names(&mut self, names: Vec<String>) {
        self.names = names;
    }

    /// The name after the name of the layout of `world`, in the order of the server. After the
    /// last name, and for a layout that the server does not know, it is the first one.
    pub(crate) fn name_after(&self, world: Option<&str>) -> Option<&str> {
        let now = self.name_of(world);
        let place = self.names.iter().position(|name| name == now);
        let next = place.map_or(0, |place| (place + 1) % self.names.len());
        self.names.get(next).map(String::as_str)
    }
}
