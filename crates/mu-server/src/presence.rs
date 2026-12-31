//! What the server knows about the use of each device: whether it is attached, when a person used
//! it last, its current world, and what the person saw. The memory is the truth while the server
//! runs, and [`store`] keeps a copy for the next start. Both keep a world by its id. A report of
//! a client names a world by its id, and [`api`] gives each world of a [`Report`] the name that the
//! list has for that id. An answer gives the name that the journal holds for the id.

pub(crate) mod api;
mod store;
#[cfg(test)]
mod tests;

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use mu_config::DeviceName;
use mu_config::stream::{StreamName, read_up_to};
use mu_core::{Journal, MovedLine, Seq, StreamObserver, Ulid, WorldName};
use mu_identity::key::KeyHash;
use mu_identity::private_file::CopiesStay;
use tokio::sync::{OwnedRwLockWriteGuard, RwLock, RwLockReadGuard, watch};
use tokio_util::sync::CancellationToken;

use store::{Changes, Names, PresenceFile, Saved, Written};

/// The most streams of one world with a position, for the person and for each device.
const STREAMS_MAX: usize = 256;

/// How long a change waits for more changes before the write. The rest of the second is for the
/// disk.
const WRITE_WAIT: Duration = Duration::from_millis(750);

/// The device of a record. A paired device and a client on the host share no record.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub(crate) enum Key {
    /// The clients on the host with this device name.
    Host(DeviceName),
    /// The paired device whose key has this hash.
    Paired(KeyHash),
}

/// Whose position it is.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
enum Owner {
    Person,
    Device(Key),
}

/// The highest event that somebody saw of one stream.
#[derive(Clone, Copy, Debug)]
struct Position {
    seq: u64,
    /// The revision of the last change.
    revision: u64,
}

/// The positions of the streams of each world, by the id of the world.
type Positions = HashMap<Ulid, HashMap<StreamName, Position>>;

/// A world in an answer: the name that the journal holds for its id.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Named {
    pub(crate) name: WorldName,
    pub(crate) id: Ulid,
}

/// The name of each world that the journal holds, by its id.
type Held = BTreeMap<Ulid, WorldName>;

/// The world `id` for an answer, or none for an id that the journal does not hold.
fn named(held: &Held, id: Ulid) -> Option<Named> {
    let name = held.get(&id)?.clone();
    Some(Named { name, id })
}

/// What the server keeps about one device.
#[derive(Clone, Debug, Default)]
struct Record {
    last_used_ms: i64,
    current_world: Option<Ulid>,
    positions: Positions,
}

/// One open call of a client.
struct Client {
    key: Key,
    last_used_ms: i64,
    current_world: Option<Ulid>,
}

/// One report of a client, without the values that no server can use.
#[derive(Clone, Debug, Default)]
pub(crate) struct Report {
    /// The journal of the positions.
    pub(crate) journal: Option<Ulid>,
    pub(crate) used_ago_ms: u64,
    pub(crate) current_world: Option<WorldName>,
    pub(crate) positions: Vec<(WorldName, StreamName, u64)>,
}

/// What the server compares a report with.
pub(crate) struct Known<'a> {
    pub(crate) now_ms: i64,
    pub(crate) journal: &'a dyn Journal,
    /// The id of a world of the list. A world that is not listed has none here.
    pub(crate) id_of: &'a dyn Fn(&WorldName) -> Option<Ulid>,
}

/// The part of a record that a reader gets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Seen {
    pub(crate) is_attached: bool,
    pub(crate) last_used_ms: i64,
    pub(crate) current_world: Option<Named>,
}

/// The state for one reader.
pub(crate) struct Snapshot {
    pub(crate) revision: u64,
    pub(crate) journal: Ulid,
    /// The positions are all positions of the person, and not only the changed ones.
    pub(crate) is_whole: bool,
    pub(crate) records: Vec<(Key, Seen)>,
    pub(crate) positions: Vec<(Named, StreamName, u64)>,
}

/// The last change of the state.
#[derive(Clone, Copy, Debug, Default)]
struct Change {
    revision: u64,
    /// The revision of the last change that a reader needs a whole message for.
    whole: u64,
}

