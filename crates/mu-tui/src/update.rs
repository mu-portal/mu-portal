//! [`update`]: the function that changes the [`Model`] for each message. It does no I/O. Only
//! the render of [`view`](crate::view) also changes the model, as the module doc of
//! [`model`](crate::model) says.

use std::time::Duration;

use mu_client::{ClientEvent, LostCause};
use mu_config::KeyContext;
use mu_config::stream::{StreamName, Streams};
use mu_proto::{EventKind, Source, World as ProtoWorld};
use ratatui::style::{Modifier, Style};
use ratatui_textarea::{CursorMove, Input, Key};
use termina::Event as TermEvent;
use termina::escape::csi::{Csi, DecPrivateMode, DecPrivateModeCode, Device, Mode};
use termina::event::{
    KeyCode, KeyEvent, KeyEventKind, Modifiers, MouseButton, MouseEvent, MouseEventKind,
};

use crate::catch_up::{CatchUp, LOADING_FRAME};
use crate::command::{self, Parse};
use crate::completion::Anchor;
use crate::config::{Echo, Ended};
use crate::convert::convert;
use crate::entry_view::{EntryView, Layout, Run};
use crate::history::HISTORY_LIMIT;
use crate::history_search::Search;
use crate::keymap::{Chord, Next, Wheel};
use crate::modal::Modal;
use crate::model::{
    ConfigRetry, Drag, HintForm, JournalLines, Late, Level, Listing, Model, Owner, PaneKey,
    QuitArm, TickWait, World, WorldStatus, line_count,
};
use crate::pane::{Caps, PaneState};
use crate::probe::{self, Outcome};
use crate::registry::{ArgKind, EntryId, candidates};
use crate::store::Image;
use crate::text::{Kind, clean_paste, echo_rows};
use mu_config::Choice;
use mu_config::layout::{BlockId, BlockKind};

/// One input of the model.
#[derive(Clone, Debug)]
pub enum Msg {
    /// An event of the terminal.
    Terminal(TermEvent),
    /// Run an entry of the registry with its argument.
    Run {
        /// The entry to run.
        entry: EntryId,
        /// Its argument, or `None` for no argument.
        arg: Option<String>,
    },
    /// An item of the event stream of the server.
    Client(ClientEvent),
    /// The result of the startup probe.
    Probe(Outcome),
    /// The bytes of an answer that the end of the probe cut, after the early input. The model
    /// holds them if it waits for late answers, and drops them if it does not.
    CutReply(Vec<u8>),
    /// The reply of a call.
    Reply(Reply),
    /// The list of the worlds after an [`Effect::ListWorlds`], or the reason that it failed.
    Listed(Result<Vec<ProtoWorld>, String>),
    /// The client configuration after an [`Effect::FetchConfig`], or the reason that the call
    /// failed.
    Config(Result<Box<mu_proto::GetClientConfigResponse>, String>),
    /// The result of an [`Effect::SaveLayout`] or an [`Effect::UseLayout`]: the reason, if it
    /// failed.
    LayoutSaved(Result<(), String>),
    /// The names of the layouts after an [`Effect::ListLayouts`], or the reason that the call
    /// failed.
    Layouts {
        /// Whether the client then uses the next layout.
        next: bool,
        /// The names, in their order.
        names: Result<Vec<String>, String>,
    },
    /// The wait of an [`Effect::Wait`] for [`Timer::RetryConfig`] ended.
    RetryConfig,
    /// The wait of an [`Effect::Wait`] for [`Timer::Tick`] ended, at this time of the clock in
    /// milliseconds since the Unix epoch.
    Tick(i64),
    /// The wait of an [`Effect::Wait`] for [`Timer::Ghost`] ended. If the editor did not change
    /// since the wait of this generation started, the ghost text shows the best match.
    Ghost(u64),
    /// The wait of an [`Effect::Wait`] for [`Timer::Loading`] ended, so the loop draws a
    /// frame: the box of a catch-up that still runs, or else the layout.
    Loading,
    /// The first read of the clock, in milliseconds, before the first frame. No wait ended, so
    /// a wait of a tick that is pending stays pending.
    Clock(i64),
    /// The result of an [`Effect::Connect`], an [`Effect::Disconnect`] or an
    /// [`Effect::RefreshPlayerNames`].
    Control {
        /// The world of the call.
        world: String,
        /// `Ok` if the server took the call, else why it did not.
        result: Result<(), ControlError>,
    },
}

/// Why a connect or a disconnect did not happen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ControlError {
    /// The server refused the call, for example for a world that it does not know.
    Refused(String),
    /// The call failed: an error of the connection, an error of the server, or no answer in
    /// time.
    Failed(String),
}

/// A step of arrange mode, which an arrange entry runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrangeAct {
    /// Leave the mode and save the layout.
    Save,
    /// Drop the pick, or leave the mode and restore the layout.
    Cancel,
    /// Pick the block of this slot, from 1, or name it as the second block.
    Pick(u8),
    /// Place the pick on this side of the second block.
    Place(mu_config::layout::Side),
    /// Stack the pick with the second block.
    Stack,
    /// Make the pick larger by one step.
    Grow,
    /// Make the pick smaller by one step.
    Shrink,
    /// Hide the pick.
    Hide,
    /// List the blocks that the layout can take.
    Add,
    /// Undo the last change of the mode.
    Undo,
}

/// What an entry of the registry does. [`Entry::build`](crate::registry::Entry::build) of each
/// entry makes the action of that entry.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Leave the client.
    Quit,
    /// Give the focus to the next world, after the last world the first.
    FocusNext,
    /// Give the focus to the previous world, before the first world the last.
    FocusPrev,
    /// Remove the alert bar of a warning or an error.
    AlertDismiss,
    /// Give the input focus to the next editor of the plan, after the last one the first.
    EditorNext,
    /// Put the block of this sentence on the screen.
    Place(String),
    /// Take the block with this id off the screen.
    PaneHide(String),
    /// Set the size of a block: its id, then the size.
    PaneSize(String),
    /// Print or change the table of an output: its id, then a field and a value.
    Output(String),
    /// Print or set the quiet streams.
    Quiet(Option<String>),
    /// Show the next block of a stack.
    PaneNext,
    /// Set the layout of this device to the layout of this name.
    LayoutUse(String),
    /// Save the layout on the screen under this name.
    LayoutSave(String),
    /// Show the name of each layout.
    LayoutList,
    /// Use the next layout in the order of the names.
    LayoutNext,
    /// Show the numbered lines of the layout on the screen.
    LayoutPlan,
    /// Put a line into the plan: its number, then a sentence.
    LayoutInsert(String),
    /// Remove this line of the plan.
    LayoutDelete(String),
    /// Replace a line of the plan: the line, then a sentence.
    LayoutEdit(String),
    /// Set the layout of the world in focus to the layout of this name, or remove it for none.
    LayoutHere(Option<String>),
    /// Start arrange mode.
    Arrange,
    /// A step of arrange mode.
    ArrangeStep(ArrangeAct),
    /// Close the modal.
    ModalClose,
    /// Move the selection of the modal.
    ModalScroll(crate::modal::ModalMove),
    /// Take the selected row of the modal: run an entry or open its argument step, open the page
    /// of an entry in the help, take a name of the completion menu, or put a text of the history
    /// search in the editor.
    ModalRun,
    /// Remove the last character of the filter of the modal.
    ModalErase,
    /// Open or close the palette, which the entry `commands` runs.
    Palette,
    /// Send the text of the pose editor to the world in focus as one command, and return its
    /// pane to the bottom.
    Submit,
    /// Send each line of the pose editor to the world in focus as its own command, in order,
    /// and return its pane to the bottom.
    SubmitLines,
    /// Insert a line break in the pose editor.
    Newline,
    /// Replace each line break of the pose editor with the line break of the world in focus.
    JoinLines,
    /// Delete the selection of the pose editor. With no selection, delete the text from the
    /// start of the line to the cursor.
    DeleteToLineStart,
    /// Undo the last edit of the pose editor.
    Undo,
    /// Bring back the edit that the last undo removed.
    Redo,
    /// In a command or a list of names, put the best match, or the match that the ghost text shows,
    /// in place of the word under the cursor. On a key elsewhere, the key goes to the pose editor
    /// (see `on_input_key`).
    Complete,
    /// In a command or a list of names, show the next match as the ghost text, after the last match
    /// the first.
    CompleteNext,
    /// In a command or a list of names, open the menu of the matches of the word under the cursor.
    CompleteMenu,
    /// Do nothing. An entry with it keeps a key from the pose editor.
    Ignore,
    /// Scroll the pane in focus by this many pages: back for a negative count, forward for a
    /// positive one. A page is the height of the text area less one row, and at least one row. The text
    /// area has no row of the unfinished line.
    ScrollPage(i32),
    /// Scroll the pane in focus by this many rows: back for a negative count, forward for a
    /// positive one.
    ScrollRows(i32),
    /// Give the focus to the world at this place of the top row, from 1. With no world at that
    /// place, do nothing.
    FocusIndex(u8),
    /// Scroll the pane in focus to its oldest line.
    ScrollTop,
    /// Return the pane in focus to the bottom.
    ScrollBottom,
    /// Ask the server to connect this world, or the world in focus for `None`.
    Connect(Option<String>),
    /// Ask the server to disconnect this world, or the world in focus for `None`.
    Disconnect(Option<String>),
    /// Ask the game of a world for the list of its players, the world in focus by default.
    RefreshPlayerNames(Option<String>),
    /// Give the focus to this world. For a world that the model does not hold, add a hint.
    Focus(String),
    /// Wait for the next keys of a leader sequence.
    Leader,
    /// Show one line for each entry of the registry.
    Help,
    /// On the first line of the pose editor, put the previous entry of the history of the world
    /// in focus in the editor. On another line, move the cursor up.
    HistoryPrev,
    /// On the last line of the pose editor, put the next entry of the history, or the draft
    /// after the newest entry, in the editor. On another line, move the cursor down.
    HistoryNext,
    /// Open the search of the history of the world in focus.
    HistorySearch,
}

