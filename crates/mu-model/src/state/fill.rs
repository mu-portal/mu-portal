//! The input history of each world from the journal: the fill that reads the typed texts of a
//! world, and the `typed` events of this client and of other clients that the stream gives.
//!
//! A text that this client typed goes into its history at once, and the server records it. Its
//! `typed` event then comes from the stream, and the fill can read it too. The numbers of those
//! events keep each one from entering the history a second time.

use std::collections::hash_map::Entry;
use std::collections::{HashMap, HashSet, VecDeque};

use mu_client::{NamedWorld, WorldId};
use mu_proto::{Event, SearchLinesResponse};

use crate::edge::{Level, Owner, StatePart, TabKey};
use crate::history::HISTORY_LIMIT;
use crate::input::{CallError, Effect, FillKind, TypedId};
use crate::state::State;
use crate::state::search::{Answered, LineRules, sent_text};
use crate::state::session::World;
use crate::target::{Typed, persons_key};

/// The most events of one step of a fill.
const STEP: u32 = 200;

/// The calls of `RecordTyped`, and the typed texts whose calls wait. The server numbers the texts
/// as their calls arrive, so each world has one call at a time.
///
/// An answer names its call and not its world, because the id of a world can change while the
/// call is with the server. A client that ends drops the texts that wait.
#[derive(Debug, Default)]
pub(crate) struct TypedQueue {
    /// The count of the calls so far, which gives each call its identity.
    calls: u64,
    /// Each world that has a call with the server.
    worlds: HashMap<WorldId, Recording>,
}

/// The call of a world that is with the server, and the texts that wait behind it.
#[derive(Debug)]
struct Recording {
    call: TypedId,
    /// The count of the Resets when the player typed the text of the call.
    resets: u64,
    /// Each text that waits, with the count of the Resets when the player typed it.
    waiting: VecDeque<(Typed, u64)>,
}

/// What the answer of a call ends.
#[derive(Debug)]
struct Recorded {
    world: WorldId,
    /// The count of the Resets when the player typed the text of the call.
    resets: u64,
    /// The next call of the world and its text, which go now.
    next: Option<(TypedId, Typed)>,
}

impl TypedQueue {
    /// Adds a text of `world`. Gives its call if it goes now, and none if the text waits.
    #[must_use = "the call that this gives must go"]
    fn push(&mut self, world: WorldId, typed: Typed, resets: u64) -> Option<(TypedId, Typed)> {
        match self.worlds.entry(world) {
            Entry::Occupied(mut recording) => {
                let waiting = &mut recording.get_mut().waiting;
                waiting.push_back((typed, resets));
                None
            }
            Entry::Vacant(free) => {
                self.calls += 1;
                let call = TypedId(self.calls);
                free.insert(Recording {
                    call,
                    resets,
                    waiting: VecDeque::new(),
                });
                Some((call, typed))
            }
        }
    }

    /// Ends `call`, and starts the next call of its world. None if no world has that call.
    fn answered(&mut self, call: TypedId) -> Option<Recorded> {
        let (&world, recording) = self.worlds.iter_mut().find(|(_, each)| each.call == call)?;
        let resets = recording.resets;
        let next = if let Some((typed, typed_resets)) = recording.waiting.pop_front() {
            self.calls += 1;
            recording.call = TypedId(self.calls);
            recording.resets = typed_resets;
            Some((recording.call, typed))
        } else {
            self.worlds.remove(&world);
            None
        };
        Some(Recorded {
            world,
            resets,
            next,
        })
    }

    /// Gives the world `to` the call and the texts of the world `from`.
    pub(crate) fn move_world(&mut self, from: WorldId, to: WorldId) {
        if let Some(recording) = self.worlds.remove(&from) {
            self.worlds.insert(to, recording);
        }
    }
}

/// The fills of the histories, and the `typed` events of each world. In this file, a Reset is one to
/// another journal. A Reset for other streams of the same journal forgets nothing here. It only
/// starts each failed fill again, as a resume does.
#[derive(Debug, Default)]
pub(crate) struct Fills {
    /// The count of the Resets of the stream.
    resets: u64,
    /// The number of the last event that the stream gave since the last Reset.
    last_read: u64,
    /// The last event of the replay of the last Reset.
    replay_end: u64,
    worlds: HashMap<WorldId, Own>,
    /// The worlds whose fill waits, in order.
    queue: VecDeque<WorldId>,
    /// The fill that runs.
    running: Option<Running>,
}

