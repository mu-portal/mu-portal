//! The terminal client with its core and no server. Its messages and its effects are the ones of
//! the client and of the core together, so a test gives a message of the server as it gives a key.
//!
//! A test names a world by its name. Each world has the id that [`id`] gives its name, and a
//! world or an event that a test builds with no id gets that id on its way to the core.

use std::cell::Cell;
use std::collections::HashMap;
use std::ops::{Deref, DerefMut};
use std::path::PathBuf;
use std::time::Duration;

use mu_client::{
    ClientError, ClientEvent, Code, LayoutVersion, NamedWorld, Send, SendAnswer, SendId, WorldId,
};
use mu_config::layout::LayoutFile;
use mu_config::{Choice, Echo, Kind};
use mu_model::{
    CallError, Core, DraftAnswer, DraftStep, FillKind, Input, NextLayout, OpenedSurface, Port,
    SearchFrom, SearchKinds, Setup, Surface, SurfaceId, SurfaceNews, TypedId,
};
pub use mu_model::{ControlError, LayoutError};
use mu_proto::{Event, GetClientConfigResponse, SearchLinesResponse, World};
use mu_tui::probe::Outcome;
use mu_tui::{EntryId, Image, Keymap, Level, Model, PaneId};
use termina::Event as TermEvent;

use super::{id, named};

thread_local! {
    /// The time that the clock of the core of this test gives.
    static NOW: Cell<i64> = const { Cell::new(0) };
}

/// A message of the client, or an input of its core.
#[derive(Clone, Debug)]
#[expect(
    clippy::large_enum_variant,
    reason = "nearly every message of a test is an event, so a box adds an allocation to each one"
)]
pub enum Msg {
    Terminal(TermEvent),
    Run {
        entry: EntryId,
        arg: Option<String>,
    },
    Client(ClientEvent),
    Probe(Outcome),
    CutReply(Vec<u8>),
    Tick(i64),
    Ghost(u64),
    Loading,
    Drafts,
    Clock(i64),
    RetryConfig,
    PacedWait {
        world: WorldId,
        run: u64,
    },
    Listed(Result<Vec<World>, String>),
    Reply(Reply),
    Control {
        world: String,
        result: Result<(), ControlError>,
    },
    Config(Result<Box<GetClientConfigResponse>, String>),
    LayoutSaved(Result<Option<LayoutVersion>, LayoutError>),
    Layouts {
        next: Option<NextLayout>,
        names: Result<Vec<String>, String>,
    },
    LayoutNames(Result<Vec<String>, String>),
    Searched(Result<Box<SearchLinesResponse>, String>),
}

/// The answer to an [`Effect::Send`].
#[derive(Clone, Debug)]
pub struct Reply {
    pub send: SendId,
    pub answer: SendAnswer,
}

/// An effect of the client, or of its core.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    Quit,
    Wait {
        after: Duration,
        then: Timer,
    },
    /// The wait of the paced send `run` of `world`.
    PacedWait {
        world: WorldId,
        run: u64,
        after: Duration,
    },
    ClipboardWrite(String),
    Notify(Vec<u8>),
    TransmitImage {
        image: Image,
        png: Vec<u8>,
    },
    DeleteImage {
        id: u32,
    },
    Send(Send),
    ListWorlds,
    Connect {
        world: String,
    },
    Disconnect {
        world: String,
    },
    RefreshPlayerNames {
        world: String,
    },
    FetchConfig,
    SaveLayout {
        name: String,
        plan: LayoutFile,
        base: Option<LayoutVersion>,
        then: Option<Choice>,
    },
    UseLayout {
        name: Option<String>,
        choice: Choice,
    },
    LearnLayouts,
    ListLayouts {
        next: Option<NextLayout>,
    },
    Draft(DraftStep),
    AskPicture {
        event: u64,
        url: String,
    },
    SearchLines {
        world: Option<String>,
        query: String,
        kinds: SearchKinds,
        from: SearchFrom,
        limit: u32,
    },
    RecordTyped {
        call: TypedId,
        world: String,
        text: String,
    },
    FillStep {
        world: String,
        kind: FillKind,
        before: u64,
        limit: u32,
    },
}

