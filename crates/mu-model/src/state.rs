//! The state of the core, as a machine with no I/O: [`State::step`] takes an input at a time of the
//! clock, changes the state, and adds effects and changes to the outbox. Each call of the core
//! does the same for a command of the client.
//!
//! The folder `state` holds one sub-model for each file. A sub-model keeps its fields private, so
//! only its own methods change it.

use std::collections::{BTreeMap, HashSet};

use jiff::tz::TimeZone;
use mu_client::{
    ClientEvent, ConfigFollow, NamedWorld, OpenedSurface, PresenceState, Surface, WorldId,
};
use mu_config::layout::{BlockKind, BlockName, Group, Layout};
use mu_config::pattern::{RuleError, Watch};
use mu_config::stream::StreamName;
use mu_config::{Echo, SurfaceName};
use mu_proto::{GetClientConfigResponse, LineStyles};

use crate::drive::Taken;
use crate::edge::{
    AlertInfo, CLIENT_OWNER, Configuration, EditKind, EntryInfo, LayoutId, LayoutInfo, Level,
    LineKind, NoticeInfo, Notification, Owner, Page, PaneId, PaneInfo, PaneKey, ReturnedFor,
    Snapshot, StatePart, TabKey, TabPart, WorldInfo,
};
use crate::input::{Effect, Input};
use crate::key::{key_of, world_block};
use crate::load::Load;
use crate::outbox::Outbox;
use crate::state::renames::Rename;

pub(crate) mod dividers;
pub(crate) mod drafts;
pub(crate) mod fill;
pub(crate) mod layout_set;
pub(crate) mod layout_writes;
pub(crate) mod line_styles;
pub(crate) mod lines;
pub(crate) mod notices;
pub(crate) mod notify;
pub(crate) mod paced;
pub(crate) mod pictures;
pub(crate) mod renames;
pub(crate) mod search;
pub(crate) mod session;
pub(crate) mod sight;
mod streams;
pub(crate) mod tabs;
#[cfg(test)]
mod tests;

use dividers::Links;
use drafts::Drafts;
use fill::{Fills, TypedQueue};
use layout_set::LayoutSet;
use layout_writes::LayoutWrites;
use lines::{NewLine, Panes};
use notices::{Notices, Outputs, Shown};
use notify::NotifyQueue;
use paced::PacedSends;
use pictures::Pictures;
use search::Searches;
use session::{Inserted, Session, World};
use sight::{Kind, Sight, is_visible};
use tabs::Tabs;

/// The text `1 line` or `<count> lines`.
#[must_use]
pub fn line_count(count: usize) -> String {
    if count == 1 {
        "1 line".to_owned()
    } else {
        format!("{count} lines")
    }
}

/// The state of the core.
#[derive(Debug)]
pub(crate) struct State {
    /// The worlds, the focus, the sends and the list of the worlds.
    pub(crate) session: Session,
    /// The connection of each world, for the boundaries between the lines.
    pub(crate) links: Links,
    /// What the person saw of each world.
    pub(crate) sight: Sight,
    /// The paced sends of the worlds.
    pub(crate) paced: PacedSends,
    /// The output panes and their lines.
    pub(crate) panes: Panes,
    /// The names of the streams of the lines, seen last.
    pub(crate) streams: streams::SeenStreams,
    /// The tabs of the panes of the outputs with a group.
    pub(crate) tabs: Tabs,
    /// The layouts, the block in front of each stack, and the edit of the layout.
    pub(crate) layouts: LayoutSet,
    /// The saves and the choices of a layout that the server did not answer yet.
    pub(crate) writes: LayoutWrites,
    /// The notices of the client.
    pub(crate) notices: Notices,
    /// The lines that wait to notify the person.
    pub(crate) notify: NotifyQueue,
    /// The notifications that the client did not take yet, oldest first.
    pub(crate) notifications: Vec<Notification>,
    /// The calls for pictures and their answers.
    pub(crate) pictures: Pictures,
    /// The drafts of the editors.
    pub(crate) drafts: Drafts,
    /// The search of the journal, the lines around a line, and their call.
    pub(crate) searches: Searches,
    /// The fills of the histories from the journal, and the `typed` events of each world.
    pub(crate) fills: Fills,
    /// The calls that record the typed texts, and the texts that wait. A Reset keeps them.
    pub(crate) typed: TypedQueue,
    /// The store hashes of the configuration, and the retry of its fetch.
    pub(crate) follow: ConfigFollow,
    /// The configuration that the state applied last.
    pub(crate) configuration: Configuration,
    /// Whether the next configuration applies whole, also with the revision of the last one: the
    /// state applied none yet, or the server took a save since then.
    pub(crate) owes_configuration: bool,
    /// The notices of that configuration.
    pub(crate) config_notices: Vec<String>,
    /// How the echo line of a send shows.
    pub(crate) echo: Echo,
    /// Whether text of a game can blink.
    pub(crate) game_blink: bool,
    /// The load of the journal that runs.
    pub(crate) load: Option<Load>,
    /// The count of the loads that ended the edits of the client.
    pub(crate) loads: u64,
    /// The entries of the client.
    pub(crate) entries: Vec<EntryInfo>,
    /// The name of this device, which starts the name of a new layout. Empty until the server gives
    /// it.
    pub(crate) device: String,
    /// The surface of this client, or why it runs none.
    pub(crate) surface: Result<Surface, String>,
    /// The name of the surface of this client, if another client runs it now.
    pub(crate) lost_surface: Option<String>,
    /// The world that takes the focus at the end of the first list, if the list holds it.
    pub(crate) last_world: Option<WorldId>,
    /// The time of the clock at this step, in milliseconds since the Unix epoch.
    pub(crate) now: i64,
    pub(crate) outbox: Outbox,
    /// The parts of the state as the last change left them, with no pane.
    seen: Snapshot,
}

