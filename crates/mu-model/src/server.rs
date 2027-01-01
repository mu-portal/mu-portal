//! What the state does with each input: an event of the server, the answer of a call, or the end of
//! a wait.

use std::collections::HashSet;

use mu_client::{
    Answered, ClientError, ClientEvent, LayoutVersion, LostCause, NotAccepted, Refusal, ResetCause,
    SendAnswer, SendId, SurfaceNews, WorldId,
};
use mu_config::Echo;
use mu_config::ansi::has_visible_text;
use mu_config::stream::{StreamName, Streams};
use mu_proto::{
    Event, EventKind, GetClientConfigResponse, Source, WatchPresenceResponse, World as ProtoWorld,
};

use crate::convert::{convert, offset};
use crate::edge::{
    Level, LineKind, Owner, PaneKey, Sender, StatePart, StyleRun, StyledText, TextStyle,
    WorldStatus,
};
use crate::input::{CallError, ControlError, Effect, Input, LayoutError, NextLayout};
use crate::load::Load;
use crate::state::State;
use crate::state::dividers::Stamp;
use crate::state::layout_writes::{Save, Start, Write};
use crate::state::lines::NewLine;
use crate::state::notify::ways_of;
use crate::state::paced::Step;
use crate::state::renames::Move;
use crate::state::session::ListAge;
use crate::state::session::Returns;
use crate::state::session::World;
use crate::state::sight::{Counted, Kind};
use crate::target::Line;
use crate::text::echo_rows;
use crate::texts::{no_world_id, not_listed};

/// Why the texts that waited came back after a Reset.
const STARTED_AGAIN: &str = "the server started again";

/// Why the texts that waited came back after the end of the stream.
const LOST_SERVER: &str = "the client lost the server";

/// The warning of a write of a layout that the server did not take, for `reason`.
fn not_taken(reason: &str) -> String {
    format!("the server did not take the change of the layout: {reason}")
}

impl State {
    /// Changes the state for `input`.
    pub(crate) fn take(&mut self, input: Input) {
        match input {
            Input::Event(item) => self.on_client(item),
            Input::Answer { send, answer } => self.on_answer(send, &answer),
            Input::Listed(listed) => self.on_listed(listed),
            // The events of the server give the result of a call that it took.
            Input::Control { result: Ok(()), .. } | Input::Tick => {}
            Input::Control {
                world,
                result: Err(error),
            } => self.on_control_error(world, error),
            Input::Config(reply) => self.on_config(reply),
            Input::Presence(presence) => self.on_presence(*presence),
            Input::Surface(news) => self.on_surface(news),
            Input::Picture(answer) => self.pictures.answered(answer),
            Input::Draft(answer) => self.draft_answered(answer),
            Input::Searched(result) => self.on_searched(result),
            Input::Typed { call, result } => self.on_typed(call, result),
            Input::RetryConfig => {
                let stale = self.follow.wait_ended();
                self.fetch_if(stale);
            }
            Input::PacedWait { world, run } => {
                // The wait of a paced send that ended gives no text.
                let world = self.session.moved(world);
                if let Some(text) = self.paced.wait_ended(world, run) {
                    self.send_paced_text(world, text);
                }
            }
            Input::LayoutSaved(result) => self.on_layout_saved(result),
            Input::Layouts { next, names } => self.on_layouts(next, names),
            Input::LayoutNames(names) => self.on_layout_names(names),
        }
    }

    /// An item of the event stream. A list of the worlds goes after a Reset, after the end of a
    /// loss if a list waited for it, and after the first event of a world that the state did not
    /// hold, so it learns the line break and the name commands of that world.
    fn on_client(&mut self, item: ClientEvent) {
        match item {
            ClientEvent::Reset {
                cause: ResetCause::Streams,
                first_seq,
                last_seq,
                ..
            } => self.fill_again(first_seq, last_seq),
            ClientEvent::Reset {
                cause: ResetCause::Journal,
                journal_id,
                first_seq,
                last_seq,
                ..
            } => {
                self.searches.journal(journal_id.as_str());
                self.links.clear();
                if self.sight.follow_journal(journal_id, last_seq) {
                    self.notify.keep_up_to(last_seq);
                } else {
                    self.notify.keep_up_to(0);
                }
                // The new journal fills each history again, and the texts that waited come back
                // after it drops the entries.
                self.fill_reset(last_seq);
                // The replay of the journal fills the panes of the worlds again. The panes of no
                // world keep their lines, so their notices are still there. Before the first Reset
                // no pane holds a line of a journal, and a command can come before that Reset.
                if self.session.reset() {
                    self.empty_panes();
                }
                // With no event to replay, this writes the notice of an ended edit, so it comes
                // after the panes are empty.
                self.start_load(ResetCause::Journal, first_seq, last_seq);
                // The replay of the journal sends the lines of each stream with no output again,
                // and their hints with them.
                self.notices.forget_no_output();
                self.return_waiting(STARTED_AGAIN);
                // The worlds lost their state, so the list gives it again.
                let goes = self.session.ask_after_reset();
                self.list_if(goes);
            }
            ClientEvent::ListChanges { instance_id, count } => {
                let goes = self.session.list_changed(instance_id, count);
                self.list_if(goes);
            }
            ClientEvent::Resumed { last_seq } => {
                let goes = self.session.resume();
                self.list_if(goes);
                self.move_load(|load| load.resume(last_seq));
                self.fill_resume();
            }
            ClientEvent::StoreHash(hash) => {
                let stale = self.follow.hash(hash);
                self.fetch_if(stale);
            }
            ClientEvent::DeviceName(name) => self.device = name,
            ClientEvent::Lost(cause) => {
                let cause = match cause {
                    LostCause::Ended => "the server closed the stream".to_owned(),
                    LostCause::Failed(error) => error.to_string(),
                };
                // One loss gives one notice, until the stream resumes or starts again.
                if self.session.lose(&cause) {
                    self.notice(Level::Error, &format!("{LOST_SERVER}: {cause}"));
                }
                self.return_waiting(LOST_SERVER);
            }
            ClientEvent::NotAccepted(refused) => self.not_accepted(&refused),
            ClientEvent::Event(event) => {
                if self.session.event_came() {
                    self.outbox.mark(StatePart::Worlds);
                    let goes = self.session.ask_owed();
                    self.list_if(goes);
                }
                self.on_event(&event);
                self.fills.read(event.seq);
                // The end of the load can add a notice, and that line does not come from the
                // journal. So the lines of the event wait from here on.
                if self.load.is_some() {
                    self.outbox.gather_panes();
                }
                self.move_load(|load| load.read(event.seq));
            }
        }
    }