/// What an [`Effect::Wait`] is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timer {
    Tick,
    Ghost(u64),
    Loading,
    Drafts,
    RetryConfig,
}

impl From<mu_tui::Effect> for Effect {
    fn from(effect: mu_tui::Effect) -> Self {
        match effect {
            mu_tui::Effect::Quit => Self::Quit,
            mu_tui::Effect::Wait { after, then } => Self::Wait {
                after,
                then: match then {
                    mu_tui::Timer::Tick => Timer::Tick,
                    mu_tui::Timer::Ghost(generation) => Timer::Ghost(generation),
                    mu_tui::Timer::Loading => Timer::Loading,
                    mu_tui::Timer::Drafts => Timer::Drafts,
                },
            },
            mu_tui::Effect::ClipboardWrite(text) => Self::ClipboardWrite(text),
            mu_tui::Effect::Notify(bytes) => Self::Notify(bytes),
            mu_tui::Effect::TransmitImage { image, png } => Self::TransmitImage { image, png },
            mu_tui::Effect::DeleteImage { id } => Self::DeleteImage { id },
        }
    }
}

impl From<mu_model::Effect> for Effect {
    fn from(effect: mu_model::Effect) -> Self {
        use mu_model::Effect as Core;
        let name = |world: &NamedWorld| world.name().to_owned();
        match effect {
            Core::Send(send) => Self::Send(send),
            Core::ListWorlds => Self::ListWorlds,
            Core::Connect { world } => Self::Connect {
                world: name(&world),
            },
            Core::Disconnect { world } => Self::Disconnect {
                world: name(&world),
            },
            Core::RefreshPlayerNames { world } => Self::RefreshPlayerNames {
                world: name(&world),
            },
            Core::FetchConfig { .. } => Self::FetchConfig,
            Core::RetryConfig { after } => Self::Wait {
                after,
                then: Timer::RetryConfig,
            },
            Core::PacedWait { world, run, after } => Self::PacedWait { world, run, after },
            Core::SaveLayout {
                name,
                plan,
                base,
                then,
                ..
            } => Self::SaveLayout {
                name,
                plan,
                base,
                then: then.map(|then| then.choice),
            },
            Core::UseLayout { name, choice } => Self::UseLayout {
                name,
                choice: choice.choice,
            },
            Core::ListLayouts { next } => Self::ListLayouts { next },
            Core::LearnLayouts => Self::LearnLayouts,
            Core::Draft(step) => Self::Draft(step),
            Core::AskPicture { event, url } => Self::AskPicture { event, url },
            Core::SearchLines {
                world,
                query,
                kinds,
                from,
                limit,
            } => Self::SearchLines {
                world: world.as_ref().map(name),
                query,
                kinds,
                from,
                limit,
            },
            Core::RecordTyped {
                call, world, text, ..
            } => Self::RecordTyped {
                call,
                world: name(&world),
                text,
            },
            Core::FillStep {
                world,
                kind,
                before,
                limit,
            } => Self::FillStep {
                world: name(&world),
                kind,
                before,
                limit,
            },
        }
    }
}

/// The wait of the next tick of the clock. The driver of the core waits for the end of a notice
/// and for a notification by itself, and the client waits for the other ticks. This helper gives
/// one wait for both.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tick {
    /// No wait runs.
    Idle,
    /// The client asked for a wait outside an update, so the next update gives it.
    Owed,
    /// A wait runs.
    Waiting,
}

/// The send of each world that the server did not answer yet, by the name of the world.
#[derive(Debug, Default)]
pub struct Released(HashMap<String, Send>);

impl Released {
    pub fn released(&self, world: &str) -> Option<&Send> {
        self.0.get(world)
    }
}