/// What the fills know of one world since the last Reset.
#[derive(Debug, Default)]
struct Own {
    status: Status,
    /// The numbers of the `typed` events that the history holds: the ones that this client
    /// recorded, and the ones of other clients that joined from the stream.
    taken: HashSet<u64>,
    /// The count of the typed texts of this client whose `RecordTyped` has no answer, also of the
    /// ones whose call waits. It counts only the texts typed since the last Reset.
    open: usize,
    /// The `typed` events and the answer of a step that wait for the answers of those calls.
    held: VecDeque<Held>,
}

/// The part of the history of the `typed` event `event`: the tab of its destination, or none for
/// a text of an editor with no binding.
fn typed_tab(event: &Event) -> Option<TabKey> {
    let to = event.typed_to.as_option()?;
    Some(persons_key(&to.names))
}

/// Where the fill of a world is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Status {
    /// The fill did not start.
    #[default]
    None,
    /// The fill waits, runs or ended. It reads the events up to `bound`, and the stream gives
    /// each newer one.
    Started { bound: u64 },
    /// A step of the fill failed. The next resume or Reset starts it again.
    Failed,
}

/// An item of the stream or of the fill that waits for the answers of `RecordTyped`.
#[derive(Debug)]
enum Held {
    Event {
        seq: u64,
        tab: Option<TabKey>,
        text: String,
    },
    Step(Box<SearchLinesResponse>),
}

/// The fill that runs.
#[derive(Debug)]
struct Running {
    world: WorldId,
    bound: u64,
    kind: FillKind,
    /// The kept texts with their parts of the history, the newest first.
    kept: Vec<(Option<TabKey>, String)>,
    /// The place in `kept` of the text of each part that the read kept last.
    last: HashMap<Option<TabKey>, usize>,
    /// Whether the read of the kind `Typed` found an event.
    found: bool,
    /// The next step reads the events below this number.
    before: u64,
    step: Step,
}

/// Where the step of the running fill is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    /// The next step must go.
    Due,
    /// The step waits for the call or runs.
    Asked,
    /// The answer of the step waits for the answers of `RecordTyped`.
    Held,
}

/// What a step of the fill gave.
enum Stepped {
    /// The fill reads on.
    More,
    /// The fill ended with these texts and their parts of the history, the newest first.
    Done(WorldId, Vec<(Option<TabKey>, String)>),
}

impl Fills {
    /// The count of the Resets of the stream.
    pub(crate) const fn resets(&self) -> u64 {
        self.resets
    }

    /// Notes that the stream gave the event `seq`.
    pub(crate) fn read(&mut self, seq: u64) {
        self.last_read = self.last_read.max(seq);
    }

    /// Forgets each fill, each held item and each number, for a new replay that ends with the
    /// event `last_seq`.
    pub(crate) fn reset(&mut self, last_seq: u64) {
        *self = Self {
            resets: self.resets + 1,
            replay_end: last_seq,
            ..Self::default()
        };
    }

    /// The bound of a fill that starts now: the end of the replay, or the last event that the
    /// stream gave if it is later.
    const fn bound(&self) -> u64 {
        if self.replay_end > self.last_read {
            self.replay_end
        } else {
            self.last_read
        }
    }

    /// Lets the fill of `world` wait, if it did not start since the last Reset.
    pub(crate) fn listed(&mut self, world: WorldId) {
        let bound = self.bound();
        let own = self.worlds.entry(world).or_default();
        if own.status == Status::None {
            own.status = Status::Started { bound };
            self.queue.push_back(world);
        }
    }

    /// Takes `world` out of the queue, because it left the list of the worlds.
    pub(crate) fn unlisted(&mut self, world: WorldId) {
        if let Some(at) = self.queue.iter().position(|each| *each == world) {
            self.queue.remove(at);
            if let Some(own) = self.worlds.get_mut(&world) {
                own.status = Status::None;
            }
        }
    }

    /// Lets the fill of each world of `worlds` whose fill failed wait again, in the order of
    /// `worlds`.
    pub(crate) fn resume(&mut self, worlds: impl IntoIterator<Item = WorldId>) {
        let bound = self.bound();
        for world in worlds {
            if let Some(own) = self.worlds.get_mut(&world)
                && own.status == Status::Failed
            {
                own.status = Status::Started { bound };
                self.queue.push_back(world);
            }
        }
    }