impl State {
    /// A state at the time `now` with the configuration `configuration` and the worlds `known`,
    /// where the last current world of `surface` is the current world, or else the first one. With no
    /// `known`, the state waits for its first list of the worlds, and asks for it. With no
    /// `surface`, the state holds why the client runs none. The dates of the lines are in `zone`.
    pub(crate) fn new(
        zone: TimeZone,
        configuration: Option<GetClientConfigResponse>,
        known: Option<Vec<NamedWorld>>,
        surface: Result<OpenedSurface, String>,
        now: i64,
    ) -> Self {
        let new_surface = new_surface(&surface);
        let last_world = surface.as_ref().ok().and_then(|opened| opened.last_world);
        let session = if known.is_some() {
            Session::new()
        } else {
            Session::starting()
        };
        let layouts = LayoutSet::new();
        let seen = Snapshot {
            revision: 0,
            worlds: Vec::new(),
            listing: false,
            list_failure: None,
            lost: None,
            unsent: 0,
            focus: None,
            moves: Vec::new(),
            layout: layout_info(&layouts, None),
            layout_id: LayoutId::NONE,
            targets: BTreeMap::new(),
            world_block: world_block(layouts.of(None), |blocks| layouts.front_of(blocks)),
            edit: None,
            panes: Vec::new(),
            streams: Vec::new(),
            status: None,
            alert: None,
            load: None,
            loads: 0,
            configuration: Configuration::default(),
            returned: Vec::new(),
            pictures: 0,
            notifications: 0,
            drafts_found: 0,
            drafts_waiting: 0,
            unsaved_drafts: HashSet::new(),
            search: None,
            around: None,
            search_failed: false,
            lost_surface: None,
        };
        let mut state = Self {
            session,
            links: Links::new(zone),
            sight: Sight::new(now),
            paced: PacedSends::default(),
            panes: Panes::new(),
            streams: streams::SeenStreams::default(),
            tabs: Tabs::default(),
            layouts,
            writes: LayoutWrites::default(),
            notices: Notices::default(),
            notify: NotifyQueue::default(),
            notifications: Vec::new(),
            pictures: Pictures::default(),
            drafts: Drafts::default(),
            searches: Searches::default(),
            fills: Fills::default(),
            typed: TypedQueue::default(),
            follow: ConfigFollow::new(),
            configuration: Configuration::default(),
            owes_configuration: true,
            config_notices: Vec::new(),
            echo: Echo::default(),
            game_blink: false,
            load: None,
            loads: 0,
            entries: Vec::new(),
            device: String::new(),
            surface: surface.map(|opened| opened.surface),
            lost_surface: None,
            last_world,
            now,
            outbox: Outbox::default(),
            seen,
        };
        if let Some(reply) = configuration {
            state.apply(reply);
        }
        match known {
            None => state.outbox.effect(Effect::ListWorlds),
            Some(worlds) => {
                for world in worlds {
                    state.world(world.id(), world.name());
                }
                // The first world that came in took the focus, and a later one can go before it.
                let first = state.session.shown().map(|(index, _)| index).next();
                if let Some(first) = first {
                    state.first_focus(first);
                }
            }
        }
        if let Some(name) = new_surface {
            state.notice(Level::Info, &format!("new surface {name}"));
        }
        state.make_world_pane();
        state.seen = state.parts();
        // The first snapshot holds all of this, so it is no change.
        state.outbox.forget_changes();
        state
    }

    /// Takes `input` at the time `now`.
    pub(crate) fn step(&mut self, input: Input, now: i64) {
        let loaded = self.load.is_some();
        // An event marks the parts that it touches, so a line costs no comparison of the state.
        let is_event = matches!(input, Input::Event(ClientEvent::Event(_)));
        if !is_event {
            self.gather_load();
        }
        self.move_clock(now);
        self.take(input);
        if !is_event {
            self.mark_all();
        }
        match (loaded, self.load.is_some()) {
            (true, true) if is_event => self.outbox.gather(),
            (true, false) => {
                self.outbox.mark(StatePart::Load);
                self.flush(Outbox::flush_load);
            }
            _ => self.flush(Outbox::flush),
        }
    }

    /// Runs `act`, a call of the client at the time `now`.
    pub(crate) fn call<T>(&mut self, now: i64, act: impl FnOnce(&mut Self) -> T) -> T {
        self.gather_load();
        self.move_clock(now);
        let result = act(self);
        self.mark_all();
        self.flush(Outbox::flush);
        result
    }

    /// Gathers each part that the events of a load changed. So the change of a command during the
    /// load names only what the command changes.
    fn gather_load(&mut self) {
        if self.load.is_some() {
            self.mark_all();
            self.flush(Outbox::gather_changed);
        }
    }