/// What the loop must do after an update.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Send `text` to `world`, and give the result back as a [`Msg::Reply`].
    Send {
        /// The world to send to: the world that had the focus at the key.
        world: String,
        /// The text of the pose editor, or one line of it.
        text: String,
    },
    /// Leave the client.
    Quit,
    /// Ask the server for the list of the worlds, and give it back as a [`Msg::Listed`].
    ListWorlds,
    /// Ask the server to connect `world`, and give the result back as a [`Msg::Control`].
    Connect {
        /// The world to connect.
        world: String,
    },
    /// Ask the server to disconnect `world`, and give the result back as a [`Msg::Control`].
    Disconnect {
        /// The world to disconnect.
        world: String,
    },
    /// Ask the server for the list of the players of `world`, and give the result back as a
    /// [`Msg::Control`].
    RefreshPlayerNames {
        /// The world of the list.
        world: String,
    },
    /// Ask the server for the client configuration, and give it back as a [`Msg::Config`].
    FetchConfig,
    /// Wait `after`, then give back the message of `then`.
    Wait {
        /// The wait.
        after: Duration,
        /// What the wait is for.
        then: Timer,
    },
    /// Ask the server to write the layout file `name` with `plan`, and give the result back as
    /// a [`Msg::LayoutSaved`].
    SaveLayout {
        /// The name of the layout file.
        name: String,
        /// The plan, the quiet streams and the tables.
        plan: mu_config::layout::LayoutFile,
        /// The name of this device.
        device: String,
        /// The choice of the device layer that then names the layout, or none if the layers
        /// stay as they are.
        then: Option<Choice>,
    },
    /// Ask the server to set a layout choice of the device layer, and give the result back as a
    /// [`Msg::LayoutSaved`].
    UseLayout {
        /// The name of this device.
        device: String,
        /// The name of the layout, or none to remove the entry.
        name: Option<String>,
        /// The choice that takes the name.
        choice: Choice,
    },
    /// Ask the server for the names of the layouts, and give them back as a [`Msg::Layouts`].
    ListLayouts {
        /// Whether the client then uses the next layout. If not, it shows the names.
        next: bool,
    },
    /// Write `text` to the clipboard of the terminal.
    ClipboardWrite(String),
    /// Send the PNG `png` to the terminal as `image`, with a virtual placement of its size,
    /// before the next frame.
    TransmitImage {
        /// The id and the size of the image.
        image: Image,
        /// The bytes of a PNG file.
        png: Vec<u8>,
    },
}

/// What an [`Effect::Wait`] is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timer {
    /// The next fetch of the client configuration. The wait gives back a
    /// [`Msg::RetryConfig`].
    RetryConfig,
    /// The next second of the clock. The wait gives back a [`Msg::Tick`] with the time of the
    /// clock at its end.
    Tick,
    /// The pause before the ghost text of completion. The wait gives back a [`Msg::Ghost`] with
    /// the same generation.
    Ghost(u64),
    /// The next frame of the box of a catch-up. The wait gives back a [`Msg::Loading`].
    Loading,
}

/// The wait between two ticks of the clock.
pub const TICK: Duration = Duration::from_secs(1);

/// The result of an [`Effect::Send`].
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Reply {
    /// The server took the line.
    Sent {
        /// The world of the line.
        world: String,
        /// The text of the line.
        text: String,
    },
    /// The server refused the line.
    Refused {
        /// The world of the line.
        world: String,
        /// The text of the line, which goes back to the pose editor.
        text: String,
        /// Why the server refused it.
        reason: String,
    },
}

/// [`update`] at the clock time `now_ms`, in milliseconds. A notice of `msg` takes that time.
pub fn update_at(model: &mut Model, now_ms: i64, msg: Msg) -> Vec<Effect> {
    model.now_ms = now_ms;
    update(model, msg)
}

/// Changes `model` for `msg` and returns the effects for the loop to perform, in order. If
/// the screen changes with the clock and no tick of the clock waits, an effect is the wait of the
/// next tick. If a catch-up runs and no frame of its box waits, the last effect is that wait.
pub fn update(model: &mut Model, msg: Msg) -> Vec<Effect> {
    let mut effects = step(model, msg);
    if model.tick == TickWait::Idle && model.needs_tick() {
        model.tick = TickWait::Waiting;
        effects.push(Effect::Wait {
            after: TICK,
            then: Timer::Tick,
        });
    }
    if model.loading == TickWait::Idle && model.catch_up.is_some() {
        model.loading = TickWait::Waiting;
        effects.push(Effect::Wait {
            after: LOADING_FRAME,
            then: Timer::Loading,
        });
    }
    effects
}

fn step(model: &mut Model, msg: Msg) -> Vec<Effect> {
    match msg {
        Msg::Clock(now_ms) => {
            model.now_ms = now_ms;
            Vec::new()
        }
        Msg::Tick(now_ms) => {
            model.now_ms = now_ms;
            model.tick = TickWait::Idle;
            Vec::new()
        }
        Msg::Loading => {
            model.loading = TickWait::Idle;
            Vec::new()
        }
        Msg::LayoutSaved(Err(reason)) => on_layout_refused(model, &reason),
        Msg::Layouts { next, names } => on_layouts(model, next, names),
        Msg::Terminal(TermEvent::Key(key)) => on_key(model, key),
        Msg::Terminal(TermEvent::Mouse(mouse)) => on_mouse(model, mouse),
        Msg::Terminal(TermEvent::Paste(text)) => on_paste(model, &text),
        Msg::Terminal(TermEvent::Csi(Csi::Device(Device::DeviceAttributes(())))) => {
            model.late = Late::None;
            Vec::new()
        }
        Msg::Terminal(TermEvent::Csi(Csi::Mode(Mode::ReportDecPrivateMode {
            mode: DecPrivateMode::Code(DecPrivateModeCode::GraphemeClustering),
            setting,
        }))) => {
            // Only the probe asks for the mode, and its reply comes before DA1.
            if model.late != Late::None {
                model.keeps_grapheme_mode = probe::is_set(setting);
            }
            Vec::new()
        }
        // A save that is done needs nothing: the watch of the store brings the new configuration.
        Msg::LayoutSaved(Ok(())) | Msg::Terminal(_) => Vec::new(),
        Msg::Run { entry, arg } => run_entry(model, entry, arg),
        Msg::Client(item) => on_client(model, item),
        Msg::Config(Ok(reply)) => {
            if model.latest_hash.as_ref() == Some(&reply.store_hash) {
                model.apply_config(*reply);
                model.config_failures = 0;
            }
            Vec::new()
        }
        Msg::Config(Err(reason)) => config_failed(model, &reason),
        Msg::Ghost(generation) => on_ghost(model, generation),
        Msg::RetryConfig => {
            model.config_retry = ConfigRetry::Idle;
            if config_stale(model) {
                vec![Effect::FetchConfig]
            } else {
                Vec::new()
            }
        }
        Msg::Listed(listed) => {
            let again = model.listing == Listing::AskedBeforeChange;
            model.listing = Listing::Idle;
            // A failed list keeps its reason for Alt+R. A later new world, a reset, or Alt+R on
            // a world that no list held asks again.
            match listed {
                Ok(worlds) => {
                    model.list_failure = None;
                    model.learn(worlds);
                }
                Err(reason) => {
                    if model.first_list && !again {
                        model.notice(
                            Level::Error,
                            &format!("could not list the worlds: {reason}"),
                        );
                    }
                    model.list_failure = Some(reason);
                    // The next message of the watch asks again.
                    model.list_changes = None;
                }
            }
            if again {
                // The reply can be of the server before the change, so it does not end the first
                // list.
                list_worlds(model).into_iter().collect()
            } else {
                if model.first_list {
                    model.end_first_list();
                }
                Vec::new()
            }
        }
        Msg::Probe(outcome) => {
            on_probe(model, &outcome);
            Vec::new()
        }
        Msg::CutReply(bytes) => {
            if model.late == Late::Waiting && !bytes.is_empty() {
                model.hold_cut_reply(bytes);
            }
            Vec::new()
        }
        Msg::Reply(reply) => on_reply(model, reply),
        Msg::Control { world, result } => {
            if let Err(error) = result {
                on_control_error(model, &world, error);
            }
            Vec::new()
        }
    }
}

/// The notice of a call on `world` that did not happen: a warning for a
/// refusal, and an error for a failed call. The error comes back after a Reset, as the other
/// errors of a call to the server do.
fn on_control_error(model: &mut Model, world: &str, error: ControlError) {
    match error {
        ControlError::Refused(reason) => model.hint(Level::Warning, &format!("{world}: {reason}")),
        ControlError::Failed(reason) => model.notice(Level::Error, &format!("{world}: {reason}")),
    }
}

/// The notice when the probe gives no character widths.
const WIDTH_NOTICE: &str =
    "the terminal gave no character widths, so wide characters can be out of line";

fn on_probe(model: &mut Model, outcome: &Outcome) {
    model.set_caps(Caps::from(outcome));
    if !outcome.complete {
        model.await_late_replies();
    }
    if !outcome.measured {
        model.notice(Level::Warning, WIDTH_NOTICE);
    }
}

/// The most keys of a late graphics reply. A reply that is longer ends here.
const GRAPHICS_KEYS: usize = 256;

/// The character of a key that is text: no modifier but Shift.
fn text(key: KeyEvent) -> Option<char> {
    match key.code {
        KeyCode::Char(c) if (key.modifiers - Modifiers::SHIFT).is_empty() => Some(c),
        _ => None,
    }
}

fn on_key(model: &mut Model, key: KeyEvent) -> Vec<Effect> {
    if key.kind == KeyEventKind::Release {
        return Vec::new();
    }
    let alt = |c: char| key.code == KeyCode::Char(c) && key.modifiers == Modifiers::ALT;
    match model.late {
        Late::None => {}
        Late::Waiting => {
            if alt('_') {
                model.late = Late::Graphics { keys: 0 };
                return Vec::new();
            }
        }
        Late::Graphics { keys } => {
            if alt('\\') {
                model.late = Late::Waiting;
                return Vec::new();
            }
            if key.code == KeyCode::Escape && key.modifiers.is_empty() {
                model.late = Late::GraphicsEscape;
                return Vec::new();
            }
            // A graphics reply starts with `G`. Any other key after Alt+`_` is the user's.
            if text(key).is_some()
                && (keys > 0 || key.code == KeyCode::Char('G'))
                && keys < GRAPHICS_KEYS
            {
                model.late = Late::Graphics { keys: keys + 1 };
                return Vec::new();
            }
            return not_a_graphics_reply(model, key);
        }
        Late::GraphicsEscape => {
            if text(key) == Some('\\') {
                model.late = Late::Waiting;
                return Vec::new();
            }
            return not_a_graphics_reply(model, key);
        }
        Late::Csi(ref mut bytes) => {
            let bytes = std::mem::take(bytes);
            return on_cut_reply_key(model, bytes, key);
        }
    }
    on_input_key(model, key)
}

/// `key` after the start of a graphics answer that did not go on. The model waits for late
/// answers again, and the Alt+`_` that started the answer and `key` are the user's.
fn not_a_graphics_reply(model: &mut Model, key: KeyEvent) -> Vec<Effect> {
    model.late = Late::Waiting;
    let mut effects = on_input_key(model, KeyEvent::new(KeyCode::Char('_'), Modifiers::ALT));
    effects.extend(on_input_key(model, key));
    effects
}

