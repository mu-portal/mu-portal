//! The model of the terminal client: one value that the loop owns. It holds the [`Core`], the last
//! snapshot of it, and the state of this client alone, such as the typed texts, the scroll
//! positions and the open modal. [`update`](crate::update) changes it for each message, and
//! [`Model::sync`] makes it follow the core.
//!
//! [`view`](crate::view) records what each pane drew, and returns
//! a scrolled pane to the bottom when the newest row shows. It also records the size of the
//! screen: the first frame under the minimum ends what that frame cannot show, and the first
//! frame that is big enough again says what ended. It also gives an open modal its place, and
//! closes one that has no room. The first draw of an editor makes its state.

use std::collections::BTreeMap;
use std::sync::Arc;

use jiff::tz::TimeZone;
use mu_config::layout::{BlockKind, BlockName, Layout};
use mu_config::theme::{Part, Theme};
use mu_config::{KeyContext, Way};
use mu_model::{
    Change, Changed, Command, Configuration, Core, EditId, EditKind, Held, NoticeInfo, Place, Seen,
    Snapshot, StatePart, TabInfo, Target, WorldId, persons_key,
};
pub use mu_model::{Level, Owner, PaneId, PaneKey};

use crate::editor::EditorState;
use crate::geometry;
use crate::keymap::Keymap;
use crate::links::Targets;
use crate::modal::{Modal, ModalKind};
use crate::notify::{self, Desktop};
use crate::pane::{Caps, PaneState};
use crate::question::Losses;
use crate::search_view::LINES_MAX;
use crate::update::Effect;
use crate::window::{Look, led, part_of};

mod album;
mod editors;
mod edits;
mod keys;
mod late_replies;
mod panes;
#[cfg(test)]
mod tests;

use album::Album;
use editors::Editors;
use edits::Edits;
pub(crate) use edits::{Ended, Release};
use keys::Keys;
pub(crate) use keys::Stepped;
use late_replies::LateReplies;
pub(crate) use late_replies::Taken;
use panes::Panes;

/// Whether the wait of a tick of the clock, of a frame of the box of a load, or of a save of the
/// drafts runs, so a second one does not start.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum TickWait {
    /// No wait runs.
    #[default]
    Idle,
    /// A wait runs, and its [`Msg::Tick`](crate::update::Msg::Tick),
    /// [`Msg::Loading`](crate::update::Msg::Loading) or
    /// [`Msg::Drafts`](crate::update::Msg::Drafts) did not come yet.
    Waiting,
}

/// The fewest columns on which the client draws its layout.
pub const MIN_COLUMNS: u16 = 40;

/// The fewest rows on which the client draws its layout.
pub const MIN_ROWS: u16 = 8;