    /// Moves the clock to `now`, and shows the notifications that are due. If the time of a notice
    /// ended, the change goes out also while a journal loads.
    fn move_clock(&mut self, now: i64) {
        // A clock that goes back can bring a notice back.
        let due = now < self.now || self.next_end().is_some_and(|end| end <= now);
        // No time of a waiting line is after the clock, so only a clock that goes back changes one.
        if now < self.now {
            self.notify.follow_clock(now);
        }
        self.now = now;
        self.sight.follow_clock(now);
        if due {
            self.notify_due();
            self.outbox.mark(StatePart::Notices);
            if self.load.is_some() {
                self.flush(Outbox::flush);
            }
        }
    }

    /// Marks each part that is no pane. [`Self::flush`] then finds the ones that differ.
    fn mark_all(&mut self) {
        for part in [
            StatePart::Worlds,
            StatePart::Focus,
            StatePart::Layout,
            StatePart::Edit,
            StatePart::Notices,
            StatePart::Load,
            StatePart::Configuration,
            StatePart::Returned,
            StatePart::Pictures,
            StatePart::Notifications,
            StatePart::Drafts,
            StatePart::Search,
            StatePart::Around,
            StatePart::Surface,
        ] {
            self.outbox.mark(part);
        }
    }

    /// Ends a step with `end`, which gets the parts of the step that differ from the last change.
    fn flush(&mut self, end: impl FnOnce(&mut Outbox, &dyn Fn(StatePart) -> bool)) {
        // A client reads the lines of a load from a page after it, so a load matches no line.
        if self.load.is_none() {
            self.style_new_lines();
        }
        if self.outbox.is_marked(StatePart::Layout) {
            self.make_world_pane();
        }
        if self.outbox.has_parts() {
            let now = self.parts();
            let seen = std::mem::replace(&mut self.seen, now);
            end(&mut self.outbox, &|part| differs(part, &seen, &self.seen));
        } else {
            end(&mut self.outbox, &|_| false);
        }
    }

    /// Lays the styles of the rules over the lines of this step. The time of the matches adds up
    /// until [`Self::take_out`].
    fn style_new_lines(&mut self) {
        let Self {
            session,
            panes,
            outbox,
            ..
        } = self;
        let lines = outbox
            .lines_mut()
            .filter_map(|(pane, line)| Some((panes.game(pane, line.number)?, line)));
        let failed = line_styles::lay(&mut Watch, line_styles::Of::NewLines, session, lines);
        self.rules_failed(failed);
    }

    /// Shows a warning for each error of `failed`, whose rules are off now, and marks the panes of
    /// each world with an error.
    fn rules_failed(&mut self, failed: Vec<(WorldId, Vec<RuleError>)>) {
        for (world, errors) in failed {
            self.restyle(world);
            for error in errors {
                self.warn_of_rule(world, &error.text);
            }
        }
    }

    /// Marks each pane that can hold a line of `world`, because the rules give its lines other
    /// styles.
    fn restyle(&mut self, world: WorldId) {
        for pane in self.panes.restyle(world) {
            self.outbox.mark(StatePart::Pane(pane));
        }
    }

    /// Shows the warning `text` about a style rule of `world`.
    fn warn_of_rule(&mut self, world: WorldId, text: &str) {
        let name = self.session.name_of(world).unwrap_or_default();
        let text = format!("{name}: {text}");
        self.keep_notice(Owner::World(world), Level::Warning, &text);
    }

    /// Takes the style rules `listed` of `world` from a list of the worlds.
    pub(crate) fn learn_styles(&mut self, world: WorldId, listed: LineStyles) {
        let Some(index) = self.session.find(world) else {
            return;
        };
        let Some(unread) = self.session.at_mut(index).styles_mut().learn(listed) else {
            return;
        };
        self.restyle(world);
        for text in unread {
            self.warn_of_rule(world, &text);
        }
    }

    /// The time of the next end of a notice, or of the next notification. While a journal loads, no
    /// notification comes, so its time does not count.
    pub(crate) fn next_end(&self) -> Option<i64> {
        let due = self.notify.next_due().filter(|_| self.load.is_none());
        self.notices.next_end(self.now).into_iter().chain(due).min()
    }

    /// Shows the notification of each world that is due. While a journal loads, the lines wait.
    pub(crate) fn notify_due(&mut self) {
        if self.load.is_some() {
            return;
        }
        let name_of = |world| self.session.name_of(world).unwrap_or_default().to_owned();
        let due = self
            .notify
            .take_due(self.now, self.configuration.notify, name_of);
        for notification in due {
            if notification.ways.notice {
                self.show_notification(&notification);
            }
            self.notifications.push(notification);
            self.outbox.mark(StatePart::Notifications);
        }
    }

    /// Shows the way `notice` of `notification`: the name of the world and the text in the
    /// statusline, with each current world, and the text in each output that names the stream
    /// `notices`.
    fn show_notification(&mut self, notification: &Notification) {
        let body = notification.body();
        let text = format!("{}: {body}", notification.name);
        self.notices
            .place(&Owner::Client, Level::Info, &text, self.now);
        self.outbox.mark(StatePart::Notices);
        let owner = Owner::World(notification.world);
        let keys = route_notice(&self.layouts, &self.session, &owner, Outputs::Naming);
        let panes = self.add_line_to(keys, &owner, Level::Info, &body);
        self.notices
            .keep_notification(notification.world, &body, panes);
    }