/// The rows that the file does not have yet.
#[derive(Default)]
struct Unsaved {
    records: HashSet<Key>,
    positions: HashSet<(Owner, Ulid, StreamName)>,
    /// The file has the id of another journal, or none.
    journal: bool,
    /// A forget or a revoke ran, so the copies of the file must go. A row of `records`
    /// does not say this, because the device can report again before the write.
    removal: bool,
}

struct Inner {
    journal: Ulid,
    change: Change,
    records: HashMap<Key, Record>,
    clients: HashMap<u64, Client>,
    last_client: u64,
    /// The positions of the person: the highest position of any device.
    person: Positions,
    /// None for a presence with no file.
    unsaved: Option<Unsaved>,
    /// The path of a file that this server cannot use, so `unsaved` is none.
    unusable: Option<PathBuf>,
}

/// The file of the presence, after the open at the start.
pub(crate) struct Saver {
    path: PathBuf,
    /// None before the first report.
    file: Option<PresenceFile>,
    /// The id of each world that the journal held at the start, for the move of a file of the
    /// format 1.
    names: Arc<Names>,
}

/// The presence of one server.
pub(crate) struct Presence {
    inner: Mutex<Inner>,
    /// The path of the file that this presence writes. It is not in `inner`, because a revoke needs
    /// it under the lock of the devices, and a holder of the lock of `inner` can wait for that one.
    file: Option<PathBuf>,
    /// The copies that stayed at the last deletion, as the log names them. A holder of this lock
    /// takes no other one.
    logged: Mutex<Option<String>>,
    changed: watch::Sender<Change>,
    /// Each report holds it for reading. A restore holds it for writing from the last check of the
    /// backup, before the swap of the journal, until the server has the new ids.
    reports: Arc<RwLock<()>>,
}

/// An attached client. A drop ends it.
pub(crate) struct Attached {
    presence: Arc<Presence>,
    client: u64,
}

impl Drop for Attached {
    fn drop(&mut self) {
        self.presence.detach(self.client);
    }
}

impl Attached {
    /// Takes one more report of the client.
    pub(crate) fn report(&self, report: Report, known: &Known<'_>) {
        self.presence.change(|inner, revision| {
            count_report();
            inner.take(self.client, report, known, revision)
        });
    }
}

impl Presence {
    /// A presence in memory for `journal`, with no record.
    pub(crate) fn in_memory(journal: &dyn Journal) -> Self {
        Self::new(Inner {
            journal: journal.journal_id(),
            change: Change::default(),
            records: HashMap::new(),
            clients: HashMap::new(),
            last_client: 0,
            person: HashMap::new(),
            unsaved: None,
            unusable: None,
        })
    }

    fn new(inner: Inner) -> Self {
        Self {
            changed: watch::Sender::new(inner.change),
            reports: Arc::default(),
            inner: Mutex::new(inner),
            file: None,
            logged: Mutex::new(None),
        }
    }