/// The state of the terminal client.
#[derive(Debug)]
pub struct Model {
    core: Core,
    /// The last snapshot of the core. A change with lines moves only its number.
    pub(crate) seen: Snapshot,
    /// What each output pane shows.
    pub(crate) panes: Panes,
    /// What the terminal can draw, which every pane shares.
    pub(crate) caps: Arc<Caps>,
    /// The style of each part of the chrome.
    pub(crate) theme: Arc<Theme>,
    /// The pictures of the image lines.
    pub(crate) album: Album,
    /// The links that the panes drew since the start of the frame.
    pub(crate) links: Targets,
    /// The panes that the last frame drew with their newest row, without the ones under the search
    /// view.
    pub(crate) at_newest: Vec<PaneId>,
    /// The panes that the core has as the ones with their newest row on the screen.
    told: Vec<PaneId>,
    /// The editors, the input focus and the completion.
    pub(crate) editors: Editors,
    /// The keymaps and the key sequence that waits.
    pub(crate) keys: Keys,
    /// The open modal.
    pub(crate) modal: Option<crate::modal::Modal>,
    /// Whether a quit waits for its answer. Only an answer ends this state.
    pub(crate) asks_to_leave: bool,
    /// The answers of the terminal after the probe.
    pub(crate) late: LateReplies,
    /// The sequence of a desktop notification.
    pub(crate) desktop: Desktop,
    /// The count of the desktop notifications that the client wrote. It makes the id of the next
    /// one.
    notified: u64,
    /// The time of the last tick of the clock, in milliseconds since the Unix epoch.
    pub(crate) now_ms: i64,
    pub(crate) tick: TickWait,
    /// The wait of the next frame of the box of a load.
    pub(crate) loading: TickWait,
    /// The wait before the next save of the drafts.
    pub(crate) saving: TickWait,
    /// Whether the load that runs, or one that it replaced, dropped a paste or typed text. At the
    /// live point, the client then warns and holds a send.
    pub(crate) dropped: bool,
    /// The columns and the rows of the last frame, or `None` before the first frame.
    pub(crate) screen: Option<(u16, u16)>,
    /// The block that `scroll-next` gave the scroll keys, or `None` for the pane that has them by
    /// default. The layout on the screen can lack the block. In a stack, the block in front
    /// scrolls, which can be another one.
    pub(crate) scroll_block: Option<BlockName>,
    /// The edits of the layout, and the state of the mouse.
    pub(crate) edits: Edits,
    /// The edit of the core that arrange mode or a drag runs.
    edit: Option<EditId>,
    /// The number of the last swap of panes that the client followed.
    swapped: u64,
    /// The number of the last move of a world to another id that the client followed.
    moved: u64,
    /// The time zone of the times that the client shows.
    pub(crate) zone: TimeZone,
}

/// The key of the editor that takes a returned text of `world`: the editor of the place `bound`,
/// or the editor `block` for a text that no bound editor sent.
fn returned_key(world: WorldId, block: &BlockName, bound: Option<&Place>) -> PaneKey {
    let owner = Owner::of(Some(world));
    let Some(place) = bound else {
        return PaneKey::new(owner, block.clone());
    };
    PaneKey {
        tab: Some(place.tab.clone()),
        ..PaneKey::new(owner, place.block.clone())
    }
}

impl Model {
    /// The model of the client of `core`.
    #[must_use]
    pub fn new(core: Core) -> Self {
        core.add_entries(crate::registry::infos());
        let caps = Arc::default();
        let mut model = Self {
            seen: core.snapshot(),
            core,
            panes: Panes::default(),
            album: Album::default(),
            links: Targets::default(),
            at_newest: Vec::new(),
            told: Vec::new(),
            editors: Editors::new(&caps),
            caps,
            theme: Arc::new(Theme::builtin()),
            keys: Keys::new(),
            modal: None,
            asks_to_leave: false,
            late: LateReplies::default(),
            desktop: Desktop::default(),
            notified: 0,
            now_ms: 0,
            tick: TickWait::Idle,
            loading: TickWait::Idle,
            saving: TickWait::Idle,
            dropped: false,
            screen: None,
            scroll_block: None,
            edits: Edits::default(),
            edit: None,
            swapped: 0,
            moved: 0,
            zone: TimeZone::UTC,
        };
        // Before the first configuration, the client has its built-in theme and default keys.
        if model.seen.configuration != Configuration::default() {
            model.configure();
        }
        model.sync();
        model
    }

    /// The core of the client.
    pub(crate) const fn core(&self) -> &Core {
        &self.core
    }

    /// Takes a change of the core. New lines that directly follow the last known line go into
    /// their pane. For each other change, and after a gap in the numbers, the model takes a new
    /// snapshot. A change that the last snapshot includes is old. A change of a history reads
    /// the history of an open history search again, also when the change is old, because a
    /// snapshot holds no history.
    pub(crate) fn take_change(&mut self, change: Change) {
        let history =
            matches!(&change.what, Changed::Parts(parts) if parts.contains(&StatePart::History));
        if change.revision > self.seen.revision {
            match change.what {
                Changed::Lines(new) if change.revision == self.seen.revision + 1 => {
                    self.seen.revision = change.revision;
                    self.panes.append(new);
                }
                Changed::Lines(_) | Changed::Parts(_) => self.sync(),
            }
        }
        if history {
            self.follow_history();
        }
    }

