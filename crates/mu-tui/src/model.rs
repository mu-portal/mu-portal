//! The model of the terminal client: one value that the loop owns. [`update`](crate::update)
//! changes it for each message. [`view`](crate::view) records what each pane drew, and returns
//! a scrolled pane to the bottom when the newest row shows. It also records the size of the
//! screen: the first frame under the minimum ends what that frame cannot show, and the first
//! frame that is big enough again says what ended.

use mu_config::theme::{Part, Theme};
use std::collections::{BTreeMap, HashMap, HashSet, VecDeque};
use std::sync::Arc;

use mu_config::layout::{
    BUILT_IN, Block, BlockId, BlockKind, BuiltIn, DEFAULT_LAYOUT, Layout, LayoutFile,
};
use mu_config::stream::StreamName;
use mu_config::{Choice, Label, Segment, WorldId, layout_for};
use mu_proto::World as ProtoWorld;
use ratatui::style::{Modifier, Style};

use crate::config::Echo;
use crate::editor::EditorState;
use crate::keymap::Keymap;
use crate::pane::{Caps, PaneState};
use crate::text::Kind;

mod session;
#[cfg(test)]
mod tests;

use session::Session;
pub(crate) use session::{Inserted, World};

/// The handle of an output pane. A [`PaneKey`] names the pane that it stands for.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct PaneId(usize);

/// The handle of the pane of `main` of no world, which the model makes at its start.
const CLIENT_MAIN: PaneId = PaneId(0);

/// Who a pane, an editor or a line belongs to.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Owner {
    /// One world, by its id.
    World(String),
    /// No world.
    Client,
    /// Every world: the pane of an output of all worlds.
    All,
}

impl Owner {
    /// The owner `World` of `world`, or `Client` for no world.
    #[must_use]
    pub fn of(world: Option<&str>) -> Self {
        world.map_or(Self::Client, |id| Self::World(id.to_owned()))
    }

    /// The owner of the pane of an output in the layout of `world`: `All` for an output of
    /// all worlds, and the owner of `world` for each other output. This is the one
    /// rule of the owner of an output pane.
    #[must_use]
    pub fn of_output(all_worlds: bool, world: Option<&str>) -> Self {
        if all_worlds {
            Self::All
        } else {
            Self::of(world)
        }
    }

    /// The world of the owner `World`, and none for each other owner.
    #[must_use]
    pub fn world(&self) -> Option<&str> {
        match self {
            Self::World(id) => Some(id),
            Self::Client | Self::All => None,
        }
    }
}

/// The name of an output pane or an editor: its owner and the id of its block.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PaneKey {
    /// The owner.
    pub owner: Owner,
    /// The id of the block.
    pub id: BlockId,
}

impl PaneKey {
    /// The key of the block `id` of `owner`.
    #[must_use]
    pub const fn new(owner: Owner, id: BlockId) -> Self {
        Self { owner, id }
    }

    /// The key of the output `main` of `world`, or of no world.
    #[must_use]
    pub fn main(world: Option<&str>) -> Self {
        Self::new(Owner::of(world), BlockId::of(BlockKind::Output))
    }
}

/// The level of a notice of the client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    /// A fact that the user can read or skip.
    Info,
    /// The client or the server refused what the user asked, or a result does not show.
    Warning,
    /// A call to the server failed, the server sent bad data, or the event stream ended.
    Error,
}

impl Level {
    /// The kind of the line of a notice of the level.
    pub(crate) const fn kind(self) -> Kind {
        match self {
            Self::Info => Kind::Info,
            Self::Warning => Kind::Warning,
            Self::Error => Kind::Error,
        }
    }
}

/// How long an info notice shows in the statusline, in milliseconds.
pub const STATUS_NOTICE_MS: i64 = 5_000;

/// How long a warning shows in the alert bar, in milliseconds. An error shows until a dismiss.
pub const ALERT_WARNING_MS: i64 = 10_000;

/// How long a quit that a key armed stays armed, in milliseconds. A second press of a key of
/// `quit` in this time quits.
pub const QUIT_WINDOW_MS: i64 = 2_000;

/// The form of the hint of a quit that a key armed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum HintForm {
    /// The text of the alert bar.
    Bar,
    /// The short text of the one row of a screen under the minimum.
    Row,
}

/// The text `1 line` or `<count> lines`.
pub(crate) fn line_count(count: usize) -> String {
    if count == 1 {
        "1 line".to_owned()
    } else {
        format!("{count} lines")
    }
}

/// A notice that shows in one place for a time. It knows nothing of the place.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Shown {
    /// The level of the notice.
    pub(crate) level: Level,
    /// The full text of the notice, with no leader. A draw function cuts it.
    pub(crate) text: String,
    /// The world of the notice, or `Client` for none. The notice shows while that world has
    /// the focus. A notice of no world shows with each focus.
    pub(crate) owner: Owner,
    /// The time of the clock when the notice came, in milliseconds.
    pub(crate) since: i64,
    /// How long the notice shows, in milliseconds, or none to show until a dismiss.
    pub(crate) lasts: Option<i64>,
}

impl Shown {
    /// Whether the notice shows at the clock time `now`.
    pub(crate) fn shows_at(&self, now: i64) -> bool {
        self.lasts.is_none_or(|lasts| now - self.since < lasts)
    }

    /// Whether the notice shows at `now` and goes at a later time of the clock.
    fn ends_after(&self, now: i64) -> bool {
        self.lasts.is_some() && self.shows_at(now)
    }
}

/// A notice of the client, which a reset of the panes keeps.
#[derive(Clone, Debug)]
pub(crate) struct Kept {
    /// The level of the notice.
    pub(crate) level: Level,
    /// The text of the notice, with no leader. A replay draws it with the theme of that time.
    pub(crate) text: String,
    /// The world that the notice belongs to, or `Client` for none.
    pub(crate) owner: Owner,
    /// The panes that hold the line.
    pub(crate) panes: HashSet<PaneKey>,
}

