//! The tabs of the panes of the outputs with a group. A tab is a pane of the store, with the key of
//! the output pane and a [`TabKey`]. The pane of the output itself is the tab `all`.

use std::collections::HashMap;

use mu_config::layout::{BlockKind, BlockName, Layout};

use crate::WorldId;
use crate::edge::{LayoutId, Owner, PaneId, PaneKey, TabId, TabInfo, TabKey};
use crate::key::{moved_key, moved_tab, tab_key_of};
use crate::state::renames::Rename;
use crate::state::renames::swapped;

/// The most tabs of a pane beside the tab `all`.
pub(crate) const TABS_MAX: usize = 32;

/// The name of the first tab of a pane, which holds each line of the output.
pub(crate) const ALL: &str = "all";

/// One tab of a pane.
#[derive(Debug)]
struct Tab {
    id: TabId,
    /// The key of the tab, or none for the tab `all`.
    key: Option<TabKey>,
    /// The name of the tab with no world part.
    name: String,
    /// The world of a tab of a shared pane. The character part of its name goes before the name
    /// of the tab.
    world: Option<WorldId>,
    /// The other persons of a tab of `group = "player"`, in the order of its first line.
    persons: Vec<String>,
    pane: PaneId,
}

/// The tabs of one pane, with the tab `all` first, and the index of the tab in front.
#[derive(Debug)]
pub(crate) struct PaneTabs {
    tabs: Vec<Tab>,
    front: usize,
}

impl PaneTabs {
    /// The pane of the tab of `key`, or none for a key with no tab.
    fn pane_of(&self, key: &TabKey) -> Option<PaneId> {
        self.tabs
            .iter()
            .find(|tab| tab.key.as_ref() == Some(key))
            .map(|tab| tab.pane)
    }

    /// The id of the tab in front.
    pub(crate) fn front(&self) -> TabId {
        self.tabs[self.front].id
    }

    /// The key of the tab in front, or none for the tab `all`.
    pub(crate) fn front_key(&self) -> Option<&TabKey> {
        self.tabs[self.front].key.as_ref()
    }

    /// The other persons of the tab in front, and its world.
    pub(crate) fn front_persons(&self) -> (&[String], Option<WorldId>) {
        let tab = &self.tabs[self.front];
        (&tab.persons, tab.world)
    }

    /// Puts the next tab in front, or with `forward` off the tab before. The order goes over its end,
    /// so the tab `all` comes after the last tab.
    pub(crate) fn step(&mut self, forward: bool) {
        let count = self.tabs.len();
        let by = if forward { 1 } else { count - 1 };
        self.front = (self.front + by) % count;
    }

    /// Puts the tab `id` in front. `false` for a tab that the pane does not have.
    pub(crate) fn show(&mut self, id: TabId) -> bool {
        match self.tabs.iter().position(|tab| tab.id == id) {
            Some(index) => {
                self.front = index;
                true
            }
            None => false,
        }
    }

    /// The tabs as the interface gives them. The name of a tab with a world starts with the text
    /// that `lead` gives for that world.
    pub(crate) fn infos(&self, lead: impl Fn(WorldId) -> String) -> Vec<TabInfo> {
        self.tabs
            .iter()
            .enumerate()
            .map(|(index, tab)| TabInfo {
                id: tab.id,
                name: tab.world.map_or_default(&lead) + &tab.name,
                world: tab.world,
                persons: (tab.key.is_none() || !tab.persons.is_empty())
                    .then(|| tab.persons.clone()),
                front: index == self.front,
                pane: tab.pane,
            })
            .collect()
    }
}

/// The name that the output `now` had before `renames`. Each rename swaps the panes of its two
/// names, so this takes each of them back, from the last one.
fn name_before<'a>(now: &'a BlockName, renames: &'a [Rename]) -> &'a BlockName {
    renames.iter().rev().fold(now, |name, (old, new)| {
        if name == new {
            old
        } else if name == old {
            new
        } else {
            name
        }
    })
}

/// Whether `old` holds the output `was` and `new` holds the output `now`, with the same table. A
/// rename can write the streams of the old name as `show`, so a renamed output with the same
/// streams has the same table.
fn unchanged(old: &Layout, new: &Layout, was: &BlockName, now: &BlockName) -> bool {
    if !old.holds(BlockKind::Output, was) || !new.holds(BlockKind::Output, now) {
        return false;
    }
    let (mut before, after) = (old.table(was), new.table(now));
    if was != now && before.shown_patterns(was) == after.shown_patterns(now) {
        before.show.clone_from(&after.show);
    }
    before == after
}

/// The tabs of each pane of an output with a group, by the key of the output pane, and the layout
/// that they belong to, with its id.
#[derive(Debug, Default)]
pub(crate) struct Tabs {
    panes: HashMap<PaneKey, PaneTabs>,
    last_id: TabId,
    layout: Option<(LayoutId, Layout)>,
}

impl Default for TabId {
    fn default() -> Self {
        Self::NONE
    }
}

impl Tabs {
    fn next_id(&mut self) -> TabId {
        self.last_id = self.last_id.next();
        self.last_id
    }

