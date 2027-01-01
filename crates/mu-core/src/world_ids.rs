//! The id of each world that the engine knows. The journal makes and stores each id.

use std::collections::HashMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use ulid::Ulid;

use crate::journal::{Journal, JournalError};
use crate::world_name::WorldName;

/// The id of one world. The engine, the session and the scripts of the world share one cell, so
/// each of them reads the same id after a restore of the journal.
#[derive(Debug)]
pub struct IdCell {
    /// A rename gives the new name a cell of its own, so the name of a cell never changes.
    world: WorldName,
    id: Mutex<Ulid>,
}

impl IdCell {
    /// A new cell of `world` that holds `id`. Only a registry that holds the cell changes it, after a
    /// restore.
    #[must_use]
    pub fn fixed(world: WorldName, id: Ulid) -> Arc<Self> {
        Arc::new(Self {
            world,
            id: Mutex::new(id),
        })
    }

    /// The name that the cell is for.
    #[must_use]
    pub const fn world(&self) -> &WorldName {
        &self.world
    }

    /// The id of the world now.
    #[must_use]
    pub fn get(&self) -> Ulid {
        *self.id.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn set(&self, id: Ulid) {
        *self.id.lock().unwrap_or_else(PoisonError::into_inner) = id;
    }
}

/// What a read of the ids after a restore gave. Both lists are in the order of the names.
#[derive(Debug, Default)]
#[must_use = "no world can connect while an id failed"]
pub struct Refreshed {
    /// The worlds whose id changed.
    pub changed: Vec<WorldName>,
    /// The worlds whose id the journal could not give, each with its error. They keep the id of
    /// before the restore.
    pub failed: Vec<(WorldName, JournalError)>,
}

/// The cell of each world that the engine knows, by the name of the world.
pub struct WorldIds {
    journal: Arc<dyn Journal>,
    cells: Mutex<HashMap<WorldName, Arc<IdCell>>>,
    /// The id of each name of the journal, from one read of the journal, or none when the next
    /// call of `held` must read the journal again. Only a name with no cell is read there.
    stored: Mutex<Option<HashMap<WorldName, Ulid>>>,
    /// Held from the read of the journal to the insert of a new cell, and for a whole refresh.
    /// So a refresh after a restore reads each cell that an add made with an id of before the
    /// restore.
    adding: Mutex<()>,
}

impl WorldIds {
    /// A registry with no world, which asks `journal` for each id.
    #[must_use]
    pub fn new(journal: Arc<dyn Journal>) -> Self {
        Self {
            journal,
            cells: Mutex::default(),
            stored: Mutex::default(),
            adding: Mutex::default(),
        }
    }

    /// The journal that makes the ids.
    #[must_use]
    pub fn journal(&self) -> &Arc<dyn Journal> {
        &self.journal
    }

    fn lock(&self) -> MutexGuard<'_, HashMap<WorldName, Arc<IdCell>>> {
        self.cells.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// The cell of `world`. For a name with no cell, the registry asks the journal for the id
    /// first, and the journal makes one for a name that it does not know.
    ///
    /// # Errors
    ///
    /// [`JournalError`] when the journal cannot store the id. The name then has no cell.
    pub fn cell(&self, world: &WorldName) -> Result<Arc<IdCell>, JournalError> {
        if let Some(cell) = self.known(world) {
            return Ok(cell);
        }
        // The journal can write to the disk here, so the lock of the cells is not held. The
        // lock of an add is: a refresh then runs before this read or after the insert.
        let _adding = self.adding.lock().unwrap_or_else(PoisonError::into_inner);
        let id = self.journal.world_id(world)?;
        let mut cells = self.lock();
        let cell = cells
            .entry(world.clone())
            .or_insert_with(|| IdCell::fixed(world.clone(), id));
        Ok(Arc::clone(cell))
    }

    /// The cell of `world`, or none for a name with no cell. It asks the journal nothing.
    #[must_use]
    pub fn known(&self, world: &WorldName) -> Option<Arc<IdCell>> {
        self.lock().get(world).cloned()
    }

    /// The id of `world`, or none for a name with no cell. It asks the journal nothing.
    #[must_use]
    pub fn get(&self, world: &WorldName) -> Option<Ulid> {
        self.lock().get(world).map(|cell| cell.get())
    }

