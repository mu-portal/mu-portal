//! A core with no driver and no server, for the tests of its interface.

#![allow(dead_code, reason = "each test binary uses a part of this module")]

pub mod store;

use std::cell::{Cell, RefCell};
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

use mu_client::fake::{Asked, FakeServer, Talk};
use mu_client::{
    ClientError, ClientEvent, Code, LostCause, NamedWorld, PortalClient, Refusal, ResetCause, Send,
    SendAnswer, StreamsVersion, WorldId,
};
use mu_config::layout::{BlockKind, BlockName, Change as LayoutChange, Layout, LayoutFile};
use mu_config::{Choice, Kind};
use mu_model::{
    CallError, Change, Changed, Command, Core, Effect, Held, Input, Level, LineKind, Listener,
    NoticeInfo, OpenedSurface, PaneId, PaneKey, PictureAnswer, PictureFailure, PictureResult, Port,
    Returned, Seen, SendMode, Sent, Setup, Snapshot, StatePart, Surface, SurfaceChoice, SurfaceId,
    TypedId, core, drive,
};
use mu_proto::{
    Event, EventKind, GetClientConfigResponse, NamedLayout, SearchLinesResponse, Source,
    SubscribeResponse, WatchPresenceResponse, World, WorldState,
};
use tokio::sync::mpsc;

pub const ARIA: &str = "alpha/aria";
pub const BRYN: &str = "beta/bryn";

/// The id of the world `name` in each test: the same id for the same name each time.
pub fn id(name: &str) -> WorldId {
    id_of(name, "the first journal")
}

/// The id that a restore of another journal gives the world `name`: not the id of [`id`].
pub fn other_id(name: &str) -> WorldId {
    id_of(name, "another journal")
}

/// An id for the world `name` in `journal`: the time part of a ULID, and then 16 digits from the
/// hash of the two texts.
fn id_of(name: &str, journal: &str) -> WorldId {
    let mut hasher = DefaultHasher::new();
    (name, journal).hash(&mut hasher);
    let text = format!("01ARZ3NDEK{:016X}", hasher.finish());
    WorldId::parse(&text).expect("the text of a ULID")
}

/// The world `name` with its id of [`id`].
pub fn named(name: &str) -> NamedWorld {
    NamedWorld::new(id(name), name)
}

/// The id of the journal of [`Rig::reset`] and of [`Rig::found`].
pub const JOURNAL: &str = "i";

/// The id of the surface of a [`Rig`].
pub const SURFACE: &str = "01ARZ3NDEKTSV4RRFFQ69G5FAV";

/// A surface with the id `id` and the name `name` that existed before its open, with no last world.
pub fn opened(id: &str, name: &str) -> OpenedSurface {
    OpenedSurface {
        surface: Surface {
            id: SurfaceId::parse(id).expect("the id of a surface"),
            name: name.to_owned(),
        },
        is_new: false,
        last_world: None,
    }
}

/// `choice` in the settings of the surface of a [`Rig`].
pub fn chosen(choice: Choice) -> SurfaceChoice {
    SurfaceChoice {
        surface: SurfaceId::parse(SURFACE).expect("the id of a surface"),
        choice,
    }
}

/// The error of a call to a server that is not there.
pub fn down() -> ClientError {
    ClientError::Failed {
        code: Code::Unavailable,
        message: "down".to_owned(),
    }
}

thread_local! {
    /// The time that the clock of a core of this test gives.
    static NOW: Cell<i64> = const { Cell::new(0) };
}

/// A core and the port that drives it.
pub struct Rig {
    pub core: Core,
    pub port: Port,
    seq: Cell<u64>,
    /// The effects `RecordTyped` that [`Self::take`] took. They are not among its effects, so a
    /// test of another effect does not see them.
    recorded: RefCell<Vec<Effect>>,
}

/// A server of the test that takes the calls of a core.
pub struct Served {
    asked: mpsc::UnboundedReceiver<Asked>,
    /// The streams of the events and of the presence stay open while these live.
    _events: mpsc::UnboundedSender<SubscribeResponse>,
    _presence: mpsc::UnboundedSender<WatchPresenceResponse>,
}

