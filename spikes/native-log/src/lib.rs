//! The core of the native log spike: it holds the connection to one `mu` server, keeps the lines
//! of one world, and offers them to the Swift app through UniFFI. The shape follows the contract
//! of the screen layer: `snapshot()`, `lines(pane, before, n)` and a listener with
//! `LinesAppended` and `Invalidated`.
//!
//! The core opens the tail of the journal first, so the first screen does not wait for the whole
//! history. A second stream reads the older lines in the background.

uniffi::setup_scaffolding!();

pub mod corpus;
pub mod style;

use std::sync::{Arc, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use mu_client::{NamedWorld, PortalClient, WorldId};
use mu_proto::__buffa::oneof::subscribe_response::Message;
use mu_proto::EventKind;

pub use style::{Cluster, Color, Line, Run, Style};

/// The id of the one pane of the spike.
pub const PANE: &str = "main";

/// A pane in a snapshot. It holds no line text.
#[derive(Clone, Debug, uniffi::Record)]
pub struct PaneInfo {
    pub id: String,
    /// The number of the newest line, or 0 for no line.
    pub newest_line: u64,
    /// The number of the oldest line that `lines` can give now, or 0 for no line.
    pub oldest_line: u64,
    /// The number of lines that `lines` can give now.
    pub line_count: u64,
}

/// The present state, with its revision.
#[derive(Clone, Debug, uniffi::Record)]
pub struct Snapshot {
    pub revision: u64,
    pub world: String,
    pub panes: Vec<PaneInfo>,
    /// False while the core still reads the older lines.
    pub history_complete: bool,
}

/// One change, with the revision that it makes.
#[derive(Clone, Debug, uniffi::Enum)]
pub enum Change {
    LinesAppended {
        revision: u64,
        pane: String,
        lines: Vec<Line>,
    },
    /// The named parts changed. The app takes them again from a snapshot.
    Invalidated { revision: u64, parts: Vec<String> },
}

/// The app's side of the changes. The core calls it from its own threads.
#[uniffi::export(with_foreign)]
pub trait Listener: Send + Sync {
    fn on_change(&self, change: Change);
}

/// The choices of the spike.
#[derive(Clone, Debug, uniffi::Record)]
pub struct Options {
    /// The number of events that the first stream reads before the live ones.
    pub tail: u32,
    /// The longest time that the core holds appended lines to send them in one change.
    pub coalesce_ms: u32,
}

/// What the core measured.
#[derive(Clone, Debug, Default, uniffi::Record)]
pub struct Timings {
    /// From the start of the core to the end of the tail.
    pub tail_ms: f64,
    /// From the start of the core to the end of the history, or 0 before.
    pub history_ms: f64,
    pub lines: u64,
    /// The bytes of line text that the core keeps.
    pub text_bytes: u64,
    pub changes_sent: u64,
    pub lines_sent: u64,
    /// The time that the listener calls took, in all.
    pub listener_ms: f64,
    pub error: Option<String>,
}

struct Stored {
    number: u64,
    start: Style,
    text: Box<str>,
}

#[derive(Default)]
struct State {
    revision: u64,
    /// The history, in order, all older than `newer`.
    older: Vec<Stored>,
    /// The tail and the live lines, in order.
    newer: Vec<Stored>,
    newer_style: Style,
    tail_ready: bool,
    history_complete: bool,
    timings: Timings,
}

impl State {
    fn len(&self) -> usize {
        self.older.len() + self.newer.len()
    }

    fn get(&self, index: usize) -> &Stored {
        if index < self.older.len() {
            &self.older[index]
        } else {
            &self.newer[index - self.older.len()]
        }
    }

    /// The index of the first line with a number at or above `number`.
    fn partition(&self, number: u64) -> usize {
        let in_older = self.older.partition_point(|line| line.number < number);
        if in_older < self.older.len() {
            in_older
        } else {
            self.older.len() + self.newer.partition_point(|line| line.number < number)
        }
    }

    fn pane(&self) -> PaneInfo {
        let len = self.len();
        PaneInfo {
            id: PANE.to_owned(),
            newest_line: if len == 0 {
                0
            } else {
                self.get(len - 1).number
            },
            oldest_line: if len == 0 { 0 } else { self.get(0).number },
            line_count: len as u64,
        }
    }
}

/// The core of one world.
#[derive(uniffi::Object)]
pub struct LogCore {
    world: String,
    state: Arc<Mutex<State>>,
    runtime: tokio::runtime::Runtime,
    client: PortalClient,
}

/// The world that the server lists with exactly the name `name`, or why the server gave none.
pub async fn named_world(client: &PortalClient, name: &str) -> Result<NamedWorld, String> {
    let worlds = client
        .list_worlds()
        .await
        .map_err(|error| format!("the list of the worlds failed: {error}"))?;
    let world = worlds
        .into_iter()
        .find(|world| world.name == name)
        .ok_or_else(|| format!("the server lists no world {name}"))?;
    let id = WorldId::parse(&world.id)
        .ok_or_else(|| format!("the server gave the world {name} no id"))?;
    Ok(NamedWorld::new(id, world.name))
}

fn lock(state: &Mutex<State>) -> MutexGuard<'_, State> {
    state.lock().unwrap_or_else(PoisonError::into_inner)
}

