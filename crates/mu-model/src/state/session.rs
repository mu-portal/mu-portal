//! The session with the server: the worlds and their states, the focus, the sends that wait and
//! the list of the worlds. It does no I/O and gives no effect, so its
//! methods say what the caller must do.

use std::collections::{HashMap, HashSet, VecDeque};

use mu_client::{Answered, InstanceId, NamedWorld, Send, SendAnswer, SendId, Sends, WorldId};
use mu_config::{ReplyForm, WorldName};
use mu_proto::{EventKind, Source, World as ProtoWorld, WorldState};

use crate::edge::{Place, TabKey, TextStyle, WorldMove, WorldStatus};
use crate::history::{HISTORY_LIMIT, History};
use crate::names::KnownNames;
use crate::quote::QuoteValues;
use crate::state::line_styles::WorldStyles;
use crate::target::{Line, Origin};

/// One world, with what the events and the lists of the worlds gave.
#[derive(Debug)]
pub(crate) struct World {
    /// The id and the name. The id is the key of each state of the world, and the name is what a
    /// person reads and types.
    named: NamedWorld,
    /// The SGR style at the end of the last game line, which the next game line starts with.
    style: TextStyle,
    /// The text that the game reads as a line break inside one command, from the list of the
    /// worlds. None for a world that has none, or that no list held yet, and for a text that is
    /// empty or holds a control character.
    line_break: Option<String>,
    /// The quote values of the world, from the list of the worlds. The defaults for a world that
    /// no list held yet, and for a list with no quote values.
    quote: QuoteValues,
    /// The line rules that decide the styles of its lines, from the list of the worlds.
    styles: WorldStyles,
    /// True once a list of the worlds held this world, so `line_break` is known.
    listed: bool,
    /// True while the last list of the worlds did not hold this world. The tabs, the moves of
    /// the focus and the world arguments skip it, and its panes, editors and history stay.
    gone: bool,
    /// True from a Reset to another journal until an event or a list names the id of this world or
    /// moves the world to another id, or the next list ends. A list that can be older than the Reset
    /// ends it only by a move. Only while it is set, another id with the name of this world moves
    /// the world to that id.
    open: bool,
    /// The texts that the player sent to this world, and the walk of Up and Down through them.
    history: History,
    /// Whether the world is connected, from the last list of the worlds and the events since.
    state: WorldStatus,
    /// The time of the event of the last connect, in milliseconds since the Unix epoch, while
    /// the world is connected.
    connected_ms: Option<i64>,
    /// The time of the last send to the world from any client.
    sent_ms: Option<i64>,
    /// The command words of the game that take a list of players, from the list of the worlds.
    name_commands: Vec<String>,
    /// The page form of the game, from the list of the worlds, empty for a world with none. The
    /// reason for a form that breaks a rule of this client.
    reply: Result<ReplyForm, String>,
    /// The names of the players that the events of the world gave.
    names: KnownNames,
}

impl World {
    fn new(id: WorldId, name: &str) -> Self {
        Self {
            named: NamedWorld::new(id, name),
            style: TextStyle::default(),
            line_break: None,
            quote: QuoteValues::default(),
            styles: WorldStyles::default(),
            listed: false,
            gone: false,
            open: false,
            history: History::default(),
            state: WorldStatus::Unknown,
            connected_ms: None,
            sent_ms: None,
            name_commands: Vec::new(),
            reply: Ok(ReplyForm::default()),
            names: KnownNames::default(),
        }
    }

    /// The name of the world, such as `alpha/aria`.
    pub(crate) fn name(&self) -> &str {
        self.named.name()
    }

    /// The id of the world.
    pub(crate) const fn id(&self) -> WorldId {
        self.named.id()
    }

    /// The id and the name of the world, for a call to the server.
    pub(crate) const fn named(&self) -> &NamedWorld {
        &self.named
    }

    /// Whether the last list of the worlds did not hold this world.
    pub(crate) const fn gone(&self) -> bool {
        self.gone
    }

    /// The style that the next game line starts with.
    pub(crate) const fn style(&self) -> TextStyle {
        self.style
    }

    /// Takes `style`, the style at the end of a game line. A prompt ends no line, so its style
    /// does not come here.
    pub(crate) const fn end_line(&mut self, style: TextStyle) {
        self.style = style;
    }