/// A key while the model holds `bytes` of an answer that the probe cut. A key that is a CSI byte
/// as text adds its byte. At the final byte, the bytes go to the decoder of the probe, and each
/// event is handled as a terminal event. After a lone ESC, `[` continues the CSI, and `_` starts
/// a graphics answer. Any other key, or a byte past [`probe::PENDING_MAX`], drops the held bytes,
/// and the key acts as it does while the model waits for late answers.
fn on_cut_reply_key(model: &mut Model, mut bytes: Vec<u8>, key: KeyEvent) -> Vec<Effect> {
    let byte = text(key)
        .and_then(|c| u8::try_from(c).ok())
        .filter(|&b| probe::is_csi_body(b) || probe::is_csi_final(b));
    match byte {
        Some(b'_') if bytes.len() == 1 => {
            model.late = Late::Graphics { keys: 0 };
            return Vec::new();
        }
        Some(byte) if bytes.len() < probe::PENDING_MAX && (bytes.len() > 1 || byte == b'[') => {
            bytes.push(byte);
            if bytes.len() > 2 && probe::is_csi_final(byte) {
                model.late = Late::Waiting;
                return probe::decode_csi(&bytes)
                    .into_iter()
                    .flat_map(|event| update(model, Msg::Terminal(event)))
                    .collect();
            }
            model.late = Late::Csi(bytes);
            return Vec::new();
        }
        _ => {}
    }
    model.late = Late::Waiting;
    on_key(model, key)
}

/// A paste replaces a selection of the pose editor, and one undo removes its text. With the
/// entry view or the history search open, the first line of the paste goes to its filter. The
/// completion menu closes, and the paste goes to the editor. On a screen under the minimum, or
/// while a catch-up runs, a paste does nothing but [`drop_text`].
fn on_paste(model: &mut Model, text: &str) -> Vec<Effect> {
    if !text.is_empty() {
        drop_text(model);
    }
    if model.too_small() || model.catch_up.is_some() {
        return Vec::new();
    }
    model.waiting.clear();
    let clean = clean_paste(text);
    if model
        .modal
        .as_ref()
        .is_some_and(|open| open.menu().is_some())
    {
        model.modal = None;
    }
    if let Some(open) = model.modal.as_mut() {
        open.type_text(clean.split('\n').next().unwrap_or_default());
        fit_modal(model);
        return Vec::new();
    }
    model.pose().textarea().insert_str(clean);
    edited(model)
}

/// A change of the layout that the server did not take, for `reason`. The screen goes back to what
/// the server holds, and the next fetch confirms it.
fn on_layout_refused(model: &mut Model, reason: &str) -> Vec<Effect> {
    let text = format!("the server did not take the change of the layout: {reason}");
    model.notice(Level::Warning, &text);
    model.restore_layouts();
    vec![Effect::FetchConfig]
}

/// The entries of the panes that keep the ghost text and the undo steps of completion
/// themselves, so a key or a wheel step runs them with no snapshot of the editor.
const UNTRACKED: [&str; 3] = ["complete-next", "undo", "redo"];

/// Handles `key` as [`dispatch_key`] does, with the name of the key in `Model::press` while it
/// runs.
fn on_input_key(model: &mut Model, key: KeyEvent) -> Vec<Effect> {
    model.press = Chord::of_key(&key).name().map(|name| name.to_string());
    let effects = dispatch_key(model, key);
    model.press = None;
    effects
}

/// On a screen under the minimum, only a single key bound to `quit` acts, and any other key
/// cancels a quit that waits, whether a key or `/quit` armed it. An unbound printable key there
/// counts as dropped text of a catch-up that runs. While a catch-up runs,
/// [`on_catch_up_key`] takes the key. Else arrange mode takes a key first. Else the keymap of an
/// open modal applies, as [`modal_entry`] says, or the keymap of the
/// panes with no modal. A key that the keymap does not bind cancels a quit that waits for a second press. With no modal,
/// the pose editor then takes that key. With a modal, a printable character with no modifier or
/// with only Shift goes to the filter, and any other key does nothing.
fn dispatch_key(model: &mut Model, key: KeyEvent) -> Vec<Effect> {
    if model.too_small() {
        return match model.keymap.get(&key) {
            Some(entry) if entry == EntryId::of("quit") => run_key_entry(model, entry, Some(key)),
            entry => {
                if entry.is_none() && printable(&key).is_some() {
                    drop_text(model);
                }
                model.quit_arm = None;
                Vec::new()
            }
        };
    }
    if model.catch_up.is_some() {
        return on_catch_up_key(model, key);
    }
    if model.arrange.is_some() {
        return model.arrange_key(key);
    }
    if model
        .modal
        .as_ref()
        .is_some_and(|open| open.menu().is_some())
    {
        return on_menu_key(model, key);
    }
    if model.modal.is_none() {
        match model.keymap.next(&model.waiting, &key) {
            // A quit that a key armed stays, so a second press of a sequence of `quit` quits.
            Next::Wait(step) => {
                model.waiting.push(step);
                return Vec::new();
            }
            Next::Run(entry) => {
                model.press = model
                    .keymap
                    .run_by(&model.waiting, &key)
                    .map(ToString::to_string);
                model.waiting.clear();
                return run_key_entry(model, entry, None);
            }
            // A key that is not a next key ends the wait and does nothing else.
            Next::Stop if !model.waiting.is_empty() => {
                model.waiting.clear();
                model.disarm_quit();
                return Vec::new();
            }
            Next::Stop => {}
        }
    }
    let entry = if model.modal.is_some() {
        modal_entry(model, &key)
    } else {
        model.keymap.get(&key)
    };
    if let Some(entry) = entry {
        return run_key_entry(model, entry, Some(key));
    }
    model.disarm_quit();
    match model.modal.as_mut() {
        None => {
            let before = snapshot(model);
            model.pose().textarea().input(input_key(key));
            return edited_since(model, &before);
        }
        Some(open) => {
            if let Some(c) = printable(&key) {
                open.type_text(c.encode_utf8(&mut [0; 4]));
                fit_modal(model);
            }
        }
    }
    Vec::new()
}

/// A key while a catch-up runs. Only a key or a key sequence of `quit` acts, through the keymap of
/// the panes. A step of a sequence, such as the leader key, leaves an armed quit. Each other key
/// ends a sequence that waits and cancels the quit. While a sequence waits, that is also true of
/// a single key of `quit`. A printable key that runs no entry and is no step of a sequence counts
/// as dropped text, see [`drop_text`]. A key that ends a waiting sequence does not count.
fn on_catch_up_key(model: &mut Model, key: KeyEvent) -> Vec<Effect> {
    let (entry, single) = match model.keymap.next(&model.waiting, &key) {
        Next::Wait(step) => {
            model.waiting.push(step);
            return Vec::new();
        }
        Next::Run(entry) => {
            model.press = model
                .keymap
                .run_by(&model.waiting, &key)
                .map(ToString::to_string);
            (Some(entry), None)
        }
        Next::Stop if !model.waiting.is_empty() => (None, None),
        Next::Stop => {
            let entry = model.keymap.get(&key);
            if entry.is_none() && printable(&key).is_some() {
                drop_text(model);
            }
            (entry, Some(key))
        }
    };
    model.waiting.clear();
    match entry {
        Some(entry) if [EntryId::of("quit"), EntryId::of("leader")].contains(&entry) => {
            run_key_entry(model, entry, single)
        }
        _ => {
            model.quit_arm = None;
            Vec::new()
        }
    }
}

/// Remembers that the catch-up that runs dropped a paste or typed text. With no catch-up, it does
/// nothing.
fn drop_text(model: &mut Model) {
    if let Some(run) = model.catch_up.as_mut() {
        run.dropped = true;
    }
}

/// Starts the catch-up of a journal with the events `first` to `last`. Each edit on the screen
/// ends, because no release of a drag reaches the model during a catch-up. A catch-up that
/// replaces another one keeps its note of dropped text. It also keeps the edit that the other one
/// ended, unless it ends one itself. A journal with no event starts none, and ends a catch-up that runs.
fn start_catch_up(model: &mut Model, first: u64, last: u64) {
    let Some(mut run) = CatchUp::new(first, last) else {
        end_catch_up(model);
        return;
    };
    let before = model.catch_up.map_or(Ended::Nothing, |run| run.ended);
    run.dropped = model.catch_up.is_some_and(|run| run.dropped);
    run.ended = match model.leave_edits() {
        Ended::Nothing => before,
        ended => ended,
    };
    model.quit_arm = None;
    model.catch_up = Some(run);
}

/// Ends the catch-up that runs, and says which edit a reset ended. No step of a sequence and no
/// armed quit stays, so no key of the catch-up acts together with a later key. After dropped text,
/// it warns and holds the next send of the editor in focus, so the rest of a cut line does not go
/// to a world at the first send.
fn end_catch_up(model: &mut Model) {
    if let Some(run) = model.catch_up.take() {
        model.waiting.clear();
        model.quit_arm = None;
        model.say_ended("the journal loaded again", run.ended);
        if run.dropped {
            let editor = model
                .focused()
                .map(|world| PaneKey::new(Owner::of(Some(world)), model.input_id()));
            model.send_holds.insert(editor);
            model.notice(
                Level::Warning,
                "typed text was dropped during the load, check the line before you send it",
            );
        }
    }
}

/// Changes the catch-up that runs with `change`, and ends it at the live point.
fn move_catch_up(model: &mut Model, change: impl FnOnce(&mut CatchUp)) {
    if let Some(run) = model.catch_up.as_mut() {
        change(run);
        if run.is_done() {
            end_catch_up(model);
        }
    }
}

/// The entry that `key` runs in the modal context. A key that the panes bind to `history-search`
/// moves the selection of an open history search up, unless it is a printable character or the
/// modal context binds exactly that key.
fn modal_entry(model: &Model, key: &KeyEvent) -> Option<EntryId> {
    let search_key = model
        .modal
        .as_ref()
        .is_some_and(|open| open.search().is_some())
        && printable(key).is_none()
        && model.keymap.get_exact(key) == Some(EntryId::of("history-search"));
    if search_key && model.modal_keymap.get_exact(key).is_none() {
        return Some(EntryId::of("modal-up"));
    }
    model.modal_keymap.get(key)
}

/// Runs `entry`, which the single key `key` runs, or the last key of a sequence with `None`. In
/// the panes, each entry outside `UNTRACKED` runs between a snapshot of the editor and the check
/// of the edit. If `complete` completes nothing, a single key goes to the editor, and the key of
/// a sequence does not.
fn run_key_entry(model: &mut Model, entry: EntryId, key: Option<KeyEvent>) -> Vec<Effect> {
    let name = entry.entry().name;
    if model.modal.is_some() || UNTRACKED.contains(&name) {
        return run_entry(model, entry, None);
    }
    if name == "complete" {
        model.disarm_quit();
        if crate::completion::complete(model) {
            return Vec::new();
        }
        let Some(key) = key else {
            return Vec::new();
        };
        let before = snapshot(model);
        model.pose().textarea().input(input_key(key));
        return edited_since(model, &before);
    }
    let before = snapshot(model);
    let mut effects = run_entry(model, entry, None);
    effects.extend(edited_since(model, &before));
    effects
}

