//! What the server knows about the use of each device: whether it is attached, when a person used
//! it last, its current world, and what the person saw. The memory is the truth while the server
//! runs, and [`store`] keeps a copy for the next start.

pub(crate) mod api;
mod store;
#[cfg(test)]
mod tests;

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::Duration;

use mu_config::DeviceName;
use mu_config::stream::StreamName;
use mu_core::{Journal, Seq, Ulid, WorldName};
use mu_identity::key::KeyHash;
use tokio::sync::watch;
use tokio_util::sync::CancellationToken;

use store::{Changes, PresenceFile, Saved};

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

/// The positions of the streams of each world.
type Positions = HashMap<WorldName, HashMap<StreamName, Position>>;

/// What the server keeps about one device.
#[derive(Clone, Debug, Default)]
struct Record {
    last_used_ms: i64,
    current_world: Option<WorldName>,
    positions: Positions,
}

/// One open call of a client.
struct Client {
    key: Key,
    last_used_ms: i64,
    current_world: Option<WorldName>,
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
    pub(crate) has_world: &'a dyn Fn(&WorldName) -> bool,
}

/// The part of a record that a reader gets.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Seen {
    pub(crate) is_attached: bool,
    pub(crate) last_used_ms: i64,
    pub(crate) current_world: Option<WorldName>,
}

/// The state for one reader.
pub(crate) struct Snapshot {
    pub(crate) revision: u64,
    pub(crate) journal: Ulid,
    /// The positions are all positions of the person, and not only the changed ones.
    pub(crate) is_whole: bool,
    pub(crate) records: Vec<(Key, Seen)>,
    pub(crate) positions: Vec<(WorldName, StreamName, u64)>,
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
    positions: HashSet<(Owner, WorldName, StreamName)>,
    /// The file has the id of another journal, or none.
    journal: bool,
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
}

/// The file of the presence, after the open at the start.
pub(crate) struct Saver {
    path: PathBuf,
    /// None before the first report.
    file: Option<PresenceFile>,
}