    /// The presence that the file at `path` keeps for `journal`, and what writes it. With no path,
    /// the presence stays in memory. It drops each position that does not fit the journal, and
    /// each value with an id that the journal does not hold. With `paired`, it also drops the
    /// record of each paired device that is not in there. If the file does not open, or the journal
    /// cannot give its worlds, the log gets a warning, and the presence stays in memory.
    pub(crate) fn open(
        path: Option<PathBuf>,
        journal: &dyn Journal,
        paired: Option<&HashSet<KeyHash>>,
    ) -> (Self, Option<Saver>) {
        let mut presence = Self::in_memory(journal);
        let Some(path) = path else {
            return (presence, None);
        };
        let names: Arc<Names> = match journal.worlds() {
            Ok(held) => Arc::new(held.into_iter().map(|(id, name)| (name, id)).collect()),
            Err(error) => {
                tracing::warn!(
                    "the presence of the devices stays in memory, because the journal cannot \
                     give its worlds: {}",
                    error.cause()
                );
                presence.lock().unusable = Some(path);
                return (presence, None);
            }
        };
        let opened = PresenceFile::open(&path, &names).and_then(|file| {
            let saved = file.as_ref().map(PresenceFile::load).transpose()?;
            Ok((file, saved.unwrap_or_default()))
        });
        let (file, saved) = match opened {
            Ok(opened) => opened,
            Err(error) => {
                tracing::warn!("the presence of the devices stays in memory: {error}");
                presence.lock().unusable = Some(path);
                return (presence, None);
            }
        };
        {
            let mut inner = presence.lock();
            inner.unsaved = Some(Unsaved::default());
            inner.load(saved);
            inner.follow(journal, 0);
            if let Some(paired) = paired {
                let gone: Vec<Key> = inner
                    .records
                    .keys()
                    .filter(|key| matches!(key, Key::Paired(hash) if !paired.contains(hash)))
                    .cloned()
                    .collect();
                // The copies stay. A revoke deletes them before it removes the device.
                for key in gone {
                    inner.remove(&key);
                }
            }
        }
        presence.file = Some(path.clone());
        (presence, Some(Saver { path, file, names }))
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Runs `change` with the revision that its change gets, and tells each reader if it gives
    /// true.
    fn change(&self, change: impl FnOnce(&mut Inner, u64) -> bool) {
        let mut inner = self.lock();
        let revision = inner.change.revision + 1;
        if change(&mut inner, revision) {
            inner.change.revision = revision;
            self.changed.send_replace(inner.change);
        }
    }

    /// Attaches a client of the device `key` with its first report. `is_allowed` runs under the
    /// lock of the state. If it gives false, this attaches nothing.
    pub(crate) fn attach(
        self: &Arc<Self>,
        key: Key,
        report: Report,
        known: &Known<'_>,
        is_allowed: impl FnOnce() -> bool,
    ) -> Option<Attached> {
        let mut attached = None;
        self.change(|inner, revision| {
            if !is_allowed() {
                return false;
            }
            count_report();
            inner.last_client += 1;
            let client = inner.last_client;
            attached = Some(client);
            inner.clients.insert(
                client,
                Client {
                    key,
                    last_used_ms: 0,
                    current_world: None,
                },
            );
            inner.gauge();
            inner.take(client, report, known, revision);
            true
        });
        attached.map(|client| Attached {
            presence: Arc::clone(self),
            client,
        })
    }

    fn detach(&self, client: u64) {
        self.change(|inner, _| {
            let Some(client) = inner.clients.remove(&client) else {
                return false;
            };
            inner.gauge();
            inner.settle(&client.key);
            true
        });
    }

    /// Waits until no restore replaces the journal. The caller holds the guard from the read of the
    /// list of the worlds until the presence has the report.
    pub(crate) async fn reporting(&self) -> RwLockReadGuard<'_, ()> {
        self.reports.read().await
    }

    /// Keeps each report out until the guard drops. A restore takes it before the last check of the
    /// backup and the swap of the journal, and holds it until [`Presence::follow`] ended.
    pub(crate) async fn hold_reports(&self) -> OwnedRwLockWriteGuard<()> {
        Arc::clone(&self.reports).write_owned().await
    }

    /// Goes on with the journal that `journal` is now, after a restore. Each reader gets a whole
    /// message, because a restore can give a world another id.
    pub(crate) fn follow(&self, journal: &dyn Journal) {
        self.change(|inner, revision| {
            inner.follow(journal, revision);
            inner.change.whole = revision;
            true
        });
    }

    /// Tells each reader that a world has another name. The state keeps a world by its id, so a
    /// rename moves nothing.
    pub(crate) fn rename(&self) {
        self.change(|inner, revision| {
            inner.change.whole = revision;
            true
        });
    }

    /// Deletes the copies of the file, for a revoke that did not remove its device yet. A file that
    /// the server cannot use keeps its copies. This does not take the lock of the state.
    pub(crate) fn delete_copies(&self) {
        if let Some(path) = &self.file {
            // `remove_device` has the next write try again. The server can stop before that write,
            // so the warning goes out here.
            self.log_copies(&store::delete_copies(path), false);
        }
    }

    /// Logs the copies that stay after a deletion with the result `copies`. A retry logs them only
    /// if the log does not have them yet.
    fn log_copies(&self, copies: &Result<(), CopiesStay>, is_retry: bool) {
        let stay = copies.as_ref().err().map(ToString::to_string);
        let mut logged = self.logged();
        if let Some(text) = &stay
            && !(is_retry && *logged == stay)
        {
            tracing::warn!("a copy of the presence file can still hold a device: {text}");
        }
        *logged = stay;
    }