/// The character of `key`, if it is printable with no modifier or with only Shift.
fn printable(key: &KeyEvent) -> Option<char> {
    match key.code {
        KeyCode::Char(c) if !c.is_control() && (key.modifiers - Modifiers::SHIFT).is_empty() => {
            Some(c)
        }
        _ => None,
    }
}

/// A key while the completion menu is open. The completion keymap runs its entry. A printable
/// character goes to the editor, and the menu ranks again. Any other key closes the menu. A key
/// that the panes bind to `send` or `send-lines` does no more. Each other key then goes to the
/// keymap of the panes. So a key that closes the menu never sends the command that is half typed.
fn on_menu_key(model: &mut Model, key: KeyEvent) -> Vec<Effect> {
    if let Some(entry) = model.completion_keymap.get_exact(&key) {
        return run_entry(model, entry, None);
    }
    if printable(&key).is_some() {
        model.pose().textarea().input(input_key(key));
        return menu_edited(model);
    }
    model.modal = None;
    let sends = model
        .keymap
        .get(&key)
        .is_some_and(|entry| ["send", "send-lines"].contains(&entry.entry().name));
    if sends {
        return Vec::new();
    }
    on_input_key(model, key)
}

/// After an edit of the editor while the completion menu is open: ranks the new word, or closes
/// the menu if the cursor is in no command and in no list of names.
fn menu_edited(model: &mut Model) -> Vec<Effect> {
    let anchor = model
        .modal
        .as_ref()
        .and_then(Modal::menu)
        .map_or_else(Anchor::default, crate::completion::Menu::anchor);
    model.modal = crate::completion::open_menu(model, anchor).map(Modal::completion);
    fit_modal(model);
    edited(model)
}

/// Opens the completion menu of the word under the cursor, above or below the editor with the
/// input focus. With no command and no list of names, an empty name of a command, or no room for the
/// frame and one row next to the editor, it does nothing.
fn open_menu(model: &mut Model) {
    if model.arrange.is_some() || model.modal.is_some() {
        return;
    }
    let anchor = crate::view::menu_anchor(model);
    let Some(menu) = crate::completion::open_menu(model, anchor).map(Modal::completion) else {
        return;
    };
    if !menu.has_room(model.screen_rect()) {
        return;
    }
    forget_ghost(model);
    model.modal = Some(menu);
    fit_modal(model);
}

/// Opens the history search of the world in focus, above or below the editor with the input
/// focus. The search text is the text of the editor if that text is one line. With no world in
/// focus, or no room for the frame, the search row and one row next to the editor, it does
/// nothing.
fn open_history_search(model: &mut Model) {
    if model.arrange.is_some() || model.modal.is_some() {
        return;
    }
    let Some(index) = model.focus else {
        return;
    };
    let mut filter = model.input();
    if filter.contains('\n') {
        filter.clear();
    }
    let anchor = crate::view::menu_anchor(model);
    let search = Modal::history(Search::new(&model.worlds[index].history, &filter, anchor));
    if !search.has_room(model.screen_rect()) {
        return;
    }
    forget_ghost(model);
    model.modal = Some(search);
    fit_modal(model);
}

/// Records a change of the text or the cursor of the editor: hides the ghost text, ends a cycle
/// of `complete-next`, and forgets the undo steps of the last completion. Asks for the pause
/// before the ghost text if a match can show.
pub(crate) fn edited(model: &mut Model) -> Vec<Effect> {
    model.completion.steps = 0;
    model.completion.redo = 0;
    ghost_wait(model)
}

/// Hides the ghost text and ends a cycle, and keeps the undo steps. Asks for the pause before the
/// ghost text if a match can show.
fn ghost_wait(model: &mut Model) -> Vec<Effect> {
    forget_ghost(model);
    let generation = model.completion.generation;
    if crate::completion::wants_ghost(model) {
        vec![Effect::Wait {
            after: crate::completion::GHOST_DELAY,
            then: Timer::Ghost(generation),
        }]
    } else {
        Vec::new()
    }
}

/// After the pause of `generation`, shows the ghost text, unless the editor changed in the pause.
fn on_ghost(model: &mut Model, generation: u64) -> Vec<Effect> {
    crate::completion::show_ghost(model, generation);
    Vec::new()
}

/// Runs undo, redo, `complete`, `complete-next` or `complete-menu`. Undo and redo take the steps
/// of the last completion at once, and then wait for the pause before the ghost text.
fn act_completion(model: &mut Model, action: &Action) -> Vec<Effect> {
    match action {
        Action::Undo => {
            let steps = std::mem::take(&mut model.completion.steps);
            for _ in 0..steps.max(1) {
                model.pose().textarea().undo();
            }
            model.completion.redo = steps;
            ghost_wait(model)
        }
        Action::Redo => {
            let steps = std::mem::take(&mut model.completion.redo);
            for _ in 0..steps.max(1) {
                model.pose().textarea().redo();
            }
            model.completion.steps = steps;
            ghost_wait(model)
        }
        Action::Complete => {
            crate::completion::complete(model);
            Vec::new()
        }
        Action::CompleteMenu => {
            open_menu(model);
            Vec::new()
        }
        Action::CompleteNext => {
            crate::completion::show_next(model);
            Vec::new()
        }
        _ => Vec::new(),
    }
}

/// The text and the cursor of the editor with the input focus.
fn snapshot(model: &mut Model) -> (String, (usize, usize)) {
    let area = model.pose().textarea();
    let cursor = area.cursor();
    (area.lines().join("\n"), (cursor.0, cursor.1))
}

/// [`edited`], if the text or the cursor of the editor with the input focus differs from
/// `before`. Otherwise the key still hides the ghost text and ends a cycle.
fn edited_since(model: &mut Model, before: &(String, (usize, usize))) -> Vec<Effect> {
    if snapshot(model) == *before {
        forget_ghost(model);
        Vec::new()
    } else {
        edited(model)
    }
}

/// Hides the ghost text and ends a cycle, and keeps the undo steps.
fn forget_ghost(model: &mut Model) {
    model.completion.generation += 1;
    model.completion.matches = None;
    model.completion.shown = 0;
}

/// Brings the selected row of the open modal into view.
fn fit_modal(model: &mut Model) {
    let screen = model.screen_rect();
    if let Some(open) = model.modal.as_mut() {
        let rows = open.rows_in_view(screen);
        open.fit(rows);
    }
}

/// Each report records the cell of the mouse in `hover`. The wheel scrolls the pane in focus. A
/// press of the left button on a rule or on a title row starts a drag of the border or a click on a name, and a press on an editor gives it the
/// input focus. Any other drag of the left button selects in the pane of the press, and its
/// release copies the selection. A press on no position clears the selection.
///
/// An open modal takes each report first: a step of the wheel runs its entry in the keymap of the
/// completion menu or of the modal, and any other report does nothing, so no rule lights and no
/// pane takes a press. In arrange mode, a step of the wheel runs its entry in the arrange keymap
/// and records no cell, and each other report goes to the mode. On a screen under the minimum,
/// or while a catch-up runs, each report does nothing. A wheel step runs with its name in `Model::press`.
fn on_mouse(model: &mut Model, mouse: MouseEvent) -> Vec<Effect> {
    model.press = match mouse.kind {
        MouseEventKind::ScrollUp => Some(Wheel::Up.name().to_owned()),
        MouseEventKind::ScrollDown => Some(Wheel::Down.name().to_owned()),
        _ => None,
    };
    let effects = mouse_event(model, mouse);
    model.press = None;
    effects
}

/// The report `mouse`, as [`on_mouse`] describes it.
fn mouse_event(model: &mut Model, mouse: MouseEvent) -> Vec<Effect> {
    if model.too_small() || model.catch_up.is_some() {
        return Vec::new();
    }
    let step = match mouse.kind {
        MouseEventKind::ScrollUp => Some(Wheel::Up),
        MouseEventKind::ScrollDown => Some(Wheel::Down),
        _ => None,
    };
    // The terminal reports each move of the mouse, so only a press or a wheel step ends a wait.
    if step.is_some() || matches!(mouse.kind, MouseEventKind::Down(_)) {
        model.waiting.clear();
    }
    if let Some(open) = &model.modal {
        let keymap = if open.menu().is_some() {
            &model.completion_keymap
        } else {
            &model.modal_keymap
        };
        return match step.and_then(|step| keymap.wheel(step)) {
            Some(entry) => run_entry(model, entry, None),
            None => Vec::new(),
        };
    }
    if model.arrange.is_some() {
        if let Some(step) = step {
            return match model.arrange_keymap.wheel(step) {
                Some(entry) => model.arrange_entry(entry),
                None => Vec::new(),
            };
        }
        model.hover = Some((mouse.column, mouse.row));
        model.arrange_mouse(mouse);
        return Vec::new();
    }
    model.hover = Some((mouse.column, mouse.row));
    match mouse.kind {
        MouseEventKind::ScrollUp => wheel(model, Wheel::Up),
        MouseEventKind::ScrollDown => wheel(model, Wheel::Down),
        MouseEventKind::Down(MouseButton::Left) => {
            press_left(model, mouse.column, mouse.row);
            Vec::new()
        }
        MouseEventKind::Drag(MouseButton::Left) => {
            drag_left(model, mouse.column, mouse.row);
            Vec::new()
        }
        MouseEventKind::Up(MouseButton::Left) => release_left(model),
        _ => Vec::new(),
    }
}

/// The names of the layouts from the server. The client shows them, or uses the next one.
fn on_layouts(model: &mut Model, next: bool, names: Result<Vec<String>, String>) -> Vec<Effect> {
    match names {
        Err(reason) => {
            model.notice(
                Level::Error,
                &format!("could not list the layouts: {reason}"),
            );
            Vec::new()
        }
        Ok(names) => {
            model.layout_names.clone_from(&names);
            if next {
                model.layout_after(&names)
            } else {
                model.reply(&format!("layouts: {}", names.join(", ")));
                Vec::new()
            }
        }
    }
}

