//! The session with the server: the worlds and their states, the focus, the sends that wait and
//! the list of the worlds. It does no I/O and gives no effect, so its
//! methods say what the caller must do.

use std::collections::{HashMap, HashSet};

use mu_client::{Answered, InstanceId, Send, SendAnswer, SendId, Sends};
use mu_config::{ReplyForm, WorldId};
use mu_proto::{EventKind, Source, World as ProtoWorld, WorldState};

use crate::edge::{TextStyle, WorldStatus};
use crate::history::{HISTORY_LIMIT, History};
use crate::names::KnownNames;
use crate::quote::QuoteValues;

/// One world, with what the events and the lists of the worlds gave.
#[derive(Debug)]
pub(crate) struct World {
    id: String,
    unseen: bool,
    /// The SGR style at the end of the last game line, which the next game line starts with.
    style: TextStyle,
    /// The text that the game reads as a line break inside one command, from the list of the
    /// worlds. None for a world that has none, or that no list held yet, and for a text that is
    /// empty or holds a control character.
    line_break: Option<String>,
    /// The quote values of the world, from the list of the worlds. The defaults for a world that
    /// no list held yet, and for a list with no quote values.
    quote: QuoteValues,
    /// True once a list of the worlds held this world, so `line_break` is known.
    listed: bool,
    /// True while the last list of the worlds did not hold this world. The tabs, the moves of
    /// the focus and the world arguments skip it, and its panes, editors and history stay.
    gone: bool,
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
    fn new(id: &str) -> Self {
        Self {
            id: id.to_owned(),
            unseen: false,
            style: TextStyle::default(),
            line_break: None,
            quote: QuoteValues::default(),
            listed: false,
            gone: false,
            history: History::default(),
            state: WorldStatus::Unknown,
            connected_ms: None,
            sent_ms: None,
            name_commands: Vec::new(),
            reply: Ok(ReplyForm::default()),
            names: KnownNames::default(),
        }
    }

    /// The id of the world, such as `alpha/aria`.
    pub(crate) fn id(&self) -> &str {
        &self.id
    }