    /// Gives the world `to` what the fills know of the world `from`.
    pub(crate) fn move_world(&mut self, from: WorldId, to: WorldId) {
        if let Some(own) = self.worlds.remove(&from) {
            self.worlds.insert(to, own);
        }
        let running = self.running.as_mut().map(|running| &mut running.world);
        for world in self.queue.iter_mut().chain(running) {
            if *world == from {
                *world = to;
            }
        }
    }

    /// Notes a typed text of `world`, whose call of `RecordTyped` goes now or later.
    pub(crate) fn call(&mut self, world: WorldId) {
        self.worlds.entry(world).or_default().open += 1;
    }

    /// Takes the answer of a call of `RecordTyped` for a text of `world`, typed at the count of
    /// Resets `resets`, with the number of its event, or none if the call failed. Gives the held
    /// items when each typed text of the world has its answer.
    fn answered(&mut self, world: WorldId, resets: u64, seq: Option<u64>) -> Vec<Held> {
        if resets != self.resets {
            return Vec::new();
        }
        let Some(own) = self.worlds.get_mut(&world) else {
            return Vec::new();
        };
        own.open = own.open.saturating_sub(1);
        if let Some(seq) = seq {
            own.taken.insert(seq);
        }
        if own.open == 0 {
            own.held.drain(..).collect()
        } else {
            Vec::new()
        }
    }

    /// Holds the `typed` event `seq` of `world` while a call of the world has no answer. `true` if
    /// it holds it.
    fn hold_event(&mut self, world: WorldId, seq: u64, tab: Option<&TabKey>, text: &str) -> bool {
        let Some(own) = self.worlds.get_mut(&world).filter(|own| own.open > 0) else {
            return false;
        };
        own.held.push_back(Held::Event {
            seq,
            tab: tab.cloned(),
            text: text.to_owned(),
        });
        true
    }

    /// Whether the `typed` event `seq` of `world` joins the history: the history does not hold
    /// it, and the fill of the world started and does not read it. A joined event is noted.
    fn joins(&mut self, world: WorldId, seq: u64) -> bool {
        let Some(own) = self.worlds.get_mut(&world) else {
            return false;
        };
        let reads = match own.status {
            Status::Started { bound } => seq <= bound,
            Status::None | Status::Failed => true,
        };
        if reads || own.taken.contains(&seq) {
            return false;
        }
        own.taken.insert(seq);
        true
    }

    /// The next step of the running fill, or of the next world in the queue. A world with no
    /// event before its bound ends with no step. `named` gives the name of a world for the
    /// request, and a world with no name gets no step.
    fn next_step(&mut self, named: impl Fn(WorldId) -> Option<NamedWorld>) -> Option<Effect> {
        loop {
            if self.running.is_none() {
                let world = self.queue.pop_front()?;
                let Some(Status::Started { bound }) = self.worlds.get(&world).map(|own| own.status)
                else {
                    continue;
                };
                if bound == 0 {
                    continue;
                }
                self.running = Some(Running {
                    last: HashMap::new(),
                    world,
                    bound,
                    kind: FillKind::Typed,
                    kept: Vec::new(),
                    found: false,
                    before: bound + 1,
                    step: Step::Due,
                });
            }
            let running = self.running.as_mut()?;
            if running.step != Step::Due {
                return None;
            }
            let Some(world) = named(running.world) else {
                self.running = None;
                continue;
            };
            running.step = Step::Asked;
            return Some(Effect::FillStep {
                world,
                kind: running.kind,
                before: running.before,
                limit: STEP,
            });
        }
    }

    /// Holds `answer` if a call of the world of the running fill has no answer. Else it gives
    /// `answer` back.
    fn hold_step(
        &mut self,
        answer: Box<SearchLinesResponse>,
    ) -> Option<(WorldId, Box<SearchLinesResponse>)> {
        let running = self.running.as_mut()?;
        let world = running.world;
        match self.worlds.get_mut(&world).filter(|own| own.open > 0) {
            Some(own) => {
                running.step = Step::Held;
                own.held.push_back(Held::Step(answer));
                None
            }
            None => Some((world, answer)),
        }
    }

