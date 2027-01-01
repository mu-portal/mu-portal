//! The renames of blocks: the panes that swap with each one, and the renames of a configuration.

use mu_config::layout::{BlockName, Change, Layout};
use mu_proto::LayoutStep;

use crate::edge::{Owner, PaneKey};
use crate::state::State;
use crate::state::session::World;

/// The old and the new name of a rename.
pub(crate) type Rename = (BlockName, BlockName);

/// A rename for the panes of one owner.
pub(crate) struct Move {
    rename: Rename,
    /// The layout that the rename changed, or none for a rename that this one takes back.
    layout: Option<String>,
    /// The place of the rename in all renames of the layout, for one that the server does not
    /// have yet.
    ahead: Option<usize>,
}

impl Move {
    /// A rename of the layout `layout` that the server has.
    pub(crate) fn of(layout: &str, rename: Rename) -> Self {
        Self {
            rename,
            layout: Some(layout.to_owned()),
            ahead: None,
        }
    }

    /// The moves that take `renames` back.
    pub(crate) fn back(renames: &[Rename]) -> impl Iterator<Item = Self> + use<> {
        between(renames, &[]).into_iter().map(|rename| Self {
            rename,
            layout: None,
            ahead: None,
        })
    }
}

/// The renames that lead from a screen with the renames `from` to one with the renames `to`, where
/// both lists count from the same layout.
pub(crate) fn between(from: &[Rename], to: &[Rename]) -> Vec<Rename> {
    let common = from.iter().zip(to).take_while(|(a, b)| a == b).count();
    let back = from[common..].iter().rev();
    back.map(|(old, new)| (new.clone(), old.clone()))
        .chain(to[common..].iter().cloned())
        .collect()
}

