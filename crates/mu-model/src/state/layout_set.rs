//! The layouts of the client: the layout of the configuration, the layout of each entry of
//! `[world-layouts]`, and the blocks in front of the stacks. It does not know the focus, so a
//! method about the layout of one world takes that world as an argument.

use std::collections::{BTreeMap, HashMap, VecDeque};

use mu_client::LayoutVersion;
use mu_config::layout::{
    BUILT_IN, Block, BlockKind, BlockName, BuiltIn, DEFAULT_LAYOUT, Layout, LayoutFile,
};
use mu_config::{Choice, WorldName, layout_for};

use crate::edge::{EditId, EditInfo, EditKind, Front, LayoutId, Owner, PaneKey, PaneSwap};
use crate::state::renames::{Rename, between, swapped};

/// The most swaps that the set keeps for the clients.
const SWAPS_MAX: usize = 256;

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
    /// The layouts that the last configuration gave, with each later save that the server took. A
    /// save that failed puts them back.
    served: Option<Layouts>,
    /// The version of the file of each layout, by its name. It stands for the content that the
    /// last configuration or the last save of this client gave.
    versions: HashMap<String, LayoutVersion>,
    /// The version of each layout that the panes of each owner last followed. An owner that
    /// shows another layout for a while keeps it, so it still takes the renames since then.
    followed: HashMap<(Owner, String), LayoutVersion>,
    /// The block that shows in each stack of blocks, by the first block of the stack.
    fronts: HashMap<BlockName, BlockName>,
    /// The renames that the screen holds of each layout, by its name, and that the server did not
    /// take yet, the oldest first.
    ahead: HashMap<String, Vec<Rename>>,
    /// The renames of `ahead` that came to the panes of each owner.
    swapped_ahead: Vec<Swapped>,
    /// The count of the renames of each layout that the server took.
    taken: HashMap<String, usize>,
    /// The last swaps of panes, the oldest first.
    swaps: VecDeque<PaneSwap>,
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

/// A rename that came to the panes of `owner` and that the server does not have yet.
#[derive(Debug)]
struct Swapped {
    owner: Owner,
    name: String,
    /// The place of the rename in all renames of the layout `name`, from the first one.
    number: usize,
    rename: Rename,
    /// Whether the panes swapped. If not, the block joined a pane.
    moved: bool,
}

/// An edit of the layout on the screen.
#[derive(Debug)]
struct Edit {
    info: EditInfo,
    /// The layout from before the edit, or the one of the last save while the edit runs.
    before: Layout,
    /// The renames from the layout at the start of the edit to the one on the screen.
    shown: Vec<Rename>,
    /// The renames from the layout at the start of the edit to [`Self::before`].
    kept: Vec<Rename>,
}

/// The layout of the field `layout`, and the layouts of the entries of `[world-layouts]`.
#[derive(Clone, Debug)]
pub(crate) struct Layouts {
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
        let world = world.and_then(|name| name.parse::<WorldName>().ok());
        layout_for(world.as_ref(), &self.worlds)
    }

    /// The name and the layout of the field `layout` and of each entry.
    fn all(&self) -> impl Iterator<Item = (&str, &Layout)> {
        let entries = self.worlds.values();
        std::iter::once((self.name.as_str(), &self.layout))
            .chain(entries.map(|(name, layout)| (name.as_str(), layout)))
    }

    /// The names of the layouts in use that have an output with the list of worlds `worlds`,
    /// each one time.
    fn names_with(&self, worlds: &[String]) -> Vec<&str> {
        let mut names: Vec<&str> = self
            .all()
            .filter(|(_, layout)| {
                layout.outputs().values().any(|table| {
                    let shared = table.worlds.as_ref();
                    shared.is_some_and(|shared| shared.to_texts() == worlds)
                })
            })
            .map(|(name, _)| name)
            .collect();
        names.sort_unstable();
        names.dedup();
        names
    }

    /// Gives `layout` with the name `name` to `choice`.
    fn put(&mut self, choice: &Choice, name: String, layout: Layout) {
        match choice {
            Choice::Entry(key) => {
                self.worlds.insert(key.as_str().to_owned(), (name, layout));
            }
            Choice::Default => {
                self.name = name;
                self.layout = layout;
            }
        }
    }

    /// Gives `layout` to the field `layout` and to each entry that has the name `name`.
    fn replace(&mut self, name: &str, layout: &Layout) {
        if self.name == name {
            self.layout = layout.clone();
        }
        for (held, kept) in self.worlds.values_mut() {
            if held == name {
                *kept = layout.clone();
            }
        }
    }
}