    /// The present state, with the number of the last change.
    pub(crate) fn snapshot(&mut self) -> Snapshot {
        let layout_id = self.layout_id();
        let grouped: Vec<(PaneId, PaneKey)> = self
            .panes
            .iter()
            .filter(|(_, key, ..)| key.tab.is_none() && self.group_of(key).is_some())
            .map(|(id, key, ..)| (id, key.clone()))
            .collect();
        for (id, key) in &grouped {
            self.tabs.of(key, *id);
        }
        Snapshot {
            revision: self.outbox.close(),
            layout_id,
            targets: self.targets(),
            panes: self
                .panes
                .iter()
                .map(|(id, key, bounds, styles)| PaneInfo {
                    id,
                    key: key.clone(),
                    bounds,
                    styles,
                    tabs: self
                        .tabs
                        .get(key)
                        // A shared pane can hold the tabs of the layout of another world.
                        .filter(|_| key.tab.is_none() && self.group_of(key).is_some())
                        .map_or_else(Vec::new, |tabs| {
                            tabs.infos(|world| tab_lead(self.session.name_of(world)))
                        }),
                })
                .collect(),
            ..self.parts()
        }
    }

    /// The id of the layout on the screen. A new id drops the tabs of each pane whose output
    /// changed or left the layout, with their lines.
    pub(crate) fn layout_id(&mut self) -> LayoutId {
        self.layout_id_after(&[])
    }

    /// [`Self::layout_id`] after the renames of blocks `renames`, which keep the tabs of each
    /// renamed output whose table stays.
    pub(crate) fn layout_id_after(&mut self, renames: &[Rename]) -> LayoutId {
        let world = self.session.focused().map(World::name);
        let id = self.layouts.stamp(world);
        let (dropped, alls) = self.tabs.keep_layout(id, self.layouts.of(world), renames);
        for pane in dropped {
            self.panes.remove(pane);
        }
        for pane in alls {
            self.outbox.mark(StatePart::Pane(pane));
        }
        id
    }

    /// The group of the output of the pane `key`, by the layout of its world, or of the current
    /// world for a pane of no world or of a set of worlds.
    pub(crate) fn group_of(&self, key: &PaneKey) -> Option<Group> {
        let world = key.owner.world().or_else(|| self.focused());
        self.layouts.of(self.name_of(world)).table(&key.block).group
    }

    /// The sets of streams of the lines of the current world.
    pub(crate) fn stream_sets(&self) -> Vec<Vec<StreamName>> {
        self.focused()
            .map_or_else(Vec::new, |world| self.streams.sets_of(world))
    }

    /// The present state with no pane, no number and no id of the layout.
    fn parts(&self) -> Snapshot {
        let focused = self.focused();
        let name = self.focused_name();
        let shown = |shown: &Shown| NoticeInfo {
            level: shown.level(),
            text: shown.text().to_owned(),
        };
        Snapshot {
            revision: 0,
            worlds: self
                .session
                .shown()
                .map(|(_, world)| self.world_info(world))
                .collect(),
            listing: self.session.first_list(),
            list_failure: self.session.list_failure().map(str::to_owned),
            lost: self.session.lost().map(str::to_owned),
            unsent: count(
                self.session.sends().len() + self.paced.kept_of_all() + self.paced.left_of_all(),
            ),
            focus: focused,
            moves: self.session.moves(),
            layout: layout_info(&self.layouts, name),
            layout_id: LayoutId::NONE,
            targets: BTreeMap::new(),
            world_block: self.world_block(name),
            edit: self.layouts.edit(),
            panes: Vec::new(),
            streams: self.streams.sorted(),
            status: self.notices.status(focused, self.now).map(shown),
            alert: self
                .notices
                .alert(focused, self.now)
                .map(|alert| AlertInfo {
                    id: alert.id(),
                    notice: shown(alert.shown()),
                }),
            load: self.load.as_ref().map(Load::info),
            loads: self.loads,
            configuration: self.configuration.clone(),
            returned: self
                .session
                .returned()
                .into_iter()
                .map(|world| ReturnedFor {
                    world,
                    name: self.session.name_of(world).unwrap_or_default().to_owned(),
                    editors: self.plain_editors_of(world),
                    bound: self.session.returned_places(world),
                })
                .collect(),
            pictures: count(self.pictures.waiting()),
            notifications: count(self.notifications.len()),
            drafts_found: count(self.drafts.found()),
            drafts_waiting: count(self.drafts.waiting()),
            unsaved_drafts: self.drafts.unsaved_ids(),
            search: self.searches.search_info(),
            around: self.searches.around_info(),
            search_failed: self.searches.failed(),
            lost_surface: self.lost_surface.clone(),
        }
    }

    fn world_info(&self, world: &World) -> WorldInfo {
        WorldInfo {
            name: world.name().to_owned(),
            id: world.id(),
            unseen: self.has_mark(world.id()),
            state: world.state(),
            connected_ms: world.connected_ms(),
            sent_ms: world.sent_ms(),
            waiting: count(self.session.sends().waiting(world.id()) + self.paced.kept(world.id())),
            paced: self.paced.info(world.id()),
            listed: world.listed(),
            line_break: world.line_break().map(str::to_owned),
            editors: self.editors_of(world.id()),
        }
    }