/// The model of the terminal client, its core, and the port that drives the core.
#[derive(Debug)]
pub struct Client {
    model: Model,
    pub core: Core,
    pub port: Port,
    worlds: Option<Vec<NamedWorld>>,
    now: i64,
    tick: Tick,
    released: Released,
    config: Option<GetClientConfigResponse>,
    /// The events that the core took.
    events: Vec<ClientEvent>,
    /// The number of the last event that the core took.
    last_seq: u64,
    /// The texts of the effects `RecordTyped` of the core, as pairs of a world and a text. They
    /// are not among the effects of a step, so a test of another effect does not see them.
    recorded: Vec<(String, String)>,
    /// The calls of those effects that have no answer, each with its world.
    record_calls: Vec<(String, TypedId)>,
    /// The steps for the file of the drafts, which are not among the effects either.
    draft_steps: Vec<DraftStep>,
    /// The waits before a save of the drafts, which are not among the effects either.
    draft_waits: Vec<Duration>,
}

impl Deref for Client {
    type Target = Model;

    fn deref(&self) -> &Model {
        &self.model
    }
}

impl DerefMut for Client {
    fn deref_mut(&mut self) -> &mut Model {
        &mut self.model
    }
}

/// `texts` with the lifetime that a test needs to compare them with `assert_eq`.
fn leaked(texts: impl IntoIterator<Item = String>) -> Vec<&'static str> {
    texts.into_iter().map(|text| &*text.leak()).collect()
}

impl Client {
    /// A client that holds `worlds` already, with no configuration.
    pub fn new(worlds: impl IntoIterator<Item = String>) -> Self {
        let worlds = worlds.into_iter().map(|name| named(&name));
        Self::of("", Some(worlds.collect()), None, 0, None)
    }

    /// The client of [`Self::new`] with a file of the drafts. The test runs its steps.
    pub fn with_drafts(worlds: impl IntoIterator<Item = String>) -> Self {
        let worlds = worlds.into_iter().map(|name| named(&name));
        Self::of("", Some(worlds.collect()), None, 0, Some("/nowhere".into()))
    }

    /// The client of [`Self::starting`] with a file of the drafts. The test runs its steps.
    pub fn starting_with_drafts() -> Self {
        Self::of("", None, None, 0, Some("/nowhere".into()))
    }

    /// A client that waits for its first list of the worlds.
    pub fn starting() -> Self {
        Self::of("", None, None, 0, None)
    }

    fn of(
        device: &str,
        worlds: Option<Vec<NamedWorld>>,
        configuration: Option<GetClientConfigResponse>,
        now: i64,
        drafts: Option<PathBuf>,
    ) -> Self {
        NOW.set(now);
        let (core, port) = mu_model::core(Setup {
            clock: || NOW.get(),
            configuration: configuration.clone(),
            worlds: worlds.clone(),
            drafts,
            surface: Ok(OpenedSurface {
                surface: Surface {
                    id: SurfaceId::parse("01ARZ3NDEKTSV4RRFFQ69G5FAV").expect("an id"),
                    name: "default".to_owned(),
                },
                is_new: false,
                last_world: None,
            }),
            ..Setup::new(Kind::Tui)
        });
        port.feed(Input::Event(ClientEvent::DeviceName(device.to_owned())));
        // The driver asks for the first list of the worlds.
        let _ = port.take();
        Self {
            model: Model::new(core.clone()),
            core,
            port,
            worlds,
            now,
            tick: Tick::Idle,
            released: Released::default(),
            config: configuration,
            events: Vec::new(),
            last_seq: 0,
            recorded: Vec::new(),
            record_calls: Vec::new(),
            draft_steps: Vec::new(),
            draft_waits: Vec::new(),
        }
    }

    /// A new client with the name `device`, at the time of this one. It has the worlds and the
    /// configuration of this one, and it takes the events of this one again.
    pub fn with_device(self, device: &str) -> Self {
        let mut client = Self::of(device, self.worlds, self.config, self.now, None);
        if self.tick == Tick::Waiting {
            update(&mut client, Msg::Clock(self.now));
        }
        for event in self.events {
            update(&mut client, Msg::Client(event));
        }
        client
    }

    /// This client with `echo` as the style of the echo line of a send.
    pub fn with_echo(mut self, echo: Echo) -> Self {
        self.apply_config(GetClientConfigResponse {
            revision: format!("{echo:?}"),
            echo: echo.name().to_owned(),
            theme: super::builtin_theme(),
            ..Default::default()
        });
        self
    }

