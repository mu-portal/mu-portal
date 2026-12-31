//! The names of the streams of the lines that the client got, which a client offers while the
//! player writes what an output shows or leaves out, and the sets of streams that one line had.

use std::collections::VecDeque;

use mu_client::WorldId;
use mu_config::stream::StreamName;

/// The most names that the core keeps.
const SEEN_MAX: usize = 64;

/// The most sets that the core keeps, each with its world.
const SETS_MAX: usize = 256;

/// The streams of the lines, seen last, with no internal stream.
#[derive(Debug, Default)]
pub(crate) struct SeenStreams {
    /// Each name one time, the one seen last at the back.
    names: VecDeque<String>,
    /// Each set of a world one time, its names sorted. The set seen last is at the back.
    sets: VecDeque<(WorldId, Vec<StreamName>)>,
}

/// Puts `item` at the back of `list`, which holds at most `limit` items: an item that is there
/// moves, and else the oldest goes at the limit.
fn keep<T, Q>(list: &mut VecDeque<T>, item: &Q, limit: usize)
where
    T: PartialEq<Q>,
    Q: ToOwned<Owned = T> + ?Sized,
{
    if list.back().is_some_and(|last| last == item) {
        return;
    }
    if let Some(at) = list.iter().position(|held| held == item) {
        list.remove(at);
    } else if list.len() == limit {
        list.pop_front();
    }
    list.push_back(item.to_owned());
}

impl SeenStreams {
    /// Takes the streams of a line of `world`. Says whether their set is new for `world`.
    pub(crate) fn see(&mut self, world: WorldId, streams: &[StreamName]) -> bool {
        let mut set: Vec<StreamName> = streams
            .iter()
            .filter(|name| !name.is_internal())
            .cloned()
            .collect();
        for name in &set {
            keep(&mut self.names, name.as_str(), SEEN_MAX);
        }
        if set.is_empty() {
            return false;
        }
        set.sort();
        let seen = (world, set);
        let new = !self.sets.contains(&seen);
        keep(&mut self.sets, &seen, SETS_MAX);
        new
    }

    /// Gives the sets of the world `from` to the world `to`. A set that `to` has too stays one
    /// time.
    pub(crate) fn move_world(&mut self, from: WorldId, to: WorldId) {
        for (world, set) in std::mem::take(&mut self.sets) {
            let world = if world == from { to } else { world };
            keep(&mut self.sets, &(world, set), SETS_MAX);
        }
    }

    /// The names in their order as text.
    pub(crate) fn sorted(&self) -> Vec<String> {
        let mut names: Vec<String> = self.names.iter().cloned().collect();
        names.sort();
        names
    }

    /// The sets of the lines of `world`.
    pub(crate) fn sets_of(&self, world: WorldId) -> Vec<Vec<StreamName>> {
        self.sets
            .iter()
            .filter(|(held, _)| *held == world)
            .map(|(_, set)| set.clone())
            .collect()
    }
}