    fn logged(&self) -> MutexGuard<'_, Option<String>> {
        self.logged.lock().unwrap_or_else(PoisonError::into_inner)
    }

    /// Removes the record of the revoked device `hash`, also with an attached client. `is_paired`
    /// runs under the lock of the state, as in [`Self::attach`]. If it gives true, the record stays.
    /// In each case, the next write deletes the copies of the file.
    pub(crate) fn remove_device(&self, hash: &KeyHash, is_paired: impl FnOnce() -> bool) {
        self.change(|inner, _| {
            // A copy of the file can hold the device also if no record of it exists.
            inner.mark_removal();
            if !is_paired() {
                inner.remove(&Key::Paired(*hash));
            }
            // The task that writes must run also with no removed record.
            true
        });
    }

    /// Removes the record of the clients on the host with the name `name`. It gives false for an
    /// attached one, which stays, and none for a name with no record.
    pub(crate) fn forget(&self, name: &DeviceName) -> Option<bool> {
        let key = Key::Host(name.clone());
        let mut is_gone = None;
        self.change(|inner, _| {
            if !inner.records.contains_key(&key) {
                return false;
            }
            let is_attached = inner.clients.values().any(|client| client.key == key);
            is_gone = Some(!is_attached);
            if is_attached {
                return false;
            }
            inner.mark_removal();
            // The log names a copy that stays for each forget.
            *self.logged() = None;
            inner.remove(&key)
        });
        is_gone
    }

    /// Each record that exists, in no order, with the names of `journal`.
    pub(crate) fn records(&self, journal: &dyn Journal) -> Vec<(Key, Seen)> {
        let held = held_by(journal);
        self.lock().seen(&held)
    }

    /// The state for a reader that saw the state at the revision `seen`, or nothing yet, with the
    /// names of `journal`. It holds no current world and no position for an id that the journal
    /// does not hold.
    pub(crate) fn snapshot(&self, seen: Option<u64>, journal: &dyn Journal) -> Snapshot {
        // The names are read under the lock, so they are the names of this revision: a rename
        // moves the name in the journal first, and it takes this lock to make its revision.
        let inner = self.lock();
        let held = held_by(journal);
        let is_whole = seen.is_none_or(|seen| inner.change.whole > seen);
        let after = if is_whole { None } else { seen };
        Snapshot {
            revision: inner.change.revision,
            journal: inner.journal,
            is_whole,
            records: inner.seen(&held),
            positions: rows(&inner.person)
                .filter(|(.., position)| after.is_none_or(|after| position.revision > after))
                .filter_map(|(world, stream, position)| {
                    Some((named(&held, world)?, stream.clone(), position.seq))
                })
                .collect(),
        }
    }

    /// Writes each change into the file of `saver` until `done`, and then one last time. A failed
    /// write writes one warning until a write works again, and its rows go out with the next
    /// change. A copy that stays after a removal has a warning of its own, as in
    /// [`Self::log_copies`].
    pub(crate) async fn save(&self, saver: Saver, done: CancellationToken) {
        let Saver {
            path,
            mut file,
            names,
        } = saver;
        let mut changed = self.changed.subscribe();
        // The start can drop rows.
        changed.mark_changed();
        let mut rows_warned = false;
        loop {
            let is_last = tokio::select! {
                biased;
                () = done.cancelled() => true,
                _ = changed.changed() => false,
            };
            if !is_last {
                tokio::select! {
                    () = done.cancelled() => {}
                    () = tokio::time::sleep(WRITE_WAIT) => {}
                }
            }
            changed.mark_unchanged();
            let unsaved = self.lock().unsaved(file.is_some());
            if let Some(changes) = unsaved {
                let (target, names) = (path.clone(), Arc::clone(&names));
                let write = tokio::task::spawn_blocking(move || {
                    let written = store::write(&target, &mut file, &names, &changes);
                    (file, changes, written)
                });
                let Ok((back, tried, written)) = write.await else {
                    // The text of a panic can hold a position, so the warning has only the path.
                    tracing::warn!(
                        "a write into {} stopped, so the server keeps the presence only in \
                         memory until its next start",
                        path.display()
                    );
                    return;
                };
                file = back;
                let Written { rows, copies } = written;
                if let Err(error) = &rows {
                    self.lock().put_back(tried);
                    if !rows_warned {
                        tracing::warn!("the server cannot keep the presence: {error}");
                    }
                }
                rows_warned = rows.is_err();
                if let Some(copies) = &copies {
                    self.log_copies(copies, true);
                    if copies.is_err() {
                        self.lock().mark_removal();
                    }
                }
            }
            if is_last {
                return;
            }
        }
    }
}