/// The output panes: the state of each pane, and the handle of each pane by its key. A handle
/// comes only from [`Panes::at`], and no pane goes away, so each handle names a state.
#[derive(Debug)]
pub(crate) struct Panes {
    /// The state of each pane, at the index of its handle.
    states: Vec<PaneState>,
    keys: HashMap<PaneKey, PaneId>,
}

impl Panes {
    /// The pane of `main` of no world alone.
    fn new() -> Self {
        Self {
            states: vec![PaneState::default()],
            keys: HashMap::from([(PaneKey::main(None), CLIENT_MAIN)]),
        }
    }

    /// The handle of the pane of `key`, or none for a pane that holds no line yet.
    pub(crate) fn id(&self, key: &PaneKey) -> Option<PaneId> {
        self.keys.get(key).copied()
    }

    /// The handle of the pane of `key`, made with `caps` if it does not exist yet.
    pub(crate) fn make(&mut self, key: &PaneKey, caps: &Arc<Caps>) -> PaneId {
        if let Some(pane) = self.keys.get(key) {
            return *pane;
        }
        let pane = PaneId(self.states.len());
        self.states.push(PaneState::with_caps(Arc::clone(caps)));
        self.keys.insert(key.clone(), pane);
        pane
    }

    /// The state of the pane of `key`, made with `caps` if it does not exist yet.
    pub(crate) fn at(&mut self, key: &PaneKey, caps: &Arc<Caps>) -> &mut PaneState {
        let pane = self.make(key, caps);
        &mut self.states[pane.0]
    }

    /// The state of the pane `id`.
    pub(crate) fn get(&self, id: PaneId) -> Option<&PaneState> {
        self.states.get(id.0)
    }

    /// The state of the pane `id`, to change.
    pub(crate) fn get_mut(&mut self, id: PaneId) -> Option<&mut PaneState> {
        self.states.get_mut(id.0)
    }

    /// The state of each pane, to change.
    pub(crate) fn states_mut(&mut self) -> impl Iterator<Item = &mut PaneState> {
        self.states.iter_mut()
    }

    /// Clears each pane whose key `wanted` takes.
    pub(crate) fn clear_where(&mut self, wanted: impl Fn(&PaneKey) -> bool) {
        for (key, pane) in &self.keys {
            if wanted(key) {
                self.states[pane.0].clear();
            }
        }
    }
}

/// Whether the wait of a tick of the clock, or of a frame of the box of a catch-up, runs, so a
/// second one does not start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum TickWait {
    /// No wait runs.
    #[default]
    Idle,
    /// A wait runs, and its [`Msg::Tick`](crate::update::Msg::Tick) or
    /// [`Msg::Loading`](crate::update::Msg::Loading) did not come yet.
    Waiting,
}

/// The fewest columns on which the client draws its layout.
pub const MIN_COLUMNS: u16 = 40;

/// The fewest rows on which the client draws its layout.
pub const MIN_ROWS: u16 = 8;

/// What set the arm of a quit, which decides what cancels it. The start and the end of a catch-up
/// cancel each kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum QuitArm {
    /// A press of a key of `quit` at the time `since_ms`, by the name `key` of the key, the key
    /// sequence or the wheel step. It runs out after [`QUIT_WINDOW_MS`]. The next key or action
    /// that is not a quit cancels it, except `leader` and a key that a sequence waits for.
    Key { since_ms: i64, key: String },
    /// A run of `quit` with no key, by `/quit` or the list of commands, while lines wait to be
    /// sent. A second quit of any kind leaves. Any other submitted text or command cancels it,
    /// and another key does not, except on a screen under the minimum or during a catch-up.
    Command,
}