    pub fn with_keymap(self, keymap: Keymap) -> Self {
        Self {
            model: self.model.with_keymap(keymap),
            ..self
        }
    }

    /// This client with `zone` as the time zone of the times that it shows.
    pub fn with_time_zone(self, zone: jiff::tz::TimeZone) -> Self {
        Self {
            model: self.model.with_time_zone(zone),
            ..self
        }
    }

    pub fn with_modal_keymap(self, keymap: Keymap) -> Self {
        Self {
            model: self.model.with_modal_keymap(keymap),
            ..self
        }
    }

    /// Gives the client the configuration `reply`, as the answer to a fetch after a new store hash.
    pub fn apply_config(&mut self, reply: GetClientConfigResponse) {
        let hash = ClientEvent::StoreHash(reply.store_hash.clone().into());
        self.port.feed(Input::Event(hash));
        // The fetch that the core asks for is the one that `reply` answers.
        let _ = self.port.take();
        self.feed(Input::Config(Ok(Box::new(reply))));
        self.drain();
    }

    /// Gives `input` to the core. A world and an event with no id get the id of [`id`] first.
    fn feed(&mut self, mut input: Input) {
        let reply = match &input {
            Input::Config(Ok(reply)) => Some((**reply).clone()),
            _ => None,
        };
        match &mut input {
            Input::Event(ClientEvent::Event(event)) => give_id(event),
            Input::Searched(Ok(found)) => found.events.iter_mut().for_each(give_id),
            Input::Listed(Ok(worlds)) => {
                for world in worlds.iter_mut().filter(|world| world.id.is_empty()) {
                    world.id = id(&world.name).to_string();
                }
            }
            _ => {}
        }
        if let Input::Event(event) = &mut input {
            // The server gives each event a number, so an event of a test with none gets the next.
            if let ClientEvent::Event(event) = event {
                if event.seq == 0 {
                    event.seq = self.last_seq + 1;
                }
                self.last_seq = event.seq;
            }
            self.events.push(event.clone());
        }
        self.port.feed(input);
        if let Some(reply) = reply {
            let applied = self.core.snapshot().configuration;
            if (&applied.revision, &applied.store_hash) == (&reply.revision, &reply.store_hash) {
                self.config = Some(reply);
            }
        }
    }

    /// Gives each change to the model until none is left. Gives the effects.
    fn drain(&mut self) -> Vec<Effect> {
        let mut effects = Vec::new();
        loop {
            let taken = self.port.take();
            effects.extend(taken.effects.into_iter().map(Effect::from));
            let Some(change) = taken.change else { break };
            effects.extend(self.give(mu_tui::Msg::Core(change)));
        }
        for effect in &effects {
            if let Effect::Send(send) = effect {
                let world = send.world().name().to_owned();
                self.released.0.insert(world, send.clone());
            }
        }
        effects.retain(|effect| match effect {
            Effect::RecordTyped { call, world, text } => {
                self.record_calls.push((world.clone(), *call));
                self.recorded.push((world.clone(), text.clone()));
                false
            }
            Effect::Draft(step) => {
                self.draft_steps.push(step.clone());
                false
            }
            _ => true,
        });
        effects
    }

    /// Gives the core the answer `result` of the oldest call `RecordTyped` of `world` with no
    /// answer. Gives the effects.
    pub fn answer_record(&mut self, world: &str, result: Result<u64, &str>) -> Vec<Effect> {
        let mut calls = self.record_calls.iter();
        let index = calls.position(|(name, _)| name == world);
        let (_, call) = self
            .record_calls
            .remove(index.expect("a call of the world"));
        self.feed(Input::Typed {
            call,
            result: result.map_err(failed),
        });
        self.drain()
    }

    /// Gives `event` to the core and drops each change that it makes, as a full queue of changes
    /// does. The model then gets the message that it is behind.
    pub fn drop_changes_of(&mut self, event: ClientEvent) -> Vec<Effect> {
        self.feed(Input::Event(event));
        while self.port.take().change.is_some() {}
        self.give(mu_tui::Msg::Behind)
    }