/// A press of the left button. On a rule that a border owns, or on the title row of a pane below
/// another, it starts the drag of that border. On another title row, it starts a click. In an editor, it
/// gives the input focus. In a pane of output, it starts a selection.
fn press_left(model: &mut Model, column: u16, row: u16) {
    model.drag = None;
    model.pressed_pane = None;
    let solved = crate::view::solved_now(model);
    let pane = solved.pane_at(column, row).cloned();
    let on_title = pane
        .as_ref()
        .is_some_and(|pane| pane.title && pane.area.y == row);
    // A press on a rule moves it. A press on a title row moves the rule of rows above it.
    let border = solved
        .borders
        .iter()
        .find(|border| {
            border.line.holds(column, row)
                || (border.dir == mu_config::layout::Dir::Rows
                    && on_title
                    && row > 0
                    && border.line.holds(column, row - 1))
        })
        .cloned();
    if border.is_some() || on_title {
        model.drag = Some(Drag {
            from: model.layout().clone(),
            border,
            pressed: (column, row),
            moved: false,
            refused: None,
        });
        return;
    }
    let Some(pane) = pane else {
        return;
    };
    let Some(block) = crate::view::front(model, &pane).cloned() else {
        return;
    };
    match block.kind {
        BlockKind::Editor => {
            if model.input_id() != block.id {
                model.completion.reset();
            }
            model.input = block.id;
        }
        BlockKind::Output => {
            let Some(id) = model.pane_of_block(&block.id) else {
                return;
            };
            model.pressed_pane = Some(id);
            if let Some(state) = model.panes.get_mut(id) {
                match state.position(column, row) {
                    Some(position) => state.press(position),
                    None => state.clear_selection(),
                }
            }
        }
        BlockKind::Tabs | BlockKind::Statusline => {}
    }
}

/// A move of the mouse with the left button down: the border follows it, or the selection of
/// the pane of the press grows.
fn drag_left(model: &mut Model, column: u16, row: u16) {
    if let Some(drag) = model.drag.clone() {
        let Some(border) = &drag.border else {
            return;
        };
        let (at, from, line) = match border.dir {
            mu_config::layout::Dir::Columns => (column, drag.pressed.0, border.line.x),
            mu_config::layout::Dir::Rows => (row, drag.pressed.1, border.line.y),
        };
        if at == from && !drag.moved {
            return;
        }
        // The rule keeps its offset from the cell of the press.
        let at = (i32::from(line) + i32::from(at) - i32::from(from)).max(0);
        let at = u16::try_from(at).unwrap_or(u16::MAX);
        // Each report resizes the layout of the press, so the result does not drift.
        let resized = drag
            .from
            .resize_border(&border.owner, border.cells_at(at), border.total);
        // A resize changes one line of the plan, so mu never writes the plan again here.
        let refused = match resized {
            Ok(changed) => {
                model.show_layout(changed.layout);
                None
            }
            Err(error) => Some(error.to_string()),
        };
        if let Some(drag) = &mut model.drag {
            drag.moved = true;
            drag.refused = refused;
        }
        return;
    }
    if let Some(state) = model
        .pressed_pane
        .and_then(|pane| model.panes.get_mut(pane))
        && let Some(position) = state.position(column, row)
    {
        state.drag(position);
    }
}

/// The release of the left button: a moved border saves the layout, a press on a title with no
/// move is a click on its name, and a selection goes to the clipboard.
fn release_left(model: &mut Model) -> Vec<Effect> {
    if let Some(drag) = model.drag.take() {
        if drag.moved {
            // A drag that ends on the plan of its start changed nothing, so it saves nothing.
            if model.layout() == &drag.from {
                // A border that the rules do not let move says why.
                if let Some(reason) = &drag.refused {
                    model.hint(Level::Warning, reason);
                }
                return Vec::new();
            }
            return model.save_shown();
        }
        click_title(model, drag.pressed.0, drag.pressed.1);
        return Vec::new();
    }
    model
        .pressed_pane
        .take()
        .and_then(|pane| model.panes.get_mut(pane))
        .and_then(PaneState::release)
        .map(Effect::ClipboardWrite)
        .into_iter()
        .collect()
}

/// A click on the title row at this cell: the block of the name under it shows.
fn click_title(model: &mut Model, column: u16, row: u16) {
    let solved = crate::view::solved_now(model);
    let Some(pane) = solved
        .pane_at(column, row)
        .filter(|pane| pane.title && pane.area.y == row)
    else {
        return;
    };
    let picked = crate::view::title_cells(model, pane)
        .into_iter()
        .find(|(_, _, columns)| columns.contains(&column))
        .map(|(block, _, _)| block.id.clone());
    if let (Some(picked), Some(first)) = (picked, pane.blocks.first()) {
        model.fronts.insert(first.id.clone(), picked);
    }
}

fn wheel(model: &mut Model, step: Wheel) -> Vec<Effect> {
    let Some(entry) = model.keymap.wheel(step) else {
        return Vec::new();
    };
    if UNTRACKED.contains(&entry.entry().name) {
        return run_entry(model, entry, None);
    }
    let before = snapshot(model);
    let mut effects = run_entry(model, entry, None);
    effects.extend(edited_since(model, &before));
    effects
}

/// Builds the action of `entry` with `arg` and runs it. An entry that needs an argument and has
/// none, or that takes none and has one, runs nothing and gives a hint. A quit while
/// `Model::press` holds a name runs [`quit_key`] with that name. A quit with no name runs
/// [`quit_command`]. Every action but a quit and `leader` cancels a quit that a key armed, and
/// so does an entry that runs nothing. While the hint shows, `alert-dismiss` only cancels it.
pub(crate) fn run_entry(model: &mut Model, entry: EntryId, arg: Option<String>) -> Vec<Effect> {
    let press = model.press.take();
    let name = entry.entry().name;
    let arg = match arity(entry, arg, name) {
        Ok(arg) => arg,
        Err(reason) => {
            model.disarm_quit();
            model.hint(Level::Warning, &reason);
            return Vec::new();
        }
    };
    let action = (entry.entry().build)(arg);
    match action {
        Action::Quit => {
            return match press {
                Some(key) => quit_key(model, key),
                None => quit_command(model),
            };
        }
        Action::Leader => {}
        Action::AlertDismiss if model.quit_hint(HintForm::Bar).is_some() => {
            model.disarm_quit();
            return Vec::new();
        }
        _ => model.disarm_quit(),
    }
    act(model, &action, press.as_deref())
}

/// A press of a key of `quit`, by the name `key` of the key, the key sequence or the wheel step.
/// It quits if a quit is armed. Else it arms the quit for
/// [`QUIT_WINDOW_MS`](crate::model::QUIT_WINDOW_MS) and closes an open modal, so the alert bar
/// shows the hint.
pub(crate) fn quit_key(model: &mut Model, key: String) -> Vec<Effect> {
    if model.quit_armed() {
        return vec![Effect::Quit];
    }
    model.quit_arm = Some(QuitArm::Key {
        since_ms: model.now_ms,
        key,
    });
    model.modal = None;
    Vec::new()
}

/// A quit by `/quit`, by the list of commands or by another run of `quit` with no key. It quits
/// at once, unless lines wait to be sent and no quit is armed. Then it arms the quit and warns of
/// the lines.
fn quit_command(model: &mut Model) -> Vec<Effect> {
    if model.waiting_lines() == 0 || model.quit_armed() {
        return vec![Effect::Quit];
    }
    model.quit_arm = Some(QuitArm::Command);
    // The warning shows in the alert bar, which a modal covers.
    model.modal = None;
    let text = format!(
        "{} not sent yet, quit again to leave and drop them",
        line_count(model.waiting_lines())
    );
    model.hint(Level::Warning, &text);
    Vec::new()
}

/// The text ` (<kept> in history)`, or nothing if the history kept no entry.
fn in_history(kept: usize) -> String {
    if kept > 0 {
        format!(" ({kept} in history)")
    } else {
        String::new()
    }
}

/// The text `no world has the focus, so <what>`.
fn no_world(what: &str) -> String {
    format!("no world has the focus, so {what}")
}

/// The world that an argument names, or the world in focus for `None`. `name` is the entry,
/// for the text of a refusal.
///
/// # Errors
///
/// The text of a hint if no world has the focus, or if the client holds no world `world`.
fn world_arg(model: &Model, arg: Option<String>, name: &str) -> Result<String, String> {
    match arg {
        None => model
            .focused()
            .map(str::to_owned)
            .ok_or_else(|| no_world(&format!("{name} needs a {}", ArgKind::World.word()))),
        Some(world) if candidates(model, ArgKind::World).contains(&world) => Ok(world),
        Some(world) => Err(format!("no world is named {world}")),
    }
}

/// Runs the command `parse`. A bad command leaves the editor as it is and adds a hint. A good
/// command clears the editor before it runs. Any command but `/quit` cancels an armed quit.
fn run_command(model: &mut Model, text: &str, parse: &Parse<'_>) -> Vec<Effect> {
    let checked = check_command(model, parse);
    let entry = match checked {
        Ok((entry, _)) => Some(entry),
        Err(_) => None,
    };
    let quit = EntryId::of("quit");
    if entry != Some(quit) {
        model.quit_arm = None;
    }
    match checked {
        Err(reason) => {
            model.hint(Level::Warning, &reason);
            Vec::new()
        }
        Ok((entry, arg)) => {
            record(model, text);
            model.set_input("");
            run_entry(model, entry, arg)
        }
    }
}

/// The entry and the argument of the command `parse`, after the checks of a command.
///
/// # Errors
///
/// The text of a hint that says why the command is bad.
fn check_command(model: &Model, parse: &Parse<'_>) -> Result<(EntryId, Option<String>), String> {
    // A command of two words, such as `/pane hide`, is the entry `pane-hide`.
    let two_words = parse.arg.and_then(|arg| {
        let (word, rest) = arg.split_once(' ').unwrap_or((arg, ""));
        let name = format!("{}-{word}", parse.name);
        let rest = rest.trim_start_matches(' ');
        EntryId::named(&name).map(|id| (id, name, (!rest.is_empty()).then_some(rest)))
    });
    let (id, name, given) = match (EntryId::named(parse.name), two_words) {
        (Some(id), _) => (id, parse.name.to_owned(), parse.arg),
        (None, Some(found)) => found,
        (None, None) => return Err(format!("unknown command /{}", parse.name)),
    };
    let name = name.as_str();
    let entry = id.entry();
    if entry.edits {
        return Err(format!(
            "/{name} is not a command, because it edits the text"
        ));
    }
    if entry.runs_in(KeyContext::Arrange) && !entry.runs_in(KeyContext::Panes) {
        return Err(format!(
            "/{name} is not a command, because it acts only in arrange mode"
        ));
    }
    if !entry.runs_in(KeyContext::Panes) {
        return Err(format!(
            "/{name} is not a command, because it acts only on an open modal"
        ));
    }
    let shown = format!("/{name}");
    let arg = match (entry.arg, arity(id, given.map(str::to_owned), &shown)?) {
        (Some(arg), given) => match arg.kind {
            ArgKind::World => Some(world_arg(model, given, &shown)?),
            ArgKind::Text | ArgKind::Block | ArgKind::Layout => given,
        },
        (None, given) => given,
    };
    Ok((id, arg))
}