    /// What the client tells the server about its use.
    pub(crate) fn presence(&self) -> PresenceState {
        self.sight.state(self.focused())
    }

    /// Whether `world` has the unseen mark, which the current world never has.
    pub(crate) fn has_mark(&self, world: WorldId) -> bool {
        self.focused() != Some(world) && self.sight.has_news(world)
    }

    /// Counts each event that the person can see now as seen, of `only` or of each world, and
    /// raises the read positions. While a journal loads, the client draws no pane and its events
    /// are not complete, so nothing changes.
    pub(crate) fn look(&mut self, only: Option<WorldId>) {
        if self.load.is_some() {
            return;
        }
        if self.sight.counts(self.now) {
            self.look_at_panes(only);
        }
        self.sight.raise(only);
    }

    /// Counts each event that a visible pane shows as seen, of `only` or of each world.
    fn look_at_panes(&mut self, only: Option<WorldId>) {
        let Self {
            sight,
            notify,
            panes,
            layouts,
            session,
            ..
        } = self;
        let keys: Vec<PaneKey> = sight
            .panes()
            .iter()
            .filter_map(|id| panes.key(*id).cloned())
            .collect();
        if keys.is_empty() {
            return;
        }
        let shows = |world, kind, streams: &[StreamName]| {
            let (routed, _) = route(layouts, session, Some(world), streams);
            is_visible(&keys, &routed, world, kind, streams)
        };
        sight.look(only, shows);
        notify.look(only, |world, streams, _| shows(world, Kind::Line, streams));
    }

    /// The editors of the layout of `world`, in the order of the plan.
    fn editors_of(&self, world: WorldId) -> Vec<BlockName> {
        let layout = self.layouts.of(self.session.name_of(world));
        layout.names_of(BlockKind::Editor).cloned().collect()
    }

    /// The editors of the layout of `world` that take a text that no bound editor sent, as
    /// [`ReturnedFor::editors`] says.
    fn plain_editors_of(&self, world: WorldId) -> Vec<BlockName> {
        let bound = self.layouts.of(self.session.name_of(world)).editors();
        let all = self.editors_of(world);
        if all.iter().all(|editor| bound.contains_key(editor)) {
            return all;
        }
        all.into_iter()
            .filter(|editor| !bound.contains_key(editor))
            .collect()
    }

    /// Takes out the effects, and the next change.
    pub(crate) fn take_out(&mut self) -> Taken {
        line_styles::start_passes(&mut self.session);
        Taken {
            effects: self.outbox.take_effects(),
            change: self.outbox.take_change(),
        }
    }

    /// The notices that a Reset keeps, oldest first.
    pub(crate) fn kept_notices(&self) -> Vec<NoticeInfo> {
        let kept = self.notices.kept().iter();
        kept.map(|kept| NoticeInfo {
            level: kept.level(),
            text: kept.text().to_owned(),
        })
        .collect()
    }

    /// The place of the open walk of the editors of `world` with no binding in their history.
    pub(crate) fn walk_place(&self, world: WorldId) -> Option<usize> {
        let world = self.session.at(self.session.find(world)?);
        world.history().walk_place(None)
    }

    /// A page of the pane `id`, as [`Panes::page`] gives it, with the styles of the rules. Also
    /// says whether a rule went off. Then the panes and the notices changed at the time `now`.
    pub(crate) fn page(
        &mut self,
        now: i64,
        id: PaneId,
        before: Option<u64>,
        count: u32,
    ) -> (Page, bool) {
        let mut page = self.panes.page(id, before, count);
        let Self { session, panes, .. } = self;
        let lines = page.lines.iter_mut();
        let lines = lines.filter_map(|line| Some((panes.game(id, line.number)?, line)));
        let failed = line_styles::lay(&mut Watch, line_styles::Of::Page, session, lines);
        let has_failed = !failed.is_empty();
        if has_failed {
            self.call(now, |state| state.rules_failed(failed));
        }
        (page, has_failed)
    }

    /// The current world.
    pub(crate) fn focused(&self) -> Option<WorldId> {
        self.session.focused().map(World::id)
    }

    /// The name of the current world.
    pub(crate) fn focused_name(&self) -> Option<&str> {
        self.session.focused().map(World::name)
    }

    /// The name of `world`, for the parts that read a name: the choice of a layout, a pattern of
    /// `worlds` and a text for the person. None for no world, and for a world that the session
    /// does not hold.
    pub(crate) fn name_of(&self, world: Option<WorldId>) -> Option<&str> {
        self.session.name_of(world?)
    }

    /// The layout on the screen: the layout of the current world.
    pub(crate) fn layout(&self) -> &Layout {
        self.layouts.of(self.focused_name())
    }

    /// Marks what a change of a layout can change: the layout on the screen, and the editors of a
    /// world.
    pub(crate) fn mark_layouts(&mut self) {
        self.outbox.mark(StatePart::Layout);
        self.outbox.mark(StatePart::Worlds);
        self.outbox.mark(StatePart::Edit);
    }