impl StreamObserver for Presence {
    /// Keeps each line that somebody read as a read line in its new streams.
    fn on_moved(&self, world: Ulid, lines: &[MovedLine]) {
        self.change(|inner, revision| inner.on_moved(world, lines, revision));
    }
}

/// Counts one report that the server took.
fn count_report() {
    tracing::event!(
        target: mu_core::METRICS_TARGET,
        tracing::Level::INFO,
        "monotonic_counter.mu.presence.reports" = 1_u64,
    );
}

/// Each position of `positions`.
fn rows(positions: &Positions) -> impl Iterator<Item = (Ulid, &StreamName, Position)> {
    positions.iter().flat_map(|(world, streams)| {
        streams
            .iter()
            .map(move |(stream, position)| (*world, stream, *position))
    })
}

/// The name of each world that `journal` holds. A journal that cannot read gives no name, so an
/// answer then holds no world, and the log gets a warning.
fn held_by(journal: &dyn Journal) -> Held {
    journal.worlds().unwrap_or_else(|error| {
        tracing::warn!(
            "the presence names no world, because the journal cannot give its worlds: {}",
            error.cause()
        );
        Held::default()
    })
}

impl Inner {
    /// Records the number of the attached clients.
    fn gauge(&self) {
        tracing::event!(
            target: mu_core::METRICS_TARGET,
            tracing::Level::INFO,
            "gauge.mu.presence.attached" = self.clients.len() as u64,
        );
    }

    /// Takes the state that the file had. The file has each of these rows.
    fn load(&mut self, saved: Saved) {
        // A file with no id gives no position.
        self.journal = saved.journal.unwrap_or_default();
        for (key, last_used_ms, current_world) in saved.records {
            let record = Record {
                last_used_ms,
                current_world,
                positions: HashMap::new(),
            };
            self.records.insert(key, record);
        }
        for (owner, world, stream, seq) in saved.positions {
            let position = Position { seq, revision: 0 };
            if let Some(positions) = self.positions_of(&owner) {
                positions.entry(world).or_default().insert(stream, position);
            }
        }
    }

    fn positions_of(&mut self, owner: &Owner) -> Option<&mut Positions> {
        match owner {
            Owner::Person => Some(&mut self.person),
            Owner::Device(key) => self
                .records
                .get_mut(key)
                .map(|record| &mut record.positions),
        }
    }

    /// The owner of each list of positions.
    fn owners(&self) -> Vec<Owner> {
        let devices = self.records.keys().cloned().map(Owner::Device);
        std::iter::once(Owner::Person).chain(devices).collect()
    }

    fn mark_record(&mut self, key: &Key) {
        if let Some(unsaved) = &mut self.unsaved {
            unsaved.records.insert(key.clone());
        }
    }

    /// Has the next write delete the copies of the file. A file that the server cannot use keeps
    /// its copies, because one of them can be the only good one, and the log then says so.
    fn mark_removal(&mut self) {
        if let Some(unsaved) = &mut self.unsaved {
            unsaved.removal = true;
        } else if let Some(path) = &self.unusable {
            tracing::warn!(
                "a device went from the presence, but the server cannot use {}, so this file and \
                 its copies can still hold the device",
                path.display()
            );
        }
    }

    fn mark_position(&mut self, owner: &Owner, world: Ulid, stream: &StreamName) {
        if let Some(unsaved) = &mut self.unsaved {
            unsaved
                .positions
                .insert((owner.clone(), world, stream.clone()));
        }
    }

