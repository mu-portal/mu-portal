//! The worlds that the engine holds now.

use std::collections::BTreeMap;
use std::sync::{Arc, PoisonError, RwLock, RwLockReadGuard, RwLockWriteGuard};

use tokio::sync::{mpsc, watch};

use crate::script::{Hook, Note};
use crate::session::{NewHooks, Published, Request, Settings, WorldStatus};
use crate::world_ids::WorldIds;
use crate::world_name::WorldName;

/// What the engine holds of one listed world.
pub(crate) struct Entry {
    pub(crate) requests: mpsc::UnboundedSender<Request>,
    pub(crate) status: watch::Receiver<WorldStatus>,
    /// The line break and the name settings that the session uses. Only the session writes them.
    pub(crate) published: watch::Receiver<Published>,
    /// Whether the world leaves when it has no connection and no wait.
    pub(crate) retired: bool,
}

impl Entry {
    /// Gives the session `settings`, and ends a retire.
    pub(crate) fn take(&mut self, settings: Settings) {
        self.retired = false;
        // The channel closes only when the session ends, and a listed session ends only when the
        // server stops.
        let _ = self.requests.send(Request::Replace(Box::new(settings)));
    }

    /// Gives the session `hooks` for its next line, or with none only the `notes` to record.
    /// With `applied` and some hooks, the session also records the system line of a swap.
    pub(crate) fn hooks(&self, hooks: Option<Vec<Arc<dyn Hook>>>, notes: Vec<Note>, applied: bool) {
        // As in `take`, the channel is open while the world is listed.
        let _ = self.requests.send(Request::Hooks(NewHooks {
            hooks,
            notes,
            applied,
        }));
    }
}

/// The entry of each listed world, and the count of the changes of the list. Only the session of
/// a world removes its entry, and it does so only while the entry is retired, so one name never
/// has two sessions. No lock is held across an await.
pub(crate) struct Registry {
    worlds: RwLock<BTreeMap<WorldName, Entry>>,
    changes: watch::Sender<u64>,
    /// The id of each listed world. A world that leaves the list loses its cell.
    pub(crate) ids: Arc<WorldIds>,
}

/// The registry that the engine and each session share.
pub(crate) type Router = Arc<Registry>;

impl Registry {
    /// A registry with no world, whose worlds get their ids from `ids`.
    pub(crate) fn new(ids: Arc<WorldIds>) -> Self {
        Self {
            worlds: RwLock::default(),
            changes: watch::Sender::new(0),
            ids,
        }
    }

    pub(crate) fn read(&self) -> RwLockReadGuard<'_, BTreeMap<WorldName, Entry>> {
        self.worlds.read().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn write(&self) -> RwLockWriteGuard<'_, BTreeMap<WorldName, Entry>> {
        self.worlds.write().unwrap_or_else(PoisonError::into_inner)
    }

    /// The command channel of `world`, or none for a world that is not listed.
    pub(crate) fn sender(&self, world: &WorldName) -> Option<mpsc::UnboundedSender<Request>> {
        self.read().get(world).map(|entry| entry.requests.clone())
    }

    /// Whether `world` is listed and retired.
    pub(crate) fn is_retired(&self, world: &WorldName) -> bool {
        self.read().get(world).is_some_and(|entry| entry.retired)
    }

    /// Removes the entry of `world` if it is retired, and tells whether it did.
    pub(crate) fn leave(&self, world: &WorldName) -> bool {
        let mut worlds = self.write();
        let retired = worlds.get(world).is_some_and(|entry| entry.retired);
        if retired {
            worlds.remove(world);
            self.ids.remove(world);
            drop(worlds);
            self.changed();
        }
        retired
    }

    /// Counts one change of the list.
    pub(crate) fn changed(&self) {
        self.changes.send_modify(|count| *count += 1);
    }

    /// The count of the changes of the list, and each later one.
    pub(crate) fn changes(&self) -> watch::Receiver<u64> {
        self.changes.subscribe()
    }
}