    /// The text that the game reads as a line break inside one command, if the world has one.
    pub(crate) fn line_break(&self) -> Option<&str> {
        self.line_break.as_deref()
    }

    /// The quote values of the world.
    pub(crate) const fn quote(&self) -> &QuoteValues {
        &self.quote
    }

    /// The style rules of the world.
    pub(crate) const fn styles(&self) -> &WorldStyles {
        &self.styles
    }

    /// The style rules of the world, for a match or for other rules.
    pub(crate) const fn styles_mut(&mut self) -> &mut WorldStyles {
        &mut self.styles
    }

    /// Whether a list of the worlds held this world, so that [`Self::line_break`] is known.
    pub(crate) const fn listed(&self) -> bool {
        self.listed
    }

    /// Whether the world is connected.
    pub(crate) const fn state(&self) -> WorldStatus {
        self.state
    }

    /// The time of the last connect, while the world is connected.
    pub(crate) const fn connected_ms(&self) -> Option<i64> {
        self.connected_ms
    }

    /// The time of the last send to the world from any client.
    pub(crate) const fn sent_ms(&self) -> Option<i64> {
        self.sent_ms
    }

    /// The command words of the game that take a list of players.
    pub(crate) fn name_commands(&self) -> &[String] {
        &self.name_commands
    }

    /// The page form of the game, or the reason for a form that breaks a rule of this client.
    pub(crate) fn reply(&self) -> Result<&ReplyForm, &str> {
        self.reply.as_ref().map_err(String::as_str)
    }

    /// The names of the players that the events of the world gave.
    pub(crate) const fn names(&self) -> &KnownNames {
        &self.names
    }

    /// The texts that the player sent to the world.
    pub(crate) const fn history(&self) -> &History {
        &self.history
    }

    /// The history, for a step of its walk. [`History`] holds the rules of the walk.
    pub(crate) const fn history_mut(&mut self) -> &mut History {
        &mut self.history
    }

    /// Adds `text` to the history of `tab`. An open walk ends first, and its draft goes into the
    /// history before `text`. Gives `text` back if the history kept it, so that the server records it.
    /// The draft is no typed text, so it does not come back.
    pub(crate) fn record(&mut self, tab: Option<&TabKey>, text: &str) -> Option<String> {
        if let Some(draft) = self.history.end_walk(tab) {
            self.history.push(tab, &draft);
        }
        self.history.push(tab, text).then(|| text.to_owned())
    }

    /// Adds to the history of `tab` `held`, the text that the editor held, and then `rest`, the texts of sends that did
    /// not go, so that each Up gives the next one of `rest` and then `held`. It keeps `held` and
    /// at most [`HISTORY_LIMIT`] less one of the others, the first ones, so no push of this call
    /// drops `held`. The caller ends a walk of the history first, because a push drops its draft.
    /// Returns the count of the entries that the history kept.
    pub(crate) fn take_back(&mut self, tab: Option<&TabKey>, held: &str, rest: &[String]) -> usize {
        let rest = &rest[..rest.len().min(HISTORY_LIMIT - 1)];
        let mut kept = usize::from(self.history.push(tab, held));
        for text in rest.iter().rev() {
            kept += usize::from(self.history.push(tab, text));
        }
        kept
    }

    /// Takes the line break, the quote values, the name commands and the state of `listed`, the
    /// entry of this world in a list of the worlds. The session takes its name.
    pub(crate) fn learn(&mut self, listed: ProtoWorld) {
        // The editor holds no control character, and an empty text joins nothing.
        self.line_break = listed
            .line_break
            .filter(|text| !text.is_empty() && !text.chars().any(char::is_control));
        self.quote = QuoteValues::of(listed.quote.as_option());
        self.listed = true;
        self.name_commands = listed.name_commands;
        self.reply = ReplyForm::new(&listed.reply_form);
        self.state = match listed.state.as_known() {
            Some(WorldState::WORLD_STATE_CONNECTING) => WorldStatus::Connecting,
            Some(WorldState::WORLD_STATE_CONNECTED) => WorldStatus::Connected,
            Some(WorldState::WORLD_STATE_DISCONNECTED) => WorldStatus::Disconnected,
            Some(WorldState::WORLD_STATE_RECONNECTING) => WorldStatus::Reconnecting,
            Some(WorldState::WORLD_STATE_UNSPECIFIED) | None => WorldStatus::Unknown,
        };
        // The time of the connect is a fact of a connected world only.
        if self.state != WorldStatus::Connected {
            self.connected_ms = None;
        }
    }