/// The state of the terminal client.
#[derive(Debug)]
pub struct Model {
    /// The worlds, the focus, the sends and the list of the worlds.
    pub(crate) session: Session,
    /// Each pane that a line or a draw made.
    pub(crate) panes: Panes,
    /// What the terminal can draw, which every pane shares.
    pub(crate) caps: Arc<Caps>,
    /// The style of each part of the chrome.
    pub(crate) theme: Theme,
    /// The state of each editor, by its key. The owner `Client` holds the editors while no
    /// world has the focus.
    pub(crate) editors: HashMap<PaneKey, EditorState>,
    /// The editor with the input focus. [`Model::input_id`] gives the editor of the layout on
    /// the screen that it stands for.
    pub(crate) input: BlockId,
    /// The block in front of each stack, by the id of the first block of its pane.
    pub(crate) fronts: HashMap<BlockId, BlockId>,
    pub(crate) keymap: Keymap,
    /// The keymap of the modal context, which applies while a modal is open.
    pub(crate) modal_keymap: Keymap,
    /// The keymap of the completion context, which applies while the completion menu is open.
    pub(crate) completion_keymap: Keymap,
    /// The keymap of the arrange context, which applies while arrange mode is on.
    pub(crate) arrange_keymap: Keymap,
    /// The steps of the key sequence that waits for its next key, empty with no wait.
    pub(crate) waiting: Vec<mu_config::Step>,
    /// The edit that a screen under the minimum ended, to say at the next frame that is big
    /// enough.
    pub(crate) ended_small: crate::config::Ended,
    /// The open modal.
    pub(crate) modal: Option<crate::modal::Modal>,
    /// The ghost text and the undo steps of completion.
    pub(crate) completion: crate::completion::Completion,
    /// The layout of the field `layout`, and its name.
    pub(crate) layout: Layout,
    pub(crate) layout_name: String,
    /// The layout and its name for each entry of `[world-layouts]`, by the key of the entry.
    pub(crate) world_layouts: BTreeMap<String, (String, Layout)>,
    /// The layouts that the last configuration gave, which a save that failed puts back.
    pub(crate) served: Option<Served>,
    /// The label of a world tab.
    pub(crate) label: Label,
    /// The segments of the statusline from the left edge, and to the right edge.
    pub(crate) segments: (Vec<Segment>, Vec<Segment>),
    pub(crate) late: Late,
    /// The notices of the client, which a reset of the panes keeps.
    pub(crate) notices: Vec<Kept>,
    /// The newest pairs of a stream and a world that got the hint of a stream with no output,
    /// at most [`NO_OUTPUT_MAX`], oldest first.
    pub(crate) no_output: VecDeque<(String, String)>,
    /// True if a late answer gave mode 2027 as set before the probe.
    pub(crate) keeps_grapheme_mode: bool,
    /// The armed quit, if any. [`QuitArm`] says what sets and what ends each kind.
    pub(crate) quit_arm: Option<QuitArm>,
    /// The name of the key, the key sequence or the wheel step that the client handles now, or
    /// none outside of one. The first `run_entry` of the input takes it, so an entry that a modal
    /// runs, such as `quit` from the list of commands, runs with no key.
    pub(crate) press: Option<String>,
    /// How the echo line of a send shows.
    pub(crate) echo: Echo,
    /// The client configuration that the model applied last.
    pub(crate) config: Option<mu_proto::GetClientConfigResponse>,
    /// The store hashes of the configuration, and the retry of its fetch.
    pub(crate) config_follow: mu_client::ConfigFollow,
    /// The time of the last tick of the clock, in milliseconds since the Unix epoch.
    pub(crate) now_ms: i64,
    pub(crate) tick: TickWait,
    /// The catch-up that runs, if any.
    pub(crate) catch_up: Option<crate::catch_up::CatchUp>,
    /// The editors whose next send does not go, because a catch-up dropped text. None is for
    /// a catch-up that ended with no world in focus, and holds the next send of any editor.
    pub(crate) send_holds: HashSet<Option<PaneKey>>,
    /// The wait of the next frame of the box of a catch-up.
    pub(crate) loading: TickWait,
    /// The info notice of the segment `notice` of the statusline.
    pub(crate) status_notice: Option<Shown>,
    /// The warnings and errors of the alert bar over the top row of `main`: the newest one of
    /// each world, and of no world.
    pub(crate) alerts: HashMap<Owner, Shown>,
    /// The columns and the rows of the last frame, or `None` before the first frame.
    pub(crate) screen: Option<(u16, u16)>,
    /// The name of this device, which a save of the layout needs.
    pub(crate) device: String,
    /// The names of the layouts of the last list of the layouts.
    pub(crate) layout_names: Vec<String>,
    /// The drag of a border, from its press to its release.
    pub(crate) drag: Option<Drag>,
    /// The cell of the last report of the mouse, as column and row.
    pub(crate) hover: Option<(u16, u16)>,
    /// The pane that took the last press of the mouse, for its drag and its release.
    pub(crate) pressed_pane: Option<PaneId>,
    /// The state of arrange mode, while the mode is on.
    pub(crate) arrange: Option<crate::arrange::Arrange>,
}

/// The layouts of one configuration of the server.
#[derive(Clone, Debug)]
pub(crate) struct Served {
    /// The name of the layout of the field `layout`.
    pub(crate) name: String,
    /// The layout of the field `layout`.
    pub(crate) layout: Layout,
    /// The layout of each entry of `[world-layouts]`, by its key.
    pub(crate) worlds: BTreeMap<String, (String, Layout)>,
}

/// The drag of a border between two panes.
#[derive(Clone, Debug)]
pub(crate) struct Drag {
    /// The layout at the press. Each report of the mouse resizes this layout, so the result
    /// does not drift.
    pub(crate) from: Layout,
    /// The border. A press on a title row with no border above it has none, and can only be a
    /// click.
    pub(crate) border: Option<mu_config::layout::Border>,
    /// The column and the row of the press.
    pub(crate) pressed: (u16, u16),
    /// Whether the mouse moved the border since the press.
    pub(crate) moved: bool,
    /// The reason that the layout rules refused the last report of the drag.
    pub(crate) refused: Option<String>,
}

/// The wait for the probe answers that came after the probe stopped reading. Termina gives the
/// kitty graphics answer as keys: Alt+`_`, the keys of its text, then Alt+`\`.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) enum Late {
    /// Every answer came, or the probe did not stop early.
    #[default]
    None,
    /// The answers after the probe end with DA1.
    Waiting,
    /// A graphics answer started with Alt+`_`, and `keys` of its text came.
    Graphics { keys: usize },
    /// A graphics answer started with Alt+`_`, and the key Escape came. A `\` key ends the answer.
    GraphicsEscape,
    /// The probe stopped inside a CSI answer, or after the ESC of one. The held bytes start with
    /// ESC, and the keys of the rest of the answer add to them until the final byte. At most
    /// [`PENDING_MAX`](crate::probe::PENDING_MAX) bytes.
    Csi(Vec<u8>),
}

impl Model {
    /// A model with these worlds, the default keymap and the default layout. The worlds are in
    /// order by game and then by character, and the first world in that order has the focus.
    #[must_use]
    pub fn new(worlds: impl IntoIterator<Item = String>) -> Self {
        let caps = Arc::default();
        let mut model = Self {
            session: Session::new(),
            panes: Panes::new(),
            editors: HashMap::new(),
            input: BlockId::of(BlockKind::Editor),
            fronts: HashMap::new(),
            caps,
            theme: Theme::builtin(),
            keymap: Keymap::default(),
            modal_keymap: Keymap::modal(),
            completion_keymap: Keymap::completion(),
            arrange_keymap: Keymap::arrange(),
            waiting: Vec::new(),
            ended_small: crate::config::Ended::Nothing,
            modal: None,
            completion: crate::completion::Completion::default(),
            layout: default_layout(),
            layout_name: DEFAULT_LAYOUT.to_owned(),
            world_layouts: BTreeMap::new(),
            served: None,
            label: Label::default(),
            segments: (
                Segment::LEFT_DEFAULT.to_vec(),
                Segment::RIGHT_DEFAULT.to_vec(),
            ),
            late: Late::None,
            notices: Vec::new(),
            no_output: VecDeque::new(),
            keeps_grapheme_mode: false,
            quit_arm: None,
            press: None,
            echo: Echo::default(),
            config: None,
            config_follow: mu_client::ConfigFollow::new(),
            now_ms: 0,
            tick: TickWait::Idle,
            catch_up: None,
            send_holds: HashSet::new(),
            loading: TickWait::Idle,
            status_notice: None,
            alerts: HashMap::new(),
            screen: None,
            device: String::new(),
            layout_names: BUILT_IN.iter().map(|each| each.name.to_owned()).collect(),
            drag: None,
            hover: None,
            pressed_pane: None,
            arrange: None,
        };
        let input = model.input.clone();
        model.editor_of(None, &input);
        for id in worlds {
            model.world(&id);
        }
        // The first world that came in took the focus, and a later one can go before it.
        let first = model.session.shown().map(|(index, _)| index).next();
        if let Some(first) = first {
            model.set_focus(first);
        }
        model
    }

