//! The journal: one sequence of events for all worlds, and its subscribers.

use std::collections::{BTreeMap, HashMap, VecDeque};
use std::error::Error;
use std::path::Path;
use std::sync::{Mutex, MutexGuard, PoisonError};
use std::time::{Duration, SystemTime};

use mu_config::Ways;
use mu_config::ansi::plain;
use mu_config::matching::Query;
use mu_config::stream::MAIN;
use thiserror::Error;
use tokio::sync::broadcast;

use crate::event::{Event, EventKind, NewEvent, Seq, Source};
use crate::world::Exponential;
use crate::world_name::WorldName;
use ulid::Ulid;

#[cfg(any(test, feature = "contract"))]
pub mod contract;
pub mod file;
pub mod migrate;
mod streams;
mod subscription;

pub use file::FileJournal;
pub use streams::{Fingerprint, StreamVersions, StreamsChange, VersionsHold};
pub use subscription::{StreamError, Subscription};

/// The capacity of the live channel of the server.
pub const DEFAULT_CAPACITY: usize = 1024;

/// The largest capacity that [`MemoryJournal::new`] accepts.
pub const MAX_CAPACITY: usize = 65_536;

/// The number of events that the memory journal of the server keeps.
pub const MEMORY_LIMIT: usize = 100_000;

/// The wait before a new try of a failed record or read: 100 ms first, doubling up to 10 s, with
/// no extra time.
pub(crate) const RETRY: Exponential =
    Exponential::new(Duration::from_millis(100), Duration::from_secs(10));

/// The longest time that a session retries a failed record: it stops before the sum of its waits
/// passes this.
pub(crate) const RETRY_TOTAL: Duration = Duration::from_secs(30);

/// A journal that cannot do what it was asked.
#[derive(Debug, Error)]
pub enum JournalError {
    /// A write or a read failed. The cause is the error of the store behind the journal.
    #[error("the journal failed")]
    Failed(#[source] Box<dyn Error + Send + Sync>),
    /// A rename gives a new name that the journal already holds events under.
    #[error("the journal holds events of the world {0}")]
    WorldHasEvents(WorldName),
}

impl JournalError {
    /// The text of the cause, with no repeat of the words `the journal failed`.
    #[must_use]
    pub fn cause(&self) -> String {
        match self {
            Self::Failed(source) => source.to_string(),
            Self::WorldHasEvents(_) => self.to_string(),
        }
    }
}

/// A page of events, with the bounds of the journal at the read.
#[derive(Clone, Debug, PartialEq)]
pub struct Page {
    /// At most `limit` events, in order, from the first number that the journal still holds at
    /// or after `from`.
    pub events: Vec<Event>,
    /// The oldest number that the journal holds, or 0 for an empty journal.
    pub first: Seq,
    /// The last number in the journal, or 0 for an empty journal.
    pub last: Seq,
}

/// What a journal gives when a subscriber opens, all taken under one lock.
#[derive(Debug)]
pub struct Opened {
    /// The oldest number that the journal holds, or 0 for an empty journal.
    pub first: Seq,
    /// The last number in the journal, or 0 for an empty journal.
    pub last: Seq,
    /// A receiver that gets exactly the events after `last`.
    pub live: broadcast::Receiver<Event>,
    /// The first page from `max(from, first)`, at most `limit` events, none past `last`.
    pub events: Vec<Event>,
    /// The version of the streams of the page.
    pub streams_version: Ulid,
}

/// The kinds of event that a search reads.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each field is one kind of an open set, and any mix of them is valid"
)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LineKinds {
    /// The lines of the game: the events of the kind `line` from the game.
    pub game: bool,
    /// The sent lines: the events of the kind `input` from the player.
    pub sent: bool,
    /// The typed texts: the events of the kind `typed` from the player.
    pub typed: bool,
    /// Each event that is no line of the three kinds, such as a connect.
    pub other: bool,
}

impl LineKinds {
    /// No event.
    pub const NONE: Self = Self {
        game: false,
        sent: false,
        typed: false,
        other: false,
    };

    /// The lines of the game alone.
    pub const GAME: Self = Self {
        game: true,
        ..Self::NONE
    };

    /// The sent lines alone.
    pub const SENT: Self = Self {
        sent: true,
        ..Self::NONE
    };

    /// The lines of the game and the sent lines.
    pub const BOTH: Self = Self {
        game: true,
        sent: true,
        ..Self::NONE
    };

    /// The typed texts alone.
    pub const TYPED: Self = Self {
        typed: true,
        ..Self::NONE
    };

    /// Each event of the journal.
    pub const EVERY: Self = Self {
        game: true,
        sent: true,
        typed: true,
        other: true,
    };

    /// Whether `event` is of one of these kinds.
    #[must_use]
    pub fn holds(self, event: &Event) -> bool {
        match (event.kind, event.source) {
            (EventKind::Line, Source::Game) => self.game,
            (EventKind::Input, Source::Player) => self.sent,
            (EventKind::Typed, Source::Player) => self.typed,
            _ => self.other,
        }
    }
}

/// Whether the one stream of `event` is `main`.
pub(crate) fn only_in_main(event: &Event) -> bool {
    matches!(event.streams.names(), [name] if name.as_str() == MAIN)
}

/// Where a search starts, and its direction.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SearchStart {
    /// From the newest event to older events.
    Newest,
    /// The events with a number below this one, the newest first.
    Before(Seq),
    /// The events with a number above this one, the oldest first.
    After(Seq),
}