    /// The tabs of the pane `key`, whose pane `all` is `all`. A pane with no tabs yet gets the tab
    /// `all` in front.
    pub(crate) fn of(&mut self, key: &PaneKey, all: PaneId) -> &mut PaneTabs {
        if !self.panes.contains_key(key) {
            let id = self.next_id();
            let tabs = PaneTabs {
                tabs: vec![Tab {
                    id,
                    key: None,
                    name: ALL.to_owned(),
                    world: None,
                    persons: Vec::new(),
                    pane: all,
                }],
                front: 0,
            };
            self.panes.insert(key.clone(), tabs);
        }
        self.panes.get_mut(key).expect("the tabs of the pane")
    }

    /// The tabs of the pane `key`, or none for a pane with no tabs.
    pub(crate) fn get(&self, key: &PaneKey) -> Option<&PaneTabs> {
        self.panes.get(key)
    }

    /// The tabs of the pane `key` to change, or none for a pane with no tabs.
    pub(crate) fn get_mut(&mut self, key: &PaneKey) -> Option<&mut PaneTabs> {
        self.panes.get_mut(key)
    }

    /// The pane of the tab of `tab` in the pane `key`, whose pane `all` is `all`. A key with no tab
    /// gets a new tab with the name and the persons that `name` gives and the pane that `make`
    /// gives, unless the pane holds [`TABS_MAX`] tabs beside `all`: then none. The flag is `true`
    /// for a new tab.
    pub(crate) fn tab(
        &mut self,
        key: &PaneKey,
        all: PaneId,
        tab: &TabKey,
        name: impl FnOnce() -> (String, Vec<String>),
        make: impl FnOnce(&PaneKey) -> PaneId,
    ) -> Option<(PaneId, bool)> {
        if let Some(pane) = self.of(key, all).pane_of(tab) {
            return Some((pane, false));
        }
        if self.of(key, all).tabs.len() > TABS_MAX {
            return None;
        }
        let id = self.next_id();
        let pane = make(&tab_key_of(key, tab.clone()));
        let (name, persons) = name();
        self.of(key, all).tabs.push(Tab {
            id,
            key: Some(tab.clone()),
            name,
            world: tab.world,
            persons,
            pane,
        });
        Some((pane, true))
    }

    /// Exchanges the panes of `owner` with the names `old` and `new`, with their tabs.
    pub(crate) fn swap(&mut self, owner: &Owner, old: &BlockName, new: &BlockName) {
        let moved: Vec<_> = self
            .panes
            .extract_if(|key, _| key.owner == *owner && swapped(&key.block, old, new).is_some())
            .collect();
        for (mut key, tabs) in moved {
            if let Some(block) = swapped(&key.block, old, new) {
                key.block = block.clone();
            }
            self.panes.insert(key, tabs);
        }
    }

    /// Gives each pane and each tab that names the world `from` the key that names the world
    /// `to`, as [`moved_key`] says.
    pub(crate) fn move_world(&mut self, from: WorldId, to: WorldId) {
        let moved: Vec<_> = self
            .panes
            .extract_if(|key, _| moved_key(key, from, to).is_some())
            .collect();
        for (key, tabs) in moved {
            self.panes
                .insert(moved_key(&key, from, to).unwrap_or(key), tabs);
        }
        for tab in self.panes.values_mut().flat_map(|pane| &mut pane.tabs) {
            tab.key = tab.key.take().map(|key| moved_tab(key, from, to));
            if tab.world == Some(from) {
                tab.world = Some(to);
            }
        }
    }

    /// The panes `all` of the panes that hold a tab of `world`.
    pub(crate) fn alls_of(&self, world: WorldId) -> Vec<PaneId> {
        let holds = |pane: &&PaneTabs| pane.tabs.iter().any(|tab| tab.world == Some(world));
        let panes = self.panes.values().filter(holds);
        panes.map(|pane| pane.tabs[0].pane).collect()
    }

    /// Records `layout` with the id `id` as the layout of the tabs. When the id differs from the id
    /// recorded last, drops each tab beside `all` of each pane whose output is not [`unchanged`],
    /// and gives the panes of the dropped tabs and the panes `all` that lost their tabs. `renames`
    /// are the renames of blocks that led from the layout recorded last to `layout`.
    pub(crate) fn keep_layout(
        &mut self,
        id: LayoutId,
        layout: &Layout,
        renames: &[Rename],
    ) -> (Vec<PaneId>, Vec<PaneId>) {
        if self.layout.as_ref().is_some_and(|(held, _)| *held == id) {
            return (Vec::new(), Vec::new());
        }
        let before = self.layout.replace((id, layout.clone()));
        let before = before.as_ref().map(|(_, before)| before);
        let lost = self.panes.extract_if(|key, _| {
            !before.is_some_and(|old| {
                let was = name_before(&key.block, renames);
                unchanged(old, layout, was, &key.block)
            })
        });
        let mut dropped = Vec::new();
        let mut alls = Vec::new();
        for (_, tabs) in lost {
            let mut each = tabs.tabs.into_iter();
            if let Some(all) = each.next() {
                alls.push(all.pane);
            }
            dropped.extend(each.map(|tab| tab.pane));
        }
        (dropped, alls)
    }
}