fn shown(event: &mu_proto::Event, world: &str) -> bool {
    event.world == world
        && matches!(
            event.kind.as_known(),
            Some(
                EventKind::EVENT_KIND_LINE
                    | EventKind::EVENT_KIND_PROMPT
                    | EventKind::EVENT_KIND_MESSAGE
            )
        )
}

#[uniffi::export]
impl LogCore {
    /// A core for `world` on the server at `socket`. It starts to read at once.
    #[uniffi::constructor]
    pub fn new(
        socket: String,
        world: String,
        options: Options,
        listener: Arc<dyn Listener>,
    ) -> Arc<Self> {
        let runtime = tokio::runtime::Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()
            .expect("the runtime of the core starts");
        let client = PortalClient::unix(socket);
        let state = Arc::new(Mutex::new(State::default()));
        let core = Arc::new(Self {
            world: world.clone(),
            state: Arc::clone(&state),
            runtime,
            client: client.clone(),
        });
        let started = Instant::now();
        core.runtime.spawn(async move {
            if let Err(error) = run(
                client,
                world,
                options,
                Arc::clone(&state),
                listener,
                started,
            )
            .await
            {
                lock(&state).timings.error = Some(error);
            }
        });
        core
    }

    pub fn snapshot(&self) -> Snapshot {
        let state = lock(&self.state);
        Snapshot {
            revision: state.revision,
            world: self.world.clone(),
            panes: if state.tail_ready {
                vec![state.pane()]
            } else {
                Vec::new()
            },
            history_complete: state.history_complete,
        }
    }

    /// At most `n` lines of `pane` with a number below `before`, oldest first.
    pub fn lines(&self, pane: String, before: u64, n: u32) -> Vec<Line> {
        if pane != PANE {
            return Vec::new();
        }
        let page: Vec<(u64, Style, Box<str>)> = {
            let state = lock(&self.state);
            let end = state.partition(before);
            let start = end.saturating_sub(n as usize);
            (start..end)
                .map(|index| {
                    let line = state.get(index);
                    (line.number, line.start, line.text.clone())
                })
                .collect()
        };
        page.into_iter()
            .map(|(number, start, text)| style::convert(number, &text, start).0)
            .collect()
    }

    pub fn timings(&self) -> Timings {
        lock(&self.state).timings.clone()
    }

    /// Sends `text` to the world, as a player would.
    pub fn send(&self, text: String) {
        let client = self.client.clone();
        let world = self.world.clone();
        let state = Arc::clone(&self.state);
        self.runtime.spawn(async move {
            match named_world(&client, &world).await {
                Ok(world) => {
                    if let Some(send) = mu_client::Sends::new().add(&world, [text]) {
                        let _ = client.send(&send).await;
                    }
                }
                Err(error) => lock(&state).timings.error = Some(error),
            }
        });
    }
}

fn store(state: &mut State, older: bool, style: &mut Style, event: &mu_proto::Event) {
    let start = *style;
    *style = style::end_style(&event.text, start);
    state.timings.text_bytes += event.text.len() as u64;
    let line = Stored {
        number: event.seq,
        start,
        text: event.text.clone().into_boxed_str(),
    };
    if older {
        state.older.push(line);
    } else {
        state.newer.push(line);
    }
    state.timings.lines += 1;
}

fn notify(state: &Mutex<State>, listener: &dyn Listener, change: Change, lines: u64) {
    let started = Instant::now();
    listener.on_change(change);
    let mut state = lock(state);
    state.timings.listener_ms += started.elapsed().as_secs_f64() * 1000.0;
    state.timings.changes_sent += 1;
    state.timings.lines_sent += lines;
}

fn invalidate(state: &Mutex<State>, listener: &dyn Listener, part: &str) {
    let revision = {
        let mut state = lock(state);
        state.revision += 1;
        state.revision
    };
    notify(
        state,
        listener,
        Change::Invalidated {
            revision,
            parts: vec![part.to_owned()],
        },
        0,
    );
}

async fn bounds(client: &PortalClient) -> Result<(u64, u64), String> {
    let mut stream = client
        .subscribe(u64::MAX)
        .await
        .map_err(|e| e.to_string())?;
    loop {
        match stream.next().await.map_err(|e| e.to_string())? {
            Some(response) => {
                if let Some(Message::Hello(hello)) = response.message {
                    return Ok((hello.first_seq, hello.last_seq));
                }
            }
            None => return Err("the stream ended before its hello".to_owned()),
        }
    }
}

