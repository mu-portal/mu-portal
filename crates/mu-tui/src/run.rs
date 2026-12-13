//! The loop of the terminal client: keys, the event stream and the replies of calls.

use std::collections::VecDeque;
use std::fmt;
use std::io::{self, Write};
use std::sync::Arc;
use std::time::Duration;

use futures::StreamExt as _;
use mu_client::{ClientError, PortalClient};
use ratatui::Terminal;
use termina::escape::osc::{Osc, Selection};
use termina::{EventReader, EventStream};
use tokio::sync::mpsc;

use crate::kitty;
use crate::model::Model;
use crate::probe;
use crate::screen::{self, Restore, Screen};
use mu_config::Choice;

use crate::update::{ControlError, Effect, Msg, Reply, Timer, update_at};
use crate::view::view;

/// Runs the client with the client configuration `config` of `device` on the alternate screen
/// until the Quit action or the end of terminal input. A new store hash of the watch of the
/// configuration fetches the configuration of the kind `tui`, the OS of the machine and
/// `device` again. The terminal comes back on exit, and on a panic through the panic hook of
/// Termina. A panic of any task of the client then ends the loop.
///
/// Each message takes the time of `clock`, in milliseconds, before its update. The program
/// passes [`system_ms`].
///
/// # Errors
///
/// An I/O error of the terminal, or the error of a [`Panic`] after a task of the client
/// panicked.
pub async fn run(
    client: PortalClient,
    device: String,
    config: mu_proto::GetClientConfigResponse,
    clock: fn() -> i64,
) -> io::Result<()> {
    let mut model = start(&device, config, clock());
    // The probe sets mode 2027, so a panic before its replies turns the mode off.
    let restore = Arc::new(Restore::default());
    restore.set_grapheme_mode(true);
    let (mut terminal, reader) = match screen::open(&restore) {
        Ok(opened) => opened,
        Err(error) => {
            after_the_hook(&restore).await;
            return Err(error);
        }
    };
    let probed = restore
        .check()
        .and_then(|()| probe::run(terminal.backend_mut(), probe::WAIT));
    let probed = probed.and_then(|probed| {
        // Only a terminal that answered the query in time gets the flag. A late answer is a
        // terminal event, which the update drops.
        if probed.0.keyboard == probe::KeyboardProtocol::Kitty {
            screen::push_keyboard_flag(terminal.backend_mut(), &restore)?;
        }
        Ok(probed)
    });
    let result = match probed {
        Ok((mut outcome, input)) => {
            restore.set_grapheme_mode(outcome.resets_grapheme_mode());
            let open = std::mem::take(&mut outcome.open);
            // The probe result goes first, then the input that came during the probe, then the
            // bytes of a cut answer. The input came before those bytes.
            let early = std::iter::once(Msg::Probe(outcome))
                .chain(input.into_iter().map(Msg::Terminal))
                .chain((!open.is_empty()).then_some(Msg::CutReply(open)))
                .collect();
            let result = event_loop(
                &mut terminal,
                reader,
                early,
                &mut model,
                &client,
                &device,
                clock,
                &restore,
            )
            .await;
            if model.keeps_grapheme_mode() {
                restore.set_grapheme_mode(false);
            }
            result
        }
        Err(error) => Err(error),
    };
    after_the_hook(&restore).await;
    // Dropping the backend returns the terminal to cooked mode.
    let left = screen::leave(terminal.backend_mut(), &restore);
    screen::finish(result, left)
}

/// The longest wait of the client for the end of the panic hook.
const HOOK_WAIT: Duration = Duration::from_secs(1);

/// Waits until the panic hook ended, if it recorded a panic, for at most [`HOOK_WAIT`]. The hook
/// restores the terminal and prints the panic, so the error of the client comes after them.
async fn after_the_hook(restore: &Restore) {
    if restore.panicked().is_some() {
        let _ = tokio::time::timeout(HOOK_WAIT, restore.hook_ended()).await;
    }
}