    /// Takes the state, the times and the names of players from an event of the world. `true` if
    /// the state or a time changed.
    pub(crate) fn note(&mut self, event: &mu_proto::Event) -> bool {
        let before = (self.state, self.connected_ms, self.sent_ms);
        match event.kind.as_known() {
            Some(EventKind::EVENT_KIND_CONNECTED) => {
                self.state = WorldStatus::Connected;
                self.connected_ms = Some(event.time_ms);
            }
            Some(EventKind::EVENT_KIND_DISCONNECTED) => {
                self.state = WorldStatus::Disconnected;
                self.connected_ms = None;
            }
            _ => {}
        }
        if event.source.as_known() == Some(Source::SOURCE_PLAYER) {
            self.sent_ms = Some(event.time_ms);
        }
        let typed = event.source.as_known() != Some(Source::SOURCE_GAME);
        let typed = typed.then_some(event.text.as_str());
        self.names.take(&event.player_names, typed);
        self.names.take_listed(&event.listed_names);
        before != (self.state, self.connected_ms, self.sent_ms)
    }

    /// Forgets what the events gave, before a replay of the journal gives it again. The history, the
    /// line break, the name commands and whether the world is gone stay. The next list gives the
    /// state again.
    fn reset(&mut self) {
        self.style = TextStyle::default();
        self.state = WorldStatus::Unknown;
        self.connected_ms = None;
        self.sent_ms = None;
        self.names.clear();
    }
}

/// Whether a list of the worlds is with the server, so a second one does not go.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Listing {
    /// No list is with the server.
    #[default]
    Idle,
    /// A list is with the server, and its reply did not come yet.
    Asked,
    /// A list is with the server, and after the client asked for it, the list of the server
    /// changed or a world connected or disconnected. The reply can be older than that change,
    /// so the client asks again after it.
    AskedBeforeChange,
    /// A list is with the server, and after the client asked for it, the server reset. The reply
    /// can hold the ids of the journal before the Reset, so the client asks again after it.
    AskedBeforeReset,
}

/// How old the reply of a list of the worlds can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ListAge {
    /// The server made the list after each change that the client knows of.
    Current,
    /// The list can be older than a change of the server, but not older than a Reset to another
    /// journal.
    BeforeChange,
    /// The list can be older than a Reset to another journal.
    BeforeReset,
    /// The list came while the client had lost the server, so it can hold the ids of a journal
    /// whose Reset did not come yet.
    DuringLoss,
}

/// Whether the panes can hold lines of a journal.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum JournalLines {
    /// The client got no Reset and no event yet.
    #[default]
    None,
    /// The client got a Reset or an event.
    Possible,
}

/// The most moves of a world to another id that the session keeps for the clients.
const MOVES_MAX: usize = 256;

/// The order of the worlds: the order of [`WorldName`], by the game part and then by the
/// character part. A text that is no world name comes first, in the order of its text. Two worlds
/// can have one name: two that show, until the next list, and a world that left the list beside
/// the world that took its name. Their ids then give the order.
fn order(world: &NamedWorld) -> (Option<WorldName>, &str, WorldId) {
    match world.name().parse::<WorldName>() {
        Ok(name) => (Some(name), "", world.id()),
        Err(_) => (None, world.name(), world.id()),
    }
}

/// The index of a world after [`Session::insert`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Inserted {
    /// The session did not hold the world before.
    New(usize),
    /// The session held the world already.
    Held(usize),
}

impl Inserted {
    /// The index of the world.
    pub(crate) const fn index(self) -> usize {
        match self {
            Self::New(index) | Self::Held(index) => index,
        }
    }
}

/// Texts of sends that did not go, until a client takes them.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) enum Returns {
    /// The texts of a world after a refusal, with its reason.
    Refused {
        /// The world.
        world: WorldId,
        /// The refused text, and the texts behind it.
        texts: Vec<Line>,
        /// The reason.
        reason: String,
    },
    /// The texts that waited while the stream ended or started again.
    Waited {
        /// The texts of each world, in the order of the worlds.
        texts: Vec<(WorldId, Vec<Line>)>,
        /// Why they came back.
        why: &'static str,
    },
}

