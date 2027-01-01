//! What the person saw. For each world, it keeps which events are unseen, the read positions that
//! this gives, and which world has the unseen mark. It does no I/O and knows no layout, so its
//! caller says which pane shows a line.

use std::collections::{BTreeSet, HashMap, VecDeque};
use std::sync::Arc;

use mu_client::{JournalId, PresenceState, ReadPositions, WorldId};
use mu_config::SeenRules;
use mu_config::stream::{StreamName, read_up_to};

use crate::edge::{Owner, PaneId, PaneKey, TabPart};

/// The most entries of one world. A game can make many sets of streams.
const ENTRIES_MAX: usize = 256;

/// One minute in milliseconds.
const MINUTE_MS: i64 = 60_000;

/// The kind of an event that counts, as far as it decides which pane shows the event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A line of the game or of a script.
    Line,
    /// A prompt. A pane of several worlds shows none, and neither does a tab.
    Prompt,
    /// A lost connection. If no output shows it, each pane of its world counts for it.
    Lost,
}

/// An event that counts.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Counted<'a> {
    kind: Kind,
    streams: &'a [StreamName],
    seq: u64,
    news: bool,
}

impl<'a> Counted<'a> {
    /// The event `seq` of `kind` in `streams`. `news` says whether it gives the unseen mark.
    pub(crate) const fn new(kind: Kind, streams: &'a [StreamName], seq: u64, news: bool) -> Self {
        Self {
            kind,
            streams,
            seq,
            news,
        }
    }
}

/// The events of one kind of a world that had the same set of streams.
#[derive(Debug)]
struct Entry {
    kind: Kind,
    streams: Vec<StreamName>,
    /// The numbers of the events that nobody saw, in their order.
    unseen: VecDeque<u64>,
    last: u64,
    /// The number of the last event that gives the unseen mark, or 0 for none.
    last_news: u64,
    /// Whether a pane of this client showed one of the events.
    shown: bool,
}

impl Entry {
    /// Takes the position `read` of the person in one of the streams.
    fn cover(&mut self, read: u64) {
        let seen = self.unseen.partition_point(|seq| *seq <= read);
        self.unseen.drain(..seen);
    }

    /// Whether the entry holds unseen news after the event `visited`.
    fn has_news(&self, visited: u64) -> bool {
        self.last_news > visited
            && self
                .unseen
                .front()
                .is_some_and(|first| *first <= self.last_news)
    }
}

/// What the person saw of one world.
#[derive(Debug, Default)]
struct WorldSight {
    entries: Vec<Entry>,
    /// The number of the last event at the start or the end of the last visit.
    visited: u64,
    /// Whether the world keeps its mark until the next visit: a text came back, or the world left
    /// the list with news.
    keeps_mark: bool,
}

impl WorldSight {
    /// Whether the world has news that the person did not see.
    fn has_news(&self) -> bool {
        let mut entries = self.entries.iter();
        self.keeps_mark || entries.any(|entry| entry.has_news(self.visited))
    }

    /// Takes `event`, which the person already read up to `read`. An event that came before, such
    /// as one of a replay, changes nothing.
    fn record(&mut self, event: Counted<'_>, read: u64) {
        let found = self
            .entries
            .iter()
            .position(|entry| entry.kind == event.kind && entry.streams == event.streams);
        let index = found.unwrap_or_else(|| self.add(event));
        let entry = &mut self.entries[index];
        if event.seq <= entry.last {
            return;
        }
        entry.last = event.seq;
        if event.news {
            entry.last_news = event.seq;
        }
        entry.unseen.push_back(event.seq);
        entry.cover(read);
    }

    /// Adds an empty entry for `event`, and gives its index. Past the limit, it takes the place of
    /// the entry whose last event is the oldest.
    fn add(&mut self, event: Counted<'_>) -> usize {
        let entry = Entry {
            kind: event.kind,
            streams: event.streams.to_vec(),
            unseen: VecDeque::new(),
            last: 0,
            last_news: 0,
            shown: false,
        };
        let oldest = (0..self.entries.len()).min_by_key(|index| self.entries[*index].last);
        if let Some(index) = oldest.filter(|_| self.entries.len() >= ENTRIES_MAX) {
            self.entries[index] = entry;
            index
        } else {
            self.entries.push(entry);
            self.entries.len() - 1
        }
    }

    /// The position of `stream`: the number before its first unseen event, or the number of its
    /// last event.
    fn position(&self, stream: &StreamName) -> u64 {
        let of_stream = || {
            let entries = self.entries.iter();
            entries.filter(|entry| entry.streams.contains(stream))
        };
        let unseen = of_stream().filter_map(|entry| entry.unseen.front()).min();
        unseen.map_or_else(
            || of_stream().map(|entry| entry.last).max().unwrap_or(0),
            |first| first - 1,
        )
    }
}

/// The read positions of the person, which all clients share.
#[derive(Debug, Default)]
struct Person {
    /// The id of the journal of the positions. The positions can come before that journal does.
    journal: JournalId,
    positions: ReadPositions,
}