    /// The index of the world `id`, which this adds with the name `name` in its order, with the
    /// pane of the world, if the id is new. A new world takes the focus when no world has it, with
    /// the notices in its panes, and the focus stays on its world.
    pub(crate) fn world(&mut self, id: WorldId, name: &str) -> Inserted {
        let inserted = self.session.insert(id, name);
        if let Inserted::New(index) = inserted {
            self.outbox.mark(StatePart::Worlds);
            let key = self.pane_key(Some(id));
            self.pane_at(&key);
            if self.session.focus().is_none() {
                self.set_focus(index);
            }
        }
        inserted
    }

    /// Counts the start or the end of a visit of the current world.
    fn visit_focused(&mut self) {
        if let Some(world) = self.session.focused().map(World::id) {
            self.sight.visit(world);
        }
    }

    /// Gives the focus to the world at `index` and clears its unseen mark. If no world had the
    /// focus, each kept notice of no world becomes a notice of that world and goes into its panes.
    /// Until the first list ends, and for a world that is gone, it does nothing.
    pub(crate) fn set_focus(&mut self, index: usize) {
        if !self.session.takes_focus(index) {
            return;
        }
        let focus = self.session.focus();
        // An edit belongs to the layout of the current world. So a change of the current world ends
        // it, and puts back under that world the layout from before it, or the one of its last
        // save.
        let ended = if focus == Some(index) {
            None
        } else {
            self.drop_edit()
        };
        self.visit_focused();
        self.session.focus_on(index);
        self.visit_focused();
        self.mark_focus();
        if focus.is_none() {
            self.notices.give_to(self.session.at(index).id());
            self.replay_notices();
        }
        // The player now reads the notices of this world, so the line goes there.
        self.say_ended("the current world changed", ended);
    }

    /// Marks what a move of the focus can change.
    fn mark_focus(&mut self) {
        self.outbox.mark(StatePart::Focus);
        self.outbox.mark(StatePart::Notices);
        self.mark_layouts();
    }

    /// Moves the focus from a gone world to the next world, with a notice that names both, or to
    /// no world. With no focus, the first world takes it.
    pub(crate) fn follow_shown(&mut self) {
        if self.session.focused().is_some_and(|world| !world.gone()) {
            return;
        }
        let focus = self.session.focus();
        match self.session.next_shown() {
            Some(next) => {
                self.set_focus(next);
                if let Some(focus) = focus {
                    let text = format!(
                        "{} left the list, so {} is the current world",
                        self.session.at(focus).name(),
                        self.session.at(next).name()
                    );
                    self.notice(Level::Warning, &text);
                }
            }
            None if focus.is_some() => {
                let ended = self.drop_edit();
                self.visit_focused();
                self.session.leave_focus();
                self.mark_focus();
                self.say_ended("the world left the list", ended);
            }
            None => {}
        }
    }

    /// Ends the edit of the layout with no save, and puts back the layout from before it, or the
    /// one of the last save while it ran.
    pub(crate) fn drop_edit(&mut self) -> Option<EditKind> {
        let focused = self.session.focused().map(World::name);
        let back = self.layouts.edit_back();
        let name = self.layouts.name_of(focused).to_owned();
        let world = focused.map(str::to_owned);
        let mut ended = None;
        self.screen_renamed(&name, &back, |state| {
            ended = state.layouts.drop_edit(world.as_deref());
        });
        if ended.is_some() {
            self.mark_layouts();
        }
        ended
    }

    /// Says that `why` ended the edit `ended`.
    pub(crate) fn say_ended(&mut self, why: &str, ended: Option<EditKind>) {
        match ended {
            Some(EditKind::Arrange) => self.notice(
                Level::Info,
                &format!("{why}, so arrange mode ended with no save"),
            ),
            Some(EditKind::Drag) => self.hint(
                Level::Info,
                &format!("{why}, so the drag ended with no save"),
            ),
            None => {}
        }
    }

    /// Routes each kept notice through the layout of its owner, and adds it at the bottom of
    /// each pane that shows it and does not hold it yet.
    pub(crate) fn replay_notices(&mut self) {
        let Self {
            notices,
            layouts,
            panes,
            outbox,
            session,
            ..
        } = self;
        notices.replay(|kept| {
            let owner = kept.owner();
            let keys = route_notice(layouts, session, owner, kept.outputs());
            let kind = LineKind::Notice(kept.level());
            let label = label_of(session, owner);
            for key in keys.iter().filter(|key| !kept.is_in(key)) {
                let id = pane_at(panes, outbox, key);
                let text = kept.text().into();
                let line = NewLine::new(kind, &text);
                push_at(panes, outbox, id, (owner, label), &line);
            }
            keys
        });
    }

    /// The block of the pane of the world with the name `world`, or of no world, by
    /// [`crate::key::world_block`].
    fn world_block(&self, world: Option<&str>) -> BlockName {
        world_block(self.layouts.of(world), |blocks| {
            self.layouts.front_of(blocks)
        })
    }

    /// The key of the pane of `world`, or of no world.
    fn pane_key(&self, world: Option<WorldId>) -> PaneKey {
        let name = self.name_of(world);
        key_of(self.layouts.of(name), world, &self.world_block(name))
    }

    /// Makes the pane of the current world, or of no world, so the snapshot names a pane that
    /// exists.
    fn make_world_pane(&mut self) {
        let key = self.pane_key(self.focused());
        self.pane_at(&key);
    }