    /// A model with no world that waits for its first list of the worlds. The caller asks for
    /// that list. Until the first list ends, the top row shows `listing worlds` and no world gets
    /// the focus.
    #[must_use]
    pub fn starting() -> Self {
        let mut model = Self::new([]);
        model.session = Session::starting();
        model
    }

    /// Ends the first list of the worlds, if it did not end yet: the first world, if there is
    /// one, gets the focus.
    pub(crate) fn end_first_list(&mut self) {
        if let Some(first) = self.session.end_first_list() {
            self.set_focus(first);
        }
    }

    /// The client configuration that the model applied last.
    #[must_use]
    pub const fn config(&self) -> Option<&mu_proto::GetClientConfigResponse> {
        self.config.as_ref()
    }

    /// The texts of the notices of the client, which a reset of the panes keeps.
    #[must_use]
    pub fn notices(&self) -> Vec<&str> {
        self.notices.iter().map(|kept| kept.text.as_str()).collect()
    }

    /// The text of each kept notice of the level `level`, oldest first.
    #[must_use]
    pub fn notices_of(&self, level: Level) -> Vec<&str> {
        self.notices
            .iter()
            .filter(|kept| kept.level == level)
            .map(|kept| kept.text.as_str())
            .collect()
    }

    /// The model with `device` as the name of this device.
    #[must_use]
    pub fn with_device(mut self, device: &str) -> Self {
        device.clone_into(&mut self.device);
        self
    }

    /// The names of the layouts of the last list of the layouts. Before the first list, they
    /// are the names of the built-in layouts.
    #[must_use]
    pub fn layout_names(&self) -> &[String] {
        &self.layout_names
    }

    /// The model with `echo` as the style of the echo line of a send.
    #[must_use]
    pub const fn with_echo(mut self, echo: Echo) -> Self {
        self.echo = echo;
        self
    }

    /// True if a late answer gave mode 2027 as set before the probe, so the client leaves the
    /// mode on at exit.
    #[must_use]
    pub const fn keeps_grapheme_mode(&self) -> bool {
        self.keeps_grapheme_mode
    }

    /// Waits for the late answers of the probe until DA1 comes. It drops the keys of a kitty
    /// graphics answer.
    pub(crate) fn await_late_replies(&mut self) {
        self.late = Late::Waiting;
    }

    /// Holds `bytes`, the start of a CSI answer that the probe cut, and rebuilds the answer from
    /// the keys after it. `bytes` start with ESC, and have `[` second if they hold more than one
    /// byte. They hold at most [`PENDING_MAX`](crate::probe::PENDING_MAX) bytes.
    pub(crate) fn hold_cut_reply(&mut self, bytes: Vec<u8>) {
        debug_assert!(
            bytes.first() == Some(&0x1b)
                && bytes.len() <= crate::probe::PENDING_MAX
                && (bytes.len() == 1 || bytes[1] == b'['),
            "a cut answer starts with ESC, and a longer one with ESC [: {bytes:?}"
        );
        self.late = Late::Csi(bytes);
    }

    /// This model with `keymap` in place of the keymap of the modal context.
    #[must_use]
    pub fn with_modal_keymap(mut self, keymap: Keymap) -> Self {
        self.modal_keymap = keymap;
        self
    }

    /// The steps of the key sequence that waits for its next key, empty with no wait.
    #[must_use]
    pub fn waiting(&self) -> &[mu_config::Step] {
        &self.waiting
    }

    /// The keymap of the panes.
    #[must_use]
    pub const fn keymap(&self) -> &Keymap {
        &self.keymap
    }

    /// The open modal.
    #[must_use]
    pub const fn modal(&self) -> Option<&crate::modal::Modal> {
        self.modal.as_ref()
    }

    /// Whether the last frame was under [`MIN_COLUMNS`] or [`MIN_ROWS`]. Before the first frame
    /// it is false.
    #[must_use]
    pub const fn too_small(&self) -> bool {
        matches!(self.screen, Some((columns, rows)) if columns < MIN_COLUMNS || rows < MIN_ROWS)
    }

    /// Takes the size of a new frame. The first frame under the minimum ends what that frame
    /// cannot show, through [`Self::shrink`]. The first frame that is big enough again says what
    /// ended, through [`Self::grow`].
    pub(crate) fn resize(&mut self, columns: u16, rows: u16) {
        let was_small = self.too_small();
        self.screen = Some((columns, rows));
        match (was_small, self.too_small()) {
            (false, true) => self.shrink(),
            (true, false) => self.grow(),
            (true, true) | (false, false) => {}
        }
    }

    /// The sends of each world that the server did not answer yet.
    #[must_use]
    pub const fn sends(&self) -> &mu_client::Sends {
        self.session.sends()
    }

    /// The count of the lines that wait to be sent, in all the worlds.
    pub(crate) fn waiting_lines(&self) -> usize {
        self.sends().len()
    }

    /// The screen of the last frame, as a rectangle at the origin.
    pub(crate) const fn screen_rect(&self) -> ratatui::layout::Rect {
        let (columns, rows) = match self.screen {
            Some(size) => size,
            None => (0, 0),
        };
        ratatui::layout::Rect::new(0, 0, columns, rows)
    }

    /// This model with `keymap` in place of its keymap.
    #[must_use]
    pub fn with_keymap(mut self, keymap: Keymap) -> Self {
        self.keymap = keymap;
        self
    }

    /// The id of the world in focus.
    #[must_use]
    pub fn focused(&self) -> Option<&str> {
        self.session.focused().map(World::id)
    }