    /// Gives the focus to the last current world of the surface if it shows, else to the world at
    /// `first`.
    pub(crate) fn first_focus(&mut self, first: usize) {
        let last = self.last_world.take();
        let last = last.and_then(|world| self.session.find_shown(world));
        self.set_focus(last.unwrap_or(first));
    }

    /// Takes the surface that this client runs now, or its loss. After a restart of a server with
    /// its journal in memory, the surface is another one with settings of its own.
    fn on_surface(&mut self, news: SurfaceNews) {
        match news {
            SurfaceNews::Runs(surface) => {
                let own = self.surface.as_ref().ok().map(|own| own.id);
                let is_other = own != Some(surface.id);
                self.surface = Ok(surface);
                if is_other {
                    self.follow.forget_applied();
                    self.writes.outdate();
                    self.ask_when_free();
                }
            }
            SurfaceNews::Lost(name) => self.lost_surface = Some(name),
        }
    }

    /// Fills the panes of the worlds again from the events `first` to `last` of the same journal,
    /// because the streams of its lines changed. All that does not hang on the streams stays: the
    /// histories, the search, an edit of the layout and the texts that wait. After a restore of an
    /// older copy of the journal, a history can hold a text that the journal lost.
    fn fill_again(&mut self, first: u64, last: u64) {
        self.links.clear();
        self.sight.forget_streams();
        self.notify.keep_up_to(last);
        self.session.replay();
        // The lines of the client itself do not come from the journal, so they stay.
        let emptied = self
            .panes
            .clear_events_where(|key| key.owner != Owner::Client);
        for pane in emptied {
            self.outbox.mark(StatePart::Pane(pane));
        }
        self.start_load(ResetCause::Streams, first, last);
        // The worlds lost their state, so the list gives it again.
        let goes = self.session.ask_again();
        self.list_if(goes);
        // The stream is back, so a fill that failed starts again, as after a resume.
        self.fill_resume();
    }

    /// Empties the panes of the worlds before the replay of another journal. The panes of no world
    /// keep their lines, and the kept notices come back.
    fn empty_panes(&mut self) {
        for pane in self.panes.clear_where(|key| key.owner != Owner::Client) {
            self.outbox.mark(StatePart::Pane(pane));
        }
        self.notices.clear_worlds();
        self.replay_notices();
    }

    /// Takes the read positions of the person, which each client reports.
    fn on_presence(&mut self, presence: WatchPresenceResponse) {
        let positions = presence.positions.into_iter();
        self.sight.learn(
            presence.journal_id.into(),
            presence.whole,
            // A position with no id of a world is of no world that the core can hold.
            positions
                .filter_map(|each| {
                    let world = WorldId::parse(&each.world_id)?;
                    Some(((world, each.stream), each.seq))
                })
                .collect(),
        );
        self.look_at_positions();
        // A line that another client showed can be the one that held a position of this client back.
        self.look(None);
    }

    /// Counts each waiting line that a read position of the person covers as seen.
    fn look_at_positions(&mut self) {
        let sight = &self.sight;
        self.notify.look(None, |world, streams, number| {
            sight.has_read(world, streams, number)
        });
    }

    /// Starts the load of a journal with the events `first` to `last`. Another journal ends the edit
    /// that runs. A load that replaces another one keeps the edit that the other one ended, unless
    /// it ends one itself. A journal with no event starts none, and ends a load that runs.
    fn start_load(&mut self, cause: ResetCause, first: u64, last: u64) {
        let Some(mut load) = Load::new(first, last) else {
            self.end_load();
            return;
        };
        let before = self.load.and_then(|load| load.ended);
        let ended = match cause {
            ResetCause::Journal => {
                self.loads += 1;
                self.drop_edit()
            }
            ResetCause::Streams => None,
        };
        load.ended = ended.or(before);
        self.load = Some(load);
    }

    /// Ends the load that runs, and says which edit a Reset ended.
    fn end_load(&mut self) {
        if let Some(load) = self.load.take() {
            self.say_ended("the journal loaded again", load.ended);
            self.look(None);
            // The load can give a waiting line other streams, or its world another id.
            self.look_at_positions();
            self.notify_due();
            self.outbox.mark(StatePart::Worlds);
        }
    }

