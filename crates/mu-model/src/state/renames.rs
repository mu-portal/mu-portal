//! The renames of blocks: the panes that swap with each one, and the renames of a configuration.

use mu_config::layout::{BlockId, Change, Layout};
use mu_proto::LayoutStep;

use crate::edge::{Owner, PaneKey};
use crate::state::State;

/// The old and the new id of a rename.
pub(crate) type Rename = (BlockId, BlockId);

/// The renames that lead from a screen with the renames `from` to one with the renames `to`, where
/// both lists count from the same layout.
pub(crate) fn between(from: &[Rename], to: &[Rename]) -> Vec<Rename> {
    let common = from.iter().zip(to).take_while(|(a, b)| a == b).count();
    let back = from[common..].iter().rev();
    back.map(|(old, new)| (new.clone(), old.clone()))
        .chain(to[common..].iter().cloned())
        .collect()
}

/// The fewest renames that move each block from its first id to its last one. A chain is one
/// pair. Blocks that change places go through a free id, as a swap does.
pub(crate) fn net(renames: &[Rename]) -> Vec<Rename> {
    // Each id of the renames, with the first id of the block that it holds now.
    let mut held: Vec<(&BlockId, Option<&BlockId>)> = Vec::new();
    for (old, new) in renames {
        if !held.iter().any(|(id, _)| *id == old) {
            held.push((old, Some(old)));
        }
        if !held.iter().any(|(id, _)| *id == new) {
            held.push((new, None));
        }
        let block = held
            .iter_mut()
            .find(|(id, _)| *id == old)
            .and_then(|(_, block)| block.take());
        if let Some((_, place)) = held.iter_mut().find(|(id, _)| *id == new) {
            *place = block;
        }
    }
    let mut moves: Vec<(&BlockId, &BlockId)> = held
        .iter()
        .filter_map(|(id, block)| block.map(|first| (first, *id)))
        .filter(|(first, last)| first != last)
        .collect();
    let first_place = |id: &BlockId| held.iter().position(|(each, _)| *each == id);
    moves.sort_by_key(|(first, _)| first_place(first));
    let mut net = Vec::new();
    while !moves.is_empty() {
        let free = |id: &BlockId| !moves.iter().any(|(from, _)| *from == id);
        if let Some(at) = moves.iter().position(|(_, to)| free(to)) {
            let (from, to) = moves.remove(at);
            net.push((from.clone(), to.clone()));
            continue;
        }
        // Each move waits for another one, so one block steps aside, to an id that ends with no
        // block. An id of a block that stays is never free.
        let empty = held.iter().find(|(id, block)| block.is_none() && free(id));
        let Some((aside, _)) = empty else {
            break;
        };
        let aside = *aside;
        let (from, _) = moves[0];
        net.push((from.clone(), aside.clone()));
        moves[0].0 = aside;
    }
    net
}

/// The renames of the steps that lead from the version `held` of the layout `name` to its version
/// `new`. `steps` holds the oldest first. A step that started from another layout renames the
/// blocks of that one, so it counts only for a screen that showed it, as `shown`. With no path of
/// steps, there are none.
pub(crate) fn path(
    steps: &[LayoutStep],
    held: Option<&str>,
    new: &str,
    name: &str,
    shown: &str,
) -> Vec<Rename> {
    let mut version = new;
    let mut passed = Vec::new();
    for step in steps.iter().rev() {
        if held == Some(version) {
            break;
        }
        if version.is_empty() || step.version != version {
            continue;
        }
        if step.version_before.is_empty() && step.started_from != shown {
            return Vec::new();
        }
        passed.push(step);
        version = &step.version_before;
        if version.is_empty() {
            break;
        }
    }
    if !version.is_empty() && held != Some(version) {
        return Vec::new();
    }
    let renames = passed
        .iter()
        .rev()
        .filter(|step| step.started_from == name || step.started_from == shown)
        .flat_map(|step| &step.renames);
    renames
        .filter_map(|each| Some((BlockId::new(&each.from).ok()?, BlockId::new(&each.to).ok()?)))
        .collect()
}

/// Whether `after` is `before` with nothing but the renames `renames`, or `before` is `after` with
/// nothing but those renames taken back.
fn only_renames(before: &Layout, after: &Layout, renames: &[Rename]) -> bool {
    let apply = |layout: &Layout, renames: Vec<Rename>| {
        renames
            .into_iter()
            .try_fold(layout.clone(), |layout, each| {
                let (old, new) = each;
                layout
                    .apply(Change::Rename(old, new))
                    .ok()
                    .map(|changed| changed.layout)
            })
    };
    apply(before, renames.to_vec()).as_ref() == Some(after)
        || apply(after, between(renames, &[])).as_ref() == Some(before)
}

impl State {
    /// The owners of panes and editors whose layout is the layout `name`.
    pub(crate) fn owners_of(&self, name: &str) -> Vec<Owner> {
        let owners = self.owners();
        owners
            .into_iter()
            .filter(|owner| self.layouts_of(owner).iter().any(|each| each == name))
            .collect()
    }