    /// Takes one report of the client `id`, and gives whether it changed the state. A client whose
    /// record is gone changes nothing.
    fn take(&mut self, id: u64, report: Report, known: &Known<'_>, revision: u64) -> bool {
        let Some(client) = self.clients.get_mut(&id) else {
            return false;
        };
        let last_used_ms = known
            .now_ms
            .saturating_sub_unsigned(report.used_ago_ms)
            .max(0);
        client.last_used_ms = client.last_used_ms.max(last_used_ms);
        client.current_world = report.current_world.and_then(|world| (known.id_of)(&world));
        let key = client.key.clone();
        let mut is_changed = self.settle(&key);
        if known.journal.journal_id() != self.journal {
            is_changed |= self.follow(known.journal, revision);
        }
        if report.journal != Some(self.journal) {
            return is_changed;
        }
        let Seq(last) = known.journal.last();
        let device = Owner::Device(key);
        for (world, stream, seq) in report.positions {
            if seq == 0 || seq > last {
                continue;
            }
            let Some(world) = (known.id_of)(&world) else {
                continue;
            };
            for owner in [&device, &Owner::Person] {
                is_changed |= self.raise(owner, world, &stream, Position { seq, revision });
            }
        }
        is_changed
    }

    /// Raises one position of `owner`, and gives whether it went up.
    fn raise(&mut self, owner: &Owner, world: Ulid, stream: &StreamName, to: Position) -> bool {
        let Some(positions) = self.positions_of(owner) else {
            return false;
        };
        let streams = positions.entry(world).or_default();
        let has_room = streams.len() < STREAMS_MAX;
        let is_raised = streams
            .get(stream)
            .map_or(has_room, |position| position.seq < to.seq);
        if is_raised {
            streams.insert(stream.clone(), to);
            self.mark_position(owner, world, stream);
        }
        is_raised
    }

    /// Raises the position of each owner in each new stream of `lines` to the highest one of these
    /// lines that the owner read by its old streams, and gives whether a position went up.
    fn on_moved(&mut self, world: Ulid, lines: &[MovedLine], revision: u64) -> bool {
        let mut is_changed = false;
        for owner in self.owners() {
            let read = self
                .positions_of(&owner)
                .and_then(|positions| positions.get(&world));
            let Some(read) = read else {
                continue;
            };
            // Each line is compared with the positions from before the change.
            let mut raised: HashMap<&StreamName, u64> = HashMap::new();
            for MovedLine { seq, old, new } in lines {
                let position = |stream: &StreamName| read.get(stream).map(|each| each.seq);
                if seq.0 <= read_up_to(old.names(), position) {
                    for stream in new.names() {
                        let to = raised.entry(stream).or_default();
                        *to = seq.0.max(*to);
                    }
                }
            }
            for (stream, seq) in raised {
                is_changed |= self.raise(&owner, world, stream, Position { seq, revision });
            }
        }
        is_changed
    }

    /// Gives the record of `key` the values of its attached client that was used last, and gives
    /// whether they changed. With no attached client, the record keeps its values.
    fn settle(&mut self, key: &Key) -> bool {
        let used_last = self
            .clients
            .iter()
            .filter(|(_, client)| client.key == *key)
            .max_by_key(|(id, client)| (client.last_used_ms, **id));
        let Some((_, client)) = used_last else {
            return false;
        };
        let is_new = !self.records.contains_key(key);
        let record = self.records.entry(key.clone()).or_default();
        let last_used_ms = record.last_used_ms.max(client.last_used_ms);
        let is_changed = is_new
            || record.last_used_ms != last_used_ms
            || record.current_world != client.current_world;
        if is_changed {
            record.last_used_ms = last_used_ms;
            record.current_world = client.current_world;
            self.mark_record(key);
        }
        is_changed
    }