    /// Changes the load that runs with `change`, and ends it at the live point.
    fn move_load(&mut self, change: impl FnOnce(&mut Load)) {
        if let Some(load) = self.load.as_mut() {
            change(load);
            if load.is_done() {
                self.end_load();
            }
        }
    }

    /// The index of the world of an event with the id `id` and the name `name`. A held id is its
    /// world, whatever the name is. An id that the core does not hold moves the open world of
    /// that name to the id. With `makes` on, each other id gives a world that is not listed, and
    /// the core asks for the list.
    fn event_world(&mut self, id: WorldId, name: &str, makes: bool) -> Option<usize> {
        if let Some(index) = self.session.find(id) {
            self.session.close(index);
            return Some(index);
        }
        if let Some(index) = self.session.find_open(name) {
            return Some(self.move_world(index, id));
        }
        if !makes {
            return None;
        }
        let index = self.world(id, name).index();
        self.list_worlds();
        Some(index)
    }

    /// One event of a world: its state, its times and its names, and its line in the panes that
    /// show it. The world is the one of the id of the event, whatever name the event holds. An
    /// event with no id of a world is dropped.
    fn on_event(&mut self, event: &Event) {
        let Some(id) = WorldId::parse(&event.world_id) else {
            return;
        };
        let typed = event.kind.as_known() == Some(EventKind::EVENT_KIND_TYPED);
        let Some(index) = self.event_world(id, &event.world, !typed) else {
            return;
        };
        if typed {
            self.on_typed_event(id, event);
            return;
        }
        let stamp = self.links.stamp(id, event);
        // A disconnect of a connected world gives the mark, whatever the outputs show. The state
        // is the one before `note` takes the event.
        let lost = event.kind.as_known() == Some(EventKind::EVENT_KIND_DISCONNECTED)
            && self.session.at(index).state() == WorldStatus::Connected;
        if self.session.at_mut(index).note(event) {
            self.outbox.mark(StatePart::Worlds);
        }
        // The list gives the state after a connect or a disconnect, such as the wait for the next
        // attempt. A list that is with the server can be older than the event, so the core asks
        // again after it.
        if matches!(
            event.kind.as_known(),
            Some(EventKind::EVENT_KIND_CONNECTED | EventKind::EVENT_KIND_DISCONNECTED)
        ) {
            let goes = self.session.ask_again();
            self.list_if(goes);
            // The game that wrote the prompt is gone, or a new session starts.
            for pane in self.panes.drop_unfinished(&Owner::World(id)) {
                self.outbox.mark(StatePart::Pane(pane));
            }
        }
        let streams = if is_echo(event) {
            Streams::sent()
        } else {
            Streams::from_wire(&event.streams)
        };
        let new_set = self.streams.see(id, streams.names());
        // The layout gets its id before the line finds its tabs, so a new id drops the old tabs
        // before the line arrives, and never after it.
        self.layout_id();
        let (keys, missing) = self.route(Some(id), streams.names());
        // A line that reaches a pane is a change of that pane.
        if new_set && keys.is_empty() && self.focused() == Some(id) {
            self.outbox.mark(StatePart::Streams);
        }
        self.wait_to_notify(id, event, &streams);
        self.see(index, event, &streams, &keys, lost);
        let owner = Owner::World(id);
        if event.kind.as_known() == Some(EventKind::EVENT_KIND_PROMPT) && is_game(event) {
            // A prompt is the unfinished line of each pane of its world that shows one of its
            // streams. A pane of an output with `worlds` is shared, so it shows no prompt. A
            // prompt ends no line, so its style does not stay. A prompt whose converted text shows
            // nothing changes no pane.
            let text = convert(
                &event.text,
                &mut self.session.at(index).style(),
                self.game_blink,
            );
            let shown = has_visible_text(&text.text);
            for key in keys.iter().filter(|key| shown && !key.owner.is_shared()) {
                let pane = self.pane_at(key);
                if self.panes.set_unfinished(pane, &text) {
                    self.outbox.mark(StatePart::Pane(pane));
                }
            }
        } else {
            let Some((kind, rows)) = self.rows(index, event) else {
                return;
            };
            self.push_rows(id, event, &streams, &keys, stamp.as_ref(), (kind, &rows));
        }
        // A line that any output shows gives no hint, and a quiet stream of the layout of its
        // world gives none too. A stream of mu gives no hint. None of these takes a place in the
        // memory of the pairs, so none pushes another pair out.
        for stream in missing.into_iter().filter(|stream| !stream.is_internal()) {
            // Not a kept notice, so a game that makes many stream names cannot grow the kept
            // notices.
            if self.notices.first_no_output(stream.as_str(), id) {
                let name = self.session.name_of(id).unwrap_or_default().to_owned();
                self.show_notice(
                    &owner,
                    Level::Warning,
                    &format!(
                        "no output of the layout of {name} shows the stream {stream}, so its lines do not show"
                    ),
                );
            }
        }
    }

    /// Lets `event` of the world `id` in `streams` wait for its notification, if it has a way. An
    /// event that waits already, which a replay gives again, takes its new streams.
    fn wait_to_notify(&mut self, id: WorldId, event: &Event, streams: &Streams) {
        let streams = streams.names();
        if self.notify.move_line(id, event.seq, streams) || event.ways.is_empty() {
            return;
        }
        let seen = self.sight.has_read(id, streams, event.seq);
        let line = (event.seq, streams, event.text.as_str());
        self.notify.add(id, line, ways_of(event), self.now, seen);
    }