impl Served {
    /// The next request of `Send`, `Connect` or `SearchLines` that the server took.
    pub async fn asked(&mut self) -> Asked {
        self.asked.recv().await.expect("a request of the core")
    }
}

/// A listener that does nothing with a change.
struct Deaf;

impl Listener for Deaf {
    fn changed(&self, _: Change) {}
}

impl Rig {
    /// Starts the driver of the core against a server of the test. The driver makes each call
    /// that waits, so a test reads the request of an effect. It needs a runtime.
    pub fn serve(self) -> Served {
        self.serve_to(Arc::new(Deaf))
    }

    /// [`Self::serve`] with `listener` for the changes.
    pub fn serve_to(self, listener: Arc<dyn Listener>) -> Served {
        let (events, heard_events) = mpsc::unbounded_channel();
        let (presence, heard_presence) = mpsc::unbounded_channel();
        let (reports, _) = mpsc::unbounded_channel();
        let (opens, _) = mpsc::unbounded_channel();
        let (took, asked) = mpsc::unbounded_channel();
        let server = FakeServer::new(Talk {
            events: heard_events,
            presence: heard_presence,
            report_ends: Vec::new(),
            opens,
            reports,
            asked: took,
        });
        tokio::spawn(drive(self.port, PortalClient::over(server), None, listener));
        Served {
            asked,
            _events: events,
            _presence: presence,
        }
    }

    /// A core with the worlds `alpha/aria` and `beta/bryn`, where the first one is the current
    /// world.
    pub fn new() -> Self {
        Self::with_config(reply("1"))
    }

    /// A core with a configuration and with no world, which waits for no list.
    pub fn with_no_world() -> Self {
        Self::of(Setup {
            configuration: Some(reply("1")),
            worlds: Some(Vec::new()),
            ..Setup::new(Kind::Tui)
        })
    }

    /// The core of [`Self::new`] with the configuration `reply`.
    pub fn with_config(reply: GetClientConfigResponse) -> Self {
        Self::of(Setup {
            configuration: Some(reply),
            worlds: Some(vec![named(ARIA), named(BRYN)]),
            ..Setup::new(Kind::Tui)
        })
    }

    /// The core of [`Self::new`] with the layout of [`plan`].
    pub fn with_layout(lines: &[&str], outputs: &[(&str, &[&str], &[&str])]) -> Self {
        Self::with_plan(plan(lines, outputs))
    }