    /// The ids of the worlds that are not gone, in their order.
    #[must_use]
    pub fn world_ids(&self) -> Vec<&str> {
        self.session.shown().map(|(_, world)| world.id()).collect()
    }

    /// Moves the focus from a gone world to the next world, with a notice that names both, or to
    /// no world. With no focus, the first world takes it.
    fn follow_shown(&mut self) {
        if self.session.focused().is_some_and(|world| !world.gone()) {
            return;
        }
        let focus = self.session.focus();
        match self.session.next_shown() {
            Some(next) => {
                self.set_focus(next);
                if let Some(focus) = focus {
                    let text = format!(
                        "{} left the list, so {} has the focus",
                        self.session.at(focus).id(),
                        self.session.at(next).id()
                    );
                    self.notice(Level::Warning, &text);
                }
            }
            None if focus.is_some() => {
                let ended = self.take_edits(true);
                self.end_world_modal();
                self.session.leave_focus();
                self.say_ended("the world left the list", ended);
            }
            None => {}
        }
    }

    /// The layout of `world`: the layout of its entry of `[world-layouts]`, then of the entry
    /// of its game, then of the field `layout`.
    pub(crate) fn layout_of(&self, world: Option<&str>) -> &Layout {
        let world = world.and_then(|id| id.parse::<WorldId>().ok());
        match layout_for(world.as_ref(), &self.world_layouts) {
            Choice::Entry(key) => self
                .world_layouts
                .get(key.as_str())
                .map_or(&self.layout, |(_, layout)| layout),
            Choice::Default => &self.layout,
        }
    }

    /// The entry or the field that gives the layout on the screen.
    #[must_use]
    pub fn choice(&self) -> Choice {
        let world = self.focused().and_then(|id| id.parse::<WorldId>().ok());
        layout_for(world.as_ref(), &self.world_layouts)
    }

    /// Whether the screen changes with the clock: the layout on the screen shows a time, a
    /// notice goes at a later time, or a quit that a key armed runs out. A kept notice of a world
    /// without the focus counts too.
    pub(crate) fn needs_tick(&self) -> bool {
        self.shows_a_time()
            || self.armed_key().is_some()
            || self
                .status_notice
                .iter()
                .chain(self.alerts.values())
                .any(|shown| shown.ends_after(self.now_ms))
    }

    /// The info notice that the segment `notice` shows now.
    pub(crate) fn status_notice(&self) -> Option<&Shown> {
        self.status_notice
            .as_ref()
            .filter(|shown| self.shows(shown))
    }

    /// The warning or the error that the alert bar shows now: the newer of the notice of the
    /// world in focus and the notice of no world, of the ones whose time did not end. Of two
    /// notices of the same time, the notice of the world shows.
    pub(crate) fn alert(&self) -> Option<&Shown> {
        [Owner::of(self.focused()), Owner::Client]
            .iter()
            .filter_map(|owner| self.alerts.get(owner))
            .filter(|shown| self.shows(shown))
            .max_by_key(|shown| (shown.since, shown.owner != Owner::Client))
    }

    /// Whether `shown` shows now: its time did not end, and its owner is the world in focus or
    /// no world.
    fn shows(&self, shown: &Shown) -> bool {
        shown.shows_at(self.now_ms)
            && (shown.owner == Owner::Client || shown.owner == Owner::of(self.focused()))
    }

    /// Whether the alert bar shows now.
    #[must_use]
    pub fn shows_an_alert(&self) -> bool {
        self.alert_bar().is_some()
    }

    /// What the alert bar shows now, as a level and a text: the hint of a quit that a key armed,
    /// or else the notice of [`Self::alert`]. The hint covers that notice and does not replace it.
    pub(crate) fn alert_bar(&self) -> Option<(Level, std::borrow::Cow<'_, str>)> {
        if let Some(hint) = self.quit_hint(HintForm::Bar) {
            return Some((Level::Warning, hint.into()));
        }
        self.alert()
            .map(|shown| (shown.level, shown.text.as_str().into()))
    }

    /// Whether the next quit leaves at once: a run of `quit` with no key armed the quit, or a
    /// key armed it less than [`QUIT_WINDOW_MS`] ago.
    pub(crate) fn quit_armed(&self) -> bool {
        match &self.quit_arm {
            Some(QuitArm::Command) => true,
            Some(QuitArm::Key { .. }) => self.armed_key().is_some(),
            None => false,
        }
    }

    /// The name of the key of a quit that a key armed, while it is armed.
    fn armed_key(&self) -> Option<&str> {
        match &self.quit_arm {
            Some(QuitArm::Key { since_ms, key }) if self.now_ms - since_ms < QUIT_WINDOW_MS => {
                Some(key)
            }
            _ => None,
        }
    }

    /// The hint of a quit that a key armed, in `form`, while it is armed. It counts the lines
    /// that wait now.
    pub(crate) fn quit_hint(&self, form: HintForm) -> Option<String> {
        let key = self.armed_key()?;
        Some(match (self.waiting_lines(), form) {
            (0, _) => format!("press {key} again to quit"),
            (count, HintForm::Bar) => format!(
                "{} not sent yet; press {key} again to quit and drop them",
                line_count(count)
            ),
            (count, HintForm::Row) => format!("{count} unsent; {key} again quits"),
        })
    }

    /// Ends a quit that a key armed. A quit that a run with no key armed stays.
    pub(crate) fn disarm_quit(&mut self) {
        if matches!(self.quit_arm, Some(QuitArm::Key { .. })) {
            self.quit_arm = None;
        }
    }

    /// Removes the notice that the alert bar shows, if one shows. An older notice that it hid
    /// then shows, if its time did not end. An alert of a world without the focus stays until
    /// that world has the focus again.
    pub(crate) fn dismiss_alert(&mut self) {
        if let Some(owner) = self.alert().map(|shown| shown.owner.clone()) {
            self.alerts.remove(&owner);
        }
    }