    /// Takes `event` of the world at `index`, which goes to the panes `keys`, for the read positions
    /// and the unseen mark, if it counts. `lost` says that the world lost its connection.
    fn see(
        &mut self,
        index: usize,
        event: &Event,
        streams: &Streams,
        keys: &[PaneKey],
        lost: bool,
    ) {
        let prompt = event.kind.as_known() == Some(EventKind::EVENT_KIND_PROMPT);
        let shown = keys.iter().any(|key| !(prompt && key.owner.is_shared()));
        let kind = match (lost, prompt) {
            (true, _) => Kind::Lost,
            _ if !shown || !can_be_news(event) => return,
            (_, true) => Kind::Prompt,
            _ => Kind::Line,
        };
        let news = lost || self.is_news(index, event, streams, keys);
        let id = self.session.at(index).id();
        let before = self.has_mark(id);
        self.sight
            .record(id, Counted::new(kind, streams.names(), event.seq, news));
        self.look(Some(id));
        if self.has_mark(id) != before {
            self.outbox.mark(StatePart::Worlds);
        }
    }

    /// Whether `event` of the world at `index` is news that gives the unseen mark: a line of the
    /// game, a prompt with visible text, or a line that a script records for the player, which an
    /// output of the layout of the world shows in one of its `streams` that is neither quiet nor a
    /// stream of mu. The streams that are not quiet can route to an output that omits another
    /// stream of the event, so only a pane that is also in `keys`, the panes that show the whole
    /// event, counts. A shared pane of a set of worlds shows no prompt, so it does not count for one.
    fn is_news(&self, index: usize, event: &Event, streams: &Streams, keys: &[PaneKey]) -> bool {
        let world = self.session.at(index);
        let prompt = event.kind.as_known() == Some(EventKind::EVENT_KIND_PROMPT);
        if !can_be_news(event) || keys.is_empty() {
            return false;
        }
        let layout = self.layouts.of(Some(world.name()));
        let loud: Vec<StreamName> = streams
            .names()
            .iter()
            .filter(|name| !name.is_internal() && !layout.is_quiet(name))
            .cloned()
            .collect();
        let (loud_keys, _) = self.route(Some(world.id()), &loud);
        keys.iter().any(|key| {
            loud_keys.contains(key) && !(prompt && matches!(key.owner, Owner::Worlds(_)))
        })
    }

    /// Adds the rows of the event `event` of the world `id`, and then its pictures, to each pane of
    /// `keys` and to the tabs of the event in it, as `tab_panes` gives them.
    fn push_rows(
        &mut self,
        id: WorldId,
        event: &Event,
        streams: &Streams,
        keys: &[PaneKey],
        stamp: Option<&Stamp>,
        (kind, rows): (LineKind, &[StyledText]),
    ) {
        let owner = Owner::World(id);
        let images: Vec<StyledText> = if self.pictures.draws() {
            event
                .image_urls
                .iter()
                .map(|url| url.as_str().into())
                .collect()
        } else {
            Vec::new()
        };
        let game = (event.kind.as_known() == Some(EventKind::EVENT_KIND_LINE)
            && event.source.as_known() == Some(Source::SOURCE_GAME))
        .then_some(id);
        for key in keys {
            let all = self.pane_at(key);
            let tabs = self.tab_panes(key, id, streams.names(), &event.page_names);
            for pane in std::iter::once(all).chain(tabs) {
                for text in rows {
                    let line = NewLine::new(kind, text).stamped(stamp).sent_by(game);
                    self.push_at(pane, &owner, &line);
                }
                for url in &images {
                    let kind = LineKind::Image { event: event.seq };
                    let line = NewLine::new(kind, url).stamped(stamp);
                    self.push_at(pane, &owner, &line);
                }
            }
        }
    }

    /// The kind and the rows of `event`, an event of the world at `index` that is no prompt. None
    /// for an echo that the configuration hides.
    fn rows(&mut self, index: usize, event: &Event) -> Option<(LineKind, Vec<StyledText>)> {
        let world = self.session.at_mut(index);
        let plain = |text: &String| StyledText::from(text.as_str());
        match event.source.as_known() {
            Some(Source::SOURCE_PLAYER) => {
                let rows = echo_rows(&event.text, world.line_break());
                let rows = match self.echo {
                    Echo::Show => rows.iter().map(plain).collect(),
                    Echo::Dim => rows.into_iter().map(dimmed).collect(),
                    Echo::Hide => return None,
                };
                Some((LineKind::Echo(Sender::Player), rows))
            }
            // The field `echo` is about the lines of the user, so `Echo::Hide` does not hide this
            // one.
            Some(Source::SOURCE_SYSTEM) if is_anti_idle(event) => {
                let rows = echo_rows(&event.text, world.line_break());
                Some((
                    LineKind::Echo(Sender::System),
                    rows.iter().map(plain).collect(),
                ))
            }
            Some(Source::SOURCE_SYSTEM | Source::SOURCE_CREDENTIAL) => {
                Some((LineKind::System, vec![plain(&event.text)]))
            }
            _ => {
                let mut style = world.style();
                let text = convert(&event.text, &mut style, self.game_blink);
                world.end_line(style);
                Some((LineKind::Game, vec![text]))
            }
        }
    }