    /// The core of [`Self::new`] with the layout of [`grouped`].
    pub fn with_groups(lines: &[&str], outputs: &[Grouped<'_>]) -> Self {
        Self::with_plan(grouped(lines, outputs))
    }

    /// The core of [`Self::new`] with the layout `mine` of `plan`.
    pub fn with_plan(plan: mu_proto::Plan) -> Self {
        let rig = Self::with_config(GetClientConfigResponse {
            layout_name: "mine".to_owned(),
            layout: plan.into(),
            ..reply("1")
        });
        // A bad layout gives a notice, and the default layout stays.
        assert_eq!(rig.port.kept_notices(), []);
        rig
    }

    /// A core of `setup` on the device `laptop` at the time 0, which runs the surface `default`.
    pub fn of(setup: Setup) -> Self {
        Self::with_surface(setup, Ok(opened(SURFACE, "default")))
    }

    /// The core of [`Self::of`] with `surface`.
    pub fn with_surface(setup: Setup, surface: Result<OpenedSurface, String>) -> Self {
        NOW.set(0);
        let (core, port) = core(Setup {
            clock: || NOW.get(),
            surface,
            ..setup
        });
        port.feed(Input::Event(ClientEvent::DeviceName("laptop".to_owned())));
        Self {
            core,
            port,
            seq: Cell::new(0),
            recorded: RefCell::new(Vec::new()),
        }
    }

    /// Gives the time `now` to the core.
    pub fn tick(&self, now: i64) {
        NOW.set(now);
        self.port.feed(Input::Tick);
    }

    /// Gives the item `item` of the event stream to the core.
    pub fn feed(&self, item: ClientEvent) {
        self.port.feed(Input::Event(item));
    }

    /// The next event of the journal, with the text `text` of `kind`.
    pub fn event(&self, world: &str, kind: EventKind, text: &str, streams: &[&str]) {
        self.seq.set(self.seq.get() + 1);
        self.feed(ClientEvent::Event(Event {
            seq: self.seq.get(),
            world: world.to_owned(),
            world_id: id(world).to_string(),
            kind: kind.into(),
            source: Source::SOURCE_GAME.into(),
            text: text.to_owned(),
            streams: streams.iter().map(ToString::to_string).collect(),
            ..Default::default()
        }));
    }

    /// The line `text` of the game of `world` in `streams`, a page with the other persons
    /// `persons`.
    pub fn page(&self, world: &str, text: &str, streams: &[&str], persons: &[&str]) {
        self.seq.set(self.seq.get() + 1);
        self.feed(ClientEvent::Event(Event {
            seq: self.seq.get(),
            world: world.to_owned(),
            world_id: id(world).to_string(),
            kind: EventKind::EVENT_KIND_LINE.into(),
            source: Source::SOURCE_GAME.into(),
            text: text.to_owned(),
            streams: streams.iter().map(ToString::to_string).collect(),
            page_names: persons.iter().map(ToString::to_string).collect(),
            ..Default::default()
        }));
    }

    /// The line `text` of the game of `world` in `streams`, which names the pictures `urls`. Gives
    /// the number of its event.
    pub fn pictures_in(&self, world: &str, text: &str, streams: &[&str], urls: &[&str]) -> u64 {
        self.seq.set(self.seq.get() + 1);
        self.feed(ClientEvent::Event(Event {
            seq: self.seq.get(),
            world: world.to_owned(),
            world_id: id(world).to_string(),
            kind: EventKind::EVENT_KIND_LINE.into(),
            source: Source::SOURCE_GAME.into(),
            text: text.to_owned(),
            streams: streams.iter().map(ToString::to_string).collect(),
            image_urls: urls.iter().map(ToString::to_string).collect(),
            ..Default::default()
        }));
        self.seq.get()
    }

    /// The server answers the request for `url` with `result`.
    pub fn give(&self, url: &str, result: PictureResult) {
        self.port.feed(Input::Picture(PictureAnswer {
            url: url.to_owned(),
            result,
        }));
    }

    /// The server has no picture for `url`.
    pub fn give_failure(&self, url: &str, reason: &str, can_retry: bool) {
        self.give(url, failure(reason, can_retry));
    }

    /// The line `text` of the game of `world` in the stream `main`.
    pub fn line(&self, world: &str, text: &str) {
        self.line_in(world, text, &[]);
    }

    /// Gives `event` to the core as the next event of the stream. The next event of
    /// [`Self::event`] follows it.
    pub fn give_event(&self, event: Event) {
        self.seq.set(event.seq);
        self.feed(ClientEvent::Event(event));
    }

    /// Gives `event` to the core as the next event of the stream, whatever number it holds.
    pub fn next_event(&self, event: Event) {
        let seq = self.seq.get() + 1;
        self.give_event(Event { seq, ..event });
    }

    /// The stream gives a `typed` event `text` of `world`. Gives its number.
    pub fn typed(&self, world: &str, text: &str) -> u64 {
        let seq = self.seq.get() + 1;
        self.give_event(typed_event(world, seq, text));
        seq
    }

    /// The answer of the call `call` of `RecordTyped`.
    pub fn record_answer(&self, call: TypedId, result: Result<u64, &str>) {
        self.port.feed(Input::Typed {
            call,
            result: result.map_err(failed),
        });
    }

    /// The line `text` of the game of `world` in `streams`.
    pub fn line_in(&self, world: &str, text: &str, streams: &[&str]) {
        self.event(world, EventKind::EVENT_KIND_LINE, text, streams);
    }

    pub fn prompt(&self, world: &str, text: &str) {
        self.event(world, EventKind::EVENT_KIND_PROMPT, text, &[]);
    }

    /// A Reset to a journal with `events` events.
    pub fn reset(&self, events: u64) {
        self.reset_to(JOURNAL, events);
    }

    /// A Reset to the journal `journal` with `events` events.
    pub fn reset_to(&self, journal: &str, events: u64) {
        self.start_again(ResetCause::Journal, journal, events);
    }

    /// The streams of the journal of [`Self::reset`] changed, and it holds `events` events.
    pub fn streams_changed(&self, events: u64) {
        self.start_again(ResetCause::Streams, JOURNAL, events);
    }

    fn start_again(&self, cause: ResetCause, journal: &str, events: u64) {
        self.seq.set(0);
        self.feed(ClientEvent::Reset {
            cause,
            streams_version: StreamsVersion::default(),
            journal_id: journal.to_owned().into(),
            first_seq: events.min(1),
            last_seq: events,
        });
    }

    /// The answer to the call of `SearchLines`: `events` of the journal of [`Self::reset`], the
    /// place `next` of the next call, and the time `reached_ms` of the last line that the call
    /// read.
    pub fn found(&self, events: Vec<Event>, next: u64, reached_ms: i64) {
        self.found_in(JOURNAL, events, next, reached_ms);
    }

    /// The answer of [`Self::found`] from the journal `journal`.
    pub fn found_in(&self, journal: &str, events: Vec<Event>, next: u64, reached_ms: i64) {
        self.port
            .feed(Input::Searched(Ok(Box::new(SearchLinesResponse {
                journal_id: journal.to_owned(),
                events,
                next,
                reached_time_ms: reached_ms,
                ..Default::default()
            }))));
    }

    /// The call of `SearchLines` failed for `reason`.
    pub fn search_fails(&self, reason: &str) {
        self.port.feed(Input::Searched(Err(failed(reason))));
    }

    /// The stream is back on the journal, whose last event the core did not read yet.
    pub fn resume(&self) {
        self.feed(ClientEvent::Resumed {
            last_seq: self.seq.get() + 1,
        });
    }

    pub fn lose(&self) {
        self.feed(ClientEvent::Lost(LostCause::Ended));
    }

    /// Takes each effect and each change that waits. An effect `RecordTyped` goes to
    /// [`Self::take_recorded`].
    pub fn take(&self) -> (Vec<Effect>, Vec<Change>) {
        let (mut effects, mut changes) = (Vec::new(), Vec::new());
        loop {
            let taken = self.port.take();
            for effect in taken.effects {
                if matches!(effect, Effect::RecordTyped { .. }) {
                    self.recorded.borrow_mut().push(effect);
                } else {
                    effects.push(effect);
                }
            }
            let Some(change) = taken.change else {
                return (effects, changes);
            };
            changes.push(change);
        }
    }

    /// Takes the effects `RecordTyped` that [`Self::take`] took.
    pub fn take_recorded(&self) -> Vec<Effect> {
        self.recorded.take()
    }

    /// What each change that waits names.
    pub fn changed(&self) -> Vec<Changed> {
        self.take().1.into_iter().map(|each| each.what).collect()
    }

    pub fn snapshot(&self) -> Snapshot {
        self.core.snapshot()
    }

    /// The server lists `worlds`.
    pub fn list(&self, worlds: &[&str]) {
        let worlds = worlds.iter().map(|name| World {
            name: (*name).to_owned(),
            id: id(name).to_string(),
            ..Default::default()
        });
        self.port.feed(Input::Listed(Ok(worlds.collect())));
    }

    /// The server lists `worlds`, each in the state `connected`.
    pub fn list_connected(&self, worlds: &[&str]) {
        let worlds = worlds.iter().map(|name| World {
            name: (*name).to_owned(),
            id: id(name).to_string(),
            state: WorldState::WORLD_STATE_CONNECTED.into(),
            ..Default::default()
        });
        self.port.feed(Input::Listed(Ok(worlds.collect())));
    }

    /// The server lists `worlds`, each in its state.
    pub fn list_states(&self, worlds: &[(&str, WorldState)]) {
        let worlds = worlds.iter().map(|(name, state)| World {
            name: (*name).to_owned(),
            id: id(name).to_string(),
            state: (*state).into(),
            ..Default::default()
        });
        self.port.feed(Input::Listed(Ok(worlds.collect())));
    }

    /// Gives `text` to the core, from the editor of the current world.
    pub fn send(&self, text: &str) -> Sent {
        self.send_seen(&self.seen(), text)
    }

    /// Gives `text` to the core, from the editor of `world`.
    pub fn send_for(&self, world: Option<&str>, text: &str) -> Sent {
        let seen = Seen {
            focus: world.map(id),
            ..self.seen()
        };
        self.send_seen(&seen, text)
    }

    /// Gives `text` to the core, from a client that showed `seen`.
    pub fn send_seen(&self, seen: &Seen, text: &str) -> Sent {
        self.core
            .send(seen.clone(), text.to_owned(), SendMode::Whole)
    }

    /// What a client shows that has the newest snapshot.
    pub fn seen(&self) -> Seen {
        self.snapshot().seen()
    }

    /// Runs `command` of a client that has the newest snapshot.
    pub fn run(&self, command: Command) {
        self.core.run(self.seen(), command);
    }

    pub fn focus(&self, world: &str) {
        self.run(Command::Focus(world.to_owned()));
    }

    /// Sends `text` to the current world, and gives the send that goes to the server.
    pub fn sent(&self, text: &str) -> Send {
        assert_eq!(self.send(text), Sent::Taken);
        send_of(&self.take().0).expect("a send that goes to the server")
    }

    /// The server takes `send`.
    pub fn accept(&self, send: &Send) {
        self.port.feed(Input::Answer {
            send: send.id(),
            answer: SendAnswer::Taken(None),
        });
    }

    /// The server refuses `send` for `reason`.
    pub fn refuse(&self, send: &Send, reason: &str) {
        self.port.feed(Input::Answer {
            send: send.id(),
            answer: SendAnswer::Refused(ClientError::Refused {
                refusal: Refusal::FailedPrecondition,
                message: reason.to_owned(),
            }),
        });
    }

    /// Takes the returned texts of the worlds of `held`, as pairs of the name of a world and a
    /// text.
    pub fn take_returned(&self, held: &[(&str, &str)]) -> Vec<(String, String)> {
        let editors = held.iter().map(|(world, text)| Held {
            bound: None,
            world: id(world),
            text: (*text).to_owned(),
        });
        let returned = self.core.take_returned(editors.collect());
        let name = |world: WorldId| {
            let found = held.iter().find(|(name, _)| id(name) == world);
            let (name, _) = found.expect("a world of the editors");
            (*name).to_owned()
        };
        returned
            .into_iter()
            .map(|Returned { world, text, .. }| (name(world), text))
            .collect()
    }

    /// The pane of the output `main` of `world`.
    pub fn main(&self, world: &str) -> PaneId {
        let key = PaneKey::main(Some(id(world)));
        self.snapshot().pane(&key).expect("the pane of main")
    }

    /// The pane of the output `name` of the layout on the screen.
    pub fn pane(&self, name: &str) -> PaneId {
        self.snapshot().pane_of(&block(name)).expect("a pane")
    }

    /// The number and the text of each line of `pane`.
    pub fn lines(&self, pane: PaneId) -> Vec<(u64, String)> {
        let newest = self.core.lines(pane, None, 1000);
        newest
            .lines
            .into_iter()
            .map(|line| (line.number, line.text))
            .collect()
    }

    /// The text of each notice line of `level` in the pane of `main` of `world`, oldest first.
    pub fn notices(&self, world: &str, level: Level) -> Vec<String> {
        let lines = self.core.lines(self.main(world), None, 1000).lines;
        lines
            .into_iter()
            .filter(|line| line.kind == LineKind::Notice(level))
            .map(|line| line.text)
            .collect()
    }

    /// The text of each warning line of each pane, in the order of the panes.
    pub fn warnings(&self) -> Vec<String> {
        let panes = self.snapshot().panes.into_iter();
        panes
            .flat_map(|pane| self.core.lines(pane.id, None, 1000).lines)
            .filter(|line| line.kind == LineKind::Notice(Level::Warning))
            .map(|line| line.text)
            .collect()
    }

    /// The warning or the error that shows now, with no id.
    pub fn alert(&self) -> Option<NoticeInfo> {
        self.snapshot().alert.map(|alert| alert.notice)
    }

    pub fn layout(&self) -> Layout {
        self.snapshot().layout.layout
    }
}

/// The send of `effects` that goes to the server.
pub fn send_of(effects: &[Effect]) -> Option<Send> {
    effects.iter().find_map(|effect| match effect {
        Effect::Send(send) => Some(send.clone()),
        _ => None,
    })
}

/// The world and the text of each send of `effects` that goes to the server, in order.
pub fn sends_of(effects: &[Effect]) -> Vec<(String, String)> {
    let sends = effects.iter().filter_map(|effect| match effect {
        Effect::Send(send) => Some((send.world().name().to_owned(), send.text().to_owned())),
        _ => None,
    });
    sends.collect()
}

/// The calls of `SearchLines` of `effects`.
pub fn searches_of(effects: &[Effect]) -> Vec<Effect> {
    let calls = effects.iter();
    calls
        .filter(|effect| matches!(effect, Effect::SearchLines { .. }))
        .cloned()
        .collect()
}

/// The event `seq` of the journal: the line `text` of the game of `world`. Its time is `seq` too.
pub fn game_line(world: &str, seq: u64, text: &str) -> Event {
    Event {
        seq,
        world: world.to_owned(),
        world_id: id(world).to_string(),
        time_ms: i64::try_from(seq).expect("a small number"),
        kind: EventKind::EVENT_KIND_LINE.into(),
        source: Source::SOURCE_GAME.into(),
        text: text.to_owned(),
        ..Default::default()
    }
}

/// The lines `t<seq>` of the game of `alpha/aria` for the events `seqs`, in that order.
pub fn game_lines(seqs: impl IntoIterator<Item = u64>) -> Vec<Event> {
    let seqs = seqs.into_iter();
    seqs.map(|seq| game_line(ARIA, seq, &format!("t{seq}")))
        .collect()
}

/// The event and the URL of each picture that `effects` ask for.
pub fn pictures_of(effects: &[Effect]) -> Vec<(u64, String)> {
    effects
        .iter()
        .filter_map(|effect| match effect {
            Effect::AskPicture { event, url } => Some((*event, url.clone())),
            _ => None,
        })
        .collect()
}

pub fn failure(reason: &str, can_retry: bool) -> PictureResult {
    PictureResult::Failure(PictureFailure {
        reason: reason.to_owned(),
        can_retry,
    })
}

pub fn block(name: &str) -> BlockName {
    BlockName::new(name).expect("the name of a block")
}

/// `layout` with the output `side` on the right of its first output.
pub fn with_side(layout: &Layout) -> Layout {
    let first = layout
        .steps()
        .iter()
        .find(|step| step.kind == BlockKind::Output)
        .expect("an output");
    let sentence = format!("output as side right of {}, 30%", first.name);
    let change = LayoutChange::place(&sentence).expect("a sentence");
    layout.apply(change).expect("a layout with side").layout
}

pub fn notice(level: Level, text: &str) -> NoticeInfo {
    NoticeInfo {
        level,
        text: text.to_owned(),
    }
}

/// The `typed` event `seq` of `world` with `text`.
pub fn typed_event(world: &str, seq: u64, text: &str) -> Event {
    Event {
        seq,
        world: world.to_owned(),
        world_id: id(world).to_string(),
        kind: EventKind::EVENT_KIND_TYPED.into(),
        source: Source::SOURCE_PLAYER.into(),
        text: text.to_owned(),
        streams: vec!["main".to_owned()],
        ..Default::default()
    }
}

/// The sent line `seq` of `world` with `text`.
pub fn sent_event(world: &str, seq: u64, text: &str) -> Event {
    Event {
        seq,
        world: world.to_owned(),
        world_id: id(world).to_string(),
        kind: EventKind::EVENT_KIND_INPUT.into(),
        source: Source::SOURCE_PLAYER.into(),
        text: text.to_owned(),
        streams: vec!["main".to_owned()],
        ..Default::default()
    }
}

/// The world `name` as the server lists it.
pub fn listed(name: &str) -> World {
    listed_as(name, id(name))
}

/// The world `name` as the server lists it with the id `id`.
pub fn listed_as(name: &str, id: WorldId) -> World {
    World {
        name: name.to_owned(),
        id: id.to_string(),
        ..Default::default()
    }
}

/// The error of a call that failed for `reason`, with no refusal of the server.
pub fn failed(reason: &str) -> CallError {
    CallError {
        refusal: None,
        reason: reason.to_owned(),
    }
}

/// A configuration with the revision `revision`, which names no layout.
pub fn reply(revision: &str) -> GetClientConfigResponse {
    GetClientConfigResponse {
        revision: revision.to_owned(),
        store_hash: format!("hash {revision}"),
        echo: "show".to_owned(),
        ..Default::default()
    }
}

/// The plan of the sentences `lines`, with the table of each output: its name, its streams, and
/// the patterns of its worlds, none for the current world.
pub fn plan(lines: &[&str], outputs: &[(&str, &[&str], &[&str])]) -> mu_proto::Plan {
    let owned = |texts: &[&str]| texts.iter().map(ToString::to_string).collect::<Vec<_>>();
    let mut file = LayoutFile {
        place: owned(lines),
        ..Default::default()
    };
    for (name, show, worlds) in outputs {
        let table = file.outputs.entry((*name).to_owned()).or_default();
        table.show = Some(owned(show));
        table.worlds = (!worlds.is_empty()).then(|| owned(worlds));
    }
    mu_model::plan_message(file)
}

/// The table of an output for [`grouped`]: its name, its streams, the patterns of its worlds, none
/// for the current world, and its group, empty for none.
pub type Grouped<'a> = (&'a str, &'a [&'a str], &'a [&'a str], &'a str);