/// What a search of the journal reads.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchRequest {
    /// The world whose lines the search reads, or none for the lines of each world.
    pub world: Option<WorldName>,
    /// The search text. A line matches if [`Query::find`] gives places for its text as
    /// [`plain`] gives it.
    pub query: Query,
    /// The kinds of line.
    pub kinds: LineKinds,
    /// The start and the direction of the read.
    pub start: SearchStart,
    /// The most lines of the page. 0 counts as 1.
    pub limit: usize,
    /// The most rows that the call examines. 0 counts as 1.
    pub step: usize,
    /// Whether the search gives only a line whose one stream is `main`.
    pub only_main: bool,
}

impl SearchRequest {
    /// Whether `event` is a line that this search gives.
    #[must_use]
    pub fn takes(&self, event: &Event) -> bool {
        self.world
            .as_ref()
            .is_none_or(|world| *world == event.world)
            && self.kinds.holds(event)
            && (!self.only_main || only_in_main(event))
            && self.query.find(&plain(&event.text)).is_some()
    }

    /// The start of the call after a call that ended at the row `next`, in the direction of
    /// this request.
    #[must_use]
    pub fn start_after(&self, next: Seq) -> SearchStart {
        match self.start {
            SearchStart::After(_) => SearchStart::After(next),
            SearchStart::Newest | SearchStart::Before(_) => SearchStart::Before(next),
        }
    }
}

/// What a drop test says about one line of a search.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Judged {
    /// The search does not give the line.
    pub dropped: bool,
    /// The search stops after the line.
    pub stop: bool,
}

/// Searches `journal` as [`Journal::search`] does, and gives each line that the journal found
/// to `judge`. The page holds the lines that `judge` does not drop.
///
/// The function calls the journal one time or more. Each call asks for the lines that the page
/// still needs and for the rows that the step still allows, so the limit and the step of
/// `request` hold for the whole call, and a dropped line counts as examined. `judge` runs
/// between two calls of the journal, so it never runs under the lock of the journal, and it can
/// read the journal itself. The rows that it reads do not count against the step.
///
/// The call ends at a full page, at the end of the rows, at the step, or after a line for
/// which `judge` says stop. The `next` of its page is the place of its last call of the
/// journal, or after a stop the number of the last line that `judge` saw.
///
/// # Errors
///
/// The errors of [`Journal::search`] and of `judge`.
pub fn search_dropping(
    journal: &dyn Journal,
    request: &SearchRequest,
    judge: &mut dyn FnMut(&Event) -> Result<Judged, JournalError>,
) -> Result<SearchPage, JournalError> {
    let (limit, step) = (request.limit.max(1), request.step.max(1));
    let mut page = SearchPage {
        events: Vec::new(),
        next: None,
        reached: None,
        examined: 0,
        indexed: false,
    };
    let mut start = request.start;
    loop {
        let part = journal.search(&SearchRequest {
            start,
            limit: limit - page.events.len(),
            step: step - page.examined,
            ..request.clone()
        })?;
        page.examined += part.examined;
        page.indexed |= part.indexed;
        page.reached = part.reached.or(page.reached);
        for event in part.events {
            let judged = judge(&event)?;
            let (seq, time) = (event.seq, event.time);
            if !judged.dropped {
                page.events.push(event);
            }
            if judged.stop {
                page.next = Some(seq);
                page.reached = Some(time);
                return Ok(page);
            }
        }
        let Some(next) = part.next else {
            return Ok(page);
        };
        if page.events.len() >= limit || page.examined >= step {
            page.next = Some(next);
            return Ok(page);
        }
        start = request.start_after(next);
    }
}

/// The lines that one call of a search found.
#[derive(Clone, Debug, PartialEq)]
pub struct SearchPage {
    /// The lines that match, in the order of the read.
    pub events: Vec<Event>,
    /// The number of the last row that the call examined, if the call stopped at its limit or at
    /// its step. The next call starts there, in the same direction. None if the read ran out of
    /// rows.
    pub next: Option<Seq>,
    /// The time of the last row that the call examined, or none if it examined no row.
    pub reached: Option<SystemTime>,
    /// The count of rows that the call examined.
    pub examined: usize,
    /// Whether an index chose the rows that the call examined.
    pub indexed: bool,
}

/// The page of one call of a search while the call reads its rows.
pub(crate) struct SearchRun<'a> {
    request: &'a SearchRequest,
    page: SearchPage,
    /// The number of the last row that the call examined.
    last: Option<Seq>,
}

impl<'a> SearchRun<'a> {
    pub(crate) fn new(request: &'a SearchRequest, indexed: bool) -> Self {
        Self {
            request,
            page: SearchPage {
                events: Vec::new(),
                next: None,
                reached: None,
                examined: 0,
                indexed,
            },
            last: None,
        }
    }

    /// The most rows that the call examines.
    pub(crate) fn step(&self) -> usize {
        self.request.step.max(1)
    }

    /// Whether the call examines one more row: it has fewer lines than its limit, and it
    /// examined fewer rows than its step.
    pub(crate) fn open(&self) -> bool {
        self.page.events.len() < self.request.limit.max(1) && self.page.examined < self.step()
    }