#[expect(
    clippy::too_many_arguments,
    reason = "the loop takes each part of the client that `run` sets up"
)]
async fn event_loop(
    terminal: &mut Screen,
    reader: EventReader,
    mut early: VecDeque<Msg>,
    model: &mut Model,
    client: &PortalClient,
    device: &str,
    clock: fn() -> i64,
    restore: &Restore,
) -> io::Result<()> {
    let mut terminal_events = EventStream::new(reader, |_| true);
    let mut events = Box::pin(client.events());
    let mut hashes = Box::pin(client.config_hashes());
    let (replies, mut answers) = reply_channel();
    // The model takes the time of the clock before the first frame.
    early.push_back(Msg::Clock(clock()));
    // The first list of the worlds, which `Model::starting` marks as asked.
    spawn_reply(&replies, Call::List, listed_of(client.clone()));
    // Whether the last message needs a frame.
    let mut frame = true;
    loop {
        // No frame is drawn while an early message waits.
        let msg = if let Some(msg) = early.pop_front() {
            msg
        } else {
            if frame {
                draw_frame(terminal, model, restore)?;
            }
            let next = async {
                tokio::select! {
                    event = terminal_events.next() => {
                        event.transpose().map(|event| event.map(Msg::Terminal))
                    }
                    Some(item) = events.next() => Ok(Some(Msg::Client(item))),
                    Some(item) = hashes.next() => Ok(Some(Msg::Client(item))),
                    msg = next_reply(&mut answers) => msg.map(Some),
                }
            };
            // The panic hook wakes the loop, so a panic ends a loop that waits for a key.
            tokio::select! {
                biased;
                error = restore.woken() => return Err(error),
                msg = next => match msg? {
                    Some(msg) => msg,
                    None => return Ok(()),
                },
            }
        };
        let loading = matches!(msg, Msg::Loading);
        let effects = take(model, &clock, msg, restore)?;
        frame = needs_frame(model, loading);
        for effect in effects {
            match effect {
                Effect::Quit => return Ok(()),
                Effect::TransmitImage { image, png } => {
                    let out = terminal.backend_mut();
                    out.write_all(&kitty::transmit(image, &png))?;
                    out.flush()?;
                }
                Effect::ClipboardWrite(text) => {
                    let out = terminal.backend_mut();
                    write!(out, "{}", Osc::SetSelection(Selection::CLIPBOARD, &text))?;
                    out.flush()?;
                }
                Effect::Send { world, text } => {
                    let client = client.clone();
                    spawn_reply(&replies, Call::Send, async move {
                        let call = async {
                            client
                                .send(&world, &text)
                                .await
                                .map_err(|error| reason_of(&error))
                        };
                        let answer = reply_of(call, world.clone(), text.clone(), CALL_LIMIT).await;
                        Msg::Reply(answer)
                    });
                }
                Effect::Connect { world } => {
                    spawn_reply(
                        &replies,
                        Call::Connect,
                        control(client.clone(), world, true),
                    );
                }
                Effect::Disconnect { world } => {
                    let call = control(client.clone(), world, false);
                    spawn_reply(&replies, Call::Disconnect, call);
                }
                Effect::RefreshPlayerNames { world } => {
                    let call = refresh_player_names(client.clone(), world);
                    spawn_reply(&replies, Call::RefreshPlayerNames, call);
                }
                Effect::ListWorlds => spawn_reply(&replies, Call::List, listed_of(client.clone())),
                Effect::FetchConfig => {
                    let call = config_of(client.clone(), device.to_owned());
                    spawn_reply(&replies, Call::Config, call);
                }
                effect @ (Effect::SaveLayout { .. }
                | Effect::UseLayout { .. }
                | Effect::ListLayouts { .. }) => layout_call(&replies, client, effect),
                Effect::Wait { after, then } => {
                    spawn_reply(&replies, Call::Timer, async move {
                        tokio::time::sleep(after).await;
                        ended(then, clock)
                    });
                }
            }
        }
    }
}

/// Starts the call of an effect of the layouts, and gives its result back as a message.
fn layout_call(replies: &Replies, client: &PortalClient, effect: Effect) {
    let client = client.clone();
    match effect {
        Effect::SaveLayout {
            name,
            plan,
            device,
            then,
        } => spawn_reply(
            replies,
            Call::Layout,
            save_layout(client, name, crate::plan_message(plan), device, then),
        ),
        Effect::UseLayout {
            device,
            name,
            choice,
        } => spawn_reply(replies, Call::Layout, async move {
            let call = async {
                client
                    .use_layout(
                        &device,
                        name.as_deref().unwrap_or_default(),
                        key_of(&choice),
                    )
                    .await
                    .map_err(|error| error.to_string())
            };
            Msg::LayoutSaved(within(call, CALL_LIMIT, UNKNOWN_RESULT).await)
        }),
        Effect::ListLayouts { next } => spawn_reply(replies, Call::Layout, async move {
            let call = async {
                client
                    .list_layouts()
                    .await
                    .map(|reply| reply.layouts.into_iter().map(|each| each.name).collect())
                    .map_err(|error| error.to_string())
            };
            Msg::Layouts {
                next,
                names: within(call, CALL_LIMIT, "").await,
            }
        }),
        _ => {}
    }
}