impl Returns {
    /// The worlds of the texts, in order.
    pub(crate) fn worlds(&self) -> Vec<WorldId> {
        match self {
            Self::Refused { world, .. } => vec![*world],
            Self::Waited { texts, .. } => texts.iter().map(|(world, _)| *world).collect(),
        }
    }

    /// The returned lines of `world`.
    fn of(&self, world: WorldId) -> &[Line] {
        match self {
            Self::Refused {
                world: of, texts, ..
            } if *of == world => texts,
            Self::Refused { .. } => &[],
            Self::Waited { texts, .. } => texts
                .iter()
                .find(|(of, _)| *of == world)
                .map_or(&[], |(_, lines)| lines),
        }
    }

    /// Gives each text of the world `from` to the world `to`.
    fn rekey(&mut self, from: WorldId, to: WorldId) {
        let worlds: Vec<&mut WorldId> = match self {
            Self::Refused { world, .. } => vec![world],
            Self::Waited { texts, .. } => texts.iter_mut().map(|(world, _)| world).collect(),
        };
        for world in worlds.into_iter().filter(|world| **world == from) {
            *world = to;
        }
    }
}

/// The worlds, the focus, the sends and the list of the worlds.
#[derive(Debug, Default)]
pub(crate) struct Session {
    /// The worlds in their order. No world goes away: one that left the list is only gone.
    worlds: Vec<World>,
    /// An index into `worlds`. After the first list, None if and only if there is no world that
    /// is not gone. [`Self::insert`] and [`Self::learn`] can break that rule, and `State` then
    /// moves the focus.
    focus: Option<usize>,
    /// The sends of each world that the server did not answer yet, in the order of the keys.
    sends: Sends,
    /// Where each send of a bound editor was typed, until its answer.
    origins: HashMap<SendId, Origin>,
    /// The count of the sends of bound editors.
    presses: u64,
    /// The texts of sends that did not go, in the order of their return.
    returned: Vec<Returns>,
    /// The cause of the loss of the server, from the end of the event stream until the stream
    /// goes on or starts again, or why the server does not accept this client.
    lost: Option<String>,
    /// True after the server said that it does not accept this client.
    refused: bool,
    /// The server instance and its count of the changes of the list of the worlds that the
    /// watch gave last, or none before the first message and after a failed list.
    list_changes: Option<(InstanceId, u64)>,
    /// Whether a list waits for the stream, because the client had lost the server.
    owes_list: bool,
    listing: Listing,
    /// True until the first list of the worlds ends. While it is set, no world gets the focus.
    first_list: bool,
    /// The reason of the last list of the worlds, if it failed.
    list_failure: Option<String>,
    journal: JournalLines,
    /// The last moves of a world to another id, the oldest first, at most [`MOVES_MAX`].
    moves: VecDeque<WorldMove>,
}

impl Session {
    /// A session with no world that has no list to wait for.
    pub(crate) fn new() -> Self {
        Self::default()
    }

    /// A session with no world whose first list of the worlds is with the server.
    pub(crate) fn starting() -> Self {
        Self {
            listing: Listing::Asked,
            first_list: true,
            ..Self::default()
        }
    }

    /// The world at `index`, an index that this session gave. No world goes away, so such an
    /// index names a world. After [`Self::insert`] adds a world, an older index can name another
    /// one.
    pub(crate) fn at(&self, index: usize) -> &World {
        &self.worlds[index]
    }

    /// The world at `index` as [`Self::at`] gives it, to change.
    pub(crate) fn at_mut(&mut self, index: usize) -> &mut World {
        &mut self.worlds[index]
    }

    /// The index of the world `id`, or `None` if the session does not hold that world.
    pub(crate) fn find(&self, id: WorldId) -> Option<usize> {
        self.worlds.iter().position(|world| world.id() == id)
    }

    /// The index of the world `id`, or `None` if no world with that id shows.
    pub(crate) fn find_shown(&self, id: WorldId) -> Option<usize> {
        self.find(id).filter(|&index| !self.worlds[index].gone)
    }

