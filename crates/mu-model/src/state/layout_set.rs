//! The layouts of the client: the layout of the configuration, the layout of each entry of
//! `[world-layouts]`, and the blocks in front of the stacks. It does not know the focus, so a
//! method about the layout of one world takes that world as an argument.

use std::collections::{BTreeMap, HashMap};

use mu_config::layout::{BUILT_IN, Block, BlockId, BuiltIn, DEFAULT_LAYOUT, Layout, LayoutFile};
use mu_config::{Choice, WorldId, layout_for};

use crate::edge::{EditId, EditInfo, EditKind, Front, LayoutId};

/// The plan of the default layout if the built-in default does not build. Its quiet stream is
/// `sent`.
pub(crate) const FALLBACK_LAYOUT: &[&str] = &["output", "editor below main"];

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
    /// The edit that runs.
    edit: Option<Edit>,
    /// The id of the last edit, so each edit has an id of its own.
    last_edit: EditId,
    /// The name and the layout that `last_id` stands for, or none before the first
    /// [`Self::stamp`].
    stamped: Option<(String, Layout)>,
    /// The last id of a layout on the screen.
    last_id: LayoutId,
}

/// An edit of the layout on the screen.
#[derive(Debug)]
struct Edit {
    info: EditInfo,
    /// The layout from before the edit.
    before: Layout,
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
            edit: None,
            last_edit: EditId::NONE,
            stamped: None,
            last_id: LayoutId::NONE,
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

    /// The id of the layout of `world`, which is on the screen. It is a new one if the name or the
    /// content differs from the last call.
    pub(crate) fn stamp(&mut self, world: Option<&str>) -> LayoutId {
        let (name, layout) = self.used.of(world);
        let same = self
            .stamped
            .as_ref()
            .is_some_and(|(held, kept)| held == name && kept == layout);
        if !same {
            self.stamped = Some((name.to_owned(), layout.clone()));
            self.last_id = self.last_id.next();
        }
        self.last_id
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

    /// The block in front of each stack, by the first block of the stack.
    pub(crate) fn fronts(&self) -> Vec<Front> {
        let mut fronts: Vec<Front> = self
            .fronts
            .iter()
            .map(|(stack, shown)| Front {
                stack: stack.clone(),
                shown: shown.clone(),
            })
            .collect();
        fronts.sort();
        fronts
    }

    /// The edit that runs.
    pub(crate) fn edit(&self) -> Option<EditInfo> {
        self.edit.as_ref().map(|edit| edit.info)
    }

    /// Starts an edit of the layout of `world`, unless one runs.
    pub(crate) fn begin_edit(&mut self, world: Option<&str>, kind: EditKind) -> Option<EditId> {
        if self.edit.is_some() {
            return None;
        }
        let id = self.last_edit.next();
        self.last_edit = id;
        self.edit = Some(Edit {
            info: EditInfo { id, kind },
            before: self.of(world).clone(),
        });
        Some(id)
    }

    /// Shows `layout`, a step of the edit `id` of the layout of `world`. With another edit, or
    /// with none, nothing changes.
    pub(crate) fn show_edit(&mut self, world: Option<&str>, id: EditId, layout: Layout) {
        if self.edit().is_some_and(|edit| edit.id == id) {
            self.show(world, layout);
        }
    }

    /// Ends the edit that runs and leaves its layout. The result is whether the layout changed.
    pub(crate) fn close_edit(&mut self, world: Option<&str>) -> bool {
        let edit = self.edit.take();
        edit.is_some_and(|edit| edit.before != *self.of(world))
    }

    /// Ends the edit that runs, and puts back the layout of `world` from before it.
    pub(crate) fn drop_edit(&mut self, world: Option<&str>) -> Option<EditKind> {
        let edit = self.edit.take()?;
        self.show(world, edit.before);
        Some(edit.info.kind)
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

#[cfg(test)]
mod tests;