    /// Takes a new snapshot after the core dropped changes. A dropped change can name the
    /// history, and a snapshot holds no history, so an open history search reads it again.
    pub(crate) fn catch_up(&mut self) {
        self.sync();
        self.follow_history();
    }

    /// Reads the history of the editor with the input focus again into an open history search.
    fn follow_history(&mut self) {
        let key = self.input_key();
        if let Owner::World(world) = key.owner
            && let Some(search) = self
                .modal
                .as_mut()
                .and_then(crate::modal::Modal::search_mut)
        {
            search.set_history(&self.core.history(world, key.tab));
        }
    }

    /// Takes a new snapshot of the core, and changes what the client holds for each part that
    /// differs from the last one.
    pub(crate) fn sync(&mut self) {
        let now = self.core.snapshot();
        let last = std::mem::replace(&mut self.seen, now);
        let look = self.look();
        for info in &self.seen.panes {
            let pictures = self.album.pictures();
            self.panes
                .follow(&self.core, info, &look, &self.caps, pictures);
        }
        let shown: std::collections::HashSet<PaneId> =
            self.seen.panes.iter().map(|info| info.id).collect();
        self.panes.retain(|id| shown.contains(&id));
        // The completion of one target is wrong for the text of another one.
        let targets = last.targets != self.seen.targets;
        if targets {
            self.editors.completion_mut().edited();
        }
        let before = self.follow_moves(last.focus);
        self.follow_swaps(before);
        // Another target has another history. The swaps give the input focus to a renamed editor,
        // so they come first.
        if targets {
            self.follow_history();
        }
        let loads = last.loads != self.seen.loads;
        if loads {
            self.leave_edits();
        }
        self.follow_edit(&last);
        if before != self.seen.focus {
            self.follow_focus(before.is_none());
        }
        let (then, now) = (&last.configuration, &self.seen.configuration);
        if then.revision != now.revision
            || then.shadowed_keys != now.shadowed_keys
            || then.bindings != now.bindings
            || then.theme != now.theme
        {
            self.configure();
        }
        if (loads || last.load.is_some()) && self.seen.load.is_none() {
            self.end_load();
        }
        self.follow_search(&last);
        self.take_returned();
        self.follow_unshown();
        // The box of arrange mode ends with the mode.
        if !self.arranges()
            && self
                .modal
                .as_ref()
                .is_some_and(|open| open.kind() == ModalKind::Unshown)
        {
            self.modal = None;
        }
    }

    /// Gives the new id of a world what the client holds for its id before. This is its editors with
    /// their held sends, the press on its tab, and an open search view or draft list. It does so for
    /// each move of a world that the client did not see yet. A rename of a world needs no move,
    /// because the id stays. Gives the id that the world `before` has after these moves.
    fn follow_moves(&mut self, mut before: Option<WorldId>) -> Option<WorldId> {
        for each in &self.seen.moves {
            if each.number > self.moved {
                self.moved = each.number;
                self.editors.move_world(each.from, each.to);
                self.edits.move_world(each.from, each.to);
                if let Some(open) = self.modal.as_mut() {
                    if let Some(view) = open.search_view_mut() {
                        view.move_world(each.from, each.to);
                    }
                    if let Some(list) = open.draft_list_mut() {
                        list.move_world(each.from, each.to);
                    }
                }
                if before == Some(each.from) {
                    before = Some(each.to);
                }
            }
        }
        before
    }