    /// The index of the world that shows with exactly the name `name`, or `None` for a name that
    /// no such world has. A world of the list goes before a world that only an event gave.
    pub(crate) fn find_named(&self, name: &str) -> Option<usize> {
        let named = || self.shown().filter(|(_, world)| world.name() == name);
        named()
            .find(|(_, world)| world.listed)
            .or_else(|| named().next())
            .map(|(index, _)| index)
    }

    /// The index of the open world with the name `name`, as the field `open` of [`World`] says. A
    /// world that shows goes before a gone one.
    pub(crate) fn find_open(&self, name: &str) -> Option<usize> {
        let open = || {
            let worlds = self.worlds.iter().enumerate();
            worlds.filter(|(_, world)| world.open && world.name() == name)
        };
        open()
            .find(|(_, world)| !world.gone)
            .or_else(|| open().next())
            .map(|(index, _)| index)
    }

    /// The name of the world `id`, or `None` if the session does not hold that world. Each part
    /// that needs a name reads it here: the choice of a layout, a pattern of `worlds` and a text
    /// for the person.
    pub(crate) fn name_of(&self, id: WorldId) -> Option<&str> {
        self.find(id).map(|index| self.worlds[index].name())
    }

    /// The id that holds what the session held for `id`: the id itself while a world has it, or
    /// else the id after each move of the world that the session still knows. A world can have
    /// an id that an older move left, so the check of the worlds comes first.
    pub(crate) fn moved(&self, id: WorldId) -> WorldId {
        if self.find(id).is_some() {
            return id;
        }
        let step = |id, each: &WorldMove| if each.from == id { each.to } else { id };
        self.moves.iter().fold(id, step)
    }

    /// The last moves of a world to another id, the oldest first.
    pub(crate) fn moves(&self) -> Vec<WorldMove> {
        self.moves.iter().copied().collect()
    }

    /// The index where `world` goes in the sorted worlds.
    fn place(&self, world: &NamedWorld) -> usize {
        self.worlds
            .partition_point(|each| order(&each.named) < order(world))
    }

    /// Adds the world `id` with the name `name` in its order if the session does not hold the id.
    /// The focus stays on its world.
    pub(crate) fn insert(&mut self, id: WorldId, name: &str) -> Inserted {
        if let Some(index) = self.find(id) {
            return Inserted::Held(index);
        }
        let world = World::new(id, name);
        let index = self.place(&world.named);
        self.worlds.insert(index, world);
        if let Some(focus) = self.focus.as_mut().filter(|focus| **focus >= index) {
            *focus += 1;
        }
        Inserted::New(index)
    }

    /// Gives the world at `index` the id and the name of `named`, and puts it at its place in the
    /// order. The focus stays on its world. Gives the index of the world after that.
    fn replace(&mut self, index: usize, named: NamedWorld) -> usize {
        let focused = self.focused().map(World::id);
        let had_focus = self.focus == Some(index);
        let mut world = self.worlds.remove(index);
        world.named = named;
        let to = self.place(&world.named);
        self.worlds.insert(to, world);
        self.focus = if had_focus {
            Some(to)
        } else {
            focused.and_then(|id| self.find(id))
        };
        to
    }

    /// Gives the world at `index` the name `name`, and puts it at its place in the order. Each
    /// state of the world stays, because its key is the id, and each send of the world takes the
    /// name. Gives the index of the world after that.
    pub(crate) fn rename(&mut self, index: usize, name: &str) -> usize {
        let named = NamedWorld::new(self.worlds[index].id(), name);
        self.sends.rename(&named);
        self.replace(index, named)
    }

    /// Moves the world at `index` to the id `to`, with each send and each returned text that the
    /// session holds for it, and keeps the move for the clients. Gives the index of the world
    /// after that.
    pub(crate) fn move_to(&mut self, index: usize, to: WorldId) -> usize {
        let from = self.worlds[index].id();
        let named = NamedWorld::new(to, self.worlds[index].name());
        self.sends.move_world(from, &named);
        for returns in &mut self.returned {
            returns.rekey(from, to);
        }
        let number = self.moves.back().map_or(1, |last| last.number + 1);
        if self.moves.len() == MOVES_MAX {
            self.moves.pop_front();
        }
        self.moves.push_back(WorldMove { number, from, to });
        self.replace(index, named)
    }