/// The save of the layout `name` with `plan`. The device layer of `device` then names the
/// layout as `then` says.
async fn save_layout(
    client: PortalClient,
    name: String,
    plan: mu_proto::Plan,
    device: String,
    then: Option<Choice>,
) -> Msg {
    // The server writes the layout file and the choice of the device in one write.
    let (device, key) = match &then {
        None => (None, None),
        Some(choice) => (Some(device.as_str()), key_of(choice)),
    };
    let call = async {
        client
            .save_layout(&name, plan, device, key)
            .await
            .map_err(|error| error.to_string())
    };
    Msg::LayoutSaved(within(call, CALL_LIMIT, UNKNOWN_RESULT).await)
}

/// The end of the text of a save or a choice of a layout that got no answer in time. The
/// server can still do the write.
const UNKNOWN_RESULT: &str = ", so the server can have the change or not";

/// The key of the entry of `choice`, or none for the field `layout`.
fn key_of(choice: &Choice) -> Option<&str> {
    match choice {
        Choice::Entry(key) => Some(key.as_str()),
        Choice::Default => None,
    }
}

/// Whether the loop draws a frame after a message, which `model` already took. While a catch-up
/// runs, only a [`Msg::Loading`] needs one, which `loading` says.
#[must_use]
pub const fn needs_frame(model: &Model, loading: bool) -> bool {
    loading || model.catch_up.is_none()
}

/// The time of the system clock, in milliseconds since the Unix epoch.
#[must_use]
pub fn system_ms() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .ok()
        .and_then(|since| i64::try_from(since.as_millis()).ok())
        .unwrap_or(0)
}

/// The message of the end of the wait of `timer`. A tick takes its time from `clock` at that
/// moment.
#[must_use]
pub fn ended(timer: Timer, clock: impl Fn() -> i64) -> Msg {
    match timer {
        Timer::RetryConfig => Msg::RetryConfig,
        Timer::Tick => Msg::Tick(clock()),
        Timer::Ghost(generation) => Msg::Ghost(generation),
        Timer::Loading => Msg::Loading,
    }
}

/// The model of the device `device` at the clock time `now_ms`, with the first configuration
/// `config`. The clock is set first, so the notices of `config` take that time.
#[must_use]
pub fn start(device: &str, config: mu_proto::GetClientConfigResponse, now_ms: i64) -> Model {
    let mut model = Model::starting().with_device(device);
    model.now_ms = now_ms;
    model.apply_config(config);
    model
}

/// Updates `model` with `msg` at the time that `clock` gives now.
pub fn step(model: &mut Model, clock: &impl Fn() -> i64, msg: Msg) -> Vec<Effect> {
    update_at(model, clock(), msg)
}

/// The effects of `msg`, as [`step`] gives them, unless the panic hook ran. The hook already
/// restored the terminal, so no key, event or reply acts after it.
///
/// # Errors
///
/// The error of the panic after the hook ran, and `model` does not change.
pub fn take(
    model: &mut Model,
    clock: &impl Fn() -> i64,
    msg: Msg,
    restore: &Restore,
) -> io::Result<Vec<Effect>> {
    restore.check()?;
    Ok(step(model, clock, msg))
}

/// The longest time that the client waits for the reply of a send or a list of the worlds. A
/// send waits on the server for at most two writes to the game, of `WRITE_TIMEOUT` (10 s) each
/// in `mu_core::session`. The limit is above that, so the server's own answer comes first when
/// the game is slow.
pub const CALL_LIMIT: Duration = Duration::from_secs(30);

/// The [`Msg::Control`] of a connect of `world` if `connect` is true, else of a disconnect,
/// within [`CALL_LIMIT`].
async fn control(client: PortalClient, world: String, connect: bool) -> Msg {
    let call = async {
        let result = if connect {
            client.connect(&world).await
        } else {
            client.disconnect(&world).await
        };
        result.map_err(|error| control_error(&error))
    };
    control_of(call, world.clone(), CALL_LIMIT).await
}

/// The [`Msg::Control`] of a request for the list of the players of `world`, within
/// [`CALL_LIMIT`].
async fn refresh_player_names(client: PortalClient, world: String) -> Msg {
    let call = async {
        let result = client.refresh_player_names(&world).await;
        result.map_err(|error| control_error(&error))
    };
    control_of(call, world.clone(), CALL_LIMIT).await
}