    /// Moves the text of each editor, the input focus and the scroll keys with each rename of a block
    /// that the client did not see yet. The scroll keys follow the world `before`, which was the
    /// current one until this snapshot: a change of the current world takes back an unsaved rename in
    /// the layout of the world that it leaves. [`Self::follow_moves`] runs first, so a rename that
    /// names the new id of a world finds the editors of that world.
    fn follow_swaps(&mut self, before: Option<WorldId>) {
        for swap in &self.seen.layout.swaps {
            if swap.number > self.swapped {
                self.swapped = swap.number;
                let focused = swap.from.owner == Owner::of(self.seen.focus);
                self.editors.swap(&swap.from, &swap.to, focused);
                if let Some(list) = self.modal.as_mut().and_then(Modal::draft_list_mut) {
                    list.swap(&swap.from, &swap.to);
                }
                let on_screen = swap.from.owner == Owner::of(before);
                if on_screen && self.scroll_block.as_ref() == Some(&swap.from.block) {
                    self.scroll_block = Some(swap.to.block.clone());
                } else if on_screen && self.scroll_block.as_ref() == Some(&swap.to.block) {
                    // The name now belongs to another block, which nobody chose.
                    self.scroll_block = None;
                }
            }
        }
    }

    /// Follows the lines around a line of the core, which an open search view shows. The view
    /// takes the lines that changed. It closes when the core closed its lines: after a new
    /// journal, or when its world left. A failed call gives a warning, which an open search view
    /// shows too.
    fn follow_search(&mut self, last: &Snapshot) {
        let around = self.seen.around;
        if let Some(view) = self.modal.as_mut().and_then(Modal::search_view_mut) {
            match around {
                None => self.modal = None,
                Some(around) if last.around != Some(around) => {
                    view.set_lines(&self.core.around_page(None, LINES_MAX), around);
                }
                Some(_) => {}
            }
        }
        if self.seen.search_failed
            && let Some(reason) = self.core.take_search_failure()
        {
            let warning = format!("the search failed: {reason}");
            self.say(Level::Warning, &warning, false);
            if let Some(view) = self.modal.as_mut().and_then(Modal::search_view_mut) {
                view.fail(warning);
            }
        }
    }

    /// Closes the lines around a line of the core, if no search view shows them.
    pub(crate) fn end_search(&mut self) {
        let shows = self.modal.as_ref().and_then(Modal::search_view).is_some();
        if !shows && self.seen.around.is_some() {
            self.core.around_close();
            self.sync();
        }
    }

    /// This model with `zone` as the time zone of the times that it shows.
    #[must_use]
    pub fn with_time_zone(mut self, zone: TimeZone) -> Self {
        self.zone = zone;
        self.draw_panes();
        self
    }

    /// Leaves arrange mode or the drag whose edit the core ended. A press on a border that moved
    /// nothing goes with the layout of the press.
    fn follow_edit(&mut self, last: &Snapshot) {
        if self.edit.is_some() && self.edit != self.seen.edit.map(|edit| edit.id) {
            self.edit = None;
            self.edits.end();
        } else if last.layout.layout != self.seen.layout.layout {
            self.edits.forget_still_drag();
        }
    }

    /// Follows a change of the current world to another world, or to no world. Each edit, the
    /// matches, the completion menu, the history search, the search view and the draft list belong
    /// to the world that was current. With `first`, there was no current world, so the text of each
    /// loose editor moves into the editor of the current world.
    fn follow_focus(&mut self, first: bool) {
        self.edits.end();
        self.editors.completion_mut().edited();
        if self.modal.as_ref().is_some_and(|modal| {
            modal.menu().is_some()
                || modal.search().is_some()
                || modal.search_view().is_some()
                || modal.draft_list().is_some()
        }) {
            self.modal = None;
        }
        if first && let Some(world) = self.seen.focus {
            self.editors.give_to(world, &self.caps);
        }
    }

    /// The end of a load. No step of a sequence stays, so no key of the load acts together with a
    /// later key. After dropped text, it warns and holds the next send of the
    /// editor in focus, so the rest of a cut line does not go to a world at the first send.
    fn end_load(&mut self) {
        self.keys.end_sequence();
        if std::mem::take(&mut self.dropped) {
            let editor = self
                .seen
                .focus
                .map(|world| PaneKey::new(Owner::of(Some(world)), self.input_block()));
            self.editors.hold(editor);
            self.say(
                Level::Warning,
                "typed text was dropped during the load, check the line before you send it",
                true,
            );
        }
    }