    /// Whether the world has news that the player did not see: an event that counts as activity, or
    /// a send that came back, while the world did not have the focus.
    pub(crate) const fn unseen(&self) -> bool {
        self.unseen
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

    /// Adds `text` to the history. An open walk ends first, and its draft goes into the history
    /// before `text`. Gives `text` back if the history kept it, so that the server records it.
    /// The draft is no typed text, so it does not come back.
    pub(crate) fn record(&mut self, text: &str) -> Option<String> {
        if let Some(draft) = self.history.end_walk() {
            self.history.push(&draft);
        }
        self.history.push(text).then(|| text.to_owned())
    }

    /// Adds `held`, the text that the editor held, and then `rest`, the texts of sends that did
    /// not go, so that each Up gives the next one of `rest` and then `held`. It keeps `held` and
    /// at most [`HISTORY_LIMIT`] less one of the others, the first ones, so no push of this call
    /// drops `held`. The caller ends a walk of the history first, because a push drops its draft.
    /// Returns the count of the entries that the history kept.
    pub(crate) fn take_back(&mut self, held: &str, rest: &[String]) -> usize {
        let rest = &rest[..rest.len().min(HISTORY_LIMIT - 1)];
        let mut kept = usize::from(self.history.push(held));
        for text in rest.iter().rev() {
            kept += usize::from(self.history.push(text));
        }
        kept
    }

    /// Takes the line break, the quote values, the name commands and the state of `listed`, the
    /// world of this id in a list of the worlds.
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
        self.unseen = false;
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
    /// A list is with the server, and after the client asked for it, the server reset or its
    /// list changed. The reply can be older than that change, so the client asks again after
    /// it.
    AskedBeforeChange,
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

/// The order of the worlds: the order of [`WorldId`], by the game part and then by the
/// character part. A text that is no world id comes first, in the order of its text.
fn order(id: &str) -> (Option<WorldId>, &str) {
    match id.parse::<WorldId>() {
        Ok(world) => (Some(world), ""),
        Err(_) => (None, id),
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
        world: String,
        /// The refused text, and the texts behind it.
        texts: Vec<String>,
        /// The reason.
        reason: String,
    },
    /// The texts that waited while the stream ended or started again.
    Waited {
        /// The texts of each world, in the order of the worlds.
        texts: Vec<(String, Vec<String>)>,
        /// Why they came back.
        why: &'static str,
    },
}

impl Returns {
    /// The worlds of the texts, in order.
    pub(crate) fn worlds(&self) -> Vec<&str> {
        match self {
            Self::Refused { world, .. } => vec![world],
            Self::Waited { texts, .. } => texts.iter().map(|(world, _)| world.as_str()).collect(),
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
    /// The texts of sends that did not go, in the order of their return.
    returned: Vec<Returns>,
    /// True from the end of the event stream until the stream goes on or starts again.
    lost: bool,
    /// True after the server said that it does not accept this client.
    refused: bool,
    /// The server instance and its count of the changes of the list of the worlds that the
    /// watch gave last, or none before the first message and after a failed list.
    list_changes: Option<(InstanceId, u64)>,
    listing: Listing,
    /// True until the first list of the worlds ends. While it is set, no world gets the focus.
    first_list: bool,
    /// The reason of the last list of the worlds, if it failed.
    list_failure: Option<String>,
    journal: JournalLines,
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

    /// The index of `id`, or `None` if the session does not hold that world.
    pub(crate) fn find(&self, id: &str) -> Option<usize> {
        self.search(id)
            .ok()
            .filter(|&index| self.worlds[index].id == id)
    }

    /// The index of `id`, or `None` if no world with that id shows.
    pub(crate) fn find_shown(&self, id: &str) -> Option<usize> {
        self.find(id).filter(|&index| !self.worlds[index].gone)
    }

    /// The index of `id` in the sorted worlds, or the index where it goes.
    fn search(&self, id: &str) -> Result<usize, usize> {
        self.worlds
            .binary_search_by(|world| order(&world.id).cmp(&order(id)))
    }

    /// Adds the world `id` in its order if it is new. The focus stays on its world.
    pub(crate) fn insert(&mut self, id: &str) -> Inserted {
        match self.search(id) {
            Ok(index) => Inserted::Held(index),
            Err(index) => {
                self.worlds.insert(index, World::new(id));
                if let Some(focus) = self.focus.as_mut().filter(|focus| **focus >= index) {
                    *focus += 1;
                }
                Inserted::New(index)
            }
        }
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

    /// Gives the focus to the world at `index` and clears its unseen mark. For a world that cannot
    /// take the focus, as [`Self::takes_focus`] says, it does nothing.
    pub(crate) fn focus_on(&mut self, index: usize) {
        if self.takes_focus(index) {
            self.worlds[index].unseen = false;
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

    /// Marks the world at `index` as unseen, unless it is the current world. `true` if the mark is
    /// new.
    pub(crate) fn mark_unseen(&mut self, index: usize) -> bool {
        self.focus != Some(index) && !std::mem::replace(&mut self.worlds[index].unseen, true)
    }

    /// Takes the ids of a new list of the worlds: a world that `list` does not hold is gone until
    /// a later list holds it. The facts of each world go to [`World::learn`].
    pub(crate) fn learn(&mut self, list: &[ProtoWorld]) {
        let held: HashSet<&str> = list.iter().map(|world| world.id.as_str()).collect();
        for world in &mut self.worlds {
            world.gone = !held.contains(world.id.as_str());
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
    pub(crate) fn ask(&mut self) -> bool {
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
    /// failed. `true` if the reply can be older than a change of the server: the client then asks
    /// once more, and the caller does not call [`Self::end_first_list`]. After a failed list, the next
    /// message of the watch asks again.
    pub(crate) fn listed(&mut self, failure: Option<&str>) -> bool {
        let again = self.listing == Listing::AskedBeforeChange;
        self.listing = Listing::Idle;
        self.list_failure = failure.map(str::to_owned);
        if failure.is_some() {
            self.list_changes = None;
        }
        again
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
    /// again. `true` if the panes can hold lines of a journal, so the caller clears them.
    pub(crate) fn reset(&mut self) -> bool {
        self.lost = false;
        for world in &mut self.worlds {
            world.reset();
        }
        std::mem::replace(&mut self.journal, JournalLines::Possible) == JournalLines::Possible
    }

    /// Notes that an event came, so the stream runs and a pane can hold a line of a journal.
    /// `true` if the client had lost the server.
    pub(crate) const fn event_came(&mut self) -> bool {
        self.journal = JournalLines::Possible;
        std::mem::replace(&mut self.lost, false)
    }

    /// Notes that the stream goes on after a loss.
    pub(crate) const fn resume(&mut self) {
        self.lost = false;
    }

    /// Notes that the stream ended. `true` for the first end since the stream ran, because one
    /// loss gives one notice.
    pub(crate) const fn lose(&mut self) -> bool {
        !std::mem::replace(&mut self.lost, true)
    }

    /// Notes that the server does not accept this client. `true` for the first time.
    pub(crate) const fn refuse(&mut self) -> bool {
        self.lost = true;
        !std::mem::replace(&mut self.refused, true)
    }

    /// Whether the client lost the server.
    pub(crate) const fn lost(&self) -> bool {
        self.lost
    }

    /// The sends of each world that the server did not answer yet.
    pub(crate) const fn sends(&self) -> &Sends {
        &self.sends
    }

    /// Adds `texts` to the sends of `world`, and gives the send that goes now, if any.
    pub(crate) fn send(
        &mut self,
        world: &str,
        texts: impl IntoIterator<Item = String>,
    ) -> Option<Send> {
        self.sends.add(world, texts)
    }

    /// Takes the answer of the server to the send `id`.
    pub(crate) fn answered(&mut self, id: SendId, answer: &SendAnswer) -> Answered {
        self.sends.answered(id, answer)
    }

    /// Takes out the texts of the sends that wait behind the send with the server, by world, in
    /// the order of the worlds. The send with the server stays, so its reply still moves on or
    /// gives back only that send.
    pub(crate) fn take_waiting(&mut self) -> Vec<(String, Vec<String>)> {
        let mut lost: HashMap<String, Vec<Send>> = self.sends.lost().into_iter().collect();
        self.worlds
            .iter()
            .filter_map(|world| {
                let back = lost.remove(&world.id)?;
                Some((
                    world.id.clone(),
                    back.into_iter().map(Send::into_text).collect(),
                ))
            })
            .collect()
    }

    /// Keeps `returns` until [`Self::take_returned`] takes it.
    pub(crate) fn give_back(&mut self, returns: Returns) {
        self.returned.push(returns);
    }

    /// The worlds with a returned text, each one time, in the order of their return.
    pub(crate) fn returned(&self) -> Vec<String> {
        let mut worlds: Vec<String> = Vec::new();
        for world in self.returned.iter().flat_map(Returns::worlds) {
            if !worlds.iter().any(|each| each == world) {
                worlds.push(world.to_owned());
            }
        }
        worlds
    }

    /// Takes out the returned texts of the worlds that `wanted` takes, in the order of their
    /// return. So each text goes to one caller, one time.
    pub(crate) fn take_returned(&mut self, wanted: impl Fn(&str) -> bool) -> Vec<Returns> {
        let mut taken = Vec::new();
        let mut kept = Vec::new();
        for returns in std::mem::take(&mut self.returned) {
            match returns {
                Returns::Refused { ref world, .. } if wanted(world) => taken.push(returns),
                Returns::Refused { .. } => kept.push(returns),
                Returns::Waited { texts, why } => {
                    let (out, stay): (Vec<_>, Vec<_>) =
                        texts.into_iter().partition(|(world, _)| wanted(world));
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