    /// The id of `world`, also for a world that left the list: the journal keeps the id of each
    /// name that it knows. A name with a cell asks the journal nothing. A name with no cell asks
    /// the journal one time after each world that leaves the list, each rename and each restore,
    /// and not for each call. It gives none for a name that the journal does not know. A journal
    /// that cannot read gives none with a warning in the log, and the next call asks it again.
    #[must_use]
    pub fn held(&self, world: &WorldName) -> Option<Ulid> {
        if let Some(id) = self.get(world) {
            return Some(id);
        }
        let mut stored = self.stored.lock().unwrap_or_else(PoisonError::into_inner);
        if stored.is_none() {
            match self.journal.worlds() {
                Ok(worlds) => {
                    *stored = Some(worlds.into_iter().map(|(id, name)| (name, id)).collect());
                }
                Err(error) => {
                    tracing::warn!(mu.world.name = %world, "the id of the world is not known: {}", error.cause());
                }
            }
        }
        stored.as_ref()?.get(world).copied()
    }

    /// Makes the next call of `held` read the journal again.
    fn forget_stored(&self) {
        *self.stored.lock().unwrap_or_else(PoisonError::into_inner) = None;
    }

    /// Moves the id of `old` to the name `new` in the journal, as [`Journal::rename_world`] does.
    /// A call of `held` for a name with no cell waits for the move and then reads the journal
    /// again, so no name keeps an id of before the move.
    ///
    /// # Errors
    ///
    /// The error of the journal. The journal then holds each id as before.
    pub fn rename(&self, old: &WorldName, new: &WorldName) -> Result<(), JournalError> {
        let mut stored = self.stored.lock().unwrap_or_else(PoisonError::into_inner);
        let renamed = self.journal.rename_world(old, new);
        *stored = None;
        renamed
    }

    /// Asks the journal for the id of each name again, after a restore put other ids into the
    /// journal. A name whose id the journal cannot give keeps its id, with one error in the log.
    pub(crate) fn refresh(&self) -> Refreshed {
        let _adding = self.adding.lock().unwrap_or_else(PoisonError::into_inner);
        let cells: Vec<(WorldName, Arc<IdCell>)> = self
            .lock()
            .iter()
            .map(|(world, cell)| (world.clone(), Arc::clone(cell)))
            .collect();
        let mut changed = Vec::new();
        let mut failed = Vec::new();
        for (world, cell) in cells {
            match self.journal.world_id(&world) {
                Ok(id) if id != cell.get() => {
                    cell.set(id);
                    changed.push(world);
                }
                Ok(_) => {}
                Err(error) => {
                    tracing::error!(mu.world.name = %world, mu.world.id = %cell.get(), "the world keeps its id of before the restore: {}", error.cause());
                    failed.push((world, error));
                }
            }
        }
        self.forget_stored();
        changed.sort();
        failed.sort_by(|(one, _), (other, _)| one.cmp(other));
        Refreshed { changed, failed }
    }

    /// Makes `cell` the cell of `world`.
    pub(crate) fn put(&self, world: &WorldName, cell: Arc<IdCell>) {
        self.lock().insert(world.clone(), cell);
    }