    /// Counts `event` as examined. True if it is a line that the search gives, which the caller
    /// then gives to [`Self::keep`].
    pub(crate) fn examine(&mut self, event: &Event) -> bool {
        self.page.examined += 1;
        self.page.reached = Some(event.time);
        self.last = Some(event.seq);
        self.request.takes(event)
    }

    pub(crate) fn keep(&mut self, event: Event) {
        self.page.events.push(event);
    }

    /// Examines the events of `events` while the call is open. True if `events` ran out.
    fn walk<'e>(&mut self, mut events: impl Iterator<Item = &'e Event>) -> bool {
        while self.open() {
            let Some(event) = events.next() else {
                return true;
            };
            if self.examine(event) {
                self.keep(event.clone());
            }
        }
        false
    }

    /// The page. `ran_out` says that the read had no row left, and not that the call stopped.
    pub(crate) fn finish(mut self, ran_out: bool) -> SearchPage {
        self.page.next = if ran_out { None } else { self.last };
        self.page
    }
}

/// The encoding of a hash chain.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Chain {
    /// The chain of the journal format 1 and of a backup of the version 1. Each hash covers
    /// the name of the world of its event.
    V1,
    /// The chain of the journal formats 2 to 4 and of a backup of the version 2. Each hash covers
    /// the id of the world of its event, and its streams.
    V2,
    /// The chain of the journal format 5 and of a backup of the version 3. Each hash covers the id
    /// of the world of its event and its metadata, and no stream.
    V3,
}

/// What names a journal file and its hash chain.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Head {
    /// The id of the journal.
    pub journal_id: Ulid,
    /// The time of the creation of the journal, in milliseconds since the Unix epoch.
    pub created_ms: i64,
    /// The number before the first kept event.
    pub anchor_seq: Seq,
    /// The hash at the anchor: the genesis hash for the anchor 0.
    pub anchor_hash: file::Hash,
    /// The last number, or the anchor with no event.
    pub last_seq: Seq,
    /// The hash of the last event, or the hash of the anchor with no event.
    pub last_hash: file::Hash,
    /// The name of each world of the journal by its id, at the read of the head. A restore
    /// does not read it: the events of a backup name their worlds.
    pub worlds: BTreeMap<Ulid, WorldName>,
}

/// An event as a journal file stores it, with its origin and its hash.
#[derive(Clone, Debug, PartialEq)]
pub struct StoredEvent {
    /// The event.
    pub event: Event,
    /// The journal that first recorded the event.
    pub origin_journal: Ulid,
    /// The number of the event in that journal.
    pub origin_seq: Seq,
    /// The hash of the chain at this event.
    pub hash: file::Hash,
    /// The id of the world of the event, which the hash covers. An event of a backup of the
    /// version 1 has none.
    pub world_id: Option<Ulid>,
}

/// A restore that the journal refuses or that fails. The journal stays as it was, except after
/// [`RestoreError::Swapped`].
#[derive(Debug, Error)]
pub enum RestoreError {
    /// The journal is in memory, so it has no file to back up or to restore.
    #[error("the server keeps its journal in memory")]
    InMemory,
    /// The journal holds events, or held events before.
    #[error("the journal holds events")]
    HoldsEvents,
    /// Another restore of the journal runs.
    #[error("another restore of the journal runs")]
    Busy,
    /// The header of the backup does not check, or the end of the chain does not match it.
    #[error("{0}")]
    BadHead(String),
    /// An event of the backup does not check.
    #[error("{reason}")]
    BadEvent {
        /// The number that the event has in the backup.
        seq: Seq,
        /// What is wrong.
        reason: String,
    },
    /// The backup ends before the last event of its header.
    #[error("the backup ends before event {0}")]
    EndsEarly(Seq),
    /// The journal failed.
    #[error("{}", .0.cause())]
    Journal(#[from] JournalError),
    /// The restored file took the place of the journal file, but the journal cannot open it.
    /// The journal records nothing until the server starts again on the restored file.
    #[error(
        "the restored journal is in place, but the server cannot open it, so start the server again: {0}"
    )]
    Swapped(String),
}

/// What a restore put in the place of the journal.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Restored {
    /// The head of the restored journal.
    pub head: Head,
    /// The count of the prompts with no visible text that the restore left out.
    pub dropped_prompts: u64,
}

/// A restore that takes the events of a backup, one at a time, after its header.
pub trait Restore: Send {
    /// Checks the next event of the backup against the chain and keeps it. After an error, the
    /// caller only drops the restore.
    ///
    /// # Errors
    ///
    /// [`RestoreError::BadEvent`] for an event that does not check.
    fn event(&mut self, stored: &StoredEvent) -> Result<(), RestoreError>;

    /// Checks the end of the chain, leaves out each prompt of a game with no visible text, and puts
    /// the restored journal in the place of the journal. If a prompt goes, the journal has a new id
    /// and new numbers. Each open live receiver then ends.
    ///
    /// # Errors
    ///
    /// A [`RestoreError`]. The journal stays as it was, except after [`RestoreError::Swapped`].
    fn finish(self: Box<Self>) -> Result<Restored, RestoreError>;
}