    /// Tells the core that another client runs its surface now. Gives the effects.
    pub fn lose_surface(&mut self) -> Vec<Effect> {
        let lost = SurfaceNews::Lost("default".to_owned());
        self.feed(Input::Surface(lost));
        self.drain()
    }

    /// Takes the texts of the effects `RecordTyped` since the last call, as pairs of a world and
    /// a text.
    pub fn take_recorded(&mut self) -> Vec<(String, String)> {
        std::mem::take(&mut self.recorded)
    }

    /// Gives the core the answer `answer` of the file of the drafts.
    pub fn answer_draft(&mut self, answer: DraftAnswer) -> Vec<Effect> {
        self.feed(Input::Draft(answer));
        self.drain()
    }

    /// The model and the port of its core, for a test that drives both at one time.
    pub const fn split(&mut self) -> (&mut Model, &Port) {
        (&mut self.model, &self.port)
    }

    /// Takes the steps for the file of the drafts since the last call. The core gives them after
    /// the changes of the last message.
    pub fn take_draft_steps(&mut self) -> Vec<DraftStep> {
        self.drain();
        std::mem::take(&mut self.draft_steps)
    }

    /// Takes the waits before a save of the drafts since the last call.
    pub fn take_draft_waits(&mut self) -> Vec<Duration> {
        std::mem::take(&mut self.draft_waits)
    }

    /// Gives `msg` to the model. The wait of a tick is not among the effects, and
    /// [`Self::tick`] holds it. The wait before a save of the drafts is not among them either.
    fn give(&mut self, msg: mu_tui::Msg) -> Vec<Effect> {
        let mut effects: Vec<Effect> = mu_tui::update_at(&mut self.model, self.now, msg)
            .into_iter()
            .map(Effect::from)
            .collect();
        let count = effects.len();
        effects.retain(|effect| !is_wait(effect, Timer::Tick));
        let ticks = count - effects.len();
        effects.retain(|effect| match effect {
            Effect::Wait {
                after,
                then: Timer::Drafts,
            } => {
                self.draft_waits.push(*after);
                false
            }
            _ => true,
        });
        if ticks > 0 && self.tick == Tick::Idle {
            self.tick = Tick::Owed;
        }
        effects
    }

    /// The configuration that the core applied last.
    pub const fn config(&self) -> Option<&GetClientConfigResponse> {
        self.config.as_ref()
    }

    /// The sends that are with the server.
    pub const fn sends(&self) -> &Released {
        &self.released
    }

    /// The texts of the notices that a Reset keeps, oldest first.
    pub fn notices(&self) -> Vec<&'static str> {
        leaked(self.port.kept_notices().into_iter().map(|kept| kept.text))
    }

    /// The texts of [`Self::notices`] of the level `level`.
    pub fn notices_of(&self, level: Level) -> Vec<&'static str> {
        let kept = self.port.kept_notices().into_iter();
        leaked(
            kept.filter(|kept| kept.level == level)
                .map(|kept| kept.text),
        )
    }

    /// The text of the warning or the error that the core gives the alert bar.
    pub fn alert(&self) -> Option<String> {
        let alert = self.core.snapshot().alert?;
        Some(alert.notice.text)
    }

    /// The input history of `world`, the oldest entry first, or none for an unknown world.
    pub fn history(&self, world: &str) -> Option<Vec<&'static str>> {
        let world = self.core.snapshot().world(world)?.id;
        Some(leaked(self.core.history(world, None)))
    }

    /// The place of the open walk of `world` in its history, and the length of that history.
    pub fn walk(&self, world: &str) -> Option<(usize, usize)> {
        let world = self.core.snapshot().world(world)?.id;
        let place = self.port.walk_place(world)?;
        Some((place, self.core.history(world, None).len()))
    }

    pub fn focused_pane(&self) -> PaneId {
        self.model.focused_pane().expect("the pane of the world")
    }
}

/// Gives `event` the id of its world, if it has none.
fn give_id(event: &mut Event) {
    if event.world_id.is_empty() {
        event.world_id = id(&event.world).to_string();
    }
}

/// The error of a call that failed for `reason`, with no refusal of the server.
fn failed(reason: impl Into<String>) -> CallError {
    CallError {
        refusal: None,
        reason: reason.into(),
    }
}