impl LayoutSet {
    /// The default layout, with no layout of a world.
    pub(crate) fn new() -> Self {
        Self {
            used: Layouts::default(),
            served: None,
            versions: HashMap::new(),
            followed: HashMap::new(),
            fronts: HashMap::new(),
            ahead: HashMap::new(),
            swapped_ahead: Vec::new(),
            taken: HashMap::new(),
            swaps: VecDeque::new(),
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

    /// Whether a layout in use other than `name` has the output `block` with the list of worlds
    /// `worlds`.
    pub(crate) fn another_has(&self, name: &str, worlds: &[String], block: &BlockName) -> bool {
        self.used.all().any(|(each, layout)| {
            let shared = layout.table(block).worlds;
            each != name
                && layout.holds(BlockKind::Output, block)
                && shared.is_some_and(|shared| shared.to_texts() == worlds)
        })
    }

    /// The names of the layouts that share the panes of the list of worlds `worlds`.
    pub(crate) fn names_with(&self, worlds: &[String]) -> Vec<&str> {
        self.used.names_with(worlds)
    }

    /// The layouts in use.
    pub(crate) fn clone_used(&self) -> Layouts {
        self.used.clone()
    }

    /// Puts `used` in place of the layouts in use.
    pub(crate) fn put_used(&mut self, used: Layouts) {
        self.used = used;
    }

    /// The version of the file of each layout, by its name.
    pub(crate) const fn versions(&self) -> &HashMap<String, LayoutVersion> {
        &self.versions
    }

    /// The version of the layout `name` that the panes of `owner` last followed.
    pub(crate) fn followed(&self, owner: &Owner, name: &str) -> Option<&LayoutVersion> {
        self.followed.get(&(owner.clone(), name.to_owned()))
    }

    /// Records that the panes of `owner` followed the version of the layout `name`.
    pub(crate) fn follow(&mut self, owner: &Owner, name: &str) {
        let key = (owner.clone(), name.to_owned());
        match self.versions.get(name) {
            Some(version) => self.followed.insert(key, version.clone()),
            None => self.followed.remove(&key),
        };
    }

    /// Gives the owner `to` each record of the owner `from`: the versions that its panes followed,
    /// the renames that came to its panes before the server has them, and the swaps of its panes.
    /// A swap keeps its number.
    pub(crate) fn move_owner(&mut self, from: &Owner, to: &Owner) {
        let moved: Vec<_> = self
            .followed
            .extract_if(|(owner, _), _| owner == from)
            .collect();
        for ((_, name), version) in moved {
            self.followed.insert((to.clone(), name), version);
        }
        for record in &mut self.swapped_ahead {
            if record.owner == *from {
                record.owner = to.clone();
            }
        }
        for swap in &mut self.swaps {
            for key in [&mut swap.from, &mut swap.to] {
                if key.owner == *from {
                    key.owner = to.clone();
                }
            }
        }
    }

    /// [`Self::follow`] for an owner with no record of the layout `name`.
    pub(crate) fn follow_first(&mut self, owner: &Owner, name: &str) {
        if self.followed(owner, name).is_none() {
            self.follow(owner, name);
        }
    }

    /// The owners whose panes took a rename of the layout `name` that the server does not have.
    pub(crate) fn swapped_owners(&self, name: &str) -> impl Iterator<Item = Owner> {
        let records = self.swapped_ahead.iter();
        records
            .filter(move |each| each.name == name)
            .map(|each| each.owner.clone())
    }

    /// The id of the layout of `world`, which is on the screen. It is a new one if the name or the
    /// content differs from the last call.
    pub(crate) fn stamp(&mut self, world: Option<&str>) -> LayoutId {
        if !self.is_stamped(world) {
            let (name, layout) = self.used.of(world);
            self.stamped = Some((name.to_owned(), layout.clone()));
            self.last_id = self.last_id.next();
        }
        self.last_id
    }

    /// Whether `id` is the id of the layout of `world` on the screen, with no new stamp. So a
    /// check drops no tab.
    pub(crate) fn has_id(&self, world: Option<&str>, id: LayoutId) -> bool {
        id == self.last_id && self.is_stamped(world)
    }

    /// Whether the last stamp has the name and the content of the layout of `world`.
    fn is_stamped(&self, world: Option<&str>) -> bool {
        let (name, layout) = self.used.of(world);
        self.stamped
            .as_ref()
            .is_some_and(|(held, kept)| held == name && kept == layout)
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
        let choice = self.choice(world);
        self.used.put(&choice, name, layout);
    }

    /// Gives the saved `layout` to the field `layout` and to each entry that has its name.
    pub(crate) fn show_saved(&mut self, name: &str, layout: &Layout) {
        self.used.replace(name, layout);
    }

    /// Takes a save that the server took, with the version `version` of the file that it wrote.
    /// [`Self::restore`] then puts back this layout too. The choice `then` names it now.
    pub(crate) fn confirm(
        &mut self,
        name: &str,
        layout: &Layout,
        then: Option<&Choice>,
        version: Option<LayoutVersion>,
    ) {
        let served = self.served.get_or_insert_default();
        served.replace(name, layout);
        if let Some(choice) = then {
            served.put(choice, name.to_owned(), layout.clone());
        }
        self.set_version(name, version);
    }

    /// The version of the file of the layout `name`, if the server gave one.
    pub(crate) fn version_of(&self, name: &str) -> Option<&LayoutVersion> {
        self.versions.get(name)
    }

    /// Takes the version `text` of the layout `name` of a configuration. It is empty for a layout
    /// with no file.
    pub(crate) fn learn_version(&mut self, name: &str, text: &str) {
        self.set_version(name, LayoutVersion::named(text.to_owned()));
    }

    fn set_version(&mut self, name: &str, version: Option<LayoutVersion>) {
        match version {
            Some(version) => self.versions.insert(name.to_owned(), version),
            None => self.versions.remove(name),
        };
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
        // The field `layout` can keep its old layout after a bad one. If an entry has its name,
        // the layout must be the one that the version of that name now stands for.
        if let Some((_, layout)) = worlds.values().find(|(name, _)| *name == self.used.name) {
            self.used.layout = layout.clone();
        }
        self.used.worlds = worlds;
        self.served = Some(self.used.clone());
    }

    /// Puts back the layouts that the last configuration gave, with each later save that the
    /// server took. With no configuration yet, that is the default layout and no layout of a
    /// world, with those saves.
    pub(crate) fn restore(&mut self) {
        self.used = self.served.clone().unwrap_or_default();
    }

    /// The block of `blocks`, the blocks of one pane, that shows: the one in front of the stack.
    pub(crate) fn front_of<'a>(&self, blocks: &'a [Block]) -> Option<&'a Block> {
        let first = blocks.first()?;
        let wanted = self.fronts.get(&first.name);
        blocks
            .iter()
            .find(|block| Some(&block.name) == wanted)
            .or(Some(first))
    }