    /// The end of a list of the worlds. A failed list keeps its reason. The next message of the
    /// watch, a new world, a connect, a disconnect, a Reset, or
    /// [`Command::ListWorlds`](crate::Command::ListWorlds) asks again.
    fn on_listed(&mut self, listed: Result<Vec<ProtoWorld>, String>) {
        let failure = listed.as_ref().err().map(String::as_str);
        let age = self.session.listed(failure);
        let again = age != ListAge::Current;
        // A reply that can be older than a change of the server starts no fill, because the
        // next reply gives the worlds after that change.
        let ids: Vec<WorldId> = match &listed {
            Ok(worlds) if !again => {
                let ids = worlds.iter().filter_map(|world| WorldId::parse(&world.id));
                ids.collect()
            }
            _ => Vec::new(),
        };
        match listed {
            Ok(_) if age == ListAge::DuringLoss => {}
            Ok(worlds) => self.learn(worlds, age),
            Err(reason) if self.session.first_list() && !again => self.notice(
                Level::Error,
                &format!("could not list the worlds: {reason}"),
            ),
            Err(_) => {}
        }
        if again {
            // The reply can be of the server before the change, so it does not end the first list.
            self.list_worlds();
        } else if let Some(first) = self.session.end_first_list() {
            self.first_focus(first);
        }
        self.fill_listed(&ids);
    }

    /// Takes a list of the worlds, in this order:
    ///
    /// 1. An entry whose id is no id of a world is not listed, and the list gives one warning.
    /// 2. An entry with a held id gives its world its name and its facts.
    /// 3. An entry with a new id and the name of an open world moves that world to the id.
    /// 4. Each other entry is a new world.
    /// 5. A world whose id the list does not hold is gone until a later list holds it. Its lines
    ///    that wait to notify go only with a current list, because an older one can lack a new world.
    ///
    /// The entries of step 2 go before the others, so each world that keeps its id has the name
    /// of its entry before step 3 looks for an open world by name. Such a world is also not open
    /// then. Only a list that can be older than a Reset can hold the ids of another journal, so it
    /// ends the open state of a world only when it moves that world: the next list can still give
    /// another name another id.
    fn learn(&mut self, worlds: Vec<ProtoWorld>, age: ListAge) {
        let closes = age != ListAge::BeforeReset;
        let count = worlds.len();
        let with_id = |world: ProtoWorld| Some((WorldId::parse(&world.id)?, world));
        let listed: Vec<(WorldId, ProtoWorld)> = worlds.into_iter().filter_map(with_id).collect();
        let unlisted = listed.len() < count;
        let (held, new): (Vec<_>, Vec<_>) = listed
            .into_iter()
            .partition(|(id, _)| self.session.find(*id).is_some());
        let mut ids = HashSet::new();
        for (id, listed) in held.into_iter().chain(new) {
            ids.insert(id);
            let index = match self.session.find(id) {
                Some(index) => {
                    if closes {
                        self.session.close(index);
                    }
                    self.rename_world(index, &listed.name)
                }
                None => match self.session.find_open(&listed.name) {
                    Some(index) => self.move_world(index, id),
                    None => self.world(id, &listed.name).index(),
                },
            };
            let styles = listed.line_styles.as_option().cloned();
            self.session.at_mut(index).learn(listed);
            self.learn_styles(id, styles.unwrap_or_default());
        }
        self.session.learn(&ids, closes);
        let session = &self.session;
        self.searches
            .keep_worlds(|id| session.find_shown(id).is_some());
        let gone: Vec<WorldId> = session
            .worlds()
            .filter(|world| world.gone())
            .map(World::id)
            .collect();
        for world in gone {
            self.sight.forget(world);
            if age == ListAge::Current {
                self.notify.forget(world);
            }
            self.fill_unlisted(world);
        }
        self.follow_shown();
        if unlisted {
            self.hint(Level::Warning, &no_world_id());
        }
    }

    /// Gives the world at `index` the name `name` of a list, and gives its index after that.
    /// Each state of the world stays, because its key is the id. Each send of the world that
    /// waits and each tab of the world in a shared pane take the new name. The layout of the
    /// world is the one of the new name from then on. An edit of the layout on the screen ends
    /// if another entry or field of the configuration then gives the layout of the current world.
    fn rename_world(&mut self, index: usize, name: &str) -> usize {
        let old = self.session.at(index).name();
        if old == name {
            return index;
        }
        let focused = self.session.focus() == Some(index);
        let stays = self.layouts.choice(Some(old)) == self.layouts.choice(Some(name));
        let ended = if focused && !stays {
            self.drop_edit()
        } else {
            None
        };
        let index = self.session.rename(index, name);
        let world = self.session.at(index);
        self.searches.rename(world.id(), world.named());
        for pane in self.tabs.alls_of(world.id()) {
            self.outbox.mark(StatePart::Pane(pane));
        }
        self.outbox.mark(StatePart::Worlds);
        if focused {
            self.mark_layouts();
        }
        self.say_ended("the current world has another name", ended);
        index
    }

    /// Moves the open world at `index` to the id `to`, which the server gave its name after a
    /// Reset, and gives its index after that. Each state that the core holds for the world gets
    /// the new id as its key, with the sends of the world, and the session keeps the move for
    /// the clients.
    fn move_world(&mut self, index: usize, to: WorldId) -> usize {
        let from = self.session.at(index).id();
        let index = self.session.move_to(index, to);
        self.session.close(index);
        for pane in self.panes.move_world(from, to) {
            self.outbox.mark(StatePart::Pane(pane));
        }
        self.tabs.move_world(from, to);
        for pane in self.tabs.alls_of(to) {
            self.outbox.mark(StatePart::Pane(pane));
        }
        self.notices.move_world(from, to);
        self.sight.move_world(from, to);
        self.notify.move_world(from, to);
        self.paced.move_world(from, to);
        self.fills.move_world(from, to);
        self.typed.move_world(from, to);
        self.streams.move_world(from, to);
        self.layouts
            .move_owner(&Owner::World(from), &Owner::World(to));
        self.searches.rename(from, self.session.at(index).named());
        self.outbox.mark(StatePart::Worlds);
        self.outbox.mark(StatePart::Focus);
        self.outbox.mark(StatePart::Returned);
        index
    }