    /// Ends the open state of the world at `index`: an event or a list named its id.
    pub(crate) fn close(&mut self, index: usize) {
        self.worlds[index].open = false;
    }

    /// Each world, in their order, to change.
    pub(crate) fn worlds_mut(&mut self) -> impl Iterator<Item = &mut World> {
        self.worlds.iter_mut()
    }

    /// Each world, in their order.
    pub(crate) fn worlds(&self) -> impl Iterator<Item = &World> {
        self.worlds.iter()
    }

    /// Each world that is not gone, with its index, in their order.
    pub(crate) fn shown(&self) -> impl Iterator<Item = (usize, &World)> {
        self.worlds
            .iter()
            .enumerate()
            .filter(|(_, world)| !world.gone)
    }

    /// The index of the current world.
    pub(crate) const fn focus(&self) -> Option<usize> {
        self.focus
    }

    /// The current world.
    pub(crate) fn focused(&self) -> Option<&World> {
        self.worlds.get(self.focus?)
    }

    /// Whether the world at `index` can take the focus: the first list ended, and the world is not
    /// gone.
    pub(crate) fn takes_focus(&self, index: usize) -> bool {
        !self.first_list && self.worlds.get(index).is_some_and(|world| !world.gone)
    }

    /// Gives the focus to the world at `index`. For a world that cannot take the focus, as
    /// [`Self::takes_focus`] says, it does nothing.
    pub(crate) fn focus_on(&mut self, index: usize) {
        if self.takes_focus(index) {
            self.focus = Some(index);
        }
    }

    /// Takes the focus from a gone world after which no world shows.
    pub(crate) fn leave_focus(&mut self) {
        debug_assert!(self.next_shown().is_none(), "a world shows");
        self.focus = None;
    }

    /// The world that becomes current after the current world left the list: the next one that
    /// is not gone, or else the first one. With no current world, it is the first one.
    pub(crate) fn next_shown(&self) -> Option<usize> {
        let after = self
            .focus
            .and_then(|focus| self.shown().find(|(index, _)| *index > focus));
        after
            .or_else(|| self.shown().next())
            .map(|(index, _)| index)
    }

    /// Takes the ids of a new list of the worlds: a world whose id `list` does not hold is gone
    /// until a later list holds it. With `closes` on, no world is open after it. The facts of
    /// each world go to [`World::learn`].
    pub(crate) fn learn(&mut self, list: &HashSet<WorldId>, closes: bool) {
        for world in &mut self.worlds {
            world.gone = !list.contains(&world.id());
            world.open &= !closes;
        }
    }

    /// Whether the client waits for the end of the first list of the worlds.
    pub(crate) const fn first_list(&self) -> bool {
        self.first_list
    }

    /// Ends the first list of the worlds. The result is the world that then takes the focus, or
    /// `None` if no world shows or if the first list ended before.
    pub(crate) fn end_first_list(&mut self) -> Option<usize> {
        std::mem::take(&mut self.first_list)
            .then(|| self.next_shown())
            .flatten()
    }

    /// The reason of the last list of the worlds, if it failed.
    pub(crate) fn list_failure(&self) -> Option<&str> {
        self.list_failure.as_deref()
    }

    /// Asks for a list of the worlds. `true` if the call must go, and `false` if a list is with
    /// the server already.
    ///
    /// While the client has lost the server, the list waits for the Reset or the resume. Other
    /// calls can reach a new server before the stream does, and only the stream says if the ids
    /// of the worlds are still valid. The watch opens again only after a pause, so the loss of
    /// the stream comes before the first message of the new server.
    pub(crate) fn ask(&mut self) -> bool {
        if self.lost.is_some() {
            self.owes_list = true;
            return false;
        }
        let goes = self.listing == Listing::Idle;
        if goes {
            self.listing = Listing::Asked;
        }
        goes
    }

    /// Asks for a list of the worlds after a change of the server, as [`Self::ask`] does. A list
    /// that is with the server can be older than the change, so [`Self::listed`] then asks for
    /// one more.
    pub(crate) fn ask_again(&mut self) -> bool {
        if self.listing == Listing::Asked {
            self.listing = Listing::AskedBeforeChange;
        }
        self.ask()
    }