    /// The pane of `key`, made if it does not exist yet.
    pub(crate) fn pane_at(&mut self, key: &PaneKey) -> PaneId {
        pane_at(&mut self.panes, &mut self.outbox, key)
    }

    /// Where a line of the streams `names` of `world` goes, as the function `route` says.
    pub(crate) fn route(
        &self,
        world: Option<WorldId>,
        names: &[StreamName],
    ) -> (Vec<PaneKey>, Vec<StreamName>) {
        route(&self.layouts, &self.session, world, names)
    }

    /// Adds `line` of `owner`, a world or `Client`, at the bottom of the pane `id`.
    pub(crate) fn push_at(&mut self, id: PaneId, owner: &Owner, line: &NewLine<'_>) {
        let label = label_of(&self.session, owner);
        let (panes, outbox) = (&mut self.panes, &mut self.outbox);
        push_at(panes, outbox, id, (owner, label), line);
    }

    /// The panes of the tabs of a line of `world` in the pane of the output `key`: one for each
    /// stream of `streams` that the output shows, or one for the set of the other persons
    /// `persons`, by the group of the output. A key with no tab gets a new tab, unless the pane
    /// holds [`TABS_MAX`] tabs beside `all`. A pane of an output with no group gives none.
    pub(crate) fn tab_panes(
        &mut self,
        key: &PaneKey,
        world: WorldId,
        streams: &[StreamName],
        persons: &[String],
    ) -> Vec<PaneId> {
        let name = self.session.name_of(world);
        let table = self.layouts.of(name).table(&key.block);
        let Some(group) = table.group else {
            return Vec::new();
        };
        let tab_world = key.owner.is_shared().then_some(world);
        // The persons of a tab of persons, and the name of a tab of a stream.
        let wanted: Vec<(TabPart, Vec<String>)> = match group {
            Group::Stream => table
                .shown_streams(&key.block, streams)
                .into_iter()
                .map(|name| {
                    let name = name.as_str().to_owned();
                    (TabPart::Stream(name.clone()), vec![name])
                })
                .collect(),
            Group::Player => persons_part(persons).into_iter().collect(),
        };
        let all = self.pane_at(key);
        let mut found = Vec::new();
        for (part, names) in wanted {
            let persons = if group == Group::Player {
                names.clone()
            } else {
                Vec::new()
            };
            let tab = TabKey {
                world: tab_world,
                part,
            };
            let Self {
                tabs,
                panes,
                outbox,
                ..
            } = self;
            let made = tabs.tab(
                key,
                all,
                &tab,
                || (names.join("+"), persons),
                |pane| pane_at(panes, outbox, pane),
            );
            if let Some((pane, new)) = made {
                if new {
                    outbox.mark(StatePart::Pane(all));
                }
                if !found.contains(&pane) {
                    found.push(pane);
                }
            }
        }
        found
    }

    /// Adds the notice `text` of `level` of the current world, or of no world, as a line of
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
        self.notices.keep(owner, level, text, panes);
    }

    /// Adds the notice `text` of `level` of the current world, or of no world, as a line of
    /// the stream `notices`. Unlike [`Self::notice`], the line does not come back after a
    /// Reset, because it is about one moment.
    pub(crate) fn hint(&mut self, level: Level, text: &str) {
        let owner = Owner::of(self.focused());
        self.show_notice(&owner, level, text);
    }

    /// Adds the reply `text` to a command of the user, as an info line of the stream `notices`
    /// of the current world. A reply shows only in the outputs of that stream.
    pub(crate) fn reply(&mut self, text: &str) {
        let owner = Owner::of(self.focused());
        self.add_line(&owner, Level::Info, text);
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
        self.notices.place(owner, level, text, self.now);
        self.outbox.mark(StatePart::Notices);
        self.add_line(owner, level, text)
    }

    /// Adds the line `text` of `level` to the stream `notices` of `owner`, and gives the keys of
    /// the panes that took it.
    fn add_line(&mut self, owner: &Owner, level: Level, text: &str) -> HashSet<PaneKey> {
        let keys = route_notice(&self.layouts, &self.session, owner, Outputs::Showing);
        self.add_line_to(keys, owner, level, text)
    }

    /// Adds the line `text` of `level` of `owner` to the panes `keys`, and gives their keys.
    fn add_line_to(
        &mut self,
        keys: Vec<PaneKey>,
        owner: &Owner,
        level: Level,
        text: &str,
    ) -> HashSet<PaneKey> {
        for key in &keys {
            let pane = self.pane_at(key);
            self.push_at(
                pane,
                owner,
                &NewLine::new(LineKind::Notice(level), &text.into()),
            );
        }
        keys.into_iter().collect()
    }
}