    /// Shows the new notice `text` of `level` in its place: an info notice in the statusline,
    /// and a warning or an error in the alert slot of `owner`. A newer info notice replaces the
    /// one of the statusline. A newer warning or error replaces only the one of its owner.
    fn place_notice(&mut self, owner: &Owner, level: Level, text: &str) {
        let lasts = match level {
            Level::Info => Some(STATUS_NOTICE_MS),
            Level::Warning => Some(ALERT_WARNING_MS),
            Level::Error => None,
        };
        let shown = Shown {
            level,
            text: text.to_owned(),
            owner: owner.clone(),
            since: self.now_ms,
            lasts,
        };
        if level == Level::Info {
            self.status_notice = Some(shown);
        } else {
            self.alerts.insert(owner.clone(), shown);
        }
    }

    /// Whether the layout on the screen shows a time, so that the screen changes with the
    /// clock.
    fn shows_a_time(&self) -> bool {
        self.layout().ids_of(BlockKind::Statusline).next().is_some()
            && self
                .segments
                .0
                .iter()
                .chain(&self.segments.1)
                .any(|segment| segment.is_time())
    }

    /// The layout on the screen: the layout of the world in focus.
    #[must_use]
    pub fn layout(&self) -> &Layout {
        self.layout_of(self.focused())
    }

    /// The name of the layout on the screen.
    #[must_use]
    pub fn layout_name(&self) -> &str {
        match self.choice() {
            Choice::Entry(key) => self
                .world_layouts
                .get(key.as_str())
                .map_or(self.layout_name.as_str(), |(name, _)| name),
            Choice::Default => &self.layout_name,
        }
    }

    /// The editor of the layout of `world` that has the input focus: the stored one if that
    /// layout holds it, and the first editor of the plan if not.
    pub(crate) fn input_id_of(&self, world: Option<&str>) -> BlockId {
        let layout = self.layout_of(world);
        if layout.holds(BlockKind::Editor, &self.input) {
            return self.input.clone();
        }
        layout
            .ids_of(BlockKind::Editor)
            .next()
            .cloned()
            .unwrap_or_else(|| self.input.clone())
    }

    /// The id of the editor with the input focus.
    #[must_use]
    pub fn input_id(&self) -> BlockId {
        self.input_id_of(self.focused())
    }

    /// The text of the editor with the input focus, with an LF between each two lines.
    #[must_use]
    pub fn input(&self) -> String {
        self.editor(&self.input_id())
            .map_or_else(String::new, EditorState::text)
    }

    /// The state of the editor `id` of the world in focus, or of no world when no world has
    /// the focus.
    #[must_use]
    pub fn editor(&self, id: &BlockId) -> Option<&EditorState> {
        self.editors
            .get(&PaneKey::new(Owner::of(self.focused()), id.clone()))
    }

    /// The editor `id` of `world`, made if it does not exist yet.
    pub(crate) fn editor_of(&mut self, world: Option<&str>, id: &BlockId) -> &mut EditorState {
        let caps = &self.caps;
        self.editors
            .entry(PaneKey::new(Owner::of(world), id.clone()))
            .or_insert_with(|| EditorState::with_caps(Arc::clone(caps)))
    }

    /// The editor with the input focus: of the world in focus, or of no world when no world
    /// has the focus.
    pub(crate) fn pose(&mut self) -> &mut EditorState {
        let world = self.focused().map(str::to_owned);
        let id = self.input_id();
        self.editor_of(world.as_deref(), &id)
    }

    /// The editor of `world` that has the input focus in the layout of that world, made if the
    /// world has none yet.
    pub(crate) fn pose_of(&mut self, world: &str) -> &mut EditorState {
        let id = self.input_id_of(Some(world));
        self.editor_of(Some(world), &id)
    }

    /// The text of the editor of `world` that has the input focus in the layout of that world,
    /// or `None` for a world that the model does not hold.
    #[must_use]
    pub fn input_of(&self, world: &str) -> Option<String> {
        self.session.find(world)?;
        let key = PaneKey::new(Owner::of(Some(world)), self.input_id_of(Some(world)));
        self.editors.get(&key).map(EditorState::text)
    }

    /// The text of the editor `id` of `world`, or `None` for an editor with no state yet.
    #[must_use]
    pub fn text_of(&self, world: Option<&str>, id: &BlockId) -> Option<String> {
        self.editors
            .get(&PaneKey::new(Owner::of(world), id.clone()))
            .map(EditorState::text)
    }

    /// The input history of `world`, the oldest entry first. `None` for a world that the model
    /// does not hold.
    #[must_use]
    pub fn history(&self, world: &str) -> Option<Vec<&str>> {
        let world = self.session.at(self.session.find(world)?);
        Some(world.history().iter().collect())
    }

    /// The place of the open walk of `world` in its history, and the length of that history.
    #[must_use]
    pub fn walk(&self, world: &str) -> Option<(usize, usize)> {
        let history = self.session.at(self.session.find(world)?).history();
        history.walk_place().map(|place| (place, history.len()))
    }

    /// Forgets the matches, and closes the completion menu or the history search. Each of them
    /// belongs to the world in focus and to its editor.
    fn end_world_modal(&mut self) {
        self.completion.reset();
        if self
            .modal
            .as_ref()
            .is_some_and(|modal| modal.menu().is_some() || modal.search().is_some())
        {
            self.modal = None;
        }
    }