    /// What follows a refusal of a call for `world` because the server does not know that world:
    /// a new list of the worlds. Gives the text that stands in place of the message of the
    /// server, with the name that the core holds for the world. The caller shows it where the
    /// message of the server shows for another refusal.
    pub(crate) fn unlisted(&mut self, world: WorldId) -> String {
        // A list that is with the server can be older than the change of its worlds.
        let goes = self.session.ask_again();
        self.list_if(goes);
        not_listed(self.session.name_of(world).unwrap_or_default())
    }

    /// Shows the warning of [`Self::unlisted`] for a call that shows no message of its own.
    pub(crate) fn warn_unlisted(&mut self, world: WorldId) -> String {
        let text = self.unlisted(world);
        self.hint(Level::Warning, &text);
        text
    }

    /// The notice of a call on `world` that did not happen: a warning for a refusal, and an error
    /// for a failed call. The error comes back after a Reset, as the other errors of a call to the
    /// server do. A refusal for a world that the server does not know is as [`Self::unlisted`]
    /// says.
    fn on_control_error(&mut self, world: WorldId, error: ControlError) {
        let world = self.session.moved(world);
        let name = self.session.name_of(world).unwrap_or_default();
        match error {
            ControlError::Refused {
                refusal: Refusal::NotFound,
                ..
            } => {
                self.warn_unlisted(world);
            }
            ControlError::Refused { reason, .. } => {
                self.hint(Level::Warning, &format!("{name}: {reason}"));
            }
            ControlError::Failed(reason) => {
                self.notice(Level::Error, &format!("{name}: {reason}"));
            }
        }
    }

    /// The end of the write of a layout that is with the server. The next write then goes out.
    fn on_layout_saved(&mut self, result: Result<Option<LayoutVersion>, LayoutError>) {
        let Some(write) = self.writes.ended() else {
            // The core sends one write at a time, so only a fault of a driver gives this. The
            // client keeps no log, so a failure shows as a notice.
            if let Err(LayoutError::Failed(reason) | LayoutError::Conflict { reason, .. }) = result
            {
                self.notice(Level::Warning, &not_taken(&reason));
            }
            return;
        };
        match (write, result) {
            (Write::Save(save), Ok(version)) => {
                self.layouts.confirm(
                    save.name(),
                    save.layout(),
                    save.then().map(|then| &then.choice),
                    version,
                );
                self.follow_save(save.name());
                self.layouts
                    .took_renames(save.from().started_from(), save.from().renames().len());
                // The last configuration is older than the save. So the next one applies whole,
                // and the core asks until one applies.
                self.owes_configuration = true;
                self.follow.forget_applied();
            }
            (Write::Use { .. }, Ok(_)) => {}
            (Write::Save(save), Err(error)) => self.on_save_refused(save, error),
            // The screen did not change with the choice, so it stays as it is.
            (
                Write::Use { .. },
                Err(LayoutError::Failed(reason) | LayoutError::Conflict { reason, .. }),
            ) => self.notice(Level::Warning, &not_taken(&reason)),
        }
        self.send_write();
        self.ask_when_free();
    }

    /// The save `save`, which the server did not take. Each save that waits goes away with it, of
    /// any layout. The screen goes back to the layouts of the last configuration, with the saves
    /// that the server took, and the next fetch replaces them.
    fn on_save_refused(&mut self, save: Save, error: LayoutError) {
        self.writes.drop_saves();
        let name = save.name();
        let text = match (error, save.start()) {
            (
                LayoutError::Conflict {
                    existing: Some(_), ..
                },
                Start::Shown,
            ) => {
                format!(
                    "the layout {name} changed on the server first, so this change is not saved"
                )
            }
            (
                LayoutError::Conflict {
                    existing: Some(existing),
                    ..
                },
                Start::New { .. },
            ) => {
                let text = format!(
                    "a layout named {name} exists. Do the same again to replace it, or use /layout-save <name>"
                );
                self.writes.await_confirmation(save, existing);
                text
            }
            (LayoutError::Conflict { reason, .. } | LayoutError::Failed(reason), _) => {
                not_taken(&reason)
            }
        };
        self.notice(Level::Warning, &text);
        let ended = self.drop_edit();
        self.say_ended("the server did not take the change", ended);
        let ahead = self.layouts.drop_ahead();
        let swaps: Vec<_> = ahead
            .into_iter()
            .map(|(owner, renames)| (owner, Move::back(&renames).collect()))
            .collect();
        self.relayout(&swaps, |state| {
            state.layouts.restore();
        });
    }

    /// The names of the layouts from the server, which a client asked for to refuse a taken one.
    fn on_layout_names(&mut self, names: Result<Vec<String>, String>) {
        match names {
            Ok(names) => self.layouts.learn_names(names),
            Err(reason) => self.notice(
                Level::Warning,
                &format!("could not list the layouts: {reason}"),
            ),
        }
    }

