//! [`update`]: the function that changes the [`Model`] for each message. It does no I/O. Only
//! the render of [`view`](crate::view) also changes the model, as the module doc of
//! [`model`](crate::model) says.

use std::time::Duration;

use mu_config::KeyContext;
use mu_config::layout::{BlockKind, BlockName, Placed};
use mu_model::command;
use mu_model::{
    ALL_WORLDS, Change, Command, Core, Front, Level, Owner, PaneId, PaneKey, QuoteEnds,
    SearchKinds, SendMode, Sent, TabFront, TabKey, Toward, WorldId,
};
use ratatui::layout::Size;
use ratatui_textarea::{CursorMove, Input, Key, TextArea};
use termina::Event as TermEvent;
use termina::escape::csi::{Csi, DecPrivateMode, DecPrivateModeCode, Device, Mode};
use termina::event::{
    KeyCode, KeyEvent, KeyEventKind, Modifiers, MouseButton, MouseEvent, MouseEventKind,
};

use crate::completion::Anchor;
use crate::draft_list::{Choice, DraftList, Scope};
use crate::entry_view::{EntryView, Layout, Run};
use crate::geometry;
use crate::history_search::Search;
use crate::keymap::{Bound, Chord, Wheel};
use crate::modal::{Modal, ModalKind};
use crate::model::{Model, Release, Stepped, Taken, TickWait};
use crate::pane::{Caps, Image, PaneState};
use crate::probe::{self, Outcome};
use crate::registry::{EntryId, Group, candidates};
use crate::search_view::{Ask, SearchView};
use crate::text::clean_paste;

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
    /// A change of the core.
    Core(Change),
    /// The queue of the changes dropped one, so the model takes a new snapshot.
    Behind,
    /// The result of the startup probe.
    Probe(Outcome),
    /// The size of a cell of the terminal in pixels, if the terminal gives one.
    Cell(Option<Size>),
    /// A frame showed an image line that needs a request, as
    /// [`Model::wants_pictures`] says.
    Drawn,
    /// The bytes of an answer that the end of the probe cut, after the early input. The model
    /// holds them if it waits for late answers, and drops them if it does not.
    CutReply(Vec<u8>),
    /// The wait of an [`Effect::Wait`] for [`Timer::Tick`] ended, at this time of the clock in
    /// milliseconds since the Unix epoch.
    Tick(i64),
    /// The wait of an [`Effect::Wait`] for [`Timer::Ghost`] ended. If the editor did not change
    /// since the wait of this generation started, the ghost text shows the best match.
    Ghost(u64),
    /// The wait of an [`Effect::Wait`] for [`Timer::Loading`] ended, so the loop draws a
    /// frame: the box of a load that still runs, or else the layout.
    Loading,
    /// The wait of an [`Effect::Wait`] for [`Timer::Drafts`] ended, so the client saves the text of
    /// each editor that changed.
    Drafts,
    /// The first read of the clock, in milliseconds, before the first frame. No wait ended, so
    /// a wait of a tick that is pending stays pending.
    Clock(i64),
}

/// A step of arrange mode, which an arrange entry runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArrangeAct {
    /// Leave the mode and save the layout.
    Save,
    /// Drop the pick, or leave the mode and restore the layout.
    Cancel,
    /// Pick the block of this slot, or name it as the second block.
    Pick(crate::arrange::Slot),
    /// Place the pick on this side of its neighbor, or of the second block.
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
    /// Set the streams that the pick leaves out.
    Omit,
    /// List the streams that no pane shows.
    ListUnshown,
    /// Rename the pick.
    Rename,
    /// Set what the picked output shows.
    Show,
    /// Save the layout under another name.
    SaveAs,
    /// Undo the last change of the mode.
    Undo,
}

/// What an entry of the registry does, as [`Entry::action`](crate::registry::Entry::action) gives
/// it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Action {
    /// Leave the client.
    Quit,
    /// Run a command of the core.
    Shared(Command),
    /// Give the input focus to the next editor of the plan, after the last one the first.
    EditorNext,
    /// Open the draft list with the drafts of a world by its name, of all worlds, or with `None`
    /// of the current world.
    Drafts(Option<String>),
    /// Show the drafts of the next world in the draft list.
    DraftNextWorld,
    /// Let the selected draft of the draft list ask whether to delete it.
    DraftDelete,
    /// Start arrange mode.
    Arrange,
    /// A step of arrange mode.
    ArrangeStep(ArrangeAct),
    /// Close the modal.
    ModalClose,
    /// Move the selection of the modal.
    ModalScroll(crate::modal::ModalMove),
    /// Take the selected row of the modal. Run an entry or open its argument step, or open the page
    /// of an entry in the help. Take a name of the completion menu, or put a text of the history
    /// search in the editor. Pull a draft of the draft list, or delete it after the question.
    ModalRun,
    /// Remove the last character of the filter of the modal.
    ModalErase,
    /// Open or close the palette, which the entry `commands-toggle` runs.
    Palette,
    /// Send the text of the pose editor to the current world as one command, and return its
    /// pane to the bottom, unless the text ran an entry of the group Scroll.
    Submit,
    /// Send each line of the pose editor to the current world as its own command, in order,
    /// and return its pane to the bottom, unless the text ran an entry of the group Scroll.
    SubmitLines,
    /// Insert a line break in the pose editor.
    Newline,
    /// Replace each line break of the pose editor with the line break of the current world.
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
    /// Scroll a pane by this many pages: back for a negative count, forward for a
    /// positive one. Each scroll action moves the pane under a wheel step, or else the pane that
    /// has the scroll keys. A page is the height of the text area less one row, and at least one row. The text
    /// area has no row of the unfinished line.
    ScrollPage(i32),
    /// Scroll a pane by this many rows: back for a negative count, forward for a
    /// positive one.
    ScrollRows(i32),
    /// Scroll a pane to its oldest line.
    ScrollTop,
    /// Return a pane to the bottom.
    ScrollBottom,
    /// Give the scroll keys to the next output pane on the screen, after the last one the first.
    ScrollNext,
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
    /// Open the search of the history of the current world.
    HistorySearch,
    /// Open the search view, with this search text.
    Search(Option<String>),
    /// Open the search view on the IC lines, with this search text.
    Quote(Option<String>),
    /// In the search view, show the next kinds of line.
    SearchKinds,
    /// In the search view, go to the next match on this side of the selected line.
    SearchFind(Toward),
    /// In the search view, mark the selected line, or remove its mark. In the review step, drop
    /// the selected row from the quote.
    SearchMark,
    /// In the search view, start a range at the selected line, or keep the open range.
    SearchRange,
    /// In the search view, show the review step of a quote of the marked lines.
    SearchQuote,
}

/// What the loop must do after an update.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Effect {
    /// Leave the client.
    Quit,
    /// Wait `after`, then give back the message of `then`.
    Wait {
        /// The wait.
        after: Duration,
        /// What the wait is for.
        then: Timer,
    },
    /// Write `text` to the clipboard of the terminal.
    ClipboardWrite(String),
    /// Write these bytes, which are the bell, a desktop notification, or both.
    Notify(Vec<u8>),
    /// Send the PNG `png` to the terminal as `image`, with a virtual placement of its size,
    /// before the next frame.
    TransmitImage {
        /// The id and the size of the image.
        image: Image,
        /// The bytes of a PNG file.
        png: Vec<u8>,
    },
    /// Delete the image `id` from the terminal.
    DeleteImage {
        /// The id of the image.
        id: u32,
    },
}