/// `given`, if it fits the argument of `entry`. `shown` names the entry in the text of a hint.
///
/// # Errors
///
/// The text of a hint if `entry` takes no argument and has one, or needs one and has none.
fn arity(entry: EntryId, given: Option<String>, shown: &str) -> Result<Option<String>, String> {
    match (entry.entry().arg, given) {
        (None, Some(_)) => Err(format!("{shown} takes no argument")),
        (Some(arg), None) if arg.required => Err(format!("{shown} needs a {}", arg.kind.word())),
        (_, given) => Ok(given),
    }
}

/// Gives the input focus to the next editor of the plan, after the last one the first.
fn editor_next(model: &mut Model) {
    let now = model.input_id();
    let editors: Vec<&BlockId> = model.layout().ids_of(BlockKind::Editor).collect();
    let place = editors.iter().position(|id| **id == now).unwrap_or(0);
    if let Some(next) = editors.get((place + 1) % editors.len().max(1)) {
        let next = (*next).clone();
        if next != now {
            model.completion.reset();
        }
        model.input = next;
    }
}

/// The actions of the help, the palette and an open modal.
fn act_modal(model: &mut Model, action: &Action) -> Vec<Effect> {
    match *action {
        Action::Help => open_view(model, Layout::Help),
        Action::Palette => open_view(model, Layout::Palette),
        Action::ModalClose => {
            // On the page or in the argument step, the close returns to the list.
            let left = model
                .modal
                .as_mut()
                .and_then(Modal::view_mut)
                .is_some_and(EntryView::leave);
            if !left {
                model.modal = None;
            }
            fit_modal(model);
        }
        Action::ModalScroll(step) => {
            let screen = model.screen_rect();
            if let Some(open) = model.modal.as_mut() {
                let rows = open.rows_in_view(screen);
                open.move_selection(step, rows);
            }
        }
        Action::ModalErase => {
            if model
                .modal
                .as_ref()
                .is_some_and(|open| open.menu().is_some())
            {
                model.pose().textarea().delete_char();
                return menu_edited(model);
            }
            if let Some(open) = model.modal.as_mut() {
                open.erase();
            }
            fit_modal(model);
        }
        Action::ModalRun => return modal_run(model),
        _ => {}
    }
    Vec::new()
}

/// Enter in a modal. In the completion menu, it puts the selected match in the editor. In the
/// history search, it runs [`search_run`]. In the help, it opens the page of the selected entry.
/// In the palette, it opens the argument step of the selected entry, or closes the view and runs
/// the entry as a key runs it.
fn modal_run(model: &mut Model) -> Vec<Effect> {
    let Some(open) = model.modal.as_ref() else {
        return Vec::new();
    };
    if let Some(menu) = open.menu() {
        let found = menu.matches().clone();
        let index = menu.selected();
        model.modal = None;
        if let Some(index) = index
            && let Some((text, cursor)) = crate::completion::command_text(model)
        {
            crate::completion::replace(model, &found, index, &text, cursor);
        }
        return Vec::new();
    }
    if let Some(search) = open.search() {
        let place = search.selected_place();
        return search_run(model, place);
    }
    let Some(view) = open.view() else {
        return Vec::new();
    };
    match view.run() {
        Run::Nothing => Vec::new(),
        Run::Step(entry) => {
            let values = entry
                .entry()
                .arg
                .map_or_else(Vec::new, |arg| candidates(model, arg.kind));
            if let Some(view) = model.modal.as_mut().and_then(Modal::view_mut) {
                view.open_step(entry, values);
            }
            fit_modal(model);
            Vec::new()
        }
        Run::Page(entry) => {
            if let Some(view) = model.modal.as_mut().and_then(Modal::view_mut) {
                view.open_page(entry);
            }
            fit_modal(model);
            Vec::new()
        }
        Run::Entry(entry, arg) => {
            model.modal = None;
            run_entry(model, entry, arg)
        }
    }
}

/// Enter in the history search: closes it, and puts the entry at `place` of the history of the
/// world in focus in the editor, with the cursor at its end. A walk of the history starts at that
/// entry, with the text of the editor as its draft. An open walk keeps its draft. With no
/// `place`, nothing changes.
fn search_run(model: &mut Model, place: Option<usize>) -> Vec<Effect> {
    let (Some(place), Some(index)) = (place, model.focus) else {
        return Vec::new();
    };
    let draft = model.input();
    let Some(text) = model.worlds[index]
        .history
        .walk_to(place, || draft)
        .map(str::to_owned)
    else {
        return Vec::new();
    };
    model.modal = None;
    model.pose().set_text(&text);
    edited(model)
}

/// The actions of the entry view and of an open modal, then the actions of the layout.
fn act_other(model: &mut Model, action: &Action) -> Vec<Effect> {
    match action {
        Action::Help
        | Action::Palette
        | Action::ModalClose
        | Action::ModalScroll(_)
        | Action::ModalRun
        | Action::ModalErase => act_modal(model, action),
        _ => act_layout(model, action),
    }
}

/// The actions that change or show the layout.
fn act_layout(model: &mut Model, action: &Action) -> Vec<Effect> {
    match action {
        Action::Place(sentence) => model.place(sentence),
        Action::PaneHide(id) => model.pane_hide(id),
        Action::PaneSize(text) => model.pane_size(text),
        Action::Output(text) => model.output(text),
        Action::Quiet(text) => model.quiet(text.as_deref()),
        Action::PaneNext => {
            model.pane_next();
            Vec::new()
        }
        Action::LayoutUse(name) => model.layout_use(name),
        Action::LayoutSave(name) => model.layout_save(name),
        Action::LayoutList => vec![Effect::ListLayouts { next: false }],
        Action::LayoutNext => vec![Effect::ListLayouts { next: true }],
        Action::LayoutPlan => {
            model.layout_plan();
            Vec::new()
        }
        Action::LayoutInsert(text) => model.layout_insert(text),
        Action::LayoutDelete(line) => model.layout_delete(line),
        Action::LayoutEdit(text) => model.layout_edit(text),
        Action::LayoutHere(name) => model.layout_here(name.as_deref()),
        Action::Arrange => {
            model.start_arrange();
            Vec::new()
        }
        Action::ArrangeStep(step) => model.arrange_act(*step),
        _ => Vec::new(),
    }
}

fn act(model: &mut Model, action: &Action, press: Option<&str>) -> Vec<Effect> {
    match *action {
        Action::Quit => quit_command(model),
        Action::AlertDismiss => dismissed(model),
        Action::Leader => {
            model.waiting = vec![mu_config::Step::Leader];
            Vec::new()
        }
        Action::FocusNext => {
            move_focus(model, true);
            Vec::new()
        }
        Action::FocusPrev => {
            move_focus(model, false);
            Vec::new()
        }
        Action::EditorNext => {
            editor_next(model);
            Vec::new()
        }
        Action::Submit | Action::SubmitLines => {
            let effects = submit(model, *action == Action::SubmitLines, press);
            if let Some(state) = model.panes.get_mut(model.focused_pane()) {
                state.to_bottom();
            }
            effects
        }
        Action::Newline => {
            model.pose().textarea().insert_newline();
            Vec::new()
        }
        Action::JoinLines => join_lines(model).into_iter().collect(),
        Action::DeleteToLineStart => {
            let textarea = model.pose().textarea();
            // At the start of a line, the delete of the library takes the line break before it.
            if textarea.cursor().1 > 0 {
                textarea.delete_line_by_head();
            }
            Vec::new()
        }
        Action::Undo
        | Action::Redo
        | Action::Complete
        | Action::CompleteNext
        | Action::CompleteMenu => act_completion(model, action),
        Action::Ignore => Vec::new(),
        Action::ScrollPage(pages) => in_pane(model, |state| state.scroll_pages(pages)),
        Action::ScrollRows(rows) => in_pane(model, |state| state.scroll_rows(rows)),
        Action::FocusIndex(place) => {
            let index = usize::from(place)
                .checked_sub(1)
                .and_then(|place| model.shown().nth(place))
                .map(|(index, _)| index);
            if let Some(index) = index {
                model.set_focus(index);
            }
            Vec::new()
        }
        Action::ScrollTop => in_pane(model, PaneState::to_top),
        Action::ScrollBottom => in_pane(model, PaneState::to_bottom),
        Action::Connect(_) | Action::Disconnect(_) | Action::RefreshPlayerNames(_) => {
            world_call(model, action)
        }
        Action::Focus(ref world) => {
            if model.first_list {
                model.hint(
                    Level::Warning,
                    "the worlds are not listed yet, so the focus does not move",
                );
                return Vec::new();
            }
            match world_arg(model, Some(world.clone()), "/focus") {
                Ok(world) => {
                    if let Some(index) = model.find(&world) {
                        model.set_focus(index);
                    }
                }
                Err(reason) => model.hint(Level::Warning, &reason),
            }
            Vec::new()
        }
        Action::HistoryPrev => {
            history_prev(model);
            Vec::new()
        }
        Action::HistoryNext => {
            history_next(model);
            Vec::new()
        }
        Action::HistorySearch => {
            open_history_search(model);
            Vec::new()
        }
        // Each other action acts on the view, or changes or shows the layout.
        _ => act_other(model, action),
    }
}

/// Up: the previous entry of the history of the world in focus. The first Up saves the text of
/// the editor as the draft of a new walk. With no older entry, nothing changes.
fn history_prev(model: &mut Model) {
    let textarea = model.pose().textarea();
    if textarea.cursor().0 > 0 {
        textarea.move_cursor(CursorMove::Up);
        return;
    }
    let Some(index) = model.focus else {
        return;
    };
    let draft = model.input();
    let Some(text) = model.worlds[index]
        .history
        .older(|| draft)
        .map(str::to_owned)
    else {
        return;
    };
    model.pose().set_text_at_start(&text);
}

/// Down: the next entry of the history of the world in focus, or after the newest entry the
/// draft, which ends the walk. With no walk, nothing changes.
fn history_next(model: &mut Model) {
    let textarea = model.pose().textarea();
    if textarea.cursor().0 + 1 < textarea.lines().len() {
        textarea.move_cursor(CursorMove::Down);
        return;
    }
    let Some(index) = model.focus else {
        return;
    };
    let Some(text) = model.worlds[index].history.newer() else {
        return;
    };
    model.pose().set_text(&text);
}

/// Adds `text` to the history of the world in focus. An open walk ends first, and its draft goes
/// into the history before `text`.
fn record(model: &mut Model, text: &str) {
    let Some(index) = model.focus else {
        return;
    };
    let history = &mut model.worlds[index].history;
    if let Some(draft) = history.end_walk() {
        history.push(&draft);
    }
    history.push(text);
}

/// Runs `change` on the state of the pane in focus.
fn in_pane(model: &mut Model, change: impl FnOnce(&mut PaneState)) -> Vec<Effect> {
    if let Some(state) = model.panes.get_mut(model.focused_pane()) {
        change(state);
    }
    Vec::new()
}