    /// Gives the focus to the world at `index` and clears its unseen mark. If no world had the
    /// focus, the text of each loose editor moves into the editor of that world, and each kept
    /// notice of no world becomes a notice of that world and goes into its panes. Until the
    /// first list ends, it does nothing.
    pub(crate) fn set_focus(&mut self, index: usize) {
        if self.session.first_list() {
            return;
        }
        let focus = self.session.focus();
        // A drag and arrange mode belong to the layout of the world in focus. So a move of the
        // focus ends them, and puts their first layout back under that world.
        let ended = if focus == Some(index) {
            crate::config::Ended::Nothing
        } else {
            let ended = self.take_edits(true);
            self.end_world_modal();
            ended
        };
        let given = self.session.focus_on(index);
        debug_assert!(given, "the focus goes to a world that is gone");
        if focus.is_none() {
            let id = self.session.at(index).id().to_owned();
            // Each text of no world moves into the editor with the same id of this world.
            let loose: Vec<BlockId> = self
                .editors
                .keys()
                .filter(|key| key.owner == Owner::Client)
                .map(|key| key.id.clone())
                .collect();
            for editor in loose {
                let state = self.editor_of(None, &editor);
                let text = state.text();
                state.set_text("");
                if !text.is_empty() {
                    // The new focus can already hold text in this editor. The loose text goes
                    // below it.
                    let own = self.editor_of(Some(&id), &editor);
                    let kept = own.text();
                    if kept.is_empty() {
                        own.set_text(&text);
                    } else {
                        own.set_text(&format!("{kept}\n{text}"));
                    }
                }
            }
            for kept in &mut self.notices {
                if kept.owner == Owner::Client {
                    kept.owner = Owner::World(id.clone());
                }
            }
            self.replay_notices();
        }
        // The player now reads the notices of this world, so the line goes there.
        self.say_ended("the focus moved", ended);
    }

    /// Routes each kept notice through the layout of its owner, and adds it at the bottom of
    /// each pane that shows it and does not hold it yet.
    pub(crate) fn replay_notices(&mut self) {
        let mut kept = std::mem::take(&mut self.notices);
        for notice in &mut kept {
            let (keys, _) = self.route(notice.owner.world(), &notices_stream());
            let (line, spans) = self.line_of(notice.level.kind(), &notice.text);
            for key in keys {
                if notice.panes.insert(key.clone()) {
                    self.push_to(&key, &notice.owner, &line, &spans);
                }
            }
        }
        self.notices = kept;
    }