    /// Makes `block` the block that shows in the stack whose first block is `first`.
    pub(crate) fn bring_to_front(&mut self, first: BlockName, block: BlockName) {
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
            shown: Vec::new(),
            kept: Vec::new(),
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

    /// Takes `renames`, those from the start of the edit `id` to its next step, and gives the ones
    /// from its last step to that one. None with another edit, or with none.
    pub(crate) fn edit_step(&mut self, id: EditId, renames: Vec<Rename>) -> Option<Vec<Rename>> {
        let edit = self.edit.as_mut().filter(|edit| edit.info.id == id)?;
        let step = between(&edit.shown, &renames);
        edit.shown = renames;
        Some(step)
    }

    /// The renames that [`Self::drop_edit`] takes back.
    pub(crate) fn edit_back(&self) -> Vec<Rename> {
        let edit = self.edit.as_ref();
        edit.map_or_else(Vec::new, |edit| between(&edit.shown, &edit.kept))
    }

    /// The renames of the layout `name` that the server did not take yet.
    pub(crate) fn ahead(&self, name: &str) -> &[Rename] {
        self.ahead.get(name).map_or(&[], Vec::as_slice)
    }

    /// Adds `renames` of the layout `name`, which the screen holds now.
    pub(crate) fn add_ahead(&mut self, name: &str, renames: &[Rename]) {
        if !renames.is_empty() {
            self.ahead
                .entry(name.to_owned())
                .or_default()
                .extend_from_slice(renames);
        }
    }

    pub(crate) fn took_renames(&mut self, name: &str, count: usize) {
        let Some(renames) = self.ahead.get_mut(name) else {
            return;
        };
        let count = count.min(renames.len());
        renames.drain(..count);
        let taken = self.taken.entry(name.to_owned()).or_default();
        *taken += count;
        self.swapped_ahead
            .retain(|each| each.name != name || each.number >= *taken);
    }

    /// The place of the first of the last `count` renames of the layout `name` that the server does
    /// not have yet, in all renames of that layout.
    pub(crate) fn first_ahead(&self, name: &str, count: usize) -> usize {
        let taken = self.taken.get(name).copied().unwrap_or_default();
        taken + self.ahead(name).len().saturating_sub(count)
    }

    /// Records that the rename `rename` with the place `number` of the layout `name` came to the
    /// panes of `owner`, and whether they swapped.
    pub(crate) fn record_ahead(
        &mut self,
        owner: &Owner,
        name: &str,
        number: usize,
        rename: &Rename,
        swapped: bool,
    ) {
        self.swapped_ahead.push(Swapped {
            owner: owner.clone(),
            name: name.to_owned(),
            number,
            rename: rename.clone(),
            moved: swapped,
        });
    }

    /// Whether the panes of `owner` swapped for the last rename of the layout `name` that the one
    /// from `old` to `new` takes back, or none if it takes back no rename of [`Self::ahead`].
    pub(crate) fn swapped_back(
        &self,
        owner: &Owner,
        name: &str,
        old: &BlockName,
        new: &BlockName,
    ) -> Option<bool> {
        let taken_back = self.swapped_ahead.iter().rev().find(|each| {
            each.owner == *owner
                && each.name == name
                && (&each.rename.1, &each.rename.0) == (old, new)
        });
        taken_back.map(|each| each.moved)
    }

    /// Forgets each rename that the server does not have, and gives those that the panes of
    /// each owner took, in their order.
    pub(crate) fn drop_ahead(&mut self) -> Vec<(Owner, Vec<Rename>)> {
        self.ahead.clear();
        let mut owners: Vec<(Owner, Vec<Rename>)> = Vec::new();
        let records = std::mem::take(&mut self.swapped_ahead);
        for each in records.into_iter().filter(|each| each.moved) {
            match owners.iter_mut().find(|(owner, _)| *owner == each.owner) {
                Some((_, renames)) => renames.push(each.rename),
                None => owners.push((each.owner, vec![each.rename])),
            }
        }
        owners
    }

    /// Exchanges `old` and `new` in the blocks in front of the stacks.
    pub(crate) fn swap_fronts(&mut self, old: &BlockName, new: &BlockName) {
        let moved = |block: BlockName| swapped(&block, old, new).cloned().unwrap_or(block);
        self.fronts = std::mem::take(&mut self.fronts)
            .into_iter()
            .map(|(stack, shown)| (moved(stack), moved(shown)))
            .collect();
    }

    /// Keeps a swap of the keys `from` and `to` for the clients.
    pub(crate) fn record_swap(&mut self, from: PaneKey, to: PaneKey) {
        let number = self.swaps.back().map_or(0, |last| last.number) + 1;
        self.swaps.push_back(PaneSwap { number, from, to });
        if self.swaps.len() > SWAPS_MAX {
            self.swaps.pop_front();
        }
    }

    /// The last swaps of panes, the oldest first.
    pub(crate) fn swaps(&self) -> Vec<PaneSwap> {
        self.swaps.iter().cloned().collect()
    }

    /// Whether the edit that runs changed the layout of `world`.
    pub(crate) fn is_edit_changed(&self, world: Option<&str>) -> bool {
        let edit = self.edit.as_ref();
        edit.is_some_and(|edit| edit.before != *self.of(world))
    }

    /// Ends the edit that runs and leaves its layout. The result is whether the layout changed.
    pub(crate) fn close_edit(&mut self, world: Option<&str>) -> bool {
        let is_changed = self.is_edit_changed(world);
        self.edit = None;
        is_changed
    }

    /// Takes a save of `layout` while an edit runs. [`Self::drop_edit`] then puts back this layout,
    /// which the version of its name stands for.
    pub(crate) fn save_in_edit(&mut self, layout: Layout) {
        if let Some(edit) = &mut self.edit {
            edit.before = layout;
            edit.kept.clone_from(&edit.shown);
        }
    }

    /// Ends the edit that runs, and puts back the layout of `world` from before it, or the one of
    /// the last save while it ran.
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

    /// The name after `now`, in the order of the server. After the last name, and for a layout that
    /// the server does not know, it is the first one.
    pub(crate) fn name_after(&self, now: &str) -> Option<&str> {
        let place = self.names.iter().position(|name| name == now);
        let next = place.map_or(0, |place| (place + 1) % self.names.len());
        self.names.get(next).map(String::as_str)
    }
}

#[cfg(test)]
mod tests;