/// The effect of the call of `action` on its world, which is the world in focus when it names
/// none. With no such world, a hint and no effect. Another action gives no effect.
fn world_call(model: &mut Model, action: &Action) -> Vec<Effect> {
    let (name, world, effect): (_, _, fn(String) -> Effect) = match action {
        Action::Connect(world) => ("connect", world, |world| Effect::Connect { world }),
        Action::Disconnect(world) => ("disconnect", world, |world| Effect::Disconnect { world }),
        Action::RefreshPlayerNames(world) => ("refresh-player-names", world, |world| {
            Effect::RefreshPlayerNames { world }
        }),
        _ => return Vec::new(),
    };
    match world_arg(model, world.clone(), name) {
        Ok(world) => vec![effect(world)],
        Err(reason) => {
            model.hint(Level::Warning, &reason);
            Vec::new()
        }
    }
}

/// Opens the entry view in `layout`, the entry of `help` or `commands`. If the view is open in
/// that layout, closes it. If it is open in the other layout, switches to `layout` and keeps the
/// filter. In the argument step, help switches to the help and palette closes the view. Arrange
/// mode keeps its keys, so this does nothing while it is on.
fn open_view(model: &mut Model, layout: Layout) {
    if model.arrange.is_some() {
        return;
    }
    match model.modal.as_mut() {
        Some(open) if open.view().is_some_and(EntryView::in_step) && layout == Layout::Palette => {
            model.modal = None;
        }
        Some(open)
            if open
                .view()
                .is_some_and(|view| !view.in_step() && view.layout() == layout) =>
        {
            model.modal = None;
        }
        Some(open) if open.view().is_some() => {
            if let Some(view) = open.view_mut() {
                view.set_layout(layout);
            }
            open.scroll_to_top();
        }
        _ => {
            let view = EntryView::new(
                layout,
                &model.keymap,
                &model.modal_keymap,
                &model.arrange_keymap,
            );
            model.modal = Some(Modal::new(view));
        }
    }
    fit_modal(model);
}

/// The world in focus, or a notice that no world has the focus.
fn world_to_send_to(model: &mut Model) -> Option<String> {
    let world = model.focused().map(str::to_owned);
    if world.is_none() {
        model.hint(Level::Warning, &no_world("the line goes nowhere"));
    }
    world
}

/// Adds `texts` to the sends of `world`, in order. If no send of the world waits, the first
/// one goes to the server now. If one waits, each of `texts` goes after the reply of the send
/// before it.
fn enqueue(
    model: &mut Model,
    world: String,
    texts: impl IntoIterator<Item = String>,
) -> Option<Effect> {
    let queue = model.sends.entry(world.clone()).or_default();
    let idle = queue.is_empty();
    queue.extend(texts);
    let text = queue.front().filter(|_| idle)?.clone();
    Some(Effect::Send { world, text })
}

/// Runs the text of the pose editor as a command, or sends it to the world in focus: as one
/// line, or for `lines` as one line for each line of the text. A text of one line that starts
/// with `//` goes without its first `/`. Each line goes to the world that has the focus now,
/// also if the focus moves before the last line goes. After a catch-up that dropped text, the
/// first send of the editor that had the focus does not go, and a warning names `press`, the key
/// that sent it, if there is one.
fn submit(model: &mut Model, lines: bool, press: Option<&str>) -> Vec<Effect> {
    let text = model.input();
    if let Some(parse) = command::parse(&text, text.len()) {
        return run_command(model, &text, &parse);
    }
    model.quit_arm = None;
    let Some(world) = world_to_send_to(model) else {
        return Vec::new();
    };
    let editor = PaneKey::new(Owner::of(Some(&world)), model.input_id());
    // Both go, so one send answers both holds.
    let held = model.send_holds.remove(&Some(editor)) | model.send_holds.remove(&None);
    if held {
        let again = press.map_or_else(|| "send it".to_owned(), |key| format!("press {key}"));
        model.hint(
            Level::Warning,
            &format!("not sent: typed text was dropped, {again} again to send"),
        );
        return Vec::new();
    }
    record(model, &text);
    model.set_input("");
    let text = match text.strip_prefix('/') {
        Some(rest) if rest.starts_with('/') && !text.contains('\n') => rest.to_owned(),
        _ => text,
    };
    let effect = if lines {
        enqueue(model, world, text.split('\n').map(str::to_owned))
    } else {
        enqueue(model, world, [text])
    };
    effect.into_iter().collect()
}

/// Replaces each line break of the pose editor with the line break of the world in focus. The
/// edit goes through the text area, so two undos bring the lines back: one for the joined text,
/// and one for the lines. If no list held the world in focus yet, the editor stays as it is, and
/// the client asks for the list of the worlds.
fn join_lines(model: &mut Model) -> Option<Effect> {
    let Some(world) = model.focused_world() else {
        model.hint(Level::Warning, &no_world("no line break joins the lines"));
        return None;
    };
    let (listed, line_break) = (world.listed, world.line_break.clone());
    if !listed {
        let hint = match &model.list_failure {
            Some(reason) => format!(
                "the client does not know the line break of the world in focus: the last list of \
                 the worlds failed ({reason}), so it asks again"
            ),
            None => "the client does not know the line break of the world in focus yet, try again"
                .to_owned(),
        };
        model.hint(Level::Warning, &hint);
        return list_worlds(model);
    }
    let Some(line_break) = line_break else {
        model.hint(
            Level::Warning,
            "the world in focus sets no line break, so the lines stay as they are",
        );
        return None;
    };
    let text = model.input();
    if !text.contains('\n') {
        return None;
    }
    let textarea = model.pose().textarea();
    textarea.select_all();
    textarea.insert_str(text.replace('\n', &line_break));
    None
}

/// True if the latest store hash is not the store hash of the applied configuration.
fn config_stale(model: &Model) -> bool {
    model.latest_hash.is_some()
        && model.latest_hash.as_ref() != model.config.as_ref().map(|config| &config.store_hash)
}

/// The effects of a failed fetch of the configuration. A failure while the configuration is not
/// stale changes nothing. Otherwise: a notice at the first failure since the last apply, and a
/// fetch again after a wait by [`mu_client::backoff`] while no other wait runs.
fn config_failed(model: &mut Model, reason: &str) -> Vec<Effect> {
    if !config_stale(model) {
        return Vec::new();
    }
    if model.config_failures == 0 {
        model.notice(
            Level::Error,
            &format!("could not get the client configuration: {reason}"),
        );
    }
    let failures = model.config_failures;
    model.config_failures = failures.saturating_add(1);
    if model.config_retry == ConfigRetry::Waiting {
        return Vec::new();
    }
    model.config_retry = ConfigRetry::Waiting;
    let after = mu_client::backoff()
        .nth(failures)
        .unwrap_or(Duration::from_secs(5));
    vec![Effect::Wait {
        after,
        then: Timer::RetryConfig,
    }]
}

/// A list of the worlds, unless one is with the server already.
fn list_worlds(model: &mut Model) -> Option<Effect> {
    (model.listing == Listing::Idle).then(|| {
        model.listing = Listing::Asked;
        Effect::ListWorlds
    })
}

/// A list of the worlds after a change of the server. A list that is with the server can be
/// older than the change, so the client asks once more after its reply.
fn list_again(model: &mut Model) -> Option<Effect> {
    if model.listing == Listing::Asked {
        model.listing = Listing::AskedBeforeChange;
    }
    list_worlds(model)
}

fn move_focus(model: &mut Model, forward: bool) {
    let shown: Vec<usize> = model.shown().map(|(index, _)| index).collect();
    let Some(place) = model
        .focus
        .and_then(|focus| shown.iter().position(|&index| index == focus))
    else {
        return;
    };
    let step = if forward { 1 } else { shown.len() - 1 };
    model.set_focus(shown[(place + step) % shown.len()]);
}

/// The effects of an item of the event stream: a list of the worlds after a Reset, or after
/// the first event of a world that the model did not hold, so the model learns its line break and
/// its name commands.
fn on_client(model: &mut Model, item: ClientEvent) -> Vec<Effect> {
    match item {
        ClientEvent::Reset {
            first_seq,
            last_seq,
            ..
        } => {
            model.lost = false;
            for world in &mut model.worlds {
                world.unseen = false;
                world.style = Style::default();
                world.state = WorldStatus::Unknown;
                world.connected_ms = None;
                world.sent_ms = None;
                world.names.clear();
            }
            // The replay of the journal fills the panes of the worlds again. The panes of no
            // world keep their lines, so their notices are still there. Before the first Reset
            // no pane holds a line of a journal, and a key can come before that Reset.
            if std::mem::replace(&mut model.journal, JournalLines::Possible)
                == JournalLines::Possible
            {
                model.panes.clear_where(|key| key.owner != Owner::Client);
                for kept in &mut model.notices {
                    kept.panes.retain(|key| key.owner == Owner::Client);
                }
                model.replay_notices();
            }
            // With no event to replay, this writes the notice of an ended edit, so it comes after
            // the panes are empty.
            start_catch_up(model, first_seq, last_seq);
            // The replay of the journal sends the lines of each stream with no output again,
            // and their hints with them.
            model.no_output.clear();
            return_waiting(model, "the server started again");
            // The worlds lost their state, so the list gives it again.
            list_again(model).into_iter().collect()
        }
        ClientEvent::ListChanges { instance_id, count } => {
            // A count names a list only on its own instance: a new instance counts from 0, and
            // its configuration can differ with the same count.
            let mark = Some((instance_id, count));
            if mark == model.list_changes {
                return Vec::new();
            }
            model.list_changes = mark;
            list_again(model).into_iter().collect()
        }
        ClientEvent::Resumed { last_seq } => {
            model.lost = false;
            move_catch_up(model, |run| run.resume(last_seq));
            Vec::new()
        }
        ClientEvent::StoreHash(hash) => {
            model.latest_hash = Some(hash);
            if config_stale(model) {
                vec![Effect::FetchConfig]
            } else {
                model.config_failures = 0;
                Vec::new()
            }
        }
        ClientEvent::Lost(cause) => {
            // One loss gives one notice, until the stream resumes or starts again.
            if !model.lost {
                let cause = match cause {
                    LostCause::Ended => "the server closed the stream".to_owned(),
                    LostCause::Failed(error) => error.to_string(),
                };
                let text = format!("the client lost the server: {cause}");
                model.keep_notice(Owner::Client, Level::Error, &text);
            }
            model.lost = true;
            return_waiting(model, "the client lost the server");
            Vec::new()
        }
        ClientEvent::Event(event) => {
            model.journal = JournalLines::Possible;
            let effects = on_event(model, &event);
            move_catch_up(model, |run| run.read(event.seq));
            effects
        }
    }
}