/// The record of every event of the server, in order.
pub trait Journal: Send + Sync + 'static {
    /// Numbers the event, records it with its streams and sends it to each live subscriber.
    ///
    /// # Errors
    ///
    /// [`JournalError`] when the journal cannot record the event. The event is not recorded, and
    /// the error does not carry the text of the event.
    fn append(&self, event: &NewEvent) -> Result<Event, JournalError>;

    /// At most `limit` events from `max(from, first)`, in order. A `from` past the last number
    /// gives no event.
    ///
    /// # Errors
    ///
    /// [`JournalError`] when the journal cannot read.
    fn read(&self, from: Seq, limit: usize) -> Result<Page, JournalError>;

    /// At most `limit` events of `world` from `max(from, first)`, in order. A `from` past the
    /// last number gives no event.
    ///
    /// # Errors
    ///
    /// [`JournalError`] when the journal cannot read.
    fn read_world(
        &self,
        world: &WorldName,
        from: Seq,
        limit: usize,
    ) -> Result<Vec<Event>, JournalError>;

    /// The lines that `request` asks for. One call examines at most `request.step` rows under
    /// one hold of the lock, and it stops before that with `request.limit` lines. A search
    /// changes nothing in the journal.
    ///
    /// # Errors
    ///
    /// [`JournalError`] when the journal cannot read.
    fn search(&self, request: &SearchRequest) -> Result<SearchPage, JournalError>;

    /// Gives the events and the id of the world `old` to the name `new`, so a read of `new` gives
    /// them and a read of `old` gives none. A world with no event is a success. A world with no
    /// event that had the name `new` loses its id. With two equal names, a world with no event
    /// keeps its id. No event is recorded.
    ///
    /// # Errors
    ///
    /// [`JournalError::WorldHasEvents`] when the journal holds an event of `new`, and
    /// [`JournalError::Failed`] when the journal cannot write.
    fn rename_world(&self, old: &WorldName, new: &WorldName) -> Result<(), JournalError>;

    /// The id of the world `world`. A world with no id gets one, and the journal stores it
    /// before it answers. The first event of the world and a rename keep the id.
    ///
    /// # Errors
    ///
    /// [`JournalError`] when the journal cannot store the id.
    fn world_id(&self, world: &WorldName) -> Result<Ulid, JournalError>;

    /// The name of each world that has an id, by the id.
    ///
    /// # Errors
    ///
    /// [`JournalError`] when the journal cannot read.
    fn worlds(&self) -> Result<BTreeMap<Ulid, WorldName>, JournalError>;

    /// Gives lines of `world` other streams and names the rules that gave them, both or neither.
    /// If the journal holds a line of the world from the game, the streams get a new version. No
    /// event changes, and no event is recorded. Each line of `change` is a line of `world`.
    ///
    /// # Errors
    ///
    /// [`JournalError`] when the journal cannot write. The streams then stay as they were.
    fn set_streams(&self, world: &WorldName, change: &StreamsChange) -> Result<(), JournalError>;

    /// The rules of the last [`Journal::set_streams`] for `world`, or none for a world with no
    /// rules, whose lines are all in `main`, apart from the replies.
    ///
    /// # Errors
    ///
    /// [`JournalError`] when the journal cannot read.
    fn stream_rules(&self, world: &WorldName) -> Result<Option<Fingerprint>, JournalError>;

    /// The announcements of the version of the streams.
    fn stream_versions(&self) -> &StreamVersions;

    /// The bounds, a live receiver and the first page from `from`, taken under the lock of
    /// `append`. So no event falls between the page and the receiver, and no drop falls between
    /// the bounds and the page.
    ///
    /// # Errors
    ///
    /// [`JournalError`] when the journal cannot read.
    fn open(&self, from: Seq, limit: usize) -> Result<Opened, JournalError>;

    /// The last sequence number, or 0 for an empty journal.
    fn last(&self) -> Seq;

    /// The id of this journal. A journal file keeps it across a reopen, and a restore
    /// changes it to the id of the backup. But a move to the format 4 or a restore that removes a
    /// prompt with no visible text gives the journal a new id. The id names the journal, not its
    /// history: a copy of a journal file keeps the id, but the two copies can then record
    /// different events.
    fn journal_id(&self) -> Ulid;

    /// The file that keeps this journal, or none for a journal in memory.
    fn file(&self) -> Option<&Path> {
        None
    }

    /// The last number that the latest restore put in the journal, or none with no restore. A
    /// subscriber whose stream a restore ended goes on after it.
    fn restored_last(&self) -> Option<Seq> {
        None
    }

    /// The header of a backup of the journal file.
    ///
    /// # Errors
    ///
    /// [`RestoreError::InMemory`] for a journal with no file, and [`RestoreError::Journal`]
    /// when the file cannot read.
    fn head(&self) -> Result<Head, RestoreError> {
        Err(RestoreError::InMemory)
    }

    /// At most `limit` stored events from `max(from, first)`, in order, with their origins
    /// and their hashes.
    ///
    /// # Errors
    ///
    /// As for [`Journal::head`].
    fn stored(&self, from: Seq, limit: usize) -> Result<Vec<StoredEvent>, RestoreError> {
        let _ = (from, limit);
        Err(RestoreError::InMemory)
    }

    /// Starts a restore of a backup with the header `head` into this journal, which must hold
    /// no event. The hashes of the backup have the encoding `chain`.
    ///
    /// # Errors
    ///
    /// [`RestoreError::InMemory`], [`RestoreError::HoldsEvents`], [`RestoreError::BadHead`],
    /// or [`RestoreError::Journal`] when the new file cannot be made.
    fn restore(&self, head: &Head, chain: Chain) -> Result<Box<dyn Restore + '_>, RestoreError> {
        let _ = (head, chain);
        Err(RestoreError::InMemory)
    }
}