/// The list of the worlds of `client`, within [`CALL_LIMIT`].
async fn listed_of(client: PortalClient) -> Msg {
    let call = async {
        client
            .list_worlds()
            .await
            .map_err(|error| error.to_string())
    };
    Msg::Listed(within(call, CALL_LIMIT, "").await)
}

/// The client configuration of the kind `tui`, the OS of the machine and `device`, within
/// [`CALL_LIMIT`].
async fn config_of(client: PortalClient, device: String) -> Msg {
    let call = async {
        crate::config::fetch(&client, &device)
            .await
            .map(Box::new)
            .map_err(|error| error.to_string())
    };
    Msg::Config(within(call, CALL_LIMIT, "").await)
}

/// The kind of a task of the client: a call to the server, or a timer of the client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Call {
    /// A send of a line to a world.
    Send,
    /// A list of the worlds.
    List,
    /// A connect of a world.
    Connect,
    /// A disconnect of a world.
    Disconnect,
    /// A request for the list of the players of a world.
    RefreshPlayerNames,
    /// A fetch of the client configuration.
    Config,
    /// A save, a choice or a list of the layouts.
    Layout,
    /// A wait of the client, such as the tick of the clock.
    Timer,
}

impl fmt::Display for Call {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Send => "send",
            Self::List => "list",
            Self::Connect => "connect",
            Self::Disconnect => "disconnect",
            Self::RefreshPlayerNames => "refresh-player-names",
            Self::Config => "config",
            Self::Layout => "layout",
            Self::Timer => "timer",
        })
    }
}

tokio::task_local! {
    static CALL: Call;
}

impl Call {
    /// Runs `future` as a task of this kind, so that [`Call::current`] gives the kind inside it.
    pub async fn scope<F: Future>(self, future: F) -> F::Output {
        CALL.scope(self, future).await
    }

    /// The kind of the call that runs now, or none outside a call. The panic hook
    /// reads it: a hook runs on the thread of the panic, inside the poll of the task.
    #[must_use]
    pub fn current() -> Option<Self> {
        CALL.try_get().ok()
    }
}

/// The task of the client whose panic ends the client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Panic {
    /// The task of a call.
    Call(Call),
    /// A task that is no call of the client.
    Task,
}

impl fmt::Display for Panic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Call(call) => write!(f, "the {call} call panicked"),
            Self::Task => f.write_str("a task of the client panicked"),
        }
    }
}

impl From<Panic> for io::Error {
    fn from(panic: Panic) -> Self {
        Self::other(panic.to_string())
    }
}

/// The sending ends of the replies of the tasks of the client.
#[derive(Clone, Debug)]
pub struct Replies {
    msgs: mpsc::UnboundedSender<Msg>,
    panics: mpsc::UnboundedSender<Call>,
}

/// The receiving ends of the replies of the tasks of the client, which the loop reads.
#[derive(Debug)]
pub struct Answers {
    msgs: mpsc::UnboundedReceiver<Msg>,
    panics: mpsc::UnboundedReceiver<Call>,
}

/// A new channel of the replies of the tasks of the client.
#[must_use]
pub fn reply_channel() -> (Replies, Answers) {
    let (msgs, msgs_out) = mpsc::unbounded_channel();
    let (panics, panics_out) = mpsc::unbounded_channel();
    (
        Replies { msgs, panics },
        Answers {
            msgs: msgs_out,
            panics: panics_out,
        },
    )
}

/// Runs `call` on a task of the kind `kind`, and gives its message to `replies`. If the task
/// panics, a second task gives `kind` to the channel of panics.
pub fn spawn_reply(
    replies: &Replies,
    kind: Call,
    call: impl Future<Output = Msg> + Send + 'static,
) {
    let msgs = replies.msgs.clone();
    let task = tokio::spawn(kind.scope(async move {
        // The loop holds the receiver until it returns.
        let _ = msgs.send(call.await);
    }));
    let panics = replies.panics.clone();
    tokio::spawn(async move {
        if task.await.is_err_and(|error| error.is_panic()) {
            let _ = panics.send(kind);
        }
    });
}

/// The next reply of a task of the client. A panic comes before any reply that waits.
///
/// # Errors
///
/// `the <call> call panicked`, after the task of `<call>` panicked.
pub async fn next_reply(answers: &mut Answers) -> io::Result<Msg> {
    tokio::select! {
        biased;
        Some(call) = answers.panics.recv() => Err(Panic::Call(call).into()),
        Some(msg) = answers.msgs.recv() => Ok(msg),
        // With both channels closed, no reply comes, so the other branches of the loop decide.
        else => std::future::pending().await,
    }
}