    /// Puts each returned text into the editor of its world, with the cursor at its start. An open
    /// history search of the world lists the new history.
    fn take_returned(&mut self) {
        if self.seen.returned.is_empty() {
            return;
        }
        // The world can be one that left the list, so its editor comes from the returned text.
        let mut editors = BTreeMap::new();
        let mut held = Vec::new();
        for each in &self.seen.returned {
            let block = self.editors.input_in(&each.editors);
            let places = each.bound.iter().cloned().map(Some);
            for bound in std::iter::once(None).chain(places) {
                let key = returned_key(each.world, &block, bound.as_ref());
                let state = self.editors.get(&key);
                let text = state.map_or_else(String::new, EditorState::text);
                held.push(Held {
                    world: each.world,
                    bound,
                    text,
                });
            }
            editors.insert(each.world, block);
        }
        let returned = self.core.take_returned(held);
        if returned.is_empty() {
            return;
        }
        for back in &returned {
            if let Some(block) = editors.get(&back.world) {
                let key = returned_key(back.world, block, back.bound.as_ref());
                self.editors
                    .at(key, &self.caps)
                    .set_text_at_start(&back.text);
            }
        }
        if self
            .seen
            .focus
            .is_some_and(|focus| returned.iter().any(|back| back.world == focus))
        {
            self.follow_history();
        }
        self.sync();
    }

    /// What this client showed: the last snapshot, the block in front of the pane that has the
    /// scroll keys, and the editor with the input focus. Each command and each send takes this
    /// value, because [`Snapshot::seen`] alone names neither.
    pub(crate) fn seen_now(&self) -> Seen {
        Seen {
            scroll: geometry::scroll_front(self),
            editor: Some(self.input_block()),
            ..self.seen.seen()
        }
    }

    /// Runs `command` in the core, on what this client showed.
    pub(crate) fn run(&mut self, command: Command) {
        self.core.run(self.seen_now(), command);
        self.sync();
    }

    /// Adds the notice `text` of `level` of the current world, or of no world. With `keep`, its
    /// line comes back after a Reset of the journal.
    pub(crate) fn say(&mut self, level: Level, text: &str, keep: bool) {
        self.core.say(level, text.to_owned(), keep);
        self.sync();
    }

    /// Starts an edit of the layout, unless one runs. Gives whether an edit of this client runs
    /// then.
    pub(crate) fn begin_edit(&mut self, kind: EditKind) -> bool {
        if self.edit.is_none() {
            self.edit = self.core.begin_edit(kind);
            self.sync();
        }
        self.edit.is_some()
    }

    /// Starts the edit of the drag at its first move. The core can have a newer state than the one
    /// of the press. If the drag ended with that state, or if it moves a border of an older layout,
    /// the edit ends with no change and the drag goes.
    pub(crate) fn begin_drag(&mut self) {
        let pressed = self.seen.layout.layout.clone();
        if self.edit.is_none()
            && self.begin_edit(EditKind::Drag)
            && (self.edits.drag().is_none() || self.seen.layout.layout != pressed)
        {
            self.edits.end();
            self.end_edit(false);
        }
    }

    /// Puts `layout` on the screen and saves nothing: a step of a drag, or of arrange mode.
    pub(crate) fn show_edit(&mut self, layout: Layout) {
        if let Some(edit) = self.edit {
            let renames = self.edits.arrange().map(|mode| mode.renames().to_vec());
            self.core
                .show_edit(edit, layout, renames.unwrap_or_default());
            self.sync();
        }
    }

    /// Ends the edit of the layout. With `save`, the server gets the layout, if the edit changed
    /// it. Otherwise the layout from before the edit comes back, or the one of the last save while
    /// the edit ran.
    pub(crate) fn end_edit(&mut self, save: bool) {
        if let Some(edit) = self.edit.take() {
            self.core.end_edit(edit, save);
            self.sync();
        }
    }

    /// The names of the layouts of the last list of the layouts. Before the first list, they
    /// are the names of the built-in layouts.
    #[must_use]
    pub fn layout_names(&self) -> &[String] {
        &self.seen.layout.names
    }