    /// Asks for a list of the worlds after a Reset to another journal, as [`Self::ask_again`] does.
    /// A list that is with the server can hold the ids of the journal before the Reset, and
    /// [`Self::listed`] says so.
    pub(crate) fn ask_after_reset(&mut self) -> bool {
        self.owes_list = false;
        if self.listing != Listing::Idle {
            self.listing = Listing::AskedBeforeReset;
        }
        self.ask()
    }

    /// Asks again as [`Self::ask_again`] does, if `count` is a new count of the changes of the
    /// list. A count names a list only on its own `instance`: a new instance counts from 0, and
    /// its configuration can differ with the same count.
    pub(crate) fn list_changed(&mut self, instance: InstanceId, count: u64) -> bool {
        let mark = Some((instance, count));
        if mark == self.list_changes {
            return false;
        }
        self.list_changes = mark;
        self.ask_again()
    }

    /// Takes the end of the list that was with the server, with the reason `failure` if it
    /// failed, and says how old the reply can be. For a reply that is not
    /// [`ListAge::Current`], the client asks once more, and the caller does not call
    /// [`Self::end_first_list`]. After a failed list, the next change that the watch names asks
    /// again.
    pub(crate) fn listed(&mut self, failure: Option<&str>) -> ListAge {
        let age = match self.listing {
            _ if self.lost.is_some() && failure.is_none() => ListAge::DuringLoss,
            Listing::Idle | Listing::Asked => ListAge::Current,
            Listing::AskedBeforeChange => ListAge::BeforeChange,
            Listing::AskedBeforeReset => ListAge::BeforeReset,
        };
        self.listing = Listing::Idle;
        self.list_failure = failure.map(str::to_owned);
        if failure.is_some() {
            self.list_changes = None;
        }
        age
    }

    /// Drops the entries and the walk of the history of each world, because a new journal fills
    /// them again. `true` if a history held an entry.
    pub(crate) fn clear_histories(&mut self) -> bool {
        let mut held = false;
        for world in &mut self.worlds {
            held |= !world.history.is_empty();
            world.history.clear();
        }
        held
    }

    /// Clears the state of each world for a replay of the journal, after the stream started
    /// again, and marks each world as open, because the journal can be another one that gives
    /// its name another id. `true` if the panes can hold lines of a journal, so the caller clears
    /// them.
    pub(crate) fn reset(&mut self) -> bool {
        self.replay();
        for world in &mut self.worlds {
            world.open = true;
        }
        std::mem::replace(&mut self.journal, JournalLines::Possible) == JournalLines::Possible
    }

    /// Clears the state of each world for a replay of the journal that the client read before. The
    /// journal is the same one, so each world keeps its id.
    pub(crate) fn replay(&mut self) {
        self.lost = None;
        for world in &mut self.worlds {
            world.reset();
        }
    }

    /// Notes that an event came, so the stream runs and a pane can hold a line of a journal.
    /// `true` if the client had lost the server.
    pub(crate) fn event_came(&mut self) -> bool {
        self.journal = JournalLines::Possible;
        self.lost.take().is_some()
    }

    /// Notes that the stream goes on after a loss. `true` if a list that waited for it must go.
    pub(crate) fn resume(&mut self) -> bool {
        self.lost = None;
        self.ask_owed()
    }

    /// Asks for the list that waited for the stream. `true` if the call must go.
    pub(crate) fn ask_owed(&mut self) -> bool {
        std::mem::take(&mut self.owes_list) && self.ask_again()
    }

    /// Notes that the stream ended with `cause`. `true` for the first end since the stream ran,
    /// because one loss gives one notice. A later end keeps the first cause.
    pub(crate) fn lose(&mut self, cause: &str) -> bool {
        let first = self.lost.is_none();
        self.lost.get_or_insert_with(|| cause.to_owned());
        first
    }

    /// Notes that the server does not accept this client, and keeps `cause` in place of an
    /// earlier one. `true` for the first time.
    pub(crate) fn refuse(&mut self, cause: &str) -> bool {
        self.lost = Some(cause.to_owned());
        !std::mem::replace(&mut self.refused, true)
    }