    /// Each owner that can hold a pane or an editor: no world, each world, and each set of worlds
    /// that has a pane.
    pub(crate) fn owners(&self) -> Vec<Owner> {
        // A world that left the list keeps its panes, so it is an owner too.
        let worlds = self.session.worlds();
        let mut owners: Vec<Owner> = std::iter::once(Owner::Client)
            .chain(worlds.map(|world| Owner::World(world.id().to_owned())))
            .collect();
        for (_, key, _) in self.panes.iter() {
            if key.owner.is_shared() && !owners.contains(&key.owner) {
                owners.push(key.owner.clone());
            }
        }
        owners
    }

    /// The names of the layouts of the panes of `owner`: that of its world, or for a shared owner
    /// each layout in use that has its list of worlds.
    pub(crate) fn layouts_of(&self, owner: &Owner) -> Vec<String> {
        match owner {
            Owner::Worlds(worlds) => {
                let names = self.layouts.names_with(worlds);
                names.into_iter().map(str::to_owned).collect()
            }
            Owner::Client | Owner::World(_) => vec![self.layout_name_of(owner).to_owned()],
        }
    }

    /// The name of the layout of the panes of `owner`.
    pub(crate) fn layout_name_of(&self, owner: &Owner) -> &str {
        self.layouts.name_of(self.world_of(owner))
    }

    /// The world whose layout is the layout of the panes of `owner`.
    fn world_of<'a>(&'a self, owner: &'a Owner) -> Option<&'a str> {
        match owner {
            Owner::World(world) => Some(world.as_str()),
            Owner::Client => None,
            Owner::Worlds(_) => self.focused(),
        }
    }

    /// Runs `change`, which puts another layout on the screen, and swaps the panes of each owner of
    /// `swaps` as its renames say. A change of the layout on the screen that is only these renames
    /// keeps the tabs.
    pub(crate) fn relayout(
        &mut self,
        swaps: &[(Owner, Vec<Rename>)],
        change: impl FnOnce(&mut Self),
    ) {
        if swaps.iter().all(|(_, renames)| renames.is_empty()) {
            change(self);
            return;
        }
        self.layout_id();
        let before = self.layout().clone();
        change(self);
        for (owner, renames) in swaps {
            for (old, new) in renames {
                self.swap_block(owner, old, new);
            }
        }
        let focused = self.focused().map(str::to_owned);
        let shown = focused.clone().map_or(Owner::Client, Owner::World);
        let Some((_, renames)) = swaps
            .iter()
            .find(|(owner, renames)| *owner == shown && !renames.is_empty())
        else {
            return;
        };
        for (old, new) in renames {
            self.layouts.swap_fronts(old, new);
        }
        if only_renames(&before, self.layout(), renames) {
            let id = self.layouts.stamp(focused.as_deref());
            self.tabs.adopt(id);
        }
    }

    /// Gives the panes, the tabs and the notices of the block `old` of `owner` to the block `new`,
    /// and those of `new` to `old`.
    fn swap_block(&mut self, owner: &Owner, old: &BlockId, new: &BlockId) {
        self.panes.swap(owner, old, new);
        self.tabs.swap(owner, old, new);
        self.notices.swap(owner, old, new);
        let key = |id: &BlockId| PaneKey {
            owner: owner.clone(),
            id: id.clone(),
            tab: None,
        };
        self.layouts.record_swap(key(old), key(new));
    }

    /// Takes the renames of a change of the layout `name` that is on the screen and not yet on the
    /// server. Only the owners whose layout the change replaces swap their panes. Another world
    /// with the same layout keeps its old one until a save gives it the new one.
    pub(crate) fn screen_renamed(
        &mut self,
        name: &str,
        renames: &[Rename],
        change: impl FnOnce(&mut Self),
    ) {
        let choice = self.layouts.choice(self.focused());
        let owners = self
            .owners_of(name)
            .into_iter()
            .filter(|owner| self.layouts.choice(self.world_of(owner)) == choice)
            .collect();
        self.layouts.add_ahead(name, renames);
        self.swap_ahead(owners, name, renames, change);
    }

    /// Gives each world of the player layout `name` the layout `layout`, which a save writes, and
    /// swaps the panes of those that did not have it, as `renames` say.
    pub(crate) fn save_to_worlds(&mut self, name: &str, layout: &Layout, renames: &[Rename]) {
        let owners = self
            .owners_of(name)
            .into_iter()
            .filter(|owner| self.layouts.of(self.world_of(owner)) != layout)
            .collect();
        self.swap_ahead(owners, name, renames, |state| {
            state.layouts.show_saved(name, layout);
        });
    }