    /// True if a late answer gave mode 2027 as set before the probe, so the client leaves the
    /// mode on at exit.
    #[must_use]
    pub const fn keeps_grapheme_mode(&self) -> bool {
        self.late.keeps_grapheme_mode()
    }

    /// This model with `keymap` in place of the keymap of the modal context.
    #[must_use]
    pub fn with_modal_keymap(mut self, keymap: Keymap) -> Self {
        self.keys.set_keymap(KeyContext::Modal, keymap);
        self
    }

    /// The steps of the key sequence that waits for its next key, empty with no wait.
    #[must_use]
    pub fn waiting(&self) -> &[mu_config::Step] {
        self.keys.waiting()
    }

    /// The keymap of the panes.
    #[must_use]
    pub const fn keymap(&self) -> &Keymap {
        self.keys.keymap(KeyContext::Panes)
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
        self.keys.set_keymap(KeyContext::Panes, keymap);
        self
    }

    /// The name of the current world.
    #[must_use]
    pub fn focused(&self) -> Option<&str> {
        self.seen.focused().map(|world| world.name.as_str())
    }

    /// The names of the worlds that are not gone, in their order.
    #[must_use]
    pub fn world_names(&self) -> Vec<&str> {
        self.seen
            .worlds
            .iter()
            .map(|world| world.name.as_str())
            .collect()
    }

    /// Whether the screen changes with the clock. That is so while the layout or the draft list
    /// shows a time. The core gives a change when a notice goes.
    pub(crate) fn needs_tick(&self) -> bool {
        self.shows_a_time() || self.modal.as_ref().and_then(Modal::draft_list).is_some()
    }

    /// The info notice that the segment `notice` shows now.
    pub(crate) const fn status_notice(&self) -> Option<&NoticeInfo> {
        self.seen.status.as_ref()
    }

    /// Whether the alert bar shows now.
    #[must_use]
    pub fn shows_an_alert(&self) -> bool {
        self.alert_bar().is_some()
    }

    /// What the alert bar shows now, as a level and a text: the alert of the core.
    pub(crate) fn alert_bar(&self) -> Option<(Level, &str)> {
        let alert = &self.seen.alert.as_ref()?.notice;
        Some((alert.level, &alert.text))
    }

    /// What a quit loses now.
    pub(crate) fn losses(&self) -> Losses {
        Losses {
            lines: usize::try_from(self.seen.unsent).unwrap_or(usize::MAX),
            draft: self.loses_a_draft(),
        }
    }

    /// Whether the layout on the screen shows a time, so that the screen changes with the
    /// clock.
    fn shows_a_time(&self) -> bool {
        let configuration = &self.seen.configuration;
        self.layout()
            .names_of(BlockKind::Statusline)
            .next()
            .is_some()
            && configuration
                .left
                .iter()
                .chain(&configuration.right)
                .any(|segment| segment.is_time())
    }

    /// The layout on the screen: the layout of the current world.
    #[must_use]
    pub const fn layout(&self) -> &Layout {
        &self.seen.layout.layout
    }

    /// The name of the layout on the screen.
    #[must_use]
    pub fn layout_name(&self) -> &str {
        &self.seen.layout.name
    }

    /// The name of the editor with the input focus.
    #[must_use]
    pub fn input_block(&self) -> BlockName {
        self.editors
            .input_in(self.layout().names_of(BlockKind::Editor))
    }

    /// The text of the editor with the input focus, with an LF between each two lines.
    #[must_use]
    pub fn input(&self) -> String {
        self.editor(&self.input_block())
            .map_or_else(String::new, EditorState::text)
    }

    /// The state of the editor `block` of the current world, or of no world when there is no
    /// current world.
    #[must_use]
    pub fn editor(&self, block: &BlockName) -> Option<&EditorState> {
        self.editors.get(&self.editor_key(self.seen.focus, block))
    }