/// A capacity or a limit that [`MemoryJournal`] refuses.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Error)]
pub enum BadJournal {
    /// The capacity of the live channel is not a power of two from 1 to [`MAX_CAPACITY`].
    #[error("the capacity {0} is not a power of two from 1 to {MAX_CAPACITY}")]
    Capacity(usize),
    /// The limit of kept events is 0.
    #[error("the limit is not 1 or more")]
    Limit,
}

struct Inner {
    events: VecDeque<Event>,
    live: broadcast::Sender<Event>,
    /// The maker of the ids, which keeps them in the order of the events.
    ids: ulid::Generator,
    /// The id of each world, by its current name.
    worlds: HashMap<WorldName, Ulid>,
    /// The rules that gave the streams of each world, by the id of the world.
    rules: HashMap<Ulid, Fingerprint>,
    /// The version of the streams.
    streams_version: Ulid,
}

impl Inner {
    fn first(&self) -> Seq {
        self.events.front().map_or(Seq(0), |event| event.seq)
    }

    fn last(&self) -> Seq {
        self.events.back().map_or(Seq(0), |event| event.seq)
    }

    /// The events from `max(from, first)`, at most `limit`, that pass `keep`.
    fn from(&self, from: Seq, limit: usize, keep: impl Fn(&Event) -> bool) -> Vec<Event> {
        let skip = usize::try_from(from.0.saturating_sub(self.first().0)).unwrap_or(usize::MAX);
        self.events
            .iter()
            .skip(skip)
            .filter(|event| keep(event))
            .take(limit)
            .cloned()
            .collect()
    }
}

/// The name of each world of `worlds` by its id.
fn by_id(worlds: &HashMap<WorldName, Ulid>) -> BTreeMap<Ulid, WorldName> {
    worlds
        .iter()
        .map(|(world, id)| (*id, world.clone()))
        .collect()
}

/// A journal in memory that keeps the last events, up to a limit. A restart of the server
/// loses it.
pub struct MemoryJournal {
    inner: Mutex<Inner>,
    limit: usize,
    id: Ulid,
    versions: StreamVersions,
}

impl MemoryJournal {
    /// A journal that keeps [`MEMORY_LIMIT`] events, whose live channel holds `capacity` events.
    ///
    /// # Errors
    ///
    /// [`BadJournal::Capacity`] for 0, a capacity that is not a power of two, or one above
    /// [`MAX_CAPACITY`].
    pub fn new(capacity: usize) -> Result<Self, BadJournal> {
        Self::with_limit(capacity, MEMORY_LIMIT)
    }

    /// A journal that keeps the last `limit` events, whose live channel holds `capacity` events.
    ///
    /// # Errors
    ///
    /// [`BadJournal::Capacity`] as for [`MemoryJournal::new`], and [`BadJournal::Limit`] for a
    /// `limit` of 0.
    pub fn with_limit(capacity: usize, limit: usize) -> Result<Self, BadJournal> {
        if !capacity.is_power_of_two() || capacity > MAX_CAPACITY {
            return Err(BadJournal::Capacity(capacity));
        }
        if limit == 0 {
            return Err(BadJournal::Limit);
        }
        let (live, _) = broadcast::channel(capacity);
        let streams_version = Ulid::generate();
        Ok(Self {
            inner: Mutex::new(Inner {
                events: VecDeque::new(),
                live,
                ids: ulid::Generator::new(),
                worlds: HashMap::new(),
                rules: HashMap::new(),
                streams_version,
            }),
            limit,
            id: Ulid::generate(),
            versions: StreamVersions::new(streams_version),
        })
    }

    fn lock(&self) -> MutexGuard<'_, Inner> {
        // A panic under the lock leaves the deque whole, so the data stays usable.
        self.inner.lock().unwrap_or_else(PoisonError::into_inner)
    }
}

impl MemoryJournal {
    /// Records `event` with the time `time`.
    #[cfg(test)]
    pub(crate) fn append_at(&self, event: &NewEvent, time: SystemTime) -> Event {
        self.record(self.lock(), event, time)
    }

    /// Records `event` with the time `time` in `inner`, which the caller locked.
    fn record(
        &self,
        mut inner: MutexGuard<'_, Inner>,
        event: &NewEvent,
        time: SystemTime,
    ) -> Event {
        let id = match inner.ids.generate_from_datetime(time) {
            Ok(id) => id,
            Err(overflow) => overflow.commit_overflow_increment(),
        };
        let world_id = *inner
            .worlds
            .entry(event.world.clone())
            .or_insert_with(Ulid::generate);
        let event = Event {
            seq: inner.last().next(),
            id,
            world: event.world.clone(),
            world_id: Some(world_id),
            kind: event.kind,
            source: event.source,
            text: event.text.clone(),
            time,
            depth: event.depth,
            metadata: event.metadata.clone(),
            streams: event.metadata.streams(event.streams.clone()),
            ways: event.ways,
        };
        if inner.events.len() == self.limit {
            inner.events.pop_front();
        }
        inner.events.push_back(Event {
            ways: Ways::NONE,
            ..event.clone()
        });
        // No receiver is not an error: the event stays in the journal.
        let _ = inner.live.send(event.clone());
        event
    }
}