/// Draws `model` on `terminal` as one synchronized update, unless the panic hook ran. The hook
/// already restored the terminal, so no new frame begins after it. A frame that began before the
/// hook can still finish on the main screen.
///
/// The begin is flushed before the frame. The panic hook writes its restore through its own
/// handle, and the buffer of `terminal` reaches the terminal later. So if the begin waited in that
/// buffer and `view` panicked, the begin would come after the restore and keep the update. The
/// update ends after the draw, which places or hides the cursor last. It also ends when the begin
/// or the draw fails.
///
/// # Errors
///
/// The error of the [`Panic`] after the hook ran, and writes nothing. Else an I/O error of the
/// terminal. If the frame and the end of the update both fail, the error of the frame, with the
/// error of the end in its message.
pub fn draw_frame<B>(
    terminal: &mut Terminal<B>,
    model: &mut Model,
    restore: &Restore,
) -> io::Result<()>
where
    B: ratatui::backend::Backend + Write,
    B::Error: std::error::Error + Send + Sync + 'static,
{
    restore.check()?;
    let drawn = screen::synchronize(terminal.backend_mut(), true).and_then(|()| {
        terminal
            .draw(|frame| view(model, frame))
            .map(drop)
            .map_err(io::Error::other)
    });
    let ended = screen::synchronize(terminal.backend_mut(), false);
    screen::finish(drawn, ended)
}

/// The result of `call`, or a reason if it gives no answer within `limit`.
///
/// # Errors
///
/// The error of `call`, or `the server gave no answer in <seconds> s` followed by `late`.
pub async fn within<T>(
    call: impl Future<Output = Result<T, String>>,
    limit: Duration,
    late: &str,
) -> Result<T, String> {
    timed(call, limit, || {
        format!("the server gave no answer in {} s{late}", limit.as_secs())
    })
    .await
}

/// The answer of `call`, or the text of `late` when `limit` ends first.
///
/// # Errors
///
/// The error of `call`, or the text of `late`.
pub async fn timed<T>(
    call: impl Future<Output = Result<T, String>>,
    limit: Duration,
    late: impl FnOnce() -> String,
) -> Result<T, String> {
    tokio::time::timeout(limit, call)
        .await
        .unwrap_or_else(|_| Err(late()))
}

/// The reply to a send of `text` to `world` that `call` makes. A call that fails is a refusal
/// with its reason. A call with no answer within `limit` is a refusal too, because a send that
/// waits stops each later send of its world.
pub async fn reply_of<T>(
    call: impl Future<Output = Result<T, String>>,
    world: String,
    text: String,
    limit: Duration,
) -> Reply {
    match within(call, limit, ", so the game can have the line or not").await {
        Ok(_) => Reply::Sent { world, text },
        Err(reason) => Reply::Refused {
            world,
            text,
            reason,
        },
    }
}

/// The codes of a call that the server refused for what the user asked. Each other code is a
/// failed call.
const REFUSALS: [&str; 5] = [
    "not_found",
    "failed_precondition",
    "invalid_argument",
    "out_of_range",
    "already_exists",
];

/// The text that the user reads for `error`. A refusal, a code of `REFUSALS`, gives the message
/// of the server alone. A failed call, or a refusal with no message, gives the code and the
/// message, so the text names enough to find the cause.
#[must_use]
pub fn reason_of(error: &ClientError) -> String {
    if REFUSALS.contains(&error.code) && !error.message.is_empty() {
        error.message.clone()
    } else {
        error.to_string()
    }
}

/// The [`ControlError`] of a connect or a disconnect that gave `error`: a refusal for a code
/// of `REFUSALS`, else a failed call. The reason is [`reason_of`] `error`.
#[must_use]
pub fn control_error(error: &ClientError) -> ControlError {
    let reason = reason_of(error);
    if REFUSALS.contains(&error.code) {
        ControlError::Refused(reason)
    } else {
        ControlError::Failed(reason)
    }
}

/// The [`Msg::Control`] of a connect or a disconnect of `world` that `call` makes. A call with
/// no answer within `limit` failed, and gives that as its reason.
pub async fn control_of(
    call: impl Future<Output = Result<(), ControlError>>,
    world: String,
    limit: Duration,
) -> Msg {
    let result = tokio::time::timeout(limit, call).await.unwrap_or_else(|_| {
        Err(ControlError::Failed(format!(
            "the server gave no answer in {} s",
            limit.as_secs()
        )))
    });
    Msg::Control { world, result }
}