    /// Drops each position that does not fit `journal`, and gives whether the state changed. The
    /// numbers of another journal mean nothing here, and an old copy of the same journal can miss
    /// its last events. It also drops each position and each current world with an id that the
    /// journal does not hold, also the current world of an attached client. Each record stays. If
    /// the journal cannot give its worlds, each id stays, and the log gets a warning.
    fn follow(&mut self, journal: &dyn Journal, revision: u64) -> bool {
        let is_other = self.journal != journal.journal_id();
        let Seq(last) = journal.last();
        let held = journal
            .worlds()
            .inspect_err(|error| {
                tracing::warn!(
                    "the presence keeps each id, because the journal cannot give its worlds: {}",
                    error.cause()
                );
            })
            .ok();
        let is_held = |world: Ulid| held.as_ref().is_none_or(|held| held.contains_key(&world));
        let mut is_changed = is_other;
        for owner in self.owners() {
            let Some(positions) = self.positions_of(&owner) else {
                continue;
            };
            let gone: Vec<_> = rows(positions)
                .filter(|(world, _, position)| is_other || position.seq > last || !is_held(*world))
                .map(|(world, stream, _)| (world, stream.clone()))
                .collect();
            for (world, stream) in &gone {
                if let Some(streams) = positions.get_mut(world) {
                    streams.remove(stream);
                }
            }
            is_changed |= !gone.is_empty();
            for (world, stream) in &gone {
                self.mark_position(&owner, *world, stream);
            }
        }
        for client in self.clients.values_mut() {
            client.current_world = client.current_world.filter(|world| is_held(*world));
        }
        let mut cleared = Vec::new();
        for (key, record) in &mut self.records {
            if record.current_world.is_some_and(|world| !is_held(world)) {
                record.current_world = None;
                cleared.push(key.clone());
            }
        }
        is_changed |= !cleared.is_empty();
        for key in &cleared {
            self.mark_record(key);
        }
        if is_other {
            self.journal = journal.journal_id();
            if let Some(unsaved) = &mut self.unsaved {
                unsaved.journal = true;
            }
        }
        if is_changed {
            self.change.whole = revision;
        }
        is_changed
    }

    /// Removes the record of `key` with its positions and its clients, and gives whether it
    /// existed. The positions of the person stay, and so do the copies of the file.
    fn remove(&mut self, key: &Key) -> bool {
        let attached = self.clients.len();
        self.clients.retain(|_, client| client.key != *key);
        if self.clients.len() != attached {
            self.gauge();
        }
        let Some(record) = self.records.remove(key) else {
            return false;
        };
        self.mark_record(key);
        let owner = Owner::Device(key.clone());
        for (world, stream, _) in rows(&record.positions) {
            self.mark_position(&owner, world, stream);
        }
        true
    }

    /// The part of each record that a reader gets, with the names of `held`.
    fn seen(&self, held: &Held) -> Vec<(Key, Seen)> {
        let attached: HashSet<&Key> = self.clients.values().map(|client| &client.key).collect();
        self.records
            .iter()
            .map(|(key, record)| {
                let seen = Seen {
                    is_attached: attached.contains(key),
                    last_used_ms: record.last_used_ms,
                    current_world: record.current_world.and_then(|id| named(held, id)),
                };
                (key.clone(), seen)
            })
            .collect()
    }

    /// The changes that the file needs, or none. They can be a removal with no row. With no file
    /// yet, only a report makes one.
    fn unsaved(&mut self, has_file: bool) -> Option<Changes> {
        let unsaved = self.unsaved.as_mut()?;
        let is_empty = unsaved.records.is_empty() && unsaved.positions.is_empty();
        let is_other = unsaved.journal && has_file;
        if is_empty && !is_other && !unsaved.removal {
            return None;
        }
        let Unsaved {
            records,
            positions,
            removal,
            ..
        } = std::mem::take(unsaved);
        let records = records
            .into_iter()
            .map(|key| {
                let record = self.records.get(&key);
                let row = record.map(|record| (record.last_used_ms, record.current_world));
                (key, row)
            })
            .collect();
        let positions = positions
            .into_iter()
            .map(|(owner, world, stream)| {
                let seq = self
                    .positions_of(&owner)
                    .and_then(|positions| positions.get(&world)?.get(&stream))
                    .map(|position| position.seq);
                (owner, world, stream, seq)
            })
            .collect();
        Some(Changes {
            journal: self.journal,
            records,
            positions,
            removal,
        })
    }

    /// Marks the rows of `changes` again after a failed write.
    fn put_back(&mut self, changes: Changes) {
        let Some(unsaved) = &mut self.unsaved else {
            return;
        };
        unsaved.journal = true;
        unsaved.removal |= changes.removal;
        let records = changes.records.into_iter().map(|(key, _)| key);
        unsaved.records.extend(records);
        let positions = changes.positions.into_iter();
        unsaved
            .positions
            .extend(positions.map(|(owner, world, stream, _)| (owner, world, stream)));
    }
}