/// The plan of the sentences `lines`, with the table of each output of `outputs`.
pub fn grouped(lines: &[&str], outputs: &[Grouped<'_>]) -> mu_proto::Plan {
    let owned = |texts: &[&str]| texts.iter().map(ToString::to_string).collect::<Vec<_>>();
    let mut file = LayoutFile {
        place: owned(lines),
        ..Default::default()
    };
    for (name, show, worlds, group) in outputs {
        let table = file.outputs.entry((*name).to_owned()).or_default();
        table.show = Some(owned(show));
        table.worlds = (!worlds.is_empty()).then(|| owned(worlds));
        table.group = (!group.is_empty()).then(|| (*group).to_owned());
    }
    mu_model::plan_message(file)
}

/// The layout `name` with the sentences `lines`, for the world or the game `key`.
pub fn world_layout(key: &str, name: &str, lines: &[&str]) -> NamedLayout {
    NamedLayout {
        key: key.to_owned(),
        name: name.to_owned(),
        plan: plan(lines, &[]).into(),
        ..Default::default()
    }
}

/// The change that names `parts`.
pub fn parts(parts: &[StatePart]) -> Changed {
    Changed::Parts(parts.to_vec())
}

/// The pane and the texts of a change with lines.
pub fn texts(changed: &Changed) -> Option<(PaneId, Vec<&str>)> {
    match changed {
        Changed::Lines(new) => Some((
            new.pane,
            new.lines.iter().map(|line| line.text.as_str()).collect(),
        )),
        Changed::Parts(_) => None,
    }
}

/// An event of `world` in the stream `main`, for [`Rig::next_event`].
pub fn event_of(world: &str, kind: EventKind, source: Source, text: &str) -> Event {
    Event {
        world: world.to_owned(),
        world_id: id(world).to_string(),
        kind: kind.into(),
        source: source.into(),
        text: text.to_owned(),
        streams: vec!["main".to_owned()],
        ..Default::default()
    }
}

/// The event of a login of `world`, a line of the system with `text`.
pub fn login(world: &str, text: &str) -> Event {
    event_of(
        world,
        EventKind::EVENT_KIND_LOGIN,
        Source::SOURCE_CREDENTIAL,
        text,
    )
}