/// What an [`Effect::Wait`] is for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Timer {
    /// The next second of the clock. The wait gives back a [`Msg::Tick`] with the time of the
    /// clock at its end.
    Tick,
    /// The pause before the ghost text of completion. The wait gives back a [`Msg::Ghost`] with
    /// the same generation.
    Ghost(u64),
    /// The next frame of the box of a load. The wait gives back a [`Msg::Loading`].
    Loading,
    /// The pause before a save of the drafts. The wait gives back a [`Msg::Drafts`].
    Drafts,
}

/// The wait between two ticks of the clock.
pub const TICK: Duration = Duration::from_secs(1);

/// The longest wait before the box of a load shows, and the wait between two of its frames.
pub const LOADING_FRAME: Duration = Duration::from_millis(100);

/// [`update`] at the clock time `now_ms`, in milliseconds.
pub fn update_at(model: &mut Model, now_ms: i64, msg: Msg) -> Vec<Effect> {
    model.now_ms = now_ms;
    update(model, msg)
}

/// Changes `model` for `msg` and returns the effects for the loop to perform, in order. If
/// the screen changes with the clock and no tick of the clock waits, an effect is the wait of the
/// next tick. Each message also takes the answers for pictures that wait in the core, because the
/// change that names them can be lost. For the same reason it takes the notifications and the
/// answers for drafts. If an
/// editor of a world needs a save, its draft came and no pause runs, an effect is the pause before
/// the save. If the journal loads and no frame of its box waits, an effect is that wait. If another
/// client runs the surface of this client now, the last effect ends this client.
pub fn update(model: &mut Model, msg: Msg) -> Vec<Effect> {
    let mut effects = step(model, msg);
    model.follow_unshown();
    follow_search(model);
    model.end_search();
    effects.extend(model.take_pictures());
    effects.extend(model.take_notifications());
    effects.extend(model.follow_drafts());
    if model.tick == TickWait::Idle && model.needs_tick() {
        model.tick = TickWait::Waiting;
        effects.push(Effect::Wait {
            after: TICK,
            then: Timer::Tick,
        });
    }
    if model.loading == TickWait::Idle && model.seen.load.is_some() {
        model.loading = TickWait::Waiting;
        effects.push(Effect::Wait {
            after: LOADING_FRAME,
            then: Timer::Loading,
        });
    }
    if model.seen.lost_surface.is_some() {
        effects.push(Effect::Quit);
    }
    effects
}

/// Tells `core` about the focus of the window and about each use of the client in `event`.
/// [`on_key`] tells it about a key, because an answer of the terminal can come as keys.
fn note_use(core: &Core, event: &TermEvent) {
    match event {
        TermEvent::FocusOut => core.window_focus(false),
        TermEvent::FocusIn => {
            core.window_focus(true);
            core.used();
        }
        TermEvent::Mouse(_) | TermEvent::Paste(_) => core.used(),
        _ => {}
    }
}

fn step(model: &mut Model, msg: Msg) -> Vec<Effect> {
    if let Msg::Terminal(event) = &msg {
        note_use(model.core(), event);
    }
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
        Msg::Drafts => {
            model.saving = TickWait::Idle;
            model.save_drafts();
            Vec::new()
        }
        Msg::Core(change) => {
            model.take_change(change);
            Vec::new()
        }
        Msg::Behind => {
            model.catch_up();
            Vec::new()
        }
        Msg::Terminal(TermEvent::Key(key)) => on_key(model, key),
        Msg::Terminal(TermEvent::Mouse(mouse)) => on_mouse(model, mouse),
        Msg::Terminal(TermEvent::Paste(text)) => on_paste(model, &text),
        Msg::Terminal(TermEvent::Csi(Csi::Device(Device::DeviceAttributes(())))) => {
            let held = model.late.end();
            on_input_keys(model, held)
        }
        Msg::Terminal(TermEvent::Csi(Csi::Mode(Mode::ReportDecPrivateMode {
            mode: DecPrivateMode::Code(DecPrivateModeCode::GraphemeClustering),
            setting,
        }))) => {
            model.late.grapheme_mode(probe::is_set(setting));
            Vec::new()
        }
        Msg::Terminal(_) => Vec::new(),
        Msg::Run { entry, arg } => run_entry(model, entry, arg),
        Msg::Ghost(generation) => on_ghost(model, generation),
        Msg::Probe(outcome) => {
            on_probe(model, &outcome);
            Vec::new()
        }
        Msg::CutReply(bytes) => {
            model.late.hold(bytes);
            Vec::new()
        }
        Msg::Cell(cell) => {
            model.album.set_cell(cell);
            Vec::new()
        }
        Msg::Drawn => {
            model.ask_pictures();
            Vec::new()
        }
    }
}

/// The notice when the probe gives no character widths.
const WIDTH_NOTICE: &str =
    "the terminal gave no character widths, so wide characters can be out of line";

fn on_probe(model: &mut Model, outcome: &Outcome) {
    model.set_caps(Caps::from(outcome));
    model.desktop = outcome.desktop;
    if !outcome.complete {
        model.late.wait();
    }
    if !outcome.measured {
        model.say(Level::Warning, WIDTH_NOTICE, true);
    }
}

/// Handles `keys`, which the player pressed in this order.
fn on_input_keys(model: &mut Model, keys: Vec<KeyEvent>) -> Vec<Effect> {
    if !keys.is_empty() {
        model.core().used();
    }
    keys.into_iter()
        .flat_map(|key| on_input_key(model, key))
        .collect()
}

/// Handles a press of `key`, unless it is a part of a late answer of the terminal. The events of
/// an answer that the key ends act as terminal events.
fn on_key(model: &mut Model, key: KeyEvent) -> Vec<Effect> {
    if key.kind == KeyEventKind::Release {
        return Vec::new();
    }
    match model.late.take(key) {
        Taken::Part => Vec::new(),
        Taken::Keys(keys) => on_input_keys(model, keys),
        Taken::Graphics(text) => {
            if let Some((id, message)) = probe::graphics_answer(&text)
                && message != probe::GRAPHICS_OK
            {
                model.refuse_picture(id, message);
            }
            Vec::new()
        }
        Taken::Events(events) => events
            .into_iter()
            .flat_map(|event| update(model, Msg::Terminal(event)))
            .collect(),
    }
}

/// A paste replaces a selection of the pose editor, and one undo removes its text. The completion
/// menu closes, and the paste goes to the editor. With another modal open, the first line of the
/// paste goes to its filter or its search text. On a screen under the minimum, while the journal
/// loads, or while a quit waits for its answer, a paste does nothing but [`drop_text`].
fn on_paste(model: &mut Model, text: &str) -> Vec<Effect> {
    if !text.is_empty() {
        drop_text(model);
    }
    if model.asks_to_leave || model.too_small() || model.seen.load.is_some() {
        return Vec::new();
    }
    model.keys.end_sequence();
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
        follow_search(model);
        fit_modal(model);
        return Vec::new();
    }
    if model.arranges() {
        // A paste goes to the text line of the mode, and never to an editor behind it.
        if let Some(line) = model
            .edits
            .arrange_mut()
            .and_then(crate::arrange::Arrange::line_mut)
        {
            let first = clean.split('\n').next().unwrap_or_default();
            line.editor.textarea().insert_str(first);
        }
        return Vec::new();
    }
    model.pose().textarea().insert_str(clean);
    edited(model)
}

/// The entries of the panes that keep the ghost text and the undo steps of completion
/// themselves, so a key or a wheel step runs them with no snapshot of the editor.
const UNTRACKED: [&str; 3] = ["completion-next", "editor-undo", "editor-redo"];