impl Person {
    /// The highest position in one of `streams` of `world`, or 0 for none.
    fn read(&self, world: WorldId, streams: &[StreamName]) -> u64 {
        read_up_to(streams, |stream| {
            let key = (world, stream.as_str().to_owned());
            self.positions.get(&key).copied()
        })
    }
}

/// What the person saw of each world, on this client and on the others.
#[derive(Debug)]
pub(crate) struct Sight {
    worlds: HashMap<WorldId, WorldSight>,
    /// The panes that show their newest row.
    panes: Vec<PaneId>,
    window_focus: bool,
    /// The time of the last use, in milliseconds since the Unix epoch.
    used_ms: i64,
    rules: SeenRules,
    /// The id of the journal of the events, or empty before the first one.
    journal: JournalId,
    person: Person,
    /// The positions that this client gives.
    positions: Arc<ReadPositions>,
}

impl Sight {
    /// The state of a client that the person used at `now`, in a window with the focus.
    pub(crate) fn new(now: i64) -> Self {
        Self {
            worlds: HashMap::new(),
            panes: Vec::new(),
            window_focus: true,
            used_ms: now,
            rules: SeenRules::default(),
            journal: JournalId::default(),
            person: Person::default(),
            positions: Arc::default(),
        }
    }

    /// Takes the panes that show their newest row.
    pub(crate) fn show(&mut self, panes: Vec<PaneId>) {
        self.panes = panes;
    }

    /// The panes that show their newest row.
    pub(crate) fn panes(&self) -> &[PaneId] {
        &self.panes
    }

    /// Takes whether the window has the focus.
    pub(crate) const fn focus_window(&mut self, has: bool) {
        self.window_focus = has;
    }

    /// Takes a use of the client at `now`.
    pub(crate) const fn note_use(&mut self, now: i64) {
        self.used_ms = now;
    }

    /// The rules for a seen line.
    pub(crate) const fn rules(&self) -> SeenRules {
        self.rules
    }

    /// Takes new rules for a seen line.
    pub(crate) const fn set_rules(&mut self, rules: SeenRules) {
        self.rules = rules;
    }

    /// Whether the rules let a visible line count as seen at `now`.
    pub(crate) fn counts(&self, now: i64) -> bool {
        let idle = i64::from(self.rules.idle_minutes.get()) * MINUTE_MS;
        (self.window_focus || !self.rules.terminal_focus)
            && (idle == 0 || now.saturating_sub(self.used_ms) <= idle)
    }

    /// Takes `event` of `world`.
    pub(crate) fn record(&mut self, world: WorldId, event: Counted<'_>) {
        let read = if self.person.journal == self.journal {
            self.person.read(world, event.streams)
        } else {
            0
        };
        self.of(world).record(event, read);
    }

    /// Whether the person read the event `seq` of `world` in one of `streams`, on any client.
    pub(crate) fn has_read(&self, world: WorldId, streams: &[StreamName], seq: u64) -> bool {
        self.person.journal == self.journal && self.person.read(world, streams) >= seq
    }

    /// Counts each entry that `shows` takes as seen, of `only` or of each world.
    pub(crate) fn look(
        &mut self,
        only: Option<WorldId>,
        shows: impl Fn(WorldId, Kind, &[StreamName]) -> bool,
    ) {
        for (id, world) in &mut self.worlds {
            if only.is_some_and(|only| only != *id) {
                continue;
            }
            for entry in &mut world.entries {
                if shows(*id, entry.kind, &entry.streams) {
                    entry.unseen.clear();
                    entry.shown = true;
                }
            }
        }
    }

    /// Raises the positions of `only` or of each world. A stream has a position after a pane of
    /// this client showed one of its events. A line that another client showed can be the one that
    /// held a position back, so this does not depend on what the panes show now.
    pub(crate) fn raise(&mut self, only: Option<WorldId>) {
        for (id, world) in &self.worlds {
            if only.is_some_and(|only| only != *id) {
                continue;
            }
            let shown = world.entries.iter().filter(|entry| entry.shown);
            let streams: BTreeSet<&StreamName> = shown.flat_map(|entry| &entry.streams).collect();
            for stream in streams {
                let read = world.position(stream);
                let key = (*id, stream.as_str().to_owned());
                if read > self.positions.get(&key).copied().unwrap_or(0) {
                    Arc::make_mut(&mut self.positions).insert(key, read);
                }
            }
        }
    }

    /// Takes the start or the end of a visit of `world`, which clears its mark.
    pub(crate) fn visit(&mut self, world: WorldId) {
        let world = self.of(world);
        let last = world.entries.iter().map(|entry| entry.last).max();
        world.visited = world.visited.max(last.unwrap_or(0));
        world.keeps_mark = false;
    }

    /// Takes a text that came back for `world`, which gives it the mark.
    pub(crate) fn give_back(&mut self, world: WorldId) {
        self.of(world).keeps_mark = true;
    }