    /// The key of the text of the editor `block` of `world`. A bound editor of the current world
    /// has one key for each target, and the text of a conversation belongs to its world.
    pub(crate) fn editor_key(&self, world: Option<WorldId>, block: &BlockName) -> PaneKey {
        let bound = self
            .seen
            .targets
            .get(block)
            .filter(|_| world == self.seen.focus);
        let Some(target) = bound else {
            return PaneKey::new(Owner::of(world), block.clone());
        };
        let owner = match target {
            Target::Conversation(conversation) => Some(conversation.world),
            Target::Missing | Target::All => world,
        };
        PaneKey {
            tab: Some(target.tab_key()),
            ..PaneKey::new(Owner::of(owner), block.clone())
        }
    }

    /// The editor `block` of `world`, made if it does not exist yet.
    pub(crate) fn editor_of(
        &mut self,
        world: Option<WorldId>,
        block: &BlockName,
    ) -> &mut EditorState {
        let key = self.editor_key(world, block);
        self.editors.at(key, &self.caps)
    }

    /// The editor with the input focus: of the current world, or of no world when there is no
    /// current world.
    pub(crate) fn pose(&mut self) -> &mut EditorState {
        let block = self.input_block();
        self.editor_of(self.seen.focus, &block)
    }

    /// The text of the editor of `world` that has the input focus in the layout of that world,
    /// or `None` for a world that does not show.
    #[must_use]
    pub fn input_of(&self, world: &str) -> Option<String> {
        let world = self.seen.world(world)?;
        let text = self.text_of(Some(world.id), &self.editors.input_in(&world.editors));
        Some(text.unwrap_or_default())
    }

    /// The text of the editor `block` of `world`, or `None` for an editor with no state yet.
    #[must_use]
    pub fn text_of(&self, world: Option<WorldId>, block: &BlockName) -> Option<String> {
        self.editors
            .get(&self.editor_key(world, block))
            .map(EditorState::text)
    }

    /// The pane whose lines show for the `output` `block` of the current world: the pane of the tab
    /// in front, or the pane of the output when it has no tabs.
    #[must_use]
    pub fn pane_of_block(&self, block: &BlockName) -> Option<PaneId> {
        self.seen.pane_of(block).map(|pane| self.shown(pane))
    }

    /// The tabs of the pane of the `output` `block` of the current world, with the tab `all` first,
    /// or none for an output with no group or with no line yet.
    #[must_use]
    pub fn tabs_of_block(&self, block: &BlockName) -> &[TabInfo] {
        let pane = self.seen.pane_of(block);
        let info = self.seen.panes.iter().find(|info| Some(info.id) == pane);
        info.map_or(&[], |info| &info.tabs)
    }

    /// The pane whose lines show for the pane `id`: the pane of its tab in front, or `id` for a
    /// pane with no tabs.
    fn shown(&self, id: PaneId) -> PaneId {
        let info = self.seen.panes.iter().find(|info| info.id == id);
        let front = info.and_then(|info| info.tabs.iter().find(|tab| tab.front));
        front.map_or(id, |tab| tab.pane)
    }

    /// Whether a bound editor of the `output` `block` holds unsent text for `tab`, which is not
    /// in front.
    pub(crate) fn holds_text_for(&self, block: &BlockName, tab: &TabInfo) -> bool {
        let Some(persons) = tab.persons.as_ref().filter(|_| !tab.front) else {
            return false;
        };
        let Some(world) = tab.world.or(self.seen.focus) else {
            return false;
        };
        let editors = self.layout().editors().iter();
        let mut bound = editors
            .filter(|(editor, output)| *output == block && self.seen.targets.contains_key(*editor));
        bound.any(|(editor, _)| {
            let key = PaneKey {
                tab: Some(persons_key(persons)),
                ..PaneKey::new(Owner::World(world), editor.clone())
            };
            let state = self.editors.get(&key);
            state.is_some_and(|state| !state.draft_text().is_empty())
        })
    }

    /// The theme of the chrome.
    #[must_use]
    pub fn theme(&self) -> &Theme {
        &self.theme
    }

    /// The ratatui style of `part` of the chrome, for the colors of the terminal.
    pub(crate) fn part(&self, part: Part) -> ratatui::style::Style {
        crate::theme::style(self.theme.style(part), self.caps.truecolor)
    }