    /// Takes `answer` for the running fill. `convert` gives the text of a sent line.
    fn take_step(
        &mut self,
        answer: &SearchLinesResponse,
        convert: impl Fn(&Event) -> String,
    ) -> Option<Stepped> {
        let running = self.running.as_mut()?;
        let taken = self.worlds.get(&running.world).map(|own| &own.taken);
        for event in &answer.events {
            running.found = true;
            if taken.is_some_and(|taken| taken.contains(&event.seq)) {
                continue;
            }
            let text = match running.kind {
                FillKind::Typed => event.text.clone(),
                FillKind::Sent => convert(event),
            };
            // A push in the order of the journal drops a text that equals the newest entry of its
            // part, so a read from the newest event drops a text that equals the one that it kept
            // last for the part.
            let tab = typed_tab(event);
            let last = running.last.get(&tab).map(|at| &running.kept[*at].1);
            if text.is_empty() || last == Some(&text) {
                continue;
            }
            running.last.insert(tab.clone(), running.kept.len());
            running.kept.push((tab, text));
            if running.kept.len() == HISTORY_LIMIT {
                break;
            }
        }
        if running.kept.len() < HISTORY_LIMIT && answer.next != 0 {
            running.before = answer.next;
            running.step = Step::Due;
            return Some(Stepped::More);
        }
        if running.kind == FillKind::Typed && !running.found {
            running.kind = FillKind::Sent;
            running.before = running.bound + 1;
            running.step = Step::Due;
            return Some(Stepped::More);
        }
        let running = self.running.take()?;
        Some(Stepped::Done(running.world, running.kept))
    }

    /// Ends the running fill after a failed step, and gives its world.
    fn fail(&mut self) -> Option<WorldId> {
        let running = self.running.take()?;
        if let Some(own) = self.worlds.get_mut(&running.world) {
            own.status = Status::Failed;
        }
        Some(running.world)
    }
}

impl State {
    /// Records `typed`, which the player typed for `world`. Its call goes after the answers for the
    /// texts of that world before it.
    pub(crate) fn record_typed(&mut self, world: &NamedWorld, typed: Typed) {
        self.fills.call(world.id());
        let resets = self.fills.resets();
        if let Some((call, Typed { text, to })) = self.typed.push(world.id(), typed, resets) {
            let world = world.clone();
            self.outbox.effect(Effect::RecordTyped {
                call,
                world,
                text,
                to,
            });
        }
    }

    /// The answer of a call of `RecordTyped`. A failed call gives no notice, unless the server
    /// does not know the world.
    pub(crate) fn on_typed(&mut self, call: TypedId, result: Result<u64, CallError>) {
        let Some(recorded) = self.typed.answered(call) else {
            return;
        };
        let Recorded {
            world,
            resets,
            next,
        } = recorded;
        if result.as_ref().is_err_and(CallError::is_not_found) {
            self.warn_unlisted(world);
        }
        if let Some(index) = self.session.find(world)
            && let Some((call, Typed { text, to })) = next
        {
            let world = self.session.at(index).named().clone();
            self.outbox.effect(Effect::RecordTyped {
                call,
                world,
                text,
                to,
            });
        }
        for held in self.fills.answered(world, resets, result.ok()) {
            match held {
                Held::Event { seq, tab, text } => {
                    self.typed_event(world, seq, tab.as_ref(), &text);
                }
                Held::Step(answer) => self.fill_step(world, &answer),
            }
        }
        self.ask_fill();
    }

    /// A `typed` event of the stream. It shows in no pane, and changes no other state of its
    /// world.
    pub(crate) fn on_typed_event(&mut self, world: WorldId, event: &Event) {
        if self.session.find(world).is_none() {
            return;
        }
        let tab = typed_tab(event);
        let tab = tab.as_ref();
        if !self.fills.hold_event(world, event.seq, tab, &event.text) {
            self.typed_event(world, event.seq, tab, &event.text);
        }
    }

    /// A `typed` event that no call holds: a text of another client, or a text that this client
    /// typed before the last Reset, joins the history.
    fn typed_event(&mut self, world: WorldId, seq: u64, tab: Option<&TabKey>, text: &str) {
        if !self.fills.joins(world, seq) {
            return;
        }
        if let Some(index) = self.session.find(world)
            && self.session.at_mut(index).history_mut().arrive(tab, text)
        {
            self.outbox.mark(StatePart::History);
        }
    }

    /// Lets the fill of each world of a list wait, unless it started.
    pub(crate) fn fill_listed(&mut self, listed: &[WorldId]) {
        for world in listed {
            self.fills.listed(*world);
        }
        self.ask_fill();
    }