/// The fewest renames that move each block from its first name to its last one. A chain is one
/// pair. Blocks that change places go through a free name, as a swap does.
pub(crate) fn net(renames: &[Rename]) -> Vec<Rename> {
    // Each name of the renames, with the first name of the block that it holds now.
    let mut held: Vec<(&BlockName, Option<&BlockName>)> = Vec::new();
    for (old, new) in renames {
        if !held.iter().any(|(name, _)| *name == old) {
            held.push((old, Some(old)));
        }
        if !held.iter().any(|(name, _)| *name == new) {
            held.push((new, None));
        }
        let block = held
            .iter_mut()
            .find(|(name, _)| *name == old)
            .and_then(|(_, block)| block.take());
        if let Some((_, place)) = held.iter_mut().find(|(name, _)| *name == new) {
            *place = block;
        }
    }
    let mut moves: Vec<(&BlockName, &BlockName)> = held
        .iter()
        .filter_map(|(name, block)| block.map(|first| (first, *name)))
        .filter(|(first, last)| first != last)
        .collect();
    let first_place = |name: &BlockName| held.iter().position(|(each, _)| *each == name);
    moves.sort_by_key(|(first, _)| first_place(first));
    let mut net = Vec::new();
    while !moves.is_empty() {
        let free = |name: &BlockName| !moves.iter().any(|(from, _)| *from == name);
        if let Some(at) = moves.iter().position(|(_, to)| free(to)) {
            let (from, to) = moves.remove(at);
            net.push((from.clone(), to.clone()));
            continue;
        }
        // Each move waits for another one, so one block steps aside, to a name that ends with no
        // block. A name of a block that stays is never free.
        let empty = held
            .iter()
            .find(|(name, block)| block.is_none() && free(name));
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
/// blocks of that one, so it counts only for an owner that showed it, as one of `shown`. With no
/// path of steps, there are none.
pub(crate) fn path(
    steps: &[LayoutStep],
    held: Option<&str>,
    new: &str,
    name: &str,
    shown: &[String],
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
        if step.version_before.is_empty() && !shown.contains(&step.started_from) {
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
        .filter(|step| step.started_from == name || shown.contains(&step.started_from))
        .flat_map(|step| &step.renames);
    renames
        .filter_map(|each| {
            Some((
                BlockName::new(&each.from).ok()?,
                BlockName::new(&each.to).ok()?,
            ))
        })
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
            .chain(worlds.map(|world| Owner::World(world.id())))
            .collect();
        for (_, key, ..) in self.panes.iter() {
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

    /// The name of the world whose layout is the layout of the panes of `owner`.
    fn world_of(&self, owner: &Owner) -> Option<&str> {
        match owner {
            Owner::World(world) => self.session.name_of(*world),
            Owner::Client => None,
            Owner::Worlds(_) => self.focused_name(),
        }
    }

    /// Runs `change`, which puts another layout on the screen, and swaps the panes of each owner of
    /// `swaps` as its moves say. A change of the layout on the screen that is only these renames
    /// keeps the tabs.
    pub(crate) fn relayout(
        &mut self,
        swaps: &[(Owner, Vec<Move>)],
        change: impl FnOnce(&mut Self),
    ) {
        if swaps.iter().all(|(_, moves)| moves.is_empty()) {
            change(self);
            return;
        }
        self.layout_id();
        let before = self.layout().clone();
        change(self);
        for (owner, moves) in swaps {
            for each in moves {
                self.move_block(owner, each);
            }
        }
        let shown = Owner::of(self.focused());
        let Some((_, moves)) = swaps
            .iter()
            .find(|(owner, moves)| *owner == shown && !moves.is_empty())
        else {
            return;
        };
        let renames: Vec<Rename> = moves.iter().map(|each| each.rename.clone()).collect();
        for (old, new) in &renames {
            self.layouts.swap_fronts(old, new);
        }
        if only_renames(&before, self.layout(), &renames) {
            let world = self.session.focused().map(World::name);
            let id = self.layouts.stamp(world);
            self.tabs.adopt(id, self.layouts.of(world));
        }
    }

    /// Swaps the panes of `owner` as `each` says, unless its block joins a pane.
    fn move_block(&mut self, owner: &Owner, each: &Move) {
        let (old, new) = &each.rename;
        let layout = each.layout.as_deref();
        let swaps = layout.is_none_or(|layout| !self.joins(owner, layout, old, new));
        if swaps {
            self.swap_block(owner, old, new);
        }
        if let (Some(layout), Some(number)) = (layout, each.ahead) {
            self.layouts
                .record_ahead(owner, layout, number, &each.rename, swaps);
        }
    }

    /// Whether the block that the layout `layout` renamed from `old` to `new` joins the pane of
    /// `new` as it is. That is so for a shared pane with lines that another layout has under the
    /// name `new`, because a swap would take those lines from it. A rename that takes back one that
    /// the server does not have does what that one did.
    fn joins(&self, owner: &Owner, layout: &str, old: &BlockName, new: &BlockName) -> bool {
        let Owner::Worlds(worlds) = owner else {
            return false;
        };
        if let Some(swapped) = self.layouts.swapped_back(owner, layout, old, new) {
            return !swapped;
        }
        let key = PaneKey {
            owner: owner.clone(),
            block: new.clone(),
            tab: None,
        };
        let pane = self.panes.id(&key).and_then(|id| self.panes.bounds(id));
        pane.is_some_and(|bounds| bounds.newest.is_some())
            && self.layouts.another_has(layout, worlds, new)
    }

    /// Gives the panes, the tabs and the notices of the block `old` of `owner` to the block `new`,
    /// and those of `new` to `old`.
    fn swap_block(&mut self, owner: &Owner, old: &BlockName, new: &BlockName) {
        self.panes.swap(owner, old, new);
        self.tabs.swap(owner, old, new);
        self.notices.swap(owner, old, new);
        let key = |block: &BlockName| PaneKey {
            owner: owner.clone(),
            block: block.clone(),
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
        let choice = self.layouts.choice(self.focused_name());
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
        let first = self.layouts.first_ahead(name, renames.len());
        let moves = || {
            let each = renames.iter().enumerate();
            each.map(|(at, rename)| Move {
                ahead: Some(first + at),
                ..Move::of(name, rename.clone())
            })
            .collect()
        };
        let swaps: Vec<_> = owners.into_iter().map(|owner| (owner, moves())).collect();
        self.relayout(&swaps, change);
    }
}

/// The name with `old` and `new` exchanged, or none for a third name.
pub(crate) fn swapped<'a>(
    block: &BlockName,
    old: &'a BlockName,
    new: &'a BlockName,
) -> Option<&'a BlockName> {
    if block == old {
        Some(new)
    } else if block == new {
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
        let block_name = |text: &str| BlockName::new(text).expect("a name");
        renames
            .iter()
            .map(|(a, b)| (block_name(a), block_name(b)))
            .collect()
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
    fn a_chain_is_one_pair_and_a_swap_keeps_its_temporary_name() {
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
    fn a_swap_steps_aside_to_a_name_that_holds_no_block() {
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
        assert_eq!(
            path(&steps, Some("1"), "2", "mine", &["mine".to_owned()]),
            []
        );
        let taken = pairs(&[("a", "b")]);
        assert_eq!(
            path(&steps, Some("1"), "2", "mine", &["other".to_owned()]),
            taken
        );
    }

    #[test]
    fn a_path_needs_each_step_from_the_held_version() {
        let steps = [
            step("1", "2", &[("a", "b")]),
            step("2", "3", &[]),
            step("3", "4", &[("b", "c")]),
        ];
        let both = pairs(&[("a", "b"), ("b", "c")]);
        assert_eq!(
            path(&steps, Some("1"), "4", "mine", &["mine".to_owned()]),
            both
        );
        assert_eq!(
            path(&steps, Some("3"), "4", "mine", &["mine".to_owned()]),
            pairs(&[("b", "c")])
        );
        assert_eq!(
            path(&steps, Some("4"), "4", "mine", &["mine".to_owned()]),
            []
        );
        assert_eq!(
            path(&steps, Some("0"), "4", "mine", &["mine".to_owned()]),
            []
        );
        assert_eq!(
            path(&steps[1..], Some("1"), "4", "mine", &["mine".to_owned()]),
            []
        );
    }

    #[test]
    fn a_step_of_a_new_file_counts_only_from_its_layout() {
        let steps = [step("", "1", &[("a", "b")])];
        assert_eq!(
            path(&steps, None, "1", "mine", &["mine".to_owned()]),
            pairs(&[("a", "b")])
        );
        assert_eq!(path(&steps, None, "1", "mine", &["other".to_owned()]), []);
    }
}