/// Whether `event` is the echo of a line to the game, which has its own stream whatever streams
/// the server gives the event: a send, or an anti-idle line.
fn is_echo(event: &mu_proto::Event) -> bool {
    event.source.as_known() == Some(Source::SOURCE_PLAYER) || is_anti_idle(event)
}

/// Whether `event` is an anti-idle line: an input of the system.
fn is_anti_idle(event: &mu_proto::Event) -> bool {
    event.source.as_known() == Some(Source::SOURCE_SYSTEM)
        && event.kind.as_known() == Some(EventKind::EVENT_KIND_INPUT)
}

/// Takes the state, the times and the names of players from an event of `world`.
fn note(world: &mut World, event: &mu_proto::Event) {
    match event.kind.as_known() {
        Some(EventKind::EVENT_KIND_CONNECTED) => {
            world.state = WorldStatus::Connected;
            world.connected_ms = Some(event.time_ms);
        }
        Some(EventKind::EVENT_KIND_DISCONNECTED) => {
            world.state = WorldStatus::Disconnected;
            world.connected_ms = None;
        }
        _ => {}
    }
    if event.source.as_known() == Some(Source::SOURCE_PLAYER) {
        world.sent_ms = Some(event.time_ms);
    }
    let typed = event.source.as_known() != Some(Source::SOURCE_GAME);
    let typed = typed.then_some(event.text.as_str());
    world.names.take(&event.player_names, typed);
    world.names.take_listed(&event.listed_names);
}

/// One event of a world: its state, its times and its names, and its line in the pane of the world.
fn on_event(model: &mut Model, event: &mu_proto::Event) -> Vec<Effect> {
    model.lost = false;
    let count = model.worlds.len();
    let index = model.world(&event.world);
    let effects = if model.worlds.len() > count {
        list_worlds(model).into_iter().collect()
    } else {
        Vec::new()
    };
    let mut effects: Vec<Effect> = effects;
    // An anti-idle line and a line of a stream of mu are no activity.
    let internal = !event.streams.is_empty()
        && Streams::from_wire(&event.streams)
            .names()
            .iter()
            .all(StreamName::is_internal);
    let unseen = model.focus != Some(index) && !is_anti_idle(event) && !internal;
    let world = &mut model.worlds[index];
    world.unseen |= unseen;
    note(world, event);
    // The list gives the state after a connect or a disconnect, such as the wait for
    // the next attempt.
    if matches!(
        event.kind.as_known(),
        Some(EventKind::EVENT_KIND_CONNECTED | EventKind::EVENT_KIND_DISCONNECTED)
    ) && model.listing == Listing::Idle
    {
        model.listing = Listing::Asked;
        effects.push(Effect::ListWorlds);
    }
    let id = model.worlds[index].id.clone();
    let echo = is_echo(event);
    let streams = if echo {
        Streams::sent()
    } else {
        Streams::from_wire(&event.streams)
    };
    let (keys, missing) = model.route(Some(&id), streams.names());
    let system = model.part(Kind::System.part());
    let world = &mut model.worlds[index];
    let prompt = event.kind.as_known() == Some(EventKind::EVENT_KIND_PROMPT);
    let rows: Vec<(String, Vec<(usize, Style)>)> = match event.source.as_known() {
        Some(Source::SOURCE_PLAYER) => {
            let spans = match model.echo {
                Echo::Show => Vec::new(),
                Echo::Dim => vec![(0, Style::default().add_modifier(Modifier::DIM))],
                Echo::Hide => return effects,
            };
            echo_rows(&event.text, world.line_break.as_deref())
                .into_iter()
                .map(|row| (row, spans.clone()))
                .collect()
        }
        // The setting `model.echo` is about the lines of the user, so `Echo::Hide` does not hide
        // this one.
        Some(Source::SOURCE_SYSTEM) if echo => echo_rows(&event.text, world.line_break.as_deref())
            .into_iter()
            .map(|row| (row, vec![(0, system)]))
            .collect(),
        Some(Source::SOURCE_SYSTEM | Source::SOURCE_CREDENTIAL) => {
            vec![model.line_of(Kind::System, &event.text)]
        }
        _ if prompt => {
            // A prompt is the unfinished line of each pane of its world that shows one of its
            // streams. A pane of all worlds is shared, so it shows no prompt.
            let mut style = world.style;
            let converted = convert(&event.text, &mut style);
            for key in keys.iter().filter(|key| key.owner != Owner::All) {
                model
                    .panes
                    .at(key, &model.caps)
                    .set_unfinished(Some(converted.clone()));
            }
            Vec::new()
        }
        _ => {
            let converted = convert(&event.text, &mut world.style);
            vec![(converted.text, converted.spans)]
        }
    };
    let owner = Owner::World(id.clone());
    for key in &keys {
        for (text, spans) in &rows {
            model.push_to(key, &owner, text, spans);
        }
    }
    // A line that any output shows gives no hint, and a quiet stream of the layout of its world
    // gives none too. A stream of mu gives no hint. None of these takes a place in the memory of
    // the pairs, so none pushes another pair out.
    for stream in missing.into_iter().filter(|stream| !stream.is_internal()) {
        // Not a kept notice, so a game that makes many stream names cannot grow the kept
        // notices.
        if model.first_no_output(stream.as_str(), &id) {
            model.show_notice(
                &owner,
                Level::Warning,
                &format!(
                    "no output of the layout of {id} shows the stream {stream}, so its lines do not show"
                ),
            );
        }
    }
    effects
}

/// The reply of the server to the first send of a world. After `Sent`, the next send of the
/// world goes. After `Refused`, no send of the world goes: the refused text and each send
/// after it go back to the editor, before the text that the player typed since.
fn on_reply(model: &mut Model, reply: Reply) -> Vec<Effect> {
    let (world, text, reason) = match reply {
        Reply::Sent { world, text } => return next_send(model, world, &text).into_iter().collect(),
        Reply::Refused {
            world,
            text,
            reason,
        } => (world, text, reason),
    };
    let waits = model
        .sends
        .get(&world)
        .is_some_and(|queue| queue.front() == Some(&text));
    let lines: Vec<String> = if waits {
        model.sends.remove(&world).into_iter().flatten().collect()
    } else {
        vec![text]
    };
    let kept = put_back(model, &world, lines);
    let notice = format!("{reason}{}", in_history(kept));
    // The notice is about a line of `world`, so it goes to the notices of that world.
    model.keep_notice(Owner::World(world), Level::Warning, &notice);
    Vec::new()
}

/// Gives `texts` back to `world`. The first goes alone into the editor of that world, with the
/// cursor at its start. The others, and then the text that the editor held, go into the history
/// of that world, so each Up gives the next one. During a walk, the held text is the draft of
/// the walk. A world out of focus gets its unseen mark. The history keeps the held text and at
/// most [`HISTORY_LIMIT`] less one of the others, the first ones, so no push of this call drops
/// the held text. An open history search of that world lists the new history. Returns the count of
/// entries that the history kept.
fn put_back(model: &mut Model, world: &str, texts: Vec<String>) -> usize {
    let Some(index) = model.find(world) else {
        return 0;
    };
    let mut texts = texts.into_iter();
    let Some(first) = texts.next() else {
        return 0;
    };
    let held = match model.worlds[index].history.end_walk() {
        Some(draft) => draft,
        None => model.pose_of(world).text(),
    };
    model.pose_of(world).set_text_at_start(&first);
    let rest: Vec<String> = texts.take(HISTORY_LIMIT - 1).collect();
    let entry = &mut model.worlds[index];
    let mut kept = usize::from(entry.history.push(&held));
    for text in rest.iter().rev() {
        kept += usize::from(entry.history.push(text));
    }
    if model.focus != Some(index) {
        entry.unseen = true;
    } else if let Some(search) = model.modal.as_mut().and_then(Modal::search_mut) {
        search.set_history(&entry.history);
    }
    kept
}

/// Gives the sends that wait behind the send with the server back to their worlds, in the
/// order of the worlds, with a hint that names `why`, the count of each world, and the count of
/// the entries that the histories kept. The send with
/// the server stays, so its reply still moves on or puts back only that send.
fn return_waiting(model: &mut Model, why: &str) {
    let mut returned = Vec::new();
    for world in &model.worlds {
        if let Some(queue) = model.sends.get_mut(&world.id) {
            let texts: Vec<String> = queue.drain(1..).collect();
            if !texts.is_empty() {
                returned.push((world.id.clone(), texts));
            }
        }
    }
    if returned.is_empty() {
        return;
    }
    let total = returned.iter().map(|(_, texts)| texts.len()).sum();
    let counts: Vec<String> = returned
        .iter()
        .map(|(world, texts)| format!("{} of {world}", line_count(texts.len())))
        .collect();
    let kept: usize = returned
        .into_iter()
        .map(|(world, texts)| put_back(model, &world, texts))
        .sum();
    model.hint(
        Level::Error,
        &format!(
            "{why}, so {} that waited went back to the editor: {}{}",
            line_count(total),
            counts.join(", "),
            in_history(kept)
        ),
    );
}

/// The next send of `world`, after the server took `text`. Only the reply of the first send
/// of the world moves its sends on.
fn next_send(model: &mut Model, world: String, text: &str) -> Option<Effect> {
    let queue = model.sends.get_mut(&world)?;
    if queue.front().map(String::as_str) != Some(text) {
        return None;
    }
    queue.pop_front();
    let Some(next) = queue.front().cloned() else {
        model.sends.remove(&world);
        return None;
    };
    Some(Effect::Send { world, text: next })
}

/// `key` as the pose editor reads it. A key that the editor does not know becomes
/// `Key::Null`, which it ignores.
fn input_key(key: KeyEvent) -> Input {
    let key_code = match key.code {
        KeyCode::Char(c) => Key::Char(c),
        KeyCode::Function(n) => Key::F(n),
        KeyCode::Backspace => Key::Backspace,
        KeyCode::Enter => Key::Enter,
        KeyCode::Left => Key::Left,
        KeyCode::Right => Key::Right,
        KeyCode::Up => Key::Up,
        KeyCode::Down => Key::Down,
        KeyCode::Tab => Key::Tab,
        KeyCode::Delete => Key::Delete,
        KeyCode::Home => Key::Home,
        KeyCode::End => Key::End,
        KeyCode::PageUp => Key::PageUp,
        KeyCode::PageDown => Key::PageDown,
        KeyCode::Escape => Key::Esc,
        _ => Key::Null,
    };
    Input {
        key: key_code,
        ctrl: key.modifiers.contains(Modifiers::CONTROL),
        alt: key.modifiers.contains(Modifiers::ALT),
        shift: key.modifiers.contains(Modifiers::SHIFT),
    }
}

/// Removes the notice that the alert bar shows. With no alert bar, nothing changes.
fn dismissed(model: &mut Model) -> Vec<Effect> {
    model.dismiss_alert();
    Vec::new()
}