/// Whether `part` of two states differs. A new id of the layout always comes with a layout that
/// differs, so the id is in no part.
fn differs(part: StatePart, a: &Snapshot, b: &Snapshot) -> bool {
    match part {
        StatePart::Worlds => {
            a.worlds != b.worlds
                || a.moves != b.moves
                || (a.listing, &a.lost, a.unsent) != (b.listing, &b.lost, b.unsent)
                || a.list_failure != b.list_failure
        }
        StatePart::Focus => a.focus != b.focus,
        StatePart::Layout => a.layout != b.layout || a.world_block != b.world_block,
        StatePart::Edit => a.edit != b.edit,
        StatePart::Notices => a.status != b.status || a.alert != b.alert,
        StatePart::Load => a.load != b.load || a.loads != b.loads,
        StatePart::Configuration => a.configuration != b.configuration,
        StatePart::Returned => a.returned != b.returned,
        StatePart::Pictures => a.pictures != b.pictures,
        StatePart::Notifications => a.notifications != b.notifications,
        StatePart::Drafts => {
            (a.drafts_found, a.drafts_waiting) != (b.drafts_found, b.drafts_waiting)
                || a.unsaved_drafts != b.unsaved_drafts
        }
        StatePart::Search => a.search != b.search || a.search_failed != b.search_failed,
        StatePart::Around => a.around != b.around,
        StatePart::Surface => a.lost_surface != b.lost_surface,
        // The snapshot holds no history, so a mark is a change.
        StatePart::Streams | StatePart::History | StatePart::Pane(_) => true,
    }
}

/// The name of `surface`, if its open made it and a notice says so.
fn new_surface(surface: &Result<OpenedSurface, String>) -> Option<String> {
    let opened = surface.as_ref().ok()?;
    let name = &opened.surface.name;
    (opened.is_new && name != SurfaceName::DEFAULT).then(|| name.clone())
}

fn layout_info(layouts: &LayoutSet, world: Option<&str>) -> LayoutInfo {
    LayoutInfo {
        name: layouts.name_of(world).to_owned(),
        layout: layouts.of(world).clone(),
        fronts: layouts.fronts(),
        swaps: layouts.swaps(),
        names: layouts.names().to_vec(),
    }
}

fn count(count: usize) -> u32 {
    u32::try_from(count).unwrap_or(u32::MAX)
}

fn pane_at(panes: &mut Panes, outbox: &mut Outbox, key: &PaneKey) -> PaneId {
    panes.id(key).unwrap_or_else(|| {
        let id = panes.make(key);
        outbox.made(id);
        id
    })
}

/// The text before the name of a tab of a shared pane: the character part of `name` and `:`.
/// `name` is the name of the world of the tab.
pub(crate) fn tab_lead(name: Option<&str>) -> String {
    let name = name.unwrap_or_default();
    let character = name
        .split_once('/')
        .map_or(name, |(_, character)| character);
    format!("{character}:")
}

/// The text that a shared pane keeps for a line of `owner`: the name of its world, or `client`
/// for a line of no world.
fn label_of<'a>(session: &'a Session, owner: &Owner) -> &'a str {
    let world = owner.world().and_then(|id| session.name_of(id));
    world.unwrap_or(CLIENT_OWNER)
}

/// Adds `line` at the bottom of the pane `id`. `owner` is the owner of the line and its
/// text for a shared pane, as [`label_of`] gives it.
fn push_at(
    panes: &mut Panes,
    outbox: &mut Outbox,
    id: PaneId,
    owner: (&Owner, &str),
    line: &NewLine<'_>,
) {
    let (owner, label) = owner;
    let line = panes.push(id, owner, label, line);
    if let (Some(line), Some(bounds)) = (line, panes.bounds(id)) {
        outbox.line(id, bounds.oldest, line);
    }
}

/// The key part and the names of the tab of the other persons `persons`: the names in lower case
/// and in sorted order, and the names in their order. Two names that differ only in case are one
/// name, with its first spelling. No person gives no tab.
fn persons_part(persons: &[String]) -> Option<(TabPart, Vec<String>)> {
    let mut keys: Vec<String> = Vec::new();
    let mut names: Vec<String> = Vec::new();
    for name in persons {
        let key = name.to_lowercase();
        if !keys.contains(&key) {
            keys.push(key);
            names.push(name.clone());
        }
    }
    if keys.is_empty() {
        return None;
    }
    keys.sort();
    Some((TabPart::Persons(keys), names))
}

/// The keys of the panes of `outputs` that take the line of a notice of `owner`, in the order of
/// the plan.
fn route_notice(
    layouts: &LayoutSet,
    session: &Session,
    owner: &Owner,
    outputs: Outputs,
) -> Vec<PaneKey> {
    let world = owner.world();
    let name = world.and_then(|id| session.name_of(id));
    let layout = layouts.of(name);
    let notices = [StreamName::notices()];
    layout
        .showing(name, &notices)
        .filter(|block| match outputs {
            Outputs::Showing => true,
            Outputs::Naming => layout.table(block).names(block, &notices[0]),
        })
        .map(|block| key_of(layout, world, block))
        .collect()
}

/// The keys of the panes that show a line of the streams `names` of `world`, in the order of
/// the plan, and, when no output of the layout of `world` shows it, the streams that its notice
/// names. This is the one rule of where a line goes.
fn route(
    layouts: &LayoutSet,
    session: &Session,
    world: Option<WorldId>,
    names: &[StreamName],
) -> (Vec<PaneKey>, Vec<StreamName>) {
    // The layout and the patterns of `worlds` read the name of the world.
    let name = world.and_then(|id| session.name_of(id));
    let layout = layouts.of(name);
    let keys: Vec<PaneKey> = layout
        .showing(name, names)
        .map(|block| key_of(layout, world, block))
        .collect();
    let missing = layout.missing(name, names).into_iter().cloned().collect();
    (keys, missing)
}