    /// Takes `world` out of the queue of the fills.
    pub(crate) fn fill_unlisted(&mut self, world: WorldId) {
        self.fills.unlisted(world);
    }

    /// Drops each fill and each history for a new replay that ends with the event `last_seq`.
    /// A history that held entries names the history part, so an open history search drops the
    /// texts of the old journal.
    pub(crate) fn fill_reset(&mut self, last_seq: u64) {
        self.fills.reset(last_seq);
        self.searches.drop_fill();
        if self.session.clear_histories() {
            self.outbox.mark(StatePart::History);
        }
    }

    /// Starts the fill of each world whose fill failed, after the stream resumed or gave the events
    /// again with other streams.
    pub(crate) fn fill_resume(&mut self) {
        self.fills.resume(self.session.worlds().map(World::id));
        self.ask_fill();
    }

    /// The answer of a step of the fill. A failed step gives a warning while the stream is up,
    /// unless `said` is true: the state gave a notice of the failure already.
    pub(crate) fn on_fill(&mut self, result: Result<Box<SearchLinesResponse>, String>, said: bool) {
        match result {
            Ok(answer) => {
                if let Some((world, answer)) = self.fills.hold_step(answer) {
                    self.fill_step(world, &answer);
                }
            }
            Err(reason) => {
                // While the stream is lost, the loss has its own notice, and the fill runs again
                // after the resume.
                if let Some(world) = self.fills.fail()
                    && self.session.lost().is_none()
                    && !said
                {
                    let name = self.session.name_of(world).unwrap_or_default();
                    let text = format!("the input history of {name} did not load: {reason}");
                    self.show_notice(&Owner::World(world), Level::Warning, &text);
                }
            }
        }
        self.ask_fill();
    }

    /// Takes the answer of a step of the fill of `world`.
    fn fill_step(&mut self, world: WorldId, answer: &SearchLinesResponse) {
        let session = &self.session;
        let line_break = |id: WorldId| {
            let world = session.find(id).map(|index| session.at(index));
            world.and_then(|world| world.line_break())
        };
        let convert = |event: &Event| {
            let text = sent_text(event, &line_break);
            if !text.contains('\n') && text.starts_with('/') {
                format!("/{text}")
            } else {
                text
            }
        };
        let Some(Stepped::Done(done, mut kept)) = self.fills.take_step(answer, convert) else {
            return;
        };
        debug_assert_eq!(done, world, "the step of another fill");
        let Some(index) = self.session.find(done) else {
            return;
        };
        let history = self.session.at_mut(index).history_mut();
        // The newest text of the journal and the oldest entry of its part are neighbors, so a
        // text that equals that entry is one push.
        let mut newest = HashSet::new();
        kept.retain(|(tab, text)| {
            !newest.insert(tab.clone()) || history.get(tab.as_ref(), 0) != Some(text.as_str())
        });
        kept.reverse();
        if history.prepend(kept) > 0 {
            self.outbox.mark(StatePart::History);
        }
    }

    /// Gives the next step of the fill to the call of the search, or the next call of the search
    /// if the call is free.
    fn ask_fill(&mut self) {
        let session = &self.session;
        let named = |id: WorldId| Some(session.at(session.find(id)?).named().clone());
        let step = self.fills.next_step(named);
        let next = self.searches.fill(step);
        self.outbox.effects(next);
    }

    /// The answer of the call of the search or of the fill. After a refusal of a call for a
    /// world that the server does not know, the reason is the warning of the core, as
    /// [`Self::warn_unlisted`] gives it.
    pub(crate) fn on_searched(&mut self, result: Result<Box<SearchLinesResponse>, CallError>) {
        let asked = self.searches.asked();
        let mut said = false;
        let result = result.map_err(|error| match asked {
            Some(world) if error.is_not_found() => {
                said = true;
                self.warn_unlisted(world)
            }
            _ => error.reason,
        });
        let session = &self.session;
        let line_break = |id: WorldId| {
            let world = session.find(id).map(|index| session.at(index));
            world.and_then(|world| world.line_break())
        };
        let rules = LineRules::new(&line_break, self.game_blink);
        match self.searches.answered(result, rules) {
            Answered::Next(next) => self.outbox.effects(next.map(|next| *next)),
            Answered::Fill(result) => self.on_fill(result, said),
        }
    }
}