    /// Records that each owner that shows the layout `name`, and each one whose panes took a
    /// rename of it, followed the version that a save of it wrote.
    pub(crate) fn follow_save(&mut self, name: &str) {
        let mut owners = self.owners_of(name);
        owners.extend(self.layouts.swapped_owners(name));
        for owner in &owners {
            self.layouts.follow(owner, name);
        }
    }

    /// Runs `change`, and swaps the panes of `owners` as `renames` of the layout `name` say.
    fn swap_ahead(
        &mut self,
        owners: Vec<Owner>,
        name: &str,
        renames: &[Rename],
        change: impl FnOnce(&mut Self),
    ) {
        let swaps: Vec<_> = owners
            .into_iter()
            .map(|owner| {
                self.layouts.record_ahead(&owner, name, renames);
                (owner, renames.to_vec())
            })
            .collect();
        self.relayout(&swaps, change);
    }
}

/// The id with `old` and `new` exchanged, or none for a third id.
pub(crate) fn swapped<'a>(id: &BlockId, old: &'a BlockId, new: &'a BlockId) -> Option<&'a BlockId> {
    if id == old {
        Some(new)
    } else if id == new {
        Some(old)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use mu_proto::Rename as Proto;

    use super::*;

    fn pairs(renames: &[(&str, &str)]) -> Vec<Rename> {
        let id = |text: &str| BlockId::new(text).expect("an id");
        renames.iter().map(|(a, b)| (id(a), id(b))).collect()
    }

    fn step(before: &str, after: &str, renames: &[(&str, &str)]) -> LayoutStep {
        LayoutStep {
            started_from: "mine".to_owned(),
            version_before: before.to_owned(),
            version: after.to_owned(),
            renames: renames
                .iter()
                .map(|(from, to)| Proto {
                    from: (*from).to_owned(),
                    to: (*to).to_owned(),
                    ..Proto::default()
                })
                .collect(),
            ..LayoutStep::default()
        }
    }

    #[test]
    fn a_chain_is_one_pair_and_a_swap_keeps_its_temporary_id() {
        assert_eq!(net(&pairs(&[("a", "b"), ("b", "c")])), pairs(&[("a", "c")]));
        assert_eq!(net(&pairs(&[("a", "b"), ("b", "a")])), pairs(&[]));
        let swap = pairs(&[("a", "t"), ("b", "a"), ("t", "b")]);
        assert_eq!(net(&swap), swap);
        let turns = pairs(&[("a", "b"), ("c", "d"), ("b", "e"), ("d", "f")]);
        assert_eq!(net(&turns), pairs(&[("a", "e"), ("c", "f")]));
        let times = |count: usize| {
            (0..count)
                .flat_map(|_| swap.iter().cloned())
                .collect::<Vec<_>>()
        };
        assert_eq!(net(&times(2)), pairs(&[]));
        assert_eq!(net(&times(23)), swap);
    }

    #[test]
    fn a_swap_steps_aside_to_an_id_that_holds_no_block() {
        // The block of `x` ends where it started, so `x` is not free for the swap of `a` and `b`.
        let renames = [("x", "q"), ("q", "x"), ("a", "t"), ("b", "a"), ("t", "b")];
        let expected = pairs(&[("a", "q"), ("b", "a"), ("q", "b")]);
        assert_eq!(net(&pairs(&renames)), expected);
    }

    #[test]
    fn a_save_over_a_layout_renames_no_block_of_the_replaced_one() {
        // The save of `mine` started from `other`, and replaced the file of `mine`.
        let steps = [LayoutStep {
            started_from: "other".to_owned(),
            ..step("1", "2", &[("a", "b")])
        }];
        assert_eq!(path(&steps, Some("1"), "2", "mine", "mine"), []);
        let taken = pairs(&[("a", "b")]);
        assert_eq!(path(&steps, Some("1"), "2", "mine", "other"), taken);
    }

    #[test]
    fn a_path_needs_each_step_from_the_held_version() {
        let steps = [
            step("1", "2", &[("a", "b")]),
            step("2", "3", &[]),
            step("3", "4", &[("b", "c")]),
        ];
        let both = pairs(&[("a", "b"), ("b", "c")]);
        assert_eq!(path(&steps, Some("1"), "4", "mine", "mine"), both);
        assert_eq!(
            path(&steps, Some("3"), "4", "mine", "mine"),
            pairs(&[("b", "c")])
        );
        assert_eq!(path(&steps, Some("4"), "4", "mine", "mine"), []);
        assert_eq!(path(&steps, Some("0"), "4", "mine", "mine"), []);
        assert_eq!(path(&steps[1..], Some("1"), "4", "mine", "mine"), []);
    }

    #[test]
    fn a_step_of_a_new_file_counts_only_from_its_layout() {
        let steps = [step("", "1", &[("a", "b")])];
        assert_eq!(
            path(&steps, None, "1", "mine", "mine"),
            pairs(&[("a", "b")])
        );
        assert_eq!(path(&steps, None, "1", "mine", "other"), []);
    }
}