/// Handles `key` as [`dispatch_key`] does, with the name of the key in `Keys` while it
/// runs.
fn on_input_key(model: &mut Model, key: KeyEvent) -> Vec<Effect> {
    let name = Chord::of_key(&key).name().map(|name| name.to_string());
    model.keys.begin(name);
    let effects = dispatch_key(model, key);
    model.keys.end();
    effects
}

/// While a quit waits for its answer, [`answer_question`] takes the key. On a screen under the
/// minimum, only a single key bound to `client-quit` acts. An unbound printable key there counts as
/// dropped text of a load that runs. While the journal loads, [`on_load_key`] takes the key. Else
/// arrange mode with no modal takes a key first. Else the keymap of an open modal applies, as [`modal_entry`]
/// says, or the keymap of the panes with no modal. With no modal, the pose editor takes a key that
/// the keymap does not bind. With a modal, a printable character with no modifier or with only
/// Shift goes to the filter, and any other key does nothing. A key bound to `none` runs nothing
/// and reaches no editor in each place.
fn dispatch_key(model: &mut Model, key: KeyEvent) -> Vec<Effect> {
    if model.asks_to_leave {
        return answer_question(model, &key);
    }
    if model.too_small() {
        return match model.keymap().get(&key) {
            Some(bound) if bound.entry == EntryId::of("client-quit") => {
                run_key_entry(model, &bound, Some(key))
            }
            bound => {
                let is_bound = bound.is_some() || model.keymap().silences(&key);
                drop_typed(model, &key, is_bound);
                Vec::new()
            }
        };
    }
    if model.seen.load.is_some() {
        return on_load_key(model, key);
    }
    if model.arranges() && model.modal.is_none() {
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
        match model.keys.step(&key) {
            // A next key waits for more keys. Any other key ends the wait and does nothing else.
            Stepped::Waits | Stepped::Ended => return Vec::new(),
            Stepped::Runs(bound) => return run_key_entry(model, &bound, None),
            Stepped::Single => {}
        }
    }
    let (bound, silent) = if model.modal.is_some() {
        let silent = model.keys.keymap(KeyContext::Modal).silences(&key);
        (modal_entry(model, &key), silent)
    } else {
        (model.keymap().get(&key), model.keymap().silences(&key))
    };
    if let Some(bound) = bound {
        return run_key_entry(model, &bound, Some(key));
    }
    keep_draft(model);
    if silent {
        return Vec::new();
    }
    match model.modal.as_mut() {
        None => {
            let before = snapshot(model);
            model.pose().textarea().input(input_key(key));
            return edited_since(model, &before);
        }
        Some(open) => {
            if let Some(c) = printable(&key) {
                open.type_text(c.encode_utf8(&mut [0; 4]));
                follow_search(model);
                fit_modal(model);
            }
        }
    }
    Vec::new()
}

/// A key while the journal loads. Only a key or a key sequence of `client-quit` acts, through the
/// keymap of the panes. Each key that is no step of a sequence ends a sequence that waits, also a
/// single key of `client-quit`, and does nothing else. A printable key that runs no entry and is no
/// step of a sequence counts as dropped text, see [`drop_text`]. A key that ends a waiting sequence
/// does not count.
fn on_load_key(model: &mut Model, key: KeyEvent) -> Vec<Effect> {
    let (bound, single) = match model.keys.step(&key) {
        Stepped::Waits => return Vec::new(),
        Stepped::Runs(bound) => (Some(bound), None),
        Stepped::Ended => (None, None),
        Stepped::Single => {
            let bound = model.keymap().get(&key);
            let is_bound = bound.is_some() || model.keymap().silences(&key);
            drop_typed(model, &key, is_bound);
            (bound, Some(key))
        }
    };
    match bound {
        Some(bound)
            if [EntryId::of("client-quit"), EntryId::of("leader-start")].contains(&bound.entry) =>
        {
            run_key_entry(model, &bound, single)
        }
        _ => Vec::new(),
    }
}

/// A key while a quit waits for its answer. Only a key that the confirm context binds acts, with no
/// fallback to the same key with no modifier: `modal-run` ends the client, and `modal-close` ends
/// the question. An unbound printable key counts as dropped text of a load that runs.
fn answer_question(model: &mut Model, key: &KeyEvent) -> Vec<Effect> {
    let keymap = model.keys.keymap(KeyContext::Confirm);
    let is_silent = keymap.silences_exact(key);
    match keymap.get_exact(key).map(|bound| bound.entry.entry().name) {
        Some("modal-run") => return vec![Effect::Quit],
        Some("modal-close") => model.asks_to_leave = false,
        _ => drop_typed(model, key, is_silent),
    }
    Vec::new()
}

/// Remembers that the load that runs dropped a paste or typed text. With no load, it does nothing.
fn drop_text(model: &mut Model) {
    model.dropped |= model.seen.load.is_some();
}

/// Counts `key` as dropped text, see [`drop_text`], if it types a character and is not bound.
fn drop_typed(model: &mut Model, key: &KeyEvent, is_bound: bool) {
    if !is_bound && printable(key).is_some() {
        drop_text(model);
    }
}

/// The modal in which the entry `name` acts, or none for an entry of more than one modal.
fn modal_of(name: &str) -> Option<ModalKind> {
    match name {
        "search-kind-next"
        | "search-older"
        | "search-newer"
        | "search-mark"
        | "search-range"
        | "search-quote-preview" => Some(ModalKind::Search),
        "draft-next-world" | "draft-delete" => Some(ModalKind::Drafts),
        _ => None,
    }
}

/// The entry that `key` runs in the modal context. A key that the panes bind to `history-search`
/// moves the selection of an open history search up, and a key that the panes bind to `search-open`
/// does nothing in an open search view. Neither is true of a printable character, nor of a key
/// that the modal context binds exactly. An entry that acts only in another modal does nothing, so
/// its key does not count as bound here. A key that the modal context binds to
/// `none` runs nothing.
fn modal_entry(model: &Model, key: &KeyEvent) -> Option<Bound> {
    let keys = model.keys.keymap(KeyContext::Modal);
    if keys.silences(key) {
        return None;
    }
    let bound = keys.get_exact(key);
    let opens = |entry: &str| {
        let runs = model.keymap().get_exact(key);
        printable(key).is_none() && runs.is_some_and(|bound| bound.entry == EntryId::of(entry))
    };
    let open = model.modal.as_ref()?;
    let idle = bound.as_ref().is_none_or(|bound| {
        modal_of(bound.entry.entry().name).is_some_and(|kind| kind != open.kind())
    });
    if open.search().is_some() && idle && opens("history-search") {
        return Some(EntryId::of("modal-up").into());
    }
    if open.search_view().is_some() && idle && opens("search-open") {
        return None;
    }
    keys.get(key)
}