fn is_wait(effect: &Effect, timer: Timer) -> bool {
    matches!(effect, Effect::Wait { then, .. } if *then == timer)
}

/// The client of `device` at the time `now` with the first configuration `config`, as the program
/// starts it.
pub fn start(device: &str, config: GetClientConfigResponse, now: i64) -> Client {
    Client::of(device, None, Some(config), now, None)
}

/// [`update`] at the time `now`.
pub fn update_at(client: &mut Client, now: i64, msg: Msg) -> Vec<Effect> {
    client.now = now;
    update(client, msg)
}

/// [`update`] at the time that `clock` gives now.
pub fn step(client: &mut Client, clock: &impl Fn() -> i64, msg: Msg) -> Vec<Effect> {
    update_at(client, clock(), msg)
}

/// Gives `msg` to the model, or to the core if the driver gives it. Then each change of the core
/// goes to the model. The effects come in this order: the ones of `msg`, the wait of the next tick,
/// and the wait of the next frame of a load.
pub fn update(client: &mut Client, msg: Msg) -> Vec<Effect> {
    if let Msg::Clock(now) | Msg::Tick(now) = msg {
        client.now = now;
    }
    if NOW.replace(client.now) != client.now {
        client.port.feed(Input::Tick);
    }
    let mut effects = client.drain();
    if matches!(msg, Msg::Tick(_)) {
        client.tick = Tick::Idle;
    }
    if let Msg::Reply(reply) = &msg {
        client.released.0.retain(|_, send| send.id() != reply.send);
    }
    let of_model = match input_of(msg) {
        Ok(input) => {
            client.feed(input);
            Vec::new()
        }
        Err(msg) => client.give(msg),
    };
    effects.extend(client.drain());
    effects.extend(of_model);
    let loading: Vec<Effect> = effects
        .extract_if(.., |effect| is_wait(effect, Timer::Loading))
        .collect();
    if client.tick == Tick::Owed || client.tick == Tick::Idle && client.port.next_end().is_some() {
        client.tick = Tick::Waiting;
        effects.push(Effect::Wait {
            after: mu_tui::TICK,
            then: Timer::Tick,
        });
    }
    effects.extend(loading);
    effects
}

/// The input of the core that `msg` is, or else the message of the model.
fn input_of(msg: Msg) -> Result<Input, mu_tui::Msg> {
    Ok(match msg {
        Msg::Terminal(event) => return Err(mu_tui::Msg::Terminal(event)),
        Msg::Run { entry, arg } => return Err(mu_tui::Msg::Run { entry, arg }),
        Msg::Probe(outcome) => return Err(mu_tui::Msg::Probe(outcome)),
        Msg::CutReply(bytes) => return Err(mu_tui::Msg::CutReply(bytes)),
        Msg::Tick(now) => return Err(mu_tui::Msg::Tick(now)),
        Msg::Ghost(generation) => return Err(mu_tui::Msg::Ghost(generation)),
        Msg::Loading => return Err(mu_tui::Msg::Loading),
        Msg::Drafts => return Err(mu_tui::Msg::Drafts),
        Msg::Clock(now) => return Err(mu_tui::Msg::Clock(now)),
        Msg::Client(event) => Input::Event(event),
        Msg::RetryConfig => Input::RetryConfig,
        Msg::PacedWait { world, run } => Input::PacedWait { world, run },
        Msg::Listed(listed) => Input::Listed(listed),
        Msg::Reply(Reply { send, answer }) => Input::Answer { send, answer },
        Msg::Control { world, result } => Input::Control {
            world: id(&world),
            result,
        },
        Msg::Config(config) => Input::Config(config.map_err(|message| ClientError::Failed {
            code: Code::Unavailable,
            message,
        })),
        Msg::LayoutSaved(saved) => Input::LayoutSaved(saved),
        Msg::Layouts { next, names } => Input::Layouts { next, names },
        Msg::LayoutNames(names) => Input::LayoutNames(names),
        Msg::Searched(found) => Input::Searched(found.map_err(failed)),
    })
}