    /// The block of `blocks`, the blocks of one pane, that shows: the one in front of the stack.
    pub(crate) fn front_of<'a>(&self, blocks: &'a [Block]) -> Option<&'a Block> {
        let first = blocks.first()?;
        let wanted = self.fronts.get(&first.id);
        blocks
            .iter()
            .find(|block| Some(&block.id) == wanted)
            .or(Some(first))
    }

    /// The key of the `output` `id` in the layout of `world`, by [`Owner::of_output`].
    pub(crate) fn key_of(&self, world: Option<&str>, id: &BlockId) -> PaneKey {
        let all_worlds = self.layout_of(world).table(id).all_worlds;
        PaneKey::new(Owner::of_output(all_worlds, world), id.clone())
    }

    /// The pane of the `output` `id` of `world`, or none for a block that holds no line yet.
    /// This is the one rule of which pane an `output` shows.
    pub(crate) fn pane_of(&self, world: Option<&str>, id: &BlockId) -> Option<PaneId> {
        self.panes.id(&self.key_of(world, id))
    }

    /// The pane of `key`, made if it does not exist yet.
    pub(crate) fn pane_at(&mut self, key: &PaneKey) -> PaneId {
        self.panes.make(key, &self.caps)
    }

    /// The keys of the panes that show a line of the streams `names` of `world`, in the order
    /// of the plan, and, when no output of the layout of `world` shows it, the streams that its
    /// notice names. This is the one rule of where a line goes.
    pub(crate) fn route(
        &self,
        world: Option<&str>,
        names: &[StreamName],
    ) -> (Vec<PaneKey>, Vec<StreamName>) {
        let layout = self.layout_of(world);
        let keys: Vec<PaneKey> = layout
            .showing(names)
            .map(|id| self.key_of(world, id))
            .collect();
        let missing = if keys.is_empty() {
            layout.unshown(names).into_iter().cloned().collect()
        } else {
            Vec::new()
        };
        (keys, missing)
    }

    /// Adds the line `text` of `owner`, a world or `Client`, with `spans` at the bottom of the
    /// pane of `key`. The owner of `key` is `owner` or `All`. A pane of all worlds puts the dim
    /// name of the owner in front of the line.
    pub(crate) fn push_to(
        &mut self,
        key: &PaneKey,
        owner: &Owner,
        text: &str,
        spans: &[(usize, Style)],
    ) {
        debug_assert!(
            key.owner == Owner::All || key.owner == *owner,
            "a line of {owner:?} in a pane of {:?}",
            key.owner
        );
        let state = self.panes.at(key, &self.caps);
        if key.owner == Owner::All {
            let (text, spans) = prefixed(owner.world().unwrap_or("client"), text, spans);
            state.push_styled(&text, &spans);
        } else {
            state.push_styled(text, spans);
        }
    }

    /// The pane of the `output` `id` of the world in focus.
    #[must_use]
    pub fn pane_of_block(&self, id: &BlockId) -> Option<PaneId> {
        self.pane_of(self.focused(), id)
    }

    /// Takes the line break and the name commands of each world of a list of the worlds. A listed
    /// world that the model does not hold yet comes in, and a world that the list does not hold
    /// is gone until a later list holds it.
    pub(crate) fn learn(&mut self, worlds: Vec<ProtoWorld>) {
        self.session.learn(&worlds);
        for listed in worlds {
            let index = self.world(&listed.id).index();
            self.session.at_mut(index).learn(listed);
        }
        self.follow_shown();
    }

    /// The index of `id`, which this adds in its order, with the pane of its `main`, if it is
    /// new. A new world takes the focus when no world has it, with the notices in its panes,
    /// and the focus stays on its world.
    pub(crate) fn world(&mut self, id: &str) -> Inserted {
        let inserted = self.session.insert(id);
        if let Inserted::New(index) = inserted {
            self.pane_at(&PaneKey::main(Some(id)));
            self.pose_of(id);
            if self.session.focus().is_none() {
                self.set_focus(index);
            }
        }
        inserted
    }

    /// The theme of the chrome.
    #[must_use]
    pub const fn theme(&self) -> &Theme {
        &self.theme
    }

    /// The ratatui style of `part` of the chrome, for the colors of the terminal.
    pub(crate) fn part(&self, part: Part) -> ratatui::style::Style {
        crate::theme::style(self.theme.style(part), self.caps.truecolor)
    }

    /// The line of `text` of `kind`, with the leader and the style of its part.
    pub(crate) fn line_of(&self, kind: Kind, text: &str) -> (String, Vec<(usize, Style)>) {
        let leader = self.theme.style(kind.part()).leader.as_deref();
        crate::text::of_kind(leader, self.part(kind.part()), text)
    }

    /// Wraps and draws every pane for a terminal with `caps`.
    pub(crate) fn set_caps(&mut self, caps: Caps) {
        self.caps = Arc::new(caps);
        for pane in self.panes.states_mut() {
            pane.set_caps(Arc::clone(&self.caps));
        }
        for editor in self.editors.values_mut() {
            editor.set_caps(Arc::clone(&self.caps));
        }
    }

    /// The state of the pane `id`.
    #[must_use]
    pub fn pane(&self, id: PaneId) -> Option<&PaneState> {
        self.panes.get(id)
    }

    /// The pane of `main` of the world in focus, or of no world when no world has the focus.
    #[must_use]
    pub fn focused_pane(&self) -> PaneId {
        self.panes
            .id(&PaneKey::main(self.focused()))
            .unwrap_or(CLIENT_MAIN)
    }

    /// Whether the stream `stream` of `world` gets the hint of a stream with no output: true the
    /// first time, and again after [`NO_OUTPUT_MAX`] newer pairs pushed the pair out. A game
    /// can make a new stream name for each line, so the memory of the pairs has a limit.
    pub(crate) fn first_no_output(&mut self, stream: &str, world: &str) -> bool {
        let pair = (stream.to_owned(), world.to_owned());
        if self.no_output.contains(&pair) {
            return false;
        }
        if self.no_output.len() == NO_OUTPUT_MAX {
            self.no_output.pop_front();
        }
        self.no_output.push_back(pair);
        true
    }

    /// Adds the notice `text` of `level` of the world in focus, or of no world, as a line of
    /// the stream `notices`. After a Reset clears the panes of the worlds, the line comes back
    /// in each pane that shows it then.
    pub(crate) fn notice(&mut self, level: Level, text: &str) {
        let owner = Owner::of(self.focused());
        self.keep_notice(owner, level, text);
    }

    /// Adds the notice `text` of `level` as a line of the stream `notices` of `owner`. After a
    /// Reset clears the panes of the worlds, the line comes back in each pane that shows it then.
    pub(crate) fn keep_notice(&mut self, owner: Owner, level: Level, text: &str) {
        let panes = self.show_notice(&owner, level, text);
        self.notices.push(Kept {
            level,
            text: text.to_owned(),
            owner,
            panes,
        });
    }

    /// Adds the notice `text` of `level` of the world in focus, or of no world, as a line of
    /// the stream `notices`. Unlike [`Self::notice`], the line does not come back after a
    /// Reset, because it is about one moment.
    pub(crate) fn hint(&mut self, level: Level, text: &str) {
        let owner = Owner::of(self.focused());
        self.show_notice(&owner, level, text);
    }

    /// Adds the reply `text` to a command of the user, as an info line of the stream `notices`
    /// of the world in focus. A reply shows only in the outputs of that stream.
    pub(crate) fn reply(&mut self, text: &str) {
        let owner = Owner::of(self.focused());
        self.add_line(&owner, Kind::Info, text);
    }

    /// Adds the notice `text` of `level` as a line of the stream `notices` of `owner`, and
    /// gives the keys of the panes that took it. The notice also shows in the place of its
    /// level: the statusline for info, and the alert bar for a warning or an error.
    pub(crate) fn show_notice(
        &mut self,
        owner: &Owner,
        level: Level,
        text: &str,
    ) -> HashSet<PaneKey> {
        self.place_notice(owner, level, text);
        self.add_line(owner, level.kind(), text)
    }

    /// Adds the line `text` of `kind` to the stream `notices` of `owner`, and gives the keys of
    /// the panes that took it.
    fn add_line(&mut self, owner: &Owner, kind: Kind, text: &str) -> HashSet<PaneKey> {
        let (keys, _) = self.route(owner.world(), &notices_stream());
        let (line, spans) = self.line_of(kind, text);
        for key in &keys {
            self.push_to(key, owner, &line, &spans);
        }
        keys.into_iter().collect()
    }

    /// Puts `text` in the pose editor, one line for each part between two LF, with the cursor at
    /// its end.
    pub(crate) fn set_input(&mut self, text: &str) {
        self.pose().set_text(text);
    }
}

/// The most pairs of a stream and a world that the client remembers for the hint of a stream
/// with no output.
pub const NO_OUTPUT_MAX: usize = 256;

/// The stream `notices` alone.
fn notices_stream() -> Vec<StreamName> {
    vec![StreamName::notices()]
}

/// The line `text` with the dim prefix `<owner>: ` in front, and `spans` moved past it.
fn prefixed(owner: &str, text: &str, spans: &[(usize, Style)]) -> (String, Vec<(usize, Style)>) {
    let prefix = format!("{owner}: ");
    let start = prefix.len();
    let mut moved = vec![(0, Style::default().add_modifier(Modifier::DIM))];
    if spans.first().is_none_or(|(offset, _)| *offset != 0) {
        moved.push((start, Style::default()));
    }
    moved.extend(spans.iter().map(|(offset, style)| (offset + start, *style)));
    (prefix + text, moved)
}

/// The plan of the default layout if the built-in default does not build. Its quiet stream is
/// `sent`.
pub const FALLBACK_LAYOUT: &[&str] = &["output", "editor below main"];

/// The layout of a client whose configuration names none.
pub(crate) fn default_layout() -> Layout {
    let fallback = || LayoutFile {
        place: FALLBACK_LAYOUT.iter().map(ToString::to_string).collect(),
        quiet: vec!["sent".to_owned()],
        ..LayoutFile::default()
    };
    BuiltIn::named(DEFAULT_LAYOUT)
        .and_then(|each| each.layout().ok())
        .map_or_else(|| Layout::from_file(&fallback()), Ok)
        .unwrap_or_else(|error| unreachable!("the fallback plan is good: {error}"))
}