/// Runs the entry of `bound` with its argument. The single key `key` runs it, or the last key of
/// a sequence with `None`. In the panes, each entry outside `UNTRACKED` runs between a snapshot of
/// the editor and the check of the edit. If `completion-accept` completes nothing, a single key
/// goes to the editor, and the key of a sequence does not.
fn run_key_entry(model: &mut Model, bound: &Bound, key: Option<KeyEvent>) -> Vec<Effect> {
    let (entry, arg) = (bound.entry, bound.arg_text());
    let name = entry.entry().name;
    if model.modal.is_some() || UNTRACKED.contains(&name) {
        return run_entry(model, entry, arg);
    }
    if name == "completion-accept" {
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
    let mut effects = run_entry(model, entry, arg);
    effects.extend(edited_since(model, &before));
    effects
}

/// The character of `key`, if it is printable with no modifier or with only Shift.
pub(crate) fn printable(key: &KeyEvent) -> Option<char> {
    match key.code {
        KeyCode::Char(c) if !c.is_control() && (key.modifiers - Modifiers::SHIFT).is_empty() => {
            Some(c)
        }
        _ => None,
    }
}

/// A key while the completion menu is open. The completion keymap runs its entry. A printable
/// character goes to the editor, and the menu ranks again. Any other key closes the menu. A key
/// that the panes bind to `editor-send` or `editor-send-lines` does no more. Each other key then
/// goes to the keymap of the panes. So a key that closes the menu never sends the command that is
/// half typed.
fn on_menu_key(model: &mut Model, key: KeyEvent) -> Vec<Effect> {
    let keys = model.keys.keymap(KeyContext::Completion);
    if let Some(bound) = keys.get_exact(&key) {
        let arg = bound.arg_text();
        return run_entry(model, bound.entry, arg);
    }
    if keys.silences_exact(&key) {
        return Vec::new();
    }
    if printable(&key).is_some() {
        model.pose().textarea().input(input_key(key));
        return menu_edited(model);
    }
    model.modal = None;
    let sends = model.keymap().get(&key).is_some_and(|bound| {
        ["editor-send", "editor-send-lines"].contains(&bound.entry.entry().name)
    });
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
    if model.arranges() || model.modal.is_some() {
        return;
    }
    let anchor = crate::geometry::menu_anchor(model);
    let Some(menu) = crate::completion::open_menu(model, anchor).map(Modal::completion) else {
        return;
    };
    if !menu.has_room(model.screen_rect()) {
        return;
    }
    model.editors.completion_mut().forget();
    model.modal = Some(menu);
    fit_modal(model);
}

/// Opens the modal `opened` next to the editor with the input focus, with its selected row in view.
/// With no room for it, nothing changes. Gives whether it opened.
fn open_at_editor(model: &mut Model, opened: Modal) -> bool {
    if !opened.has_room(model.screen_rect()) {
        return false;
    }
    model.editors.completion_mut().forget();
    model.modal = Some(opened);
    fit_modal(model);
    true
}

/// Opens the history search of the current world, above or below the editor with the input
/// focus. The search text is the text of the editor if that text is one line. With no current
/// world, or no room for the frame, the search row and one row next to the editor, it does
/// nothing.
fn open_history_search(model: &mut Model) {
    if model.arranges() || model.modal.is_some() {
        return;
    }
    let Some((world, tab)) = history_of_input(model) else {
        return;
    };
    let mut filter = model.input();
    if filter.contains('\n') {
        filter.clear();
    }
    let anchor = crate::geometry::menu_anchor(model);
    let search = Search::new(&model.core().history(world, tab), &filter, anchor);
    open_at_editor(model, Modal::history(search));
}

/// Opens the draft list above or below the editor with the input focus, and loads the drafts. `world`
/// is the name of a world, or [`ALL_WORLDS`]. With none, the list shows the current world, or all
/// worlds if there is no current one. For an unknown world, the core warns. With no room for the
/// frame, the search row and one row next to the editor, a warning says so.
fn open_draft_list(model: &mut Model, world: Option<String>) {
    if model.arranges() || model.modal.is_some() {
        return;
    }
    let scope = match world {
        None => model.seen.focus.map_or(Scope::All, Scope::World),
        Some(name) if name == ALL_WORLDS => Scope::All,
        Some(name) => {
            let world = model.core().world_named(name);
            model.sync();
            let Some(world) = world else {
                return;
            };
            Scope::World(world)
        }
    };
    let target = model.input_key();
    let list = DraftList::new(target, scope, crate::geometry::menu_anchor(model));
    if open_at_editor(model, Modal::drafts(list)) {
        model.follow_draft_list();
        model.load_draft_list();
    } else {
        model.say(Level::Warning, NO_ROOM, false);
    }
}

/// The warning for a draft list with no room.
const NO_ROOM: &str = "the list of the drafts has no room on this screen";

/// Runs an action of the draft list.
fn act_drafts(model: &mut Model, action: Action) {
    match action {
        Action::Drafts(world) => open_draft_list(model, world),
        Action::DraftNextWorld => {
            if let Some(list) = model.modal.as_mut().and_then(Modal::draft_list_mut) {
                list.next_scope();
            }
        }
        Action::DraftDelete => ask_draft_delete(model),
        _ => {}
    }
}

/// Lets the selected draft of an open draft list ask whether to delete it. A draft of another client
/// asks nothing, and a warning says why.
fn ask_draft_delete(model: &mut Model) {
    if let Some(list) = model.modal.as_mut().and_then(Modal::draft_list_mut)
        && !list.ask_delete()
    {
        model.say(Level::Warning, "another client uses this draft", false);
    }
}

/// Whether the open modal takes the entry `name`. A draft list that waits for the file takes only a
/// close and a quit. Any entry but the ones of the question ends the question of a row.
fn modal_takes(model: &mut Model, name: &str) -> bool {
    let Some(list) = model.modal.as_mut().and_then(Modal::draft_list_mut) else {
        return true;
    };
    if list.waits() {
        return ["modal-close", "client-quit"].contains(&name);
    }
    if !["modal-run", "modal-close", "draft-delete"].contains(&name) {
        list.keep();
    }
    true
}

/// Ends the question of a row of an open draft list, after an input that runs no entry.
fn keep_draft(model: &mut Model) {
    if let Some(list) = model.modal.as_mut().and_then(Modal::draft_list_mut) {
        list.keep();
    }
}

/// Opens the search view of the current world with the lines of `kinds`, above or below the
/// editor with the input focus. The search text is `text`. With no current world, it warns in
/// the name of the entry `entry`. With no room for the frame, the search row and one row next to
/// the editor, it does nothing.
fn open_search(model: &mut Model, entry: &str, kinds: SearchKinds, text: Option<&str>) {
    if model.arranges() || model.modal.is_some() {
        return;
    }
    let Some(world) = model.seen.focus else {
        let warning = format!("there is no current world, so {entry} opens no search");
        model.say(Level::Warning, &warning, false);
        return;
    };
    let anchor = crate::geometry::menu_anchor(model);
    let text = text.unwrap_or_default();
    let view = SearchView::new(world, kinds, text, model.zone.clone(), anchor);
    if open_at_editor(model, Modal::journal(view)) {
        follow_search(model);
        fit_modal(model);
    }
}

/// Gives the core what an open search view asks for: its lines, its search text, a find, and
/// more lines after a move of the selection to an end of the lines. Shows the warning of the
/// view, if its last change gave one.
fn follow_search(model: &mut Model) {
    let Some(view) = model.modal.as_mut().and_then(Modal::search_view_mut) else {
        return;
    };
    let world = view.world();
    let asks = view.take_asks();
    let quote = view.take_quote();
    if let Some(warning) = view.take_warning() {
        model.say(Level::Warning, warning, false);
    }
    if let Some((lines, prefix, ends)) = quote {
        let core = model.core();
        let plan_of =
            |prefix: String, ends: QuoteEnds| core.quote_plan(world, lines.clone(), prefix, ends);
        let (prefix, ends) = match (prefix, ends) {
            (Some(prefix), Some(ends)) => (prefix, ends),
            // A value that the view does not have yet starts as the value of the world. A review
            // step that opens again keeps its prefix.
            (prefix, ends) => {
                let of_world = plan_of(String::new(), QuoteEnds::default());
                (
                    prefix.unwrap_or(of_world.prefix),
                    ends.unwrap_or(of_world.ends),
                )
            }
        };
        let plan = plan_of(prefix, ends);
        if let Some(view) = model.modal.as_mut().and_then(Modal::search_view_mut) {
            view.set_plan(plan);
        }
    }
    if asks.is_empty() {
        return;
    }
    let core = model.core();
    for ask in asks {
        match ask {
            Ask::Newest(kinds) => core.around_newest(world, kinds),
            Ask::Around(event, kinds) => core.around(world, event, kinds),
            Ask::Text(text) => core.around_text(text),
            Ask::Find(from, toward) => core.around_find(from, toward),
            Ask::More(toward) => core.around_more(toward),
        }
    }
    model.sync();
    // The lines that came can bring the selection to the oldest line, and the view then asks
    // for older lines.
    follow_search(model);
}

/// Enter in the review step of the search view: gives the core the quote of the marked lines.
/// If the core took it, the view closes. If not, the core said why, and the review step stays.
fn send_quote(model: &mut Model) {
    let Some(view) = model.modal.as_ref().and_then(Modal::search_view) else {
        return;
    };
    let Some((lines, prefix, ends)) = view.quote() else {
        return;
    };
    let took = model.core().quote(view.world(), lines, prefix, ends);
    if took {
        model.modal = None;
    }
    model.sync();
    fit_modal(model);
}

/// A change of an open search view, such as its kinds or a find.
fn act_search(model: &mut Model, change: impl FnOnce(&mut SearchView)) {
    if let Some(view) = model.modal.as_mut().and_then(Modal::search_view_mut) {
        change(view);
        follow_search(model);
        fit_modal(model);
    }
}

/// Records a change of the text or the cursor of the editor, and asks for the pause before the
/// ghost text if a match can show.
pub(crate) fn edited(model: &mut Model) -> Vec<Effect> {
    model.editors.completion_mut().edited();
    ghost_wait(model)
}

/// Asks for the pause before the ghost text if a match can show.
fn ghost_wait(model: &mut Model) -> Vec<Effect> {
    let generation = model.editors.completion().generation();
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

/// Runs undo, redo, `completion-accept`, `completion-next` or `completion-menu`. Undo and redo take
/// the steps of the last completion at once, and then wait for the pause before the ghost text.
fn act_completion(model: &mut Model, action: &Action) -> Vec<Effect> {
    match action {
        Action::Undo => {
            for _ in 0..model.editors.completion_mut().undo_steps() {
                model.pose().textarea().undo();
            }
            ghost_wait(model)
        }
        Action::Redo => {
            for _ in 0..model.editors.completion_mut().redo_steps() {
                model.pose().textarea().redo();
            }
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
    let area = model.pose().read();
    let cursor = area.cursor();
    (area.lines().join("\n"), (cursor.0, cursor.1))
}

/// [`edited`], if the text or the cursor of the editor with the input focus differs from
/// `before`. Otherwise the key still hides the ghost text and ends a cycle.
fn edited_since(model: &mut Model, before: &(String, (usize, usize))) -> Vec<Effect> {
    if snapshot(model) == *before {
        model.editors.completion_mut().forget();
        Vec::new()
    } else {
        edited(model)
    }
}

/// Brings the selected row of the open modal into view.
fn fit_modal(model: &mut Model) {
    let screen = model.screen_rect();
    if let Some(open) = model.modal.as_mut() {
        let rows = open.rows_in_view(screen);
        open.fit(rows);
    }
}

/// Each report records the cell of the mouse in `hover`. A wheel step acts as [`wheel`] says. A
/// press of the left button on a rule or on a title row starts a drag of the border or a click on a
/// name, a press on a world tab starts a click on it, and a press on an editor gives it the input
/// focus. Any other drag of the left button selects in the pane of the press, and its
/// release copies the selection. A press on no position clears the selection.
///
/// An open modal takes each report first: a step of the wheel runs its entry in the keymap of the
/// completion menu or of the modal, and any other report does nothing, so no rule lights and no
/// pane takes a press. In arrange mode, a step of the wheel runs its entry in the arrange keymap
/// and records no cell, and each other report goes to the mode. On a screen under the minimum,
/// while the journal loads, or while a quit waits for its answer, each report does nothing. Only the
/// release that ends a drag acts during a load. A wheel step runs with its name in `Keys`.
fn on_mouse(model: &mut Model, mouse: MouseEvent) -> Vec<Effect> {
    let name = match mouse.kind {
        MouseEventKind::ScrollUp => Some(Wheel::Up.name().to_owned()),
        MouseEventKind::ScrollDown => Some(Wheel::Down.name().to_owned()),
        _ => None,
    };
    model.keys.begin(name);
    let effects = mouse_event(model, mouse);
    model.keys.end();
    effects
}

/// The report `mouse`, as [`on_mouse`] describes it.
fn mouse_event(model: &mut Model, mouse: MouseEvent) -> Vec<Effect> {
    // Also a press that acts on nothing, such as one behind a modal, ends an older press on a tab.
    if mouse.kind == MouseEventKind::Down(MouseButton::Left) {
        model.edits.take_pressed_tab();
    }
    if model.seen.load.is_some() {
        if mouse.kind == MouseEventKind::Up(MouseButton::Left) {
            end_drag_in_load(model, mouse);
        }
        return Vec::new();
    }
    if model.asks_to_leave || model.too_small() {
        return Vec::new();
    }
    let step = match mouse.kind {
        MouseEventKind::ScrollUp => Some(Wheel::Up),
        MouseEventKind::ScrollDown => Some(Wheel::Down),
        _ => None,
    };
    // The terminal reports each move of the mouse, so only a press or a wheel step ends a wait.
    if step.is_some() || matches!(mouse.kind, MouseEventKind::Down(_)) {
        model.keys.end_sequence();
    }
    if let Some(open) = &model.modal {
        let keymap = if open.menu().is_some() {
            model.keys.keymap(KeyContext::Completion)
        } else {
            model.keys.keymap(KeyContext::Modal)
        };
        if let Some(bound) = step.and_then(|step| keymap.wheel(step)) {
            let arg = bound.arg_text();
            return run_entry(model, bound.entry, arg);
        }
        if step.is_some() || matches!(mouse.kind, MouseEventKind::Down(_)) {
            keep_draft(model);
        }
        return Vec::new();
    }
    if model.arranges() {
        if let Some(step) = step {
            return match model.keys.keymap(KeyContext::Arrange).wheel(step) {
                Some(bound) => model.arrange_entry(&bound),
                None => Vec::new(),
            };
        }
        model.edits.hover_at(mouse.column, mouse.row);
        model.arrange_mouse(mouse);
        return Vec::new();
    }
    model.edits.hover_at(mouse.column, mouse.row);
    match mouse.kind {
        MouseEventKind::ScrollUp => wheel(model, Wheel::Up, mouse.column, mouse.row),
        MouseEventKind::ScrollDown => wheel(model, Wheel::Down, mouse.column, mouse.row),
        MouseEventKind::Down(MouseButton::Left) => {
            press_left(model, mouse.column, mouse.row);
            Vec::new()
        }
        MouseEventKind::Drag(MouseButton::Left) => {
            drag_left(model, mouse.column, mouse.row);
            Vec::new()
        }
        MouseEventKind::Up(MouseButton::Left) => release_left(model, mouse.column, mouse.row),
        _ => Vec::new(),
    }
}

/// The release of the left button while the journal loads. A load for a changed line rule keeps the
/// drag that runs, so the release ends it. It is no click, and it drops no block.
fn end_drag_in_load(model: &mut Model, mouse: MouseEvent) {
    if model.arranges() {
        // No pane and no entry is at this cell, so the mode keeps only a border that moved.
        model.arrange_mouse(MouseEvent {
            column: u16::MAX,
            row: u16::MAX,
            ..mouse
        });
    } else if let Some(Release::Moved(refused)) = model.edits.release(&model.seen.layout.layout) {
        end_border(model, refused);
    }
}

/// Saves the border that a drag moved. A reason in `refused` shows as a warning.
fn end_border(model: &mut Model, refused: Option<String>) {
    // A drag that ends on the plan of its start changed nothing, so the core saves nothing.
    model.end_edit(true);
    if let Some(reason) = refused {
        model.say(Level::Warning, &reason, false);
    }
}

/// A press of the left button. On a rule that a border owns, or on the title row of a pane below
/// another, it starts the drag of that border. On another title row or on a world tab, it starts a
/// click. In an editor, it gives the input focus. In a pane of output, it starts a selection.
fn press_left(model: &mut Model, column: u16, row: u16) {
    model.edits.forget_press();
    let solved = crate::geometry::solved_now(model);
    let pane = solved.pane_at(column, row).cloned();
    let on_title = pane
        .as_ref()
        .is_some_and(|pane| pane.title && pane.area.y == row);
    // A press on a rule moves it. A press on a title row moves the rule of rows above it.
    let border = crate::geometry::border_at(&solved, column, row, on_title);
    if border.is_some() || on_title {
        let layout = model.layout().clone();
        model.edits.start_drag(layout, border, column, row);
        return;
    }
    let Some(pane) = pane else {
        return;
    };
    let Some(block) = crate::geometry::front(model, &pane).cloned() else {
        return;
    };
    match block.kind {
        BlockKind::Editor => {
            let now = model.input_block();
            model.editors.focus_on(&now, block.name);
        }
        BlockKind::Output => {
            let Some(id) = model.pane_of_block(&block.name) else {
                return;
            };
            model.edits.press_pane(id);
            if let Some(state) = model.panes.get_mut(id) {
                match state.position(column, row) {
                    Some(position) => state.press(position),
                    None => state.clear_selection(),
                }
            }
        }
        BlockKind::Tabs => {
            if let Some(world) = world_tab_at(model, column, row) {
                model.edits.press_tab(world);
            }
        }
        BlockKind::Statusline => {}
    }
}

/// The world whose tab is at the cell. Only the first row of the block `tabs` shows tabs.
fn world_tab_at(model: &Model, column: u16, row: u16) -> Option<WorldId> {
    let solved = geometry::solved_now(model);
    let pane = solved.pane_at(column, row)?;
    if pane.area.y != row || geometry::front(model, pane)?.kind != BlockKind::Tabs {
        return None;
    }
    geometry::world_tab_cells(model, pane)
        .into_iter()
        .find(|cell| cell.columns.contains(&column))
        .map(|cell| cell.world)
}

/// A move of the mouse with the left button down: the border follows it, or the selection of
/// the pane of the press grows.
fn drag_left(model: &mut Model, column: u16, row: u16) {
    if let Some(drag) = model.edits.drag_mut() {
        let layout = drag.move_to(column, row);
        if drag.moved() {
            model.begin_drag();
        }
        if let Some(layout) = layout {
            model.show_edit(layout);
        }
        return;
    }
    if let Some(state) = model
        .edits
        .pressed_pane()
        .and_then(|pane| model.panes.get_mut(pane))
        && let Some(position) = state.position(column, row)
    {
        state.drag(position);
    }
}

/// The release of the left button at the cell: a moved border saves the layout, a press on a title
/// with no move is a click on its name, and a selection goes to the clipboard. A press on a world
/// tab is a click if the release is on the tab of the same world, and makes that world current.
/// The command names the world by the name that it has at the release.
fn release_left(model: &mut Model, column: u16, row: u16) -> Vec<Effect> {
    if let Some(world) = model.edits.take_pressed_tab() {
        if world_tab_at(model, column, row) == Some(world)
            && let Some(world) = model.seen.world_of(world)
        {
            model.run(Command::Focus(world.name.clone()));
        }
        return Vec::new();
    }
    match model.edits.release(&model.seen.layout.layout) {
        Some(Release::Moved(refused)) => {
            end_border(model, refused);
            return Vec::new();
        }
        Some(Release::Click(column, row)) => {
            click_title(model, column, row);
            return Vec::new();
        }
        None => {}
    }
    model
        .edits
        .take_pressed_pane()
        .and_then(|pane| model.panes.get_mut(pane))
        .and_then(PaneState::release)
        .map(Effect::ClipboardWrite)
        .into_iter()
        .collect()
}

/// A click on the title row at this cell: the block or the tab of the name under it shows. A click
/// on the divider does nothing.
fn click_title(model: &mut Model, column: u16, row: u16) {
    let solved = crate::geometry::solved_now(model);
    let Some(pane) = solved
        .pane_at(column, row)
        .filter(|pane| pane.title && pane.area.y == row)
    else {
        return;
    };
    let tab = crate::geometry::tab_cells(model, pane)
        .into_iter()
        .find(|cell| cell.columns.contains(&column))
        .and_then(|cell| cell.id);
    if let Some(tab) = tab
        && let Some(block) = crate::geometry::front(model, pane)
    {
        model.run(Command::TabFront(TabFront {
            block: block.name.clone(),
            tab,
        }));
        return;
    }
    let picked = crate::geometry::title_cells(model, pane)
        .into_iter()
        .find(|cell| cell.columns.contains(&column))
        .map(|cell| cell.block.name.clone());
    if let (Some(picked), Some(first)) = (picked, pane.blocks.first()) {
        model.run(Command::PaneFront(Front {
            stack: first.name.clone(),
            shown: picked,
        }));
    }
}

/// Runs the entry of the wheel step `step` at this cell. An entry that scrolls acts on the output
/// under the cell. Over any other cell, it acts on the pane that has the scroll keys by default.
fn wheel(model: &mut Model, step: Wheel, column: u16, row: u16) -> Vec<Effect> {
    let Some(bound) = model.keymap().wheel(step) else {
        return Vec::new();
    };
    let (entry, arg) = (bound.entry, bound.arg_text());
    let solved = geometry::solved_now(model);
    let over = solved
        .pane_at(column, row)
        .filter(|pane| geometry::holds_output(pane))
        .or_else(|| geometry::default_place(model, &solved))
        .and_then(|pane| geometry::front(model, pane))
        .map(|block| block.name.clone());
    if UNTRACKED.contains(&entry.entry().name) {
        return run_entry_in(model, entry, arg, over);
    }
    let before = snapshot(model);
    let mut effects = run_entry_in(model, entry, arg, over);
    effects.extend(edited_since(model, &before));
    effects
}

/// Builds the action of `entry` with `arg` and runs it. An entry that needs an argument and has
/// none, or that takes none and has one, runs nothing and gives a hint. A quit while `Keys` holds
/// the name of an input runs [`quit_key`]. A quit with no name runs [`quit_command`].
pub(crate) fn run_entry(model: &mut Model, entry: EntryId, arg: Option<String>) -> Vec<Effect> {
    run_entry_in(model, entry, arg, None)
}

/// Runs `entry` as [`run_entry`] does. An entry that scrolls acts on the output `over`, or with
/// `None` on the pane that has the scroll keys.
fn run_entry_in(
    model: &mut Model,
    entry: EntryId,
    arg: Option<String>,
    over: Option<BlockName>,
) -> Vec<Effect> {
    let press = model.keys.take_press();
    let name = entry.entry().name;
    if !modal_takes(model, name) {
        return Vec::new();
    }
    let arg = match mu_model::arity(entry.entry().arg, arg, name) {
        Ok(arg) => arg,
        Err(reason) => {
            model.say(Level::Warning, &reason, false);
            return Vec::new();
        }
    };
    let action = entry.entry().action(arg);
    if action == Action::Quit && press.is_some() {
        quit_key(model);
        return Vec::new();
    }
    act(model, action, press.as_deref(), over)
}

/// A press of a key of `client-quit`, or a key sequence or a wheel step of it. It always asks.
fn quit_key(model: &mut Model) {
    save_before_quit(model);
    ask_to_leave(model);
}

/// A quit by `/client-quit`, by the list of commands or by another run of `client-quit` with no
/// key. It quits at once if the quit loses nothing, and else it asks.
fn quit_command(model: &mut Model) -> Vec<Effect> {
    save_before_quit(model);
    if model.losses().is_empty() {
        return vec![Effect::Quit];
    }
    ask_to_leave(model);
    Vec::new()
}

/// Starts a save of each draft that changed, and runs each failed save again. The snapshot then
/// names a draft that this client cannot save at all.
fn save_before_quit(model: &mut Model) {
    model.save_drafts();
    model.core().flush_drafts();
    model.sync();
}

/// Opens the question of a quit, in place of an open modal and of a key sequence that waits.
fn ask_to_leave(model: &mut Model) {
    model.keys.end_sequence();
    model.modal = None;
    model.asks_to_leave = true;
}

/// Gives the input focus to the next editor of the plan, after the last one the first.
fn editor_next(model: &mut Model) {
    let now = model.input_block();
    let editors: Vec<&BlockName> = model.layout().names_of(BlockKind::Editor).collect();
    let place = editors.iter().position(|block| **block == now).unwrap_or(0);
    if let Some(next) = editors.get((place + 1) % editors.len().max(1)) {
        let next = (*next).clone();
        model.editors.focus_on(&now, next);
    }
}

/// The actions of the help, the palette and an open modal.
fn act_modal(model: &mut Model, action: &Action) -> Vec<Effect> {
    match *action {
        Action::Help => open_view(model, Layout::Help),
        Action::Palette => open_view(model, Layout::Palette),
        Action::ModalClose => {
            // On the page and in the argument step, the close returns to the list. In the search
            // view, it leaves the review step, or else it drops an open range. In the draft list,
            // it ends the question of a row.
            let left = model.modal.as_mut().is_some_and(|open| {
                open.view_mut().is_some_and(EntryView::leave)
                    || open.search_view_mut().is_some_and(SearchView::leave)
                    || open.draft_list_mut().is_some_and(DraftList::leave)
            });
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
            follow_search(model);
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
            follow_search(model);
            fit_modal(model);
        }
        Action::ModalRun => return modal_run(model),
        _ => {}
    }
    Vec::new()
}

/// Enter in a modal. In the completion menu, it puts the selected match in the editor. In the
/// history search, it runs [`search_run`]. In the search view, it goes to the next older match,
/// or sends the quote of the review step. In the draft list, it pulls the selected draft, or deletes
/// the draft whose row asks. In the help, it opens the page of the selected entry.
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
    if let Some(view) = open.search_view() {
        if view.in_review() {
            send_quote(model);
        } else {
            act_search(model, |view| view.find(Toward::Older));
        }
        return Vec::new();
    }
    if let Some(list) = open.draft_list() {
        match list.choice() {
            Some(Choice::Pull(id)) => model.pull_draft(id),
            Some(Choice::Delete(id)) => model.delete_draft(id),
            None => {}
        }
        return Vec::new();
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

/// The history of the editor with the input focus: its world and the tab key of its target, or
/// none with no current world.
fn history_of_input(model: &Model) -> Option<(WorldId, Option<TabKey>)> {
    let key = model.input_key();
    match key.owner {
        Owner::World(world) => Some((world, key.tab)),
        Owner::Client | Owner::Worlds(_) => None,
    }
}

/// Enter in the history search: closes it, and puts the entry at `place` of the history of the
/// editor with the input focus in that editor, with the cursor at its end. A walk of the history
/// starts at that entry, with the text of the editor as its draft. An open walk keeps its draft.
/// With no `place`, nothing changes.
fn search_run(model: &mut Model, place: Option<usize>) -> Vec<Effect> {
    let (Some(place), Some((world, tab))) = (place, history_of_input(model)) else {
        return Vec::new();
    };
    let draft = model.input();
    let place = u32::try_from(place).unwrap_or(u32::MAX);
    let Some(text) = model.core().walk_to(world, tab, place, draft) else {
        return Vec::new();
    };
    model.modal = None;
    model.pose().set_entry(&text);
    edited(model)
}

/// The actions of the entry view and of an open modal, then the actions of arrange mode.
fn act_other(model: &mut Model, action: &Action) -> Vec<Effect> {
    match action {
        Action::Help
        | Action::Palette
        | Action::ModalClose
        | Action::ModalScroll(_)
        | Action::ModalRun
        | Action::ModalErase => act_modal(model, action),
        Action::Arrange => {
            model.start_arrange();
            Vec::new()
        }
        Action::ArrangeStep(step) => {
            model.arrange_act(*step);
            Vec::new()
        }
        _ => Vec::new(),
    }
}

fn act(
    model: &mut Model,
    action: Action,
    press: Option<&str>,
    over: Option<BlockName>,
) -> Vec<Effect> {
    match action {
        Action::Quit => quit_command(model),
        Action::Shared(command) => {
            model.run(command);
            Vec::new()
        }
        Action::Leader => {
            model.keys.lead();
            Vec::new()
        }
        Action::EditorNext => {
            editor_next(model);
            Vec::new()
        }
        Action::Submit | Action::SubmitLines => {
            let (effects, scrolled) = submit(model, action == Action::SubmitLines, press);
            if !scrolled {
                in_pane(model, model.focused_pane(), PaneState::to_bottom);
            }
            effects
        }
        Action::Newline => {
            model.pose().textarea().insert_newline();
            Vec::new()
        }
        Action::JoinLines => {
            join_lines(model);
            Vec::new()
        }
        Action::DeleteToLineStart => {
            edit_line(model.pose().textarea(), &action);
            Vec::new()
        }
        Action::Undo
        | Action::Redo
        | Action::Complete
        | Action::CompleteNext
        | Action::CompleteMenu => act_completion(model, &action),
        Action::ScrollPage(pages) => scroll(model, over, |state| state.scroll_pages(pages)),
        Action::ScrollRows(rows) => scroll(model, over, |state| state.scroll_rows(rows)),
        Action::ScrollTop => scroll(model, over, PaneState::to_top),
        Action::ScrollBottom => scroll(model, over, PaneState::to_bottom),
        Action::ScrollNext => {
            scroll_next(model);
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
        Action::Drafts(_) | Action::DraftNextWorld | Action::DraftDelete => {
            act_drafts(model, action);
            Vec::new()
        }
        Action::Search(text) => {
            open_search(model, "search-open", SearchKinds::All, text.as_deref());
            Vec::new()
        }
        Action::Quote(text) => {
            open_search(model, "search-quote-open", SearchKinds::Ic, text.as_deref());
            Vec::new()
        }
        Action::SearchKinds => {
            act_search(model, SearchView::next_kinds);
            Vec::new()
        }
        Action::SearchFind(toward) => {
            act_search(model, |view| view.find(toward));
            Vec::new()
        }
        Action::SearchMark => {
            act_search(model, SearchView::mark);
            Vec::new()
        }
        Action::SearchRange => {
            act_search(model, SearchView::range);
            Vec::new()
        }
        Action::SearchQuote => {
            act_search(model, SearchView::review);
            Vec::new()
        }
        // Each other action acts on the view or on the layout.
        _ => act_other(model, &action),
    }
}

/// Runs an editor entry that changes only the text on `textarea`: an editor of a layout, or a
/// text line of arrange mode. Each other action does nothing.
pub(crate) fn edit_line(textarea: &mut TextArea<'static>, action: &Action) {
    match action {
        // At the start of a line, the delete of the library takes the line break before it.
        Action::DeleteToLineStart if textarea.cursor().1 > 0 => {
            textarea.delete_line_by_head();
        }
        Action::Undo => {
            textarea.undo();
        }
        Action::Redo => {
            textarea.redo();
        }
        _ => {}
    }
}

/// Up: the previous entry of the history of the editor. The first Up saves the text of
/// the editor as the draft of a new walk. With no older entry, nothing changes.
fn history_prev(model: &mut Model) {
    let textarea = model.pose().textarea();
    if textarea.cursor().0 > 0 {
        textarea.move_cursor(CursorMove::Up);
        return;
    }
    let draft = model.input();
    let history = history_of_input(model);
    let older = |(world, tab): (WorldId, Option<TabKey>)| model.core().older(world, tab, draft);
    let Some(text) = history.and_then(older) else {
        return;
    };
    let editor = model.pose();
    editor.set_entry(&text);
    editor.move_to_start();
}

/// Down: the next entry of the history of the editor, or after the newest entry the
/// draft, which ends the walk. With no walk, nothing changes.
fn history_next(model: &mut Model) {
    let textarea = model.pose().textarea();
    if textarea.cursor().0 + 1 < textarea.lines().len() {
        textarea.move_cursor(CursorMove::Down);
        return;
    }
    let newer = |(world, tab): (WorldId, Option<TabKey>)| model.core().newer(world, tab);
    let Some(text) = history_of_input(model).and_then(newer) else {
        return;
    };
    model.pose().set_entry(&text);
}

/// Runs `change` on the state of `pane`.
fn in_pane(model: &mut Model, pane: Option<PaneId>, change: impl FnOnce(&mut PaneState)) {
    if let Some(state) = pane.and_then(|pane| model.panes.get_mut(pane)) {
        change(state);
    }
}

/// Runs `change` on the pane of the output `over`, or with `None` on the pane that has the scroll
/// keys. An output with no line has no pane yet, so nothing changes.
fn scroll(
    model: &mut Model,
    over: Option<BlockName>,
    change: impl FnOnce(&mut PaneState),
) -> Vec<Effect> {
    let block = over.or_else(|| geometry::scroll_front(model));
    let pane = block.and_then(|block| model.pane_of_block(&block));
    in_pane(model, pane, change);
    Vec::new()
}

/// Gives the scroll keys to the next output pane in the order of the screen, after the last one the
/// first. For the default pane it stores `None`, so that the keys then follow a change of the world.
/// With no other output pane on the screen, the stored block stays, because another layout can show it.
fn scroll_next(model: &mut Model) {
    let solved = geometry::solved_now(model);
    let places: Vec<&Placed> = geometry::output_places(&solved).collect();
    if places.len() < 2 {
        return;
    }
    let now = geometry::scroll_place(model, &solved);
    let Some(at) = places.iter().position(|place| Some(*place) == now) else {
        return;
    };
    let next = places[(at + 1) % places.len()];
    model.scroll_block = if Some(next) == geometry::default_place(model, &solved) {
        None
    } else {
        geometry::front(model, next).map(|block| block.name.clone())
    };
}

/// Opens the entry view in `layout`, the entry of `help-toggle` or `commands-toggle`. If the view
/// is open in that layout, closes it. If it is open in the other layout, switches to `layout` and
/// keeps the filter. In the argument step, help switches to the help and palette closes the view.
/// Arrange mode keeps its keys, so this does nothing while it is on.
fn open_view(model: &mut Model, layout: Layout) {
    if model.arranges() {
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
                model.keymap(),
                model.keys.keymap(KeyContext::Modal),
                model.keys.keymap(KeyContext::Arrange),
            );
            model.modal = Some(Modal::new(view));
        }
    }
    fit_modal(model);
}

/// Gives the text of the editor with the input focus to the core, which runs it as a command or
/// sends it to the current world or to the target of a bound editor: as one line, or for `lines` as
/// one line for each line of the text. The editor
/// keeps a text that the core refuses. After a load that dropped text, the first send of the editor
/// that had the focus does not go, and a warning names `press`, the key that sent it, if there is
/// one. The second value tells whether the text ran an entry of the group Scroll.
fn submit(model: &mut Model, lines: bool, press: Option<&str>) -> (Vec<Effect>, bool) {
    let text = model.input();
    let sends = command::parse(&text, text.len()).is_none();
    if sends && let Some(world) = model.seen.focus {
        let editor = PaneKey::new(Owner::of(Some(world)), model.input_block());
        if model.editors.take_hold(editor) {
            let again = press.map_or_else(|| "send it".to_owned(), |key| format!("press {key}"));
            model.say(
                Level::Warning,
                &format!("not sent: typed text was dropped, {again} again to send"),
                false,
            );
            return (Vec::new(), false);
        }
    }
    let mode = if lines {
        SendMode::EachLine
    } else {
        SendMode::Whole
    };
    let sent = model.core().send(model.seen_now(), text, mode);
    // A command can move the focus, so the editor of the text is empty before the model follows.
    if sent != Sent::Refused {
        model.pose().set_text("");
    }
    model.sync();
    let entry = match &sent {
        Sent::Entry(call) => EntryId::named(&call.name),
        Sent::Taken | Sent::Refused => None,
    };
    match (entry, sent) {
        (Some(entry), Sent::Entry(call)) => {
            let scrolled = entry.entry().group == Group::Scroll;
            (run_entry(model, entry, call.arg), scrolled)
        }
        _ => (Vec::new(), false),
    }
}

/// Replaces each line break of the pose editor with the line break of the current world. The
/// edit goes through the text area, so two undos bring the lines back: one for the joined text,
/// and one for the lines. If no list held the current world yet, the editor stays as it is, and
/// the client asks for the list of the worlds.
fn join_lines(model: &mut Model) {
    let Some(world) = model.seen.focused() else {
        model.say(
            Level::Warning,
            "there is no current world, so no line break joins the lines",
            false,
        );
        return;
    };
    if !world.listed {
        let hint = match &model.seen.list_failure {
            Some(reason) => format!(
                "the client does not know the line break of the current world: the last list of \
                 the worlds failed ({reason}), so it asks again"
            ),
            None => "the client does not know the line break of the current world yet, try again"
                .to_owned(),
        };
        model.say(Level::Warning, &hint, false);
        model.run(Command::ListWorlds);
        return;
    }
    let Some(line_break) = world.line_break.clone() else {
        model.say(
            Level::Warning,
            "the current world sets no line break, so the lines stay as they are",
            false,
        );
        return;
    };
    let text = model.input();
    if !text.contains('\n') {
        return;
    }
    let textarea = model.pose().textarea();
    textarea.select_all();
    textarea.insert_str(text.replace('\n', &line_break));
}

/// `key` as the pose editor reads it. A key that the editor does not know becomes
/// `Key::Null`, which it ignores.
pub(crate) fn input_key(key: KeyEvent) -> Input {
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