impl Journal for MemoryJournal {
    fn append(&self, event: &NewEvent) -> Result<Event, JournalError> {
        let inner = self.lock();
        // The clock is read under the lock, so the times have the order of the numbers.
        let time = SystemTime::now();
        Ok(self.record(inner, event, time))
    }

    fn read(&self, from: Seq, limit: usize) -> Result<Page, JournalError> {
        let inner = self.lock();
        Ok(Page {
            events: inner.from(from, limit, |_| true),
            first: inner.first(),
            last: inner.last(),
        })
    }

    fn read_world(
        &self,
        world: &WorldName,
        from: Seq,
        limit: usize,
    ) -> Result<Vec<Event>, JournalError> {
        Ok(self.lock().from(from, limit, |event| event.world == *world))
    }

    fn search(&self, request: &SearchRequest) -> Result<SearchPage, JournalError> {
        let inner = self.lock();
        let first = inner.first().0;
        // The count of the events with a number below `seq`.
        let below = |seq: u64| {
            usize::try_from(seq.saturating_sub(first))
                .unwrap_or(usize::MAX)
                .min(inner.events.len())
        };
        let mut run = SearchRun::new(request, false);
        let ran_out = match request.start {
            SearchStart::Newest => run.walk(inner.events.iter().rev()),
            SearchStart::Before(seq) => run.walk(inner.events.range(..below(seq.0)).rev()),
            SearchStart::After(seq) => {
                run.walk(inner.events.range(below(seq.0.saturating_add(1))..))
            }
        };
        Ok(run.finish(ran_out))
    }

    fn rename_world(&self, old: &WorldName, new: &WorldName) -> Result<(), JournalError> {
        let mut inner = self.lock();
        if inner.events.iter().any(|event| event.world == *new) {
            return Err(JournalError::WorldHasEvents(new.clone()));
        }
        if old == new {
            return Ok(());
        }
        for event in inner.events.iter_mut().filter(|event| event.world == *old) {
            event.world = new.clone();
        }
        // A world with no event that had the new name loses its id, and the id of `old` moves.
        if let Some(taken) = inner.worlds.remove(new) {
            inner.rules.remove(&taken);
        }
        if let Some(id) = inner.worlds.remove(old) {
            inner.worlds.insert(new.clone(), id);
        }
        Ok(())
    }

    fn world_id(&self, world: &WorldName) -> Result<Ulid, JournalError> {
        Ok(*self
            .lock()
            .worlds
            .entry(world.clone())
            .or_insert_with(Ulid::generate))
    }

    fn worlds(&self) -> Result<BTreeMap<Ulid, WorldName>, JournalError> {
        Ok(by_id(&self.lock().worlds))
    }

    fn open(&self, from: Seq, limit: usize) -> Result<Opened, JournalError> {
        let inner = self.lock();
        Ok(Opened {
            first: inner.first(),
            last: inner.last(),
            live: inner.live.subscribe(),
            events: inner.from(from, limit, |_| true),
            streams_version: inner.streams_version,
        })
    }

    fn set_streams(&self, world: &WorldName, change: &StreamsChange) -> Result<(), JournalError> {
        let mut inner = self.lock();
        let id = *inner
            .worlds
            .entry(world.clone())
            .or_insert_with(Ulid::generate);
        let first = inner.first();
        for (seq, streams) in &change.lines {
            // The journal can drop an old line between the read of the caller and this call.
            let place = seq.0.checked_sub(first.0).map(usize::try_from);
            if let Some(Ok(place)) = place
                && let Some(event) = inner.events.get_mut(place)
            {
                event.streams = event.metadata.streams(streams.clone());
            }
        }
        match &change.rules {
            Some(rules) => inner.rules.insert(id, rules.clone()),
            None => inner.rules.remove(&id),
        };
        let holds_line = inner
            .events
            .iter()
            .any(|event| event.world == *world && LineKinds::GAME.holds(event));
        if holds_line {
            inner.streams_version = Ulid::generate();
            self.versions.announce(inner.streams_version);
        }
        Ok(())
    }

    fn stream_rules(&self, world: &WorldName) -> Result<Option<Fingerprint>, JournalError> {
        let inner = self.lock();
        let id = inner.worlds.get(world);
        Ok(id.and_then(|id| inner.rules.get(id)).cloned())
    }

    fn stream_versions(&self) -> &StreamVersions {
        &self.versions
    }

    fn last(&self) -> Seq {
        self.lock().last()
    }