    /// The names of the layouts from the server. The state shows them, or uses the next one.
    fn on_layouts(&mut self, next: Option<NextLayout>, names: Result<Vec<String>, String>) {
        match names {
            Err(reason) => self.notice(
                Level::Error,
                &format!("could not list the layouts: {reason}"),
            ),
            Ok(names) => {
                self.layouts.learn_names(names);
                if let Some(next) = next {
                    self.layout_after(next);
                } else {
                    let names = self.layouts.names().join(", ");
                    self.reply(&format!("layouts: {names}"));
                }
            }
        }
    }

    /// A fetch of the configuration if `stale`. While a write of a layout runs or waits, the
    /// fetch after the last write takes its place.
    fn fetch_if(&mut self, stale: bool) {
        if stale {
            self.fetch_config();
        }
    }

    /// A fetch of the configuration, unless a write of a layout holds it.
    fn fetch_config(&mut self) {
        if self.writes.ask() {
            let surface = self.surface.as_ref().ok().map(|surface| surface.id);
            self.outbox.effect(Effect::FetchConfig { surface });
        }
    }

    /// The one fetch of the configuration after the last write of a layout, or after the last reply
    /// for the surface before.
    fn ask_when_free(&mut self) {
        if self.writes.must_ask() {
            self.fetch_config();
        }
    }

    /// The end of a fetch of the configuration. A reply or a failure from before the last write of
    /// a layout, for the surface before, or while a write runs or waits, changes nothing and gives no
    /// notice.
    fn on_config(&mut self, reply: Result<Box<GetClientConfigResponse>, ClientError>) {
        if self.writes.answered() {
            match reply {
                Ok(reply) => {
                    if self.follow.fetched(&reply.store_hash.clone().into()) {
                        self.apply(*reply);
                    }
                }
                Err(error) => self.config_failed(&error),
            }
        }
        self.ask_when_free();
    }

    /// A failed fetch of the configuration, for `error`: a notice of the first failure while the
    /// configuration stays stale, and a fetch again after a wait if no other wait runs.
    fn config_failed(&mut self, error: &ClientError) {
        let failure = self.follow.failed(error);
        if let ClientError::NotAccepted(refused) = error {
            self.not_accepted(refused);
        } else if failure.report {
            self.notice(
                Level::Error,
                &format!("could not get the client configuration: {error}"),
            );
        }
        if let Some(after) = failure.wait {
            self.outbox.effect(Effect::RetryConfig { after });
        }
    }

    /// The server does not accept this client, and the client connects no more: one warning that
    /// says what the user can do.
    fn not_accepted(&mut self, refused: &NotAccepted) {
        let cause = refused.to_string();
        if self.session.refuse(&cause) {
            self.notice(Level::Warning, &cause);
        }
        self.return_waiting(LOST_SERVER);
    }

    /// A list of the worlds if the call `goes`.
    fn list_if(&mut self, goes: bool) {
        if goes {
            self.outbox.effect(Effect::ListWorlds);
        }
    }

    /// A list of the worlds, unless one is with the server already.
    pub(crate) fn list_worlds(&mut self) {
        let goes = self.session.ask();
        self.list_if(goes);
    }

    /// The answer of the server to the released send of a world. After a send that the server
    /// took, the next send of the world goes. After a refusal, no send of the world goes: the
    /// refused text and each send after it wait for the client. An answer for a send that the
    /// queue does not hold changes nothing.
    ///
    /// The paced send of the world takes the answer to one of its texts first. Such a text never
    /// waits for the client, also if its paced send ended before the answer. A refusal of such a
    /// text ends its paced send, and the typed texts that the paced send kept go to the server.
    /// A refusal for a world that the server does not know shows the warning of
    /// [`Self::unlisted`] also when no text comes back and no paced send ends.
    fn on_answer(&mut self, id: SendId, answer: &SendAnswer) {
        let refused = match answer {
            SendAnswer::Taken(_) => None,
            SendAnswer::Refused(error) => Some(error),
        };
        let step = self.paced.answered(id, refused.is_none());
        let back = match self.session.answered(id, answer) {
            Answered::Release(next) => {
                self.outbox.effect(Effect::Send(next));
                Vec::new()
            }
            Answered::Nothing => Vec::new(),
            Answered::GiveBack(back) => back,
        };
        // The world of the refused send, which is the first one that comes back.
        let world = back
            .first()
            .map(|send| self.session.moved(send.world().id()));
        let not_found = |error: &ClientError| CallError::of(error).is_not_found();
        let unlisted = world.filter(|_| refused.is_some_and(not_found));
        let reason = refused.map(|error| match unlisted {
            Some(world) => self.unlisted(world),
            None => refusal_reason(error),
        });
        let paced = step != Step::Typed;
        let texts: Vec<Line> = back
            .into_iter()
            .filter(|send| !(paced && send.id() == id))
            .map(|send| self.session.line_of(send))
            .collect();
        let comes_back = !texts.is_empty();
        if let (Some(reason), Some(world), true) = (&reason, world, comes_back) {
            self.give_back(Returns::Refused {
                world,
                texts,
                reason: reason.clone(),
            });
        }
        match step {
            Step::Late => {
                if let (Some(reason), Some(_), false) = (&reason, unlisted, comes_back) {
                    self.hint(Level::Warning, reason);
                }
            }
            Step::Typed => {}
            Step::Next { world, text } => self.send_paced_text(world, text),
            Step::Wait { world, run, after } => {
                self.outbox.effect(Effect::PacedWait { world, run, after });
            }
            Step::Done(ended) => self.end_paced(ended, None),
            Step::Stopped(ended) => self.end_paced(ended, Some((Level::Info, None))),
            Step::Refused(ended) => {
                self.end_paced(ended, Some((Level::Warning, reason.as_deref())));
            }
        }
    }