/// The presence of one server.
pub(crate) struct Presence {
    inner: Mutex<Inner>,
    changed: watch::Sender<Change>,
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
        })
    }

    fn new(inner: Inner) -> Self {
        Self {
            changed: watch::Sender::new(inner.change),
            inner: Mutex::new(inner),
        }
    }

    /// The presence that the file at `path` keeps for `journal`, and what writes it. With no path,
    /// the presence stays in memory. It drops each position that does not fit the journal. With
    /// `paired`, it also drops the record of each paired device that is not in there. If the file
    /// does not open, the log gets a warning, and the presence stays in memory.
    pub(crate) fn open(
        path: Option<PathBuf>,
        journal: &dyn Journal,
        paired: Option<&HashSet<KeyHash>>,
    ) -> (Self, Option<Saver>) {
        let presence = Self::in_memory(journal);
        let Some(path) = path else {
            return (presence, None);
        };
        let opened = PresenceFile::open(&path).and_then(|file| {
            let saved = file.as_ref().map(PresenceFile::load).transpose()?;
            Ok((file, saved.unwrap_or_default()))
        });
        let (file, saved) = match opened {
            Ok(opened) => opened,
            Err(error) => {
                tracing::warn!("the presence of the devices stays in memory: {error}");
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
                for key in gone {
                    inner.remove(&key);
                }
            }
        }
        (presence, Some(Saver { path, file }))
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

    /// Goes on with the journal that `journal` is now, after a restore.
    pub(crate) fn follow(&self, journal: &dyn Journal) {
        self.change(|inner, revision| inner.follow(journal, revision));
    }

    /// Moves the positions and the current worlds of `old` to `new`.
    pub(crate) fn rename(&self, old: &WorldName, new: &WorldName) {
        self.change(|inner, revision| {
            inner.rename(old, new);
            inner.change.whole = revision;
            true
        });
    }

    /// Removes the record of the device `hash`, also with an attached client. `is_paired` runs under
    /// the lock of the state, as in [`Self::attach`]. If it gives true, the record stays.
    pub(crate) fn remove_device(&self, hash: &KeyHash, is_paired: impl FnOnce() -> bool) {
        self.change(|inner, _| !is_paired() && inner.remove(&Key::Paired(*hash)));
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
            !is_attached && inner.remove(&key)
        });
        is_gone
    }

    /// Each record that exists, in no order.
    pub(crate) fn records(&self) -> Vec<(Key, Seen)> {
        self.lock().seen()
    }

    /// The state for a reader that saw the state at the revision `seen`, or nothing yet.
    pub(crate) fn snapshot(&self, seen: Option<u64>) -> Snapshot {
        let inner = self.lock();
        let is_whole = seen.is_none_or(|seen| inner.change.whole > seen);
        let after = if is_whole { None } else { seen };
        Snapshot {
            revision: inner.change.revision,
            journal: inner.journal,
            is_whole,
            records: inner.seen(),
            positions: rows(&inner.person)
                .filter(|(.., position)| after.is_none_or(|after| position.revision > after))
                .map(|(world, stream, position)| (world.clone(), stream.clone(), position.seq))
                .collect(),
        }
    }

    /// Writes each change into the file of `saver` until `done`, and then one last time. A failed
    /// write writes one warning until a write works again, and its rows go out with the next
    /// change.
    pub(crate) async fn save(&self, saver: Saver, done: CancellationToken) {
        let Saver { path, mut file } = saver;
        let mut changed = self.changed.subscribe();
        // The start can drop rows.
        changed.mark_changed();
        let mut has_warned = false;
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
                let target = path.clone();
                let write = tokio::task::spawn_blocking(move || {
                    let result = store::write(&target, &mut file, &changes);
                    (file, changes, result)
                });
                let Ok((back, rows, result)) = write.await else {
                    // The text of a panic can hold a position, so the warning has only the path.
                    tracing::warn!(
                        "a write into {} stopped, so the server keeps the presence only in \
                         memory until its next start",
                        path.display()
                    );
                    return;
                };
                file = back;
                if let Err(error) = &result {
                    self.lock().put_back(rows);
                    if !has_warned {
                        tracing::warn!("the server cannot keep the presence: {error}");
                    }
                }
                has_warned = result.is_err();
            }
            if is_last {
                return;
            }
        }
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
fn rows(positions: &Positions) -> impl Iterator<Item = (&WorldName, &StreamName, Position)> {
    positions.iter().flat_map(|(world, streams)| {
        streams
            .iter()
            .map(move |(stream, position)| (world, stream, *position))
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

    fn mark_position(&mut self, owner: &Owner, world: &WorldName, stream: &StreamName) {
        if let Some(unsaved) = &mut self.unsaved {
            unsaved
                .positions
                .insert((owner.clone(), world.clone(), stream.clone()));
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
        client.current_world = report
            .current_world
            .filter(|world| (known.has_world)(world));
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
            if seq == 0 || seq > last || !(known.has_world)(&world) {
                continue;
            }
            for owner in [&device, &Owner::Person] {
                is_changed |= self.raise(owner, &world, &stream, Position { seq, revision });
            }
        }
        is_changed
    }

    /// Raises one position of `owner`, and gives whether it went up.
    fn raise(
        &mut self,
        owner: &Owner,
        world: &WorldName,
        stream: &StreamName,
        to: Position,
    ) -> bool {
        let Some(positions) = self.positions_of(owner) else {
            return false;
        };
        let streams = positions.entry(world.clone()).or_default();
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
            record.current_world.clone_from(&client.current_world);
            self.mark_record(key);
        }
        is_changed
    }

    /// Drops each position that does not fit `journal`, and gives whether the state changed. The
    /// numbers of another journal mean nothing here, and an old copy of the same journal can miss
    /// its last events.
    fn follow(&mut self, journal: &dyn Journal, revision: u64) -> bool {
        let is_other = self.journal != journal.journal_id();
        let Seq(last) = journal.last();
        let mut is_changed = is_other;
        for owner in self.owners() {
            let Some(positions) = self.positions_of(&owner) else {
                continue;
            };
            let gone: Vec<_> = rows(positions)
                .filter(|(.., position)| is_other || position.seq > last)
                .map(|(world, stream, _)| (world.clone(), stream.clone()))
                .collect();
            for (world, stream) in &gone {
                if let Some(streams) = positions.get_mut(world) {
                    streams.remove(stream);
                }
            }
            is_changed |= !gone.is_empty();
            for (world, stream) in &gone {
                self.mark_position(&owner, world, stream);
            }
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

    fn rename(&mut self, old: &WorldName, new: &WorldName) {
        for owner in self.owners() {
            let Some(positions) = self.positions_of(&owner) else {
                continue;
            };
            // A journal in memory forgets old events, so a world of the past can have had the new
            // name. Its higher number would hide lines that nobody saw.
            let replaced = positions.remove(new).unwrap_or_default();
            let moved = positions.remove(old).unwrap_or_default();
            let streams: HashSet<_> = replaced.keys().chain(moved.keys()).cloned().collect();
            if !moved.is_empty() {
                positions.insert(new.clone(), moved);
            }
            for stream in &streams {
                self.mark_position(&owner, old, stream);
                self.mark_position(&owner, new, stream);
            }
        }
        for client in self.clients.values_mut() {
            if client.current_world.as_ref() == Some(old) {
                client.current_world = Some(new.clone());
            }
        }
        let mut renamed = Vec::new();
        for (key, record) in &mut self.records {
            if record.current_world.as_ref() == Some(old) {
                record.current_world = Some(new.clone());
                renamed.push(key.clone());
            }
        }
        for key in &renamed {
            self.mark_record(key);
        }
    }

    /// Removes the record of `key` with its positions and its clients, and gives whether it
    /// existed. The positions of the person stay.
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

    /// The part of each record that a reader gets.
    fn seen(&self) -> Vec<(Key, Seen)> {
        let attached: HashSet<&Key> = self.clients.values().map(|client| &client.key).collect();
        self.records
            .iter()
            .map(|(key, record)| {
                let seen = Seen {
                    is_attached: attached.contains(key),
                    last_used_ms: record.last_used_ms,
                    current_world: record.current_world.clone(),
                };
                (key.clone(), seen)
            })
            .collect()
    }

    /// The rows that the file needs, or none. With no file yet, only a report makes one.
    fn unsaved(&mut self, has_file: bool) -> Option<Changes> {
        let unsaved = self.unsaved.as_mut()?;
        let is_empty = unsaved.records.is_empty() && unsaved.positions.is_empty();
        let is_other = unsaved.journal && has_file;
        if is_empty && !is_other {
            return None;
        }
        let Unsaved {
            records, positions, ..
        } = std::mem::take(unsaved);
        let records = records
            .into_iter()
            .map(|key| {
                let record = self.records.get(&key);
                let row = record.map(|record| (record.last_used_ms, record.current_world.clone()));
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
        })
    }

    /// Marks the rows of `changes` again after a failed write.
    fn put_back(&mut self, changes: Changes) {
        let Some(unsaved) = &mut self.unsaved else {
            return;
        };
        unsaved.journal = true;
        let records = changes.records.into_iter().map(|(key, _)| key);
        unsaved.records.extend(records);
        let positions = changes.positions.into_iter();
        unsaved
            .positions
            .extend(positions.map(|(owner, world, stream, _)| (owner, world, stream)));
    }
}