    /// Forgets the cell of `world`, which left the list.
    pub(crate) fn remove(&self, world: &WorldName) {
        // In this order, a read of `held` between the two steps finds the cell.
        self.forget_stored();
        self.lock().remove(world);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::BTreeMap;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{OnceLock, Weak};

    use super::*;
    use crate::event::{Event, NewEvent, Seq};
    use crate::journal::{
        DEFAULT_CAPACITY, MemoryJournal, Opened, Page, SearchPage, SearchRequest,
    };

    fn name(text: &str) -> WorldName {
        text.parse().unwrap()
    }

    fn ids() -> WorldIds {
        WorldIds::new(Arc::new(MemoryJournal::new(DEFAULT_CAPACITY).unwrap()))
    }

    #[test]
    fn a_cell_keeps_its_id() {
        let ids = ids();
        let cell = ids.cell(&name("alpha/aria")).unwrap();
        let id = cell.get();
        assert_eq!(ids.journal().world_id(&name("alpha/aria")).unwrap(), id);
        assert_eq!(ids.get(&name("alpha/aria")), Some(id));
        assert_eq!(ids.get(&name("beta/bryn")), None);
        assert_ne!(ids.cell(&name("beta/bryn")).unwrap().get(), id);
        assert_eq!(cell.get(), id);
    }

    #[test]
    fn a_new_name_asks_the_journal_one_time() {
        let ids = ids();
        let first = ids.cell(&name("alpha/aria")).unwrap();
        // The journal now gives the name `alpha/aria` another id.
        ids.journal()
            .rename_world(&name("alpha/aria"), &name("gamma/gil"))
            .unwrap();
        let second = ids.cell(&name("alpha/aria")).unwrap();
        assert!(Arc::ptr_eq(&first, &second));
        assert_eq!(ids.journal().worlds().unwrap().len(), 1);
    }

    #[test]
    fn a_refresh_gives_the_changed_names() {
        let ids = ids();
        let aria = ids.cell(&name("alpha/aria")).unwrap();
        let bryn = ids.cell(&name("beta/bryn")).unwrap();
        let (old_aria, old_bryn) = (aria.get(), bryn.get());
        assert_eq!(ids.refresh().changed, []);
        // As after a restore: the journal holds another id for the name `alpha/aria`.
        ids.journal()
            .rename_world(&name("alpha/aria"), &name("gamma/gil"))
            .unwrap();
        assert_eq!(ids.refresh().changed, [name("alpha/aria")]);
        assert_ne!(aria.get(), old_aria);
        assert_eq!(ids.get(&name("alpha/aria")), Some(aria.get()));
        assert_eq!(bryn.get(), old_bryn);
    }

    #[test]
    fn a_refresh_gives_the_names_that_failed() {
        let (journal, ids) = watched();
        let names = [name("alpha/aria"), name("beta/bryn")];
        let old = names.each_ref().map(|world| ids.cell(world).unwrap().get());
        journal.fails.store(true, Ordering::SeqCst);
        let refreshed = ids.refresh();
        assert_eq!(refreshed.changed, []);
        let failed: Vec<_> = refreshed.failed.iter().map(|(world, _)| world).collect();
        assert_eq!(failed, [&names[0], &names[1]]);
        assert_eq!(names.each_ref().map(|world| ids.get(world).unwrap()), old);
    }

    #[test]
    fn a_world_that_left_the_list_keeps_its_id() {
        let ids = ids();
        let aria = name("alpha/aria");
        let id = ids.cell(&aria).unwrap().get();
        assert_eq!(ids.held(&aria), Some(id));
        assert_eq!(ids.held(&name("zeta/zed")), None);
        ids.remove(&aria);
        assert_eq!(ids.get(&aria), None);
        assert_eq!(ids.held(&aria), Some(id));
        assert_eq!(ids.held(&name("zeta/zed")), None);
    }

    #[test]
    fn a_name_that_moved_has_no_id() {
        let ids = ids();
        let (aria, ann) = (name("alpha/aria"), name("alpha/ann"));
        let id = ids.cell(&aria).unwrap().get();
        // As a rename does: the old name leaves the list, and then the journal moves the id.
        ids.remove(&aria);
        assert_eq!(ids.held(&aria), Some(id));
        ids.rename(&aria, &ann).unwrap();
        assert_eq!(ids.held(&aria), None);
        assert_eq!(ids.held(&ann), Some(id));
    }

    /// A journal in memory that notes, in each rename, whether its registry holds the lock of
    /// the kept read, and in each read of an id, whether it holds the lock of an add.
    struct Watched {
        journal: MemoryJournal,
        ids: OnceLock<Weak<WorldIds>>,
        was_locked: AtomicBool,
        was_adding: AtomicBool,
        /// Each question for the id of a name fails.
        fails: AtomicBool,
    }

    impl Journal for Watched {
        fn append(&self, event: &NewEvent) -> Result<Event, JournalError> {
            self.journal.append(event)
        }

        fn read(&self, from: Seq, limit: usize) -> Result<Page, JournalError> {
            self.journal.read(from, limit)
        }

        fn read_world(
            &self,
            world: &WorldName,
            from: Seq,
            limit: usize,
        ) -> Result<Vec<Event>, JournalError> {
            self.journal.read_world(world, from, limit)
        }

        fn search(&self, request: &SearchRequest) -> Result<SearchPage, JournalError> {
            self.journal.search(request)
        }

        fn rename_world(&self, old: &WorldName, new: &WorldName) -> Result<(), JournalError> {
            let ids = self.ids.get().and_then(Weak::upgrade).unwrap();
            self.was_locked
                .store(ids.stored.try_lock().is_err(), Ordering::SeqCst);
            self.journal.rename_world(old, new)
        }

        fn world_id(&self, world: &WorldName) -> Result<Ulid, JournalError> {
            // No registry yet: the test itself asks for an id.
            if let Some(ids) = self.ids.get().and_then(Weak::upgrade) {
                self.was_adding
                    .store(ids.adding.try_lock().is_err(), Ordering::SeqCst);
            }
            if self.fails.load(Ordering::SeqCst) {
                return Err(JournalError::Failed("the disk is full".into()));
            }
            self.journal.world_id(world)
        }

        fn worlds(&self) -> Result<BTreeMap<Ulid, WorldName>, JournalError> {
            self.journal.worlds()
        }

        fn open(&self, from: Seq, limit: usize) -> Result<Opened, JournalError> {
            self.journal.open(from, limit)
        }

        fn set_streams(
            &self,
            world: &WorldName,
            change: &crate::journal::StreamsChange,
        ) -> Result<(), JournalError> {
            self.journal.set_streams(world, change)
        }

        fn stream_rules(
            &self,
            world: &WorldName,
        ) -> Result<Option<crate::journal::Fingerprint>, JournalError> {
            self.journal.stream_rules(world)
        }

        fn stream_versions(&self) -> &crate::journal::StreamVersions {
            self.journal.stream_versions()
        }

        fn last(&self) -> Seq {
            self.journal.last()
        }

        fn journal_id(&self) -> Ulid {
            self.journal.journal_id()
        }
    }

    /// A registry on a watched journal.
    fn watched() -> (Arc<Watched>, Arc<WorldIds>) {
        let journal = Arc::new(Watched {
            journal: MemoryJournal::new(DEFAULT_CAPACITY).unwrap(),
            ids: OnceLock::new(),
            was_locked: AtomicBool::new(false),
            was_adding: AtomicBool::new(false),
            fails: AtomicBool::new(false),
        });
        let ids = Arc::new(WorldIds::new(Arc::clone(&journal) as Arc<dyn Journal>));
        journal.ids.set(Arc::downgrade(&ids)).unwrap();
        (journal, ids)
    }

    #[test]
    fn a_new_cell_keeps_a_refresh_out_while_it_asks_the_journal() {
        let (journal, ids) = watched();
        ids.cell(&name("alpha/aria")).unwrap();
        assert!(journal.was_adding.load(Ordering::SeqCst));
    }

    #[test]
    fn a_refresh_keeps_a_new_cell_out_while_it_asks_the_journal() {
        let (journal, ids) = watched();
        ids.cell(&name("alpha/aria")).unwrap();
        journal.was_adding.store(false, Ordering::SeqCst);
        assert_eq!(ids.refresh().changed, []);
        assert!(journal.was_adding.load(Ordering::SeqCst));
    }

    #[test]
    fn a_rename_holds_the_kept_read_while_the_journal_moves_the_id() {
        let (journal, ids) = watched();
        let (aria, ann) = (name("alpha/aria"), name("alpha/ann"));
        let id = ids.journal().world_id(&aria).unwrap();
        assert_eq!(ids.held(&aria), Some(id));
        ids.rename(&aria, &ann).unwrap();
        assert!(journal.was_locked.load(Ordering::SeqCst));
        assert_eq!(ids.held(&ann), Some(id));
    }

    #[test]
    fn a_refresh_reads_the_ids_of_the_journal_again() {
        let ids = ids();
        let (aria, ann) = (name("alpha/aria"), name("alpha/ann"));
        let id = ids.journal().world_id(&aria).unwrap();
        assert_eq!(ids.held(&aria), Some(id));
        // As after a restore: the journal holds the id under another name.
        ids.journal().rename_world(&aria, &ann).unwrap();
        assert_eq!(ids.refresh().changed, []);
        assert_eq!(ids.held(&aria), None);
        assert_eq!(ids.held(&ann), Some(id));
    }
}