    fn journal_id(&self) -> Ulid {
        self.id
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    use proptest::prelude::*;

    use super::contract::new_event;
    use super::*;

    #[test]
    fn a_memory_journal_refuses_stored() {
        let journal = MemoryJournal::new(16).unwrap();
        journal.append(&new_event("alpha/aria", "one")).unwrap();
        assert!(matches!(
            journal.stored(Seq(1), 10),
            Err(RestoreError::InMemory)
        ));
        assert!(matches!(journal.head(), Err(RestoreError::InMemory)));
    }

    #[test]
    fn a_memory_journal_refuses_a_restore() {
        let journal = MemoryJournal::new(16).unwrap();
        let head = Head {
            journal_id: Ulid::generate(),
            created_ms: 0,
            anchor_seq: Seq(0),
            anchor_hash: [0; 64],
            last_seq: Seq(0),
            last_hash: [0; 64],
            worlds: BTreeMap::new(),
        };
        assert!(matches!(
            journal.restore(&head, Chain::V2),
            Err(RestoreError::InMemory)
        ));
    }

    /// A source of random bits that gives only one bits.
    struct Ones;

    impl rand_core::TryRng for Ones {
        type Error = std::convert::Infallible;

        fn try_next_u32(&mut self) -> Result<u32, Self::Error> {
            Ok(u32::MAX)
        }

        fn try_next_u64(&mut self) -> Result<u64, Self::Error> {
            Ok(u64::MAX)
        }

        fn try_fill_bytes(&mut self, dst: &mut [u8]) -> Result<(), Self::Error> {
            dst.fill(!0);
            Ok(())
        }
    }

    fn make() -> Arc<dyn Journal> {
        Arc::new(MemoryJournal::new(DEFAULT_CAPACITY).unwrap())
    }

    crate::journal_contract!(make);

    fn ring(capacity: usize, limit: usize) -> Arc<MemoryJournal> {
        Arc::new(MemoryJournal::with_limit(capacity, limit).unwrap())
    }

    fn fill(journal: &dyn Journal, world: &str, count: u64) {
        for i in 1..=count {
            journal.append(&new_event(world, &i.to_string())).unwrap();
        }
    }

    fn seqs(events: &[Event]) -> Vec<u64> {
        events.iter().map(|event| event.seq.0).collect()
    }

    /// Every event that is ready now, as sequence numbers.
    fn ready(subscription: &mut Subscription) -> Vec<u64> {
        std::iter::from_fn(|| subscription.try_next())
            .map(|item| item.expect("no error").seq.0)
            .collect()
    }

    #[test]
    fn an_id_has_the_time_of_its_event() {
        let event = MemoryJournal::new(DEFAULT_CAPACITY)
            .unwrap()
            .append(&new_event("alpha/aria", "one"))
            .unwrap();
        let millis = event
            .time
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_millis();
        assert_eq!(u128::from(event.id.timestamp_ms()), millis);
    }

    #[test]
    fn an_id_after_a_full_millisecond_keeps_the_order() {
        let journal = MemoryJournal::new(DEFAULT_CAPACITY).unwrap();
        let later = SystemTime::now() + std::time::Duration::from_secs(3600);
        let full = journal
            .lock()
            .ids
            .generate_from_datetime_with_source(later, &mut Ones)
            .unwrap();
        let first = journal.append(&new_event("alpha/aria", "one")).unwrap().id;
        let second = journal.append(&new_event("alpha/aria", "two")).unwrap().id;
        assert!(full < first && first < second, "{full} {first} {second}");
    }

    #[test]
    fn capacity_rules() {
        for (capacity, accepted) in [
            (0, false),
            (3, false),
            (4, true),
            (65_536, true),
            (131_072, false),
        ] {
            assert_eq!(
                MemoryJournal::new(capacity).is_ok(),
                accepted,
                "capacity {capacity}"
            );
        }
    }

    #[test]
    fn a_limit_of_zero_is_refused() {
        assert_eq!(
            MemoryJournal::with_limit(4, 0).err(),
            Some(BadJournal::Limit)
        );
    }

    #[test]
    fn a_full_journal_drops_its_oldest_event() {
        let journal = ring(4, 4);
        fill(&*journal, "alpha/aria", 6);
        let page = journal.read(Seq(0), 10).unwrap();
        assert_eq!(seqs(&page.events), [3, 4, 5, 6]);
        assert_eq!((page.first, page.last), (Seq(3), Seq(6)));
        let next = journal.append(&new_event("alpha/aria", "7")).unwrap();
        assert_eq!(next.seq, Seq(7));
    }

    #[test]
    fn a_read_of_one_world_below_the_oldest_kept_event() {
        let journal = ring(4, 4);
        fill(&*journal, "alpha/aria", 6);
        let events = journal.read_world(&"alpha/aria".parse().unwrap(), Seq(1), 10);
        assert_eq!(seqs(&events.unwrap()), [3, 4, 5, 6]);
    }

    #[test]
    fn the_limit_of_the_server_journal() {
        let journal = MemoryJournal::new(DEFAULT_CAPACITY).unwrap();
        fill(&journal, "alpha/aria", 100_001);
        let page = journal.read(Seq(1), 1).unwrap();
        assert_eq!((page.first, page.last), (Seq(2), Seq(100_001)));
    }

    #[test]
    fn receiver_at_capacity_is_not_cut() {
        let journal: Arc<dyn Journal> = ring(4, 100);
        let mut subscription = Subscription::open(&journal, Seq(1)).unwrap();
        fill(&*journal, "alpha/aria", 4);
        assert_eq!(ready(&mut subscription), [1, 2, 3, 4]);
    }

    #[test]
    fn receiver_past_capacity_is_cut() {
        let journal: Arc<dyn Journal> = ring(4, 100);
        let mut subscription = Subscription::open(&journal, Seq(1)).unwrap();
        fill(&*journal, "alpha/aria", 5);
        assert!(matches!(
            subscription.try_next(),
            Some(Err(StreamError::Lagged(1)))
        ));
    }

    #[test]
    fn stream_ends_after_a_lag() {
        let journal: Arc<dyn Journal> = ring(4, 100);
        let subscription = Subscription::open(&journal, Seq(1)).unwrap();
        fill(&*journal, "alpha/aria", 5);
        drop(journal);
        let items: Vec<_> =
            futures::executor::block_on(futures::StreamExt::collect(subscription.into_stream()));
        assert!(matches!(items.as_slice(), [Err(StreamError::Lagged(1))]));
    }

    #[test]
    fn a_subscribe_below_the_oldest_kept_event() {
        let journal: Arc<dyn Journal> = ring(4, 4);
        fill(&*journal, "alpha/aria", 6);
        let mut subscription = Subscription::open(&journal, Seq(1)).unwrap();
        assert_eq!(
            (subscription.first(), subscription.last()),
            (Seq(3), Seq(6))
        );
        assert_eq!(ready(&mut subscription), [3, 4, 5, 6]);
    }

    #[test]
    fn the_journal_drops_the_next_number() {
        let journal: Arc<dyn Journal> = ring(4, 4);
        fill(&*journal, "alpha/aria", 4);
        let page = std::num::NonZeroUsize::new(2).unwrap();
        let mut subscription = Subscription::open_paged(&journal, Seq(1), page).unwrap();
        assert_eq!(subscription.try_next().unwrap().unwrap().seq, Seq(1));
        fill(&*journal, "alpha/aria", 3);
        assert_eq!(subscription.try_next().unwrap().unwrap().seq, Seq(2));
        assert!(matches!(
            subscription.try_next(),
            Some(Err(StreamError::Gap {
                expected: Seq(3),
                found: Seq(4)
            }))
        ));
        let mut again = Subscription::open(&journal, Seq(3)).unwrap();
        assert_eq!(again.first(), Seq(4));
        assert_eq!(ready(&mut again)[0], 4);
    }

    #[test]
    fn a_backlog_page_past_last_is_cut() {
        let journal: Arc<dyn Journal> = ring(DEFAULT_CAPACITY, 100);
        fill(&*journal, "alpha/aria", 3);
        let page = std::num::NonZeroUsize::new(2).unwrap();
        let mut subscription = Subscription::open_paged(&journal, Seq(1), page).unwrap();
        fill(&*journal, "alpha/aria", 2);
        assert_eq!(ready(&mut subscription), [1, 2, 3, 4, 5]);
    }

    #[test]
    fn streams_never_skip_on_a_small_ring() {
        let mut runner = proptest::test_runner::TestRunner::default();
        runner
            .run(
                &(1_usize..=8, 1_usize..=4, contract::operations()),
                |(limit, page, operations)| {
                    contract::streams_never_skip_with(
                        &|| ring(4, limit),
                        std::num::NonZeroUsize::new(page).unwrap(),
                        &operations,
                    );
                    Ok(())
                },
            )
            .unwrap();
    }

    proptest! {
        #[test]
        fn ring_never_passes_its_limit(limit in 1_usize..20, count in 0_u64..100) {
            let journal = ring(4, limit);
            fill(&*journal, "alpha/aria", count);
            let page = journal.read(Seq(0), usize::MAX).unwrap();
            let kept = usize::try_from(count).unwrap().min(limit);
            prop_assert_eq!(page.events.len(), kept);
            prop_assert_eq!(page.last, Seq(count));
        }

        #[test]
        fn ring_reads_any_number(limit in 1_usize..20, count in 0_u64..60, from in 0_u64..90) {
            let journal = ring(4, limit);
            fill(&*journal, "alpha/aria", count);
            let page = journal.read(Seq(from), 8).unwrap();
            let world = journal.read_world(&"alpha/aria".parse().unwrap(), Seq(from), 8).unwrap();
            prop_assert!(page.events.windows(2).all(|pair| pair[1].seq == pair[0].seq.next()));
            prop_assert_eq!(page.events, world);
        }

        #[test]
        fn search_dropping_gives_each_kept_line_one_time(
            count in 0_u64..40,
            dropped in proptest::collection::btree_set(1_u64..40, 0..40),
            stops in proptest::collection::btree_set(1_u64..40, 0..40),
            limit in 1_usize..6,
            step in 1_usize..8,
            (direction, from) in (0_u8..3, 0_u64..45),
        ) {
            let journal = MemoryJournal::new(DEFAULT_CAPACITY).unwrap();
            fill(&journal, "alpha/aria", count);
            let start = match direction {
                0 => SearchStart::Newest,
                1 => SearchStart::Before(Seq(from)),
                _ => SearchStart::After(Seq(from)),
            };
            let mut request = SearchRequest {
                start,
                limit,
                step,
                only_main: true,
                ..contract::search_for(Some("alpha/aria"), "")
            };
            let mut kept = Vec::new();
            loop {
                let mut judged = 0;
                let page = search_dropping(&journal, &request, &mut |event| {
                    judged += 1;
                    Ok(Judged {
                        dropped: dropped.contains(&event.seq.0),
                        stop: stops.contains(&event.seq.0),
                    })
                })
                .unwrap();
                kept.extend(page.events.iter().map(|event| event.seq.0));
                let Some(next) = page.next else {
                    break;
                };
                prop_assert!(judged >= 1, "a call that goes on judged no line");
                request.start = request.start_after(next);
            }
            let mut expected: Vec<u64> = (1..=count)
                .filter(|seq| match start {
                    SearchStart::Newest => true,
                    SearchStart::Before(Seq(from)) => *seq < from,
                    SearchStart::After(Seq(from)) => *seq > from,
                })
                .filter(|seq| !dropped.contains(seq))
                .collect();
            if !matches!(start, SearchStart::After(_)) {
                expected.reverse();
            }
            prop_assert_eq!(kept, expected);
        }
    }
}