    /// Whether `world` has news that the person did not see.
    pub(crate) fn has_news(&self, world: WorldId) -> bool {
        self.worlds.get(&world).is_some_and(WorldSight::has_news)
    }

    /// Forgets the events and the positions of `world`, which left the list of the worlds. After a
    /// Reset, the world can move to the id that took its name, and an old position would hide the
    /// lines of that id. The mark stays.
    pub(crate) fn forget(&mut self, world: WorldId) {
        if let Some(sight) = self.worlds.get_mut(&world) {
            *sight = WorldSight {
                keeps_mark: sight.has_news(),
                ..Default::default()
            };
        }
        if self.positions.keys().any(|(id, _)| *id == world) {
            Arc::make_mut(&mut self.positions).retain(|(id, _), _| *id != world);
        }
    }

    /// Takes a clock that shows `now`. After a clock that went back, the last use is not in the
    /// future.
    pub(crate) fn follow_clock(&mut self, now: i64) {
        self.used_ms = self.used_ms.min(now);
    }

    /// Takes the journal `id` of the events, whose last event is `last`. Another journal starts
    /// with no event and no position, and an old copy of the same journal drops what is past its
    /// end. A mark that stays until the next visit stays here too. Says whether the journal is the
    /// same one.
    pub(crate) fn follow_journal(&mut self, id: JournalId, last: u64) -> bool {
        let same = self.journal == id;
        self.journal = id;
        let kept = if same { last } else { 0 };
        for world in self.worlds.values_mut() {
            world.entries.retain(|entry| entry.last <= kept);
            world.visited = world.visited.min(kept);
        }
        if self.positions.values().any(|read| *read > kept) {
            Arc::make_mut(&mut self.positions).retain(|_, read| *read <= kept);
        }
        // The positions of the person come on another stream, so the old ones can still be here.
        if same && self.person.journal == self.journal {
            self.person.positions.retain(|_, read| *read <= last);
        }
        self.cover();
        same
    }

    /// Forgets the events of each world, because their streams changed, and a replay gives them
    /// again. The numbers still name the same events, so the visits, the marks that stay and the
    /// positions stay.
    pub(crate) fn forget_streams(&mut self) {
        for world in self.worlds.values_mut() {
            world.entries.clear();
        }
    }

    /// Takes positions of the person in `journal`: each one with `whole`, else the ones that
    /// changed.
    pub(crate) fn learn(&mut self, journal: JournalId, whole: bool, positions: ReadPositions) {
        if whole || self.person.journal != journal {
            self.person = Person { journal, positions };
        } else {
            self.person.positions.extend(positions);
        }
        self.cover();
    }

    /// Counts each event that a position of the person covers as seen.
    fn cover(&mut self) {
        if self.person.journal != self.journal {
            return;
        }
        for (id, world) in &mut self.worlds {
            for entry in &mut world.entries {
                entry.cover(self.person.read(*id, &entry.streams));
            }
        }
    }

    /// What this client tells the server, with the current world `current`.
    pub(crate) fn state(&self, current: Option<WorldId>) -> PresenceState {
        PresenceState {
            journal_id: self.journal.clone(),
            used_ms: self.used_ms,
            current_world: current,
            positions: Arc::clone(&self.positions),
        }
    }

    /// Gives the world `to` what the person saw of the world `from`: its events, its mark and
    /// its positions.
    pub(crate) fn move_world(&mut self, from: WorldId, to: WorldId) {
        if let Some(sight) = self.worlds.remove(&from) {
            self.worlds.insert(to, sight);
        }
        if self.positions.keys().any(|(id, _)| *id == from) {
            let positions = Arc::make_mut(&mut self.positions);
            let moved = positions.extract_if(.., |(id, _), _| *id == from);
            let moved: Vec<_> = moved.collect();
            for ((_, stream), read) in moved {
                positions.insert((to, stream), read);
            }
        }
    }

    fn of(&mut self, world: WorldId) -> &mut WorldSight {
        self.worlds.entry(world).or_default()
    }
}

/// Whether one of the visible panes `visible` shows an event of `world` of `kind` in `streams`,
/// which goes to the output panes `routed`. A tab of persons shows only a part of its stream, so it
/// counts for no event.
pub(crate) fn is_visible(
    visible: &[PaneKey],
    routed: &[PaneKey],
    world: WorldId,
    kind: Kind,
    streams: &[StreamName],
) -> bool {
    if kind == Kind::Lost && routed.is_empty() {
        return visible.iter().any(|pane| pane.owner.world() == Some(world));
    }
    visible.iter().any(|pane| {
        let is_routed = routed
            .iter()
            .any(|key| key.owner == pane.owner && key.block == pane.block);
        let in_tab = pane.tab.as_ref().is_none_or(|tab| {
            kind != Kind::Prompt
                && tab.world.is_none_or(|each| each == world)
                && matches!(&tab.part, TabPart::Stream(name)
                    if streams.iter().any(|stream| stream.as_str() == name))
        });
        is_routed && in_tab && !(kind == Kind::Prompt && matches!(pane.owner, Owner::Worlds(_)))
    })
}