    /// The cause of the loss of the server, if the client lost it.
    pub(crate) fn lost(&self) -> Option<&str> {
        self.lost.as_deref()
    }

    /// The sends of each world that the server did not answer yet.
    pub(crate) const fn sends(&self) -> &Sends {
        &self.sends
    }

    /// Adds `lines` to the sends of `world`, and gives the send that goes now, if any.
    pub(crate) fn send(
        &mut self,
        world: &NamedWorld,
        lines: impl IntoIterator<Item = Line>,
    ) -> Option<Send> {
        let mut released = None;
        for line in lines {
            let now = self.sends.add(world, [line.text]);
            released = released.or(now);
            if let Some(origin) = line.origin {
                self.origins.insert(self.sends.last_id(), origin);
            }
        }
        released
    }

    /// The number for the lines of the next send of a bound editor.
    pub(crate) const fn next_press(&mut self) -> u64 {
        self.presses += 1;
        self.presses
    }

    /// The line of `send`, which comes back from the queue.
    pub(crate) fn line_of(&mut self, send: Send) -> Line {
        Line {
            origin: self.origins.remove(&send.id()),
            text: send.into_text(),
        }
    }

    /// Takes the answer of the server to the send `id`.
    pub(crate) fn answered(&mut self, id: SendId, answer: &SendAnswer) -> Answered {
        if matches!(answer, SendAnswer::Taken(_)) {
            self.origins.remove(&id);
        }
        self.sends.answered(id, answer)
    }

    /// Takes out the texts of the sends that wait behind the send with the server, by world, in
    /// the order of the worlds. The send with the server stays, so its reply still moves on or
    /// gives back only that send.
    pub(crate) fn take_waiting(&mut self) -> Vec<(WorldId, Vec<Line>)> {
        let mut lost: HashMap<WorldId, Vec<Send>> = self.sends.lost().into_iter().collect();
        self.worlds
            .iter()
            .filter_map(|world| {
                let back = lost.remove(&world.id())?;
                let lines = back.into_iter().map(|send| Line {
                    origin: self.origins.remove(&send.id()),
                    text: send.into_text(),
                });
                Some((world.id(), lines.collect()))
            })
            .collect()
    }

    /// Keeps `returns` until [`Self::take_returned`] takes it.
    pub(crate) fn give_back(&mut self, returns: Returns) {
        self.returned.push(returns);
    }

    /// The worlds with a returned text, each one time, in the order of their return.
    pub(crate) fn returned(&self) -> Vec<WorldId> {
        let mut worlds: Vec<WorldId> = Vec::new();
        for world in self.returned.iter().flat_map(Returns::worlds) {
            if !worlds.contains(&world) {
                worlds.push(world);
            }
        }
        worlds
    }

    /// The places of bound editors that a returned text of `world` goes to, each one time.
    pub(crate) fn returned_places(&self, world: WorldId) -> Vec<Place> {
        let lines = self.returned.iter().flat_map(|returns| returns.of(world));
        let mut places: Vec<Place> = Vec::new();
        for origin in lines.filter_map(|line| line.origin.as_ref()) {
            if !places.contains(&origin.place) {
                places.push(origin.place.clone());
            }
        }
        places
    }

    /// Takes out the returned texts of the worlds that `wanted` takes, in the order of their
    /// return. So each text goes to one caller, one time.
    pub(crate) fn take_returned(
        &mut self,
        wanted: impl Fn(WorldId, &[Line]) -> bool,
    ) -> Vec<Returns> {
        let mut taken = Vec::new();
        let mut kept = Vec::new();
        for returns in std::mem::take(&mut self.returned) {
            match returns {
                Returns::Refused {
                    world, ref texts, ..
                } if wanted(world, texts) => taken.push(returns),
                Returns::Refused { .. } => kept.push(returns),
                Returns::Waited { texts, why } => {
                    let (out, stay): (Vec<_>, Vec<_>) = texts
                        .into_iter()
                        .partition(|(world, lines)| wanted(*world, lines));
                    if !out.is_empty() {
                        taken.push(Returns::Waited { texts: out, why });
                    }
                    if !stay.is_empty() {
                        kept.push(Returns::Waited { texts: stay, why });
                    }
                }
            }
        }
        self.returned = kept;
        taken
    }
}