async fn run(
    client: PortalClient,
    world: String,
    options: Options,
    state: Arc<Mutex<State>>,
    listener: Arc<dyn Listener>,
    started: Instant,
) -> Result<(), String> {
    let (first, last) = bounds(&client).await?;
    let tail_from = last
        .saturating_sub(u64::from(options.tail))
        .max(first)
        .max(1);
    if first > 0 && tail_from > first {
        let client = client.clone();
        let world = world.clone();
        let state = Arc::clone(&state);
        let listener = Arc::clone(&listener);
        tokio::spawn(async move {
            if let Err(error) = history(&client, &world, first, tail_from, &state).await {
                lock(&state).timings.error = Some(error);
            }
            {
                let mut state = lock(&state);
                state.history_complete = true;
                state.timings.history_ms = started.elapsed().as_secs_f64() * 1000.0;
            }
            invalidate(&state, &*listener, "history");
        });
    } else {
        let mut state = lock(&state);
        state.history_complete = true;
    }

    let stream = client
        .subscribe(tail_from)
        .await
        .map_err(|e| e.to_string())?;
    // One task reads the stream, and the loop below waits on its channel and the timer. So the
    // spike does not depend on whether the read of a stream message is safe to cancel.
    let (sender, mut messages) = tokio::sync::mpsc::unbounded_channel();
    tokio::spawn(async move {
        let mut stream = stream;
        loop {
            let next = stream.next().await;
            let end = !matches!(next, Ok(Some(_)));
            if sender.send(next).is_err() || end {
                return;
            }
        }
    });
    let mut tail_last = None;
    let mut pending: Vec<Line> = Vec::new();
    let mut deadline: Option<tokio::time::Instant> = None;
    let coalesce = Duration::from_millis(u64::from(options.coalesce_ms));
    loop {
        let next = match deadline {
            Some(at) => tokio::select! {
                next = messages.recv() => Some(next),
                () = tokio::time::sleep_until(at) => None,
            },
            None => Some(messages.recv().await),
        };
        let Some(next) = next else {
            flush(&state, &*listener, &mut pending);
            deadline = None;
            continue;
        };
        let Some(Ok(Some(response))) = next else {
            flush(&state, &*listener, &mut pending);
            invalidate(&state, &*listener, "connection");
            return match next {
                Some(Err(error)) => Err(error.to_string()),
                _ => Ok(()),
            };
        };
        match response.message {
            Some(Message::Hello(hello)) => {
                tail_last = Some(hello.last_seq);
                if hello.last_seq < tail_from {
                    tail_ready(&state, &*listener, started);
                }
            }
            Some(Message::Event(event)) => {
                let ready = lock(&state).tail_ready;
                if shown(&event, &world) {
                    let mut guard = lock(&state);
                    let mut style = guard.newer_style;
                    if ready {
                        let (line, _) = style::convert(event.seq, &event.text, style);
                        pending.push(line);
                    }
                    store(&mut guard, false, &mut style, &event);
                    guard.newer_style = style;
                }
                if !ready && tail_last.is_some_and(|last| event.seq >= last) {
                    tail_ready(&state, &*listener, started);
                } else if ready && !pending.is_empty() {
                    if coalesce.is_zero() {
                        flush(&state, &*listener, &mut pending);
                    } else if deadline.is_none() {
                        deadline = Some(tokio::time::Instant::now() + coalesce);
                    }
                }
            }
            None => {}
        }
    }
}

fn tail_ready(state: &Mutex<State>, listener: &dyn Listener, started: Instant) {
    {
        let mut state = lock(state);
        state.tail_ready = true;
        state.timings.tail_ms = started.elapsed().as_secs_f64() * 1000.0;
    }
    invalidate(state, listener, "pane:main");
}

fn flush(state: &Mutex<State>, listener: &dyn Listener, pending: &mut Vec<Line>) {
    if pending.is_empty() {
        return;
    }
    let lines = std::mem::take(pending);
    let count = lines.len() as u64;
    let revision = {
        let mut state = lock(state);
        state.revision += 1;
        state.revision
    };
    notify(
        state,
        listener,
        Change::LinesAppended {
            revision,
            pane: PANE.to_owned(),
            lines,
        },
        count,
    );
}

async fn history(
    client: &PortalClient,
    world: &str,
    first: u64,
    before: u64,
    state: &Mutex<State>,
) -> Result<(), String> {
    let mut stream = client.subscribe(first).await.map_err(|e| e.to_string())?;
    let mut style = Style::default();
    // A lock for each event slows the tail. The history goes in batches.
    let mut batch: Vec<mu_proto::Event> = Vec::with_capacity(4096);
    let mut done = false;
    while !done {
        match stream.next().await.map_err(|e| e.to_string())? {
            Some(response) => {
                if let Some(Message::Event(event)) = response.message {
                    if event.seq >= before {
                        done = true;
                    } else if shown(&event, world) {
                        batch.push(*event);
                    }
                }
            }
            None => done = true,
        }
        if batch.len() == batch.capacity() || (done && !batch.is_empty()) {
            let mut guard = lock(state);
            for event in batch.drain(..) {
                store(&mut guard, true, &mut style, &event);
            }
        }
    }
    Ok(())
}