    /// Gives back the sends that wait behind the send with the server, for the reason `why`. Each
    /// paced send ends with a warning, and its kept typed texts come back with the others.
    fn return_waiting(&mut self, why: &'static str) {
        let mut texts = self.session.take_waiting();
        for ended in self.paced.end_each() {
            let owner = Owner::World(ended.world());
            self.show_notice(&owner, Level::Warning, &ended.text(Some(why)));
            let (ended_world, kept) = ended.into_kept();
            if kept.is_empty() {
                continue;
            }
            match texts.iter_mut().find(|(world, _)| *world == ended_world) {
                Some((_, waiting)) => waiting.extend(kept),
                None => texts.push((ended_world, kept)),
            }
        }
        // The order of the worlds, as `Session::take_waiting` gives it.
        texts.sort_by_key(|(world, _)| self.session.find(*world));
        if !texts.is_empty() {
            self.give_back(Returns::Waited { texts, why });
        }
    }
}

/// Whether `event` is the echo of a line to the game, which has its own stream whatever streams
/// the server gives the event: a send, or an anti-idle line.
fn is_echo(event: &Event) -> bool {
    event.source.as_known() == Some(Source::SOURCE_PLAYER) || is_anti_idle(event)
}

/// Whether `event` is an anti-idle line: an input of the system.
fn is_anti_idle(event: &Event) -> bool {
    event.source.as_known() == Some(Source::SOURCE_SYSTEM)
        && event.kind.as_known() == Some(EventKind::EVENT_KIND_INPUT)
}

/// Whether the kind of `event` counts for the read positions and can give the unseen mark: a line of
/// the game, a prompt with visible text, or a line that a script records for the player.
fn can_be_news(event: &Event) -> bool {
    match event.kind.as_known() {
        Some(EventKind::EVENT_KIND_LINE) => is_game(event),
        Some(EventKind::EVENT_KIND_PROMPT) => is_game(event) && shows_text(event),
        Some(EventKind::EVENT_KIND_CUSTOM) => true,
        Some(EventKind::EVENT_KIND_ECHO) => event.source.as_known() == Some(Source::SOURCE_SCRIPT),
        _ => false,
    }
}

/// Whether the screen shows a character of the prompt `event` that is no white space.
fn shows_text(event: &Event) -> bool {
    has_visible_text(&convert(&event.text, &mut TextStyle::default(), false).text)
}

/// Whether the text of `event` is from the game, and not from a player or from `mu`.
fn is_game(event: &Event) -> bool {
    !matches!(
        event.source.as_known(),
        Some(Source::SOURCE_PLAYER | Source::SOURCE_SYSTEM | Source::SOURCE_CREDENTIAL)
    )
}

/// `text` in the dim attribute.
fn dimmed(text: String) -> StyledText {
    StyledText {
        runs: vec![StyleRun {
            start: 0,
            end: offset(text.len()),
            style: TextStyle {
                dim: true,
                ..TextStyle::default()
            },
        }],
        text,
        left_out: false,
    }
}

/// The reason of a refused send that a person reads. A send with no answer in time can still
/// reach the game, so its reason says so.
fn refusal_reason(error: &ClientError) -> String {
    match error {
        ClientError::NoAnswer { .. } => {
            format!("{error}, so the game can have the line or not")
        }
        _ => error.reason(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state::lines::Panes;

    /// Whether a pane has the line `text`.
    fn shows(panes: &Panes, text: &str) -> bool {
        panes.iter().any(|(id, ..)| {
            let page = panes.page(id, None, 100);
            page.lines.iter().any(|line| line.text == text)
        })
    }

    #[test]
    fn a_client_that_is_not_accepted_shows_the_repair() {
        let text = "the server desk does not accept this device: run mu pair on its host, and then mu join here";
        let refused = NotAccepted(text.to_owned());
        let mut state = State::new(
            jiff::tz::TimeZone::UTC,
            None,
            Some(Vec::new()),
            Err(String::new()),
            0,
        );
        let line = Event {
            seq: 1,
            world: "alpha/aria".to_owned(),
            world_id: "01JG3ZK0A1B2C3D4E5F6G7H8J9".to_owned(),
            kind: EventKind::EVENT_KIND_LINE.into(),
            source: Source::SOURCE_GAME.into(),
            text: "The rain stops.".to_owned(),
            ..Default::default()
        };
        state.step(Input::Event(ClientEvent::Event(line)), 0);
        state.step(
            Input::Event(ClientEvent::StoreHash("h2".to_owned().into())),
            0,
        );
        state.take_out();

        let error = ClientError::NotAccepted(refused.clone());
        state.step(Input::Event(ClientEvent::NotAccepted(refused)), 0);
        state.step(Input::Config(Err(error)), 0);
        let notices: Vec<_> = state
            .kept_notices()
            .into_iter()
            .map(|notice| (notice.level, notice.text))
            .collect();
        assert_eq!(notices, [(Level::Warning, text.to_owned())]);
        assert!(shows(&state.panes, "The rain stops."));
        assert_eq!(state.take_out().effects, []);
    }
}