    /// The fields that `part` of the chrome adds to the cells under it, for the colors of the
    /// terminal.
    pub(crate) fn added(&self, part: Part) -> ratatui::style::Style {
        crate::theme::patch(self.theme.style(part), self.caps.truecolor)
    }

    /// The text of a notice of `level` after the leader of its part.
    pub(crate) fn led(&self, level: Level, text: &str) -> String {
        led(&self.theme, part_of(level), mu_model::clean(text))
    }

    /// Wraps and draws every pane for a terminal with `caps`.
    pub(crate) fn set_caps(&mut self, caps: Caps) {
        self.caps = Arc::new(caps);
        self.draw_panes();
        self.editors.set_caps(&self.caps);
    }

    /// Whether the client has to ask for a picture of the last frame. The loop then gives the model
    /// a [`Msg::Drawn`](crate::update::Msg::Drawn).
    #[must_use]
    pub fn wants_pictures(&self) -> bool {
        self.caps.graphics && self.album.wants(self.now_ms)
    }

    /// Tells the core the panes of `at_newest`, if they changed.
    pub(crate) fn tell_shown(&mut self) {
        if self.at_newest != self.told {
            self.told.clone_from(&self.at_newest);
            self.core.shows(self.told.clone());
        }
    }

    /// Asks the core for the pictures of the last frame that need a request.
    pub(crate) fn ask_pictures(&mut self) {
        if self.wants_pictures() {
            self.album.ask(&self.core, self.now_ms);
            self.panes.set_pictures(self.album.pictures());
        }
    }

    /// Takes the answers for pictures from the core. Gives the effects that bring the terminal to
    /// the new state.
    pub(crate) fn take_pictures(&mut self) -> Vec<Effect> {
        let answers = self.core.take_pictures();
        if answers.is_empty() {
            return Vec::new();
        }
        let mut effects = Vec::new();
        for answer in answers {
            effects.extend(self.album.take(answer, self.now_ms));
        }
        for effect in &effects {
            if matches!(effect, Effect::TransmitImage { .. }) {
                self.late.sent();
            }
        }
        self.panes.set_pictures(self.album.pictures());
        effects
    }

    /// Takes the notifications from the core. Gives an effect for each one that rings the bell or
    /// shows on the desktop.
    pub(crate) fn take_notifications(&mut self) -> Vec<Effect> {
        let mut effects = Vec::new();
        for notification in self.core.take_notifications() {
            self.notified += u64::from(notification.ways.has(Way::Desktop));
            let bytes = notify::bytes(&notification, self.desktop, self.notified);
            if !bytes.is_empty() {
                effects.push(Effect::Notify(bytes));
            }
        }
        effects
    }

    /// Takes the error `message` of the terminal for the picture `id`.
    pub(crate) fn refuse_picture(&mut self, id: u32, message: &str) {
        self.album.refuse(id, message);
        self.panes.set_pictures(self.album.pictures());
    }

    /// Draws the chrome with `theme`. [`Self::draw_panes`] gives it to the panes.
    pub(crate) fn set_theme(&mut self, theme: Theme) {
        self.theme = Arc::new(theme);
    }

    /// Draws each pane with the theme, the configuration and the terminal of now.
    pub(crate) fn draw_panes(&mut self) {
        self.panes.draw_with(&self.look(), &self.caps);
    }

    /// What each pane needs to draw a line.
    fn look(&self) -> Look {
        Look {
            theme: Arc::clone(&self.theme),
            truecolor: self.caps.truecolor,
            dividers: self.seen.configuration.dividers,
            zone: self.zone.clone(),
        }
    }

    /// The state of the pane `id`.
    #[must_use]
    pub fn pane(&self, id: PaneId) -> Option<&PaneState> {
        self.panes.get(id)
    }

    /// The pane of the current world, or of no world when there is no current world, as the
    /// snapshot names it.
    #[must_use]
    pub fn focused_pane(&self) -> Option<PaneId> {
        self.seen.world_pane().map(|pane| self.shown(pane))
    }
}
