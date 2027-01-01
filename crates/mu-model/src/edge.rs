//! The types that the interface of the core carries. Each one holds only owned values, and no
//! type of the API or of the API client.

use std::collections::{BTreeMap, HashSet};

use mu_config::layout::{BlockName, Layout};
use mu_config::theme::Color;
use mu_config::{EditorCounts, EditorTarget, KeyContext, Label, Segment, TimeDividers, Ways};
use mu_drafts::{Draft, DraftId, DraftTarget, ListedDraft};

use crate::{Target, WorldId, clean};

/// Gives the type of an id its first value and its next one, for the core alone. The type itself is
/// outside the macro, because the source rule of the interface reads no macro.
macro_rules! counts_up {
    ($name:ident) => {
        impl $name {
            /// The id before the first one.
            pub(crate) const NONE: Self = Self(0);

            /// The id after this one.
            pub(crate) const fn next(self) -> Self {
                Self(self.0 + 1)
            }
        }
    };
}

/// The owner of a line of no world in a shared pane. No world name is this word, because a world
/// name holds a `/`.
pub const CLIENT_OWNER: &str = "client";

/// Who a pane or a line belongs to.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum Owner {
    /// One world, by its id.
    World(WorldId),
    /// No world.
    Client,
    /// The worlds that a list of patterns matches: the pane of an output with `worlds`. It holds
    /// the patterns of the list as text, so two lists give two panes.
    Worlds(Vec<String>),
}

/// The key of an output pane or an editor: its owner and the name of its block, and for the pane
/// of a tab or a bound editor, the key of the tab.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PaneKey {
    /// The owner.
    pub owner: Owner,
    /// The name of the block.
    pub block: BlockName,
    /// For an output, the key of the tab, or none for the pane of the output, which is the tab
    /// `all`. For an editor, the key that [`Target::tab_key`] gives, or none with no binding.
    pub tab: Option<TabKey>,
}

/// What the lines of a tab share: the world of the line in a pane of an output with `worlds`, and
/// the stream or the set of the other persons.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct TabKey {
    /// The world of the lines, or none in a pane of one world.
    pub world: Option<WorldId>,
    /// The stream or the set of persons.
    pub part: TabPart,
}

/// The part of a tab key that its group gives.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TabPart {
    /// The name of a stream, for `group = "stream"`. The empty name is a bound editor with no
    /// target.
    Stream(String),
    /// The names of the other persons in lower case and in sorted order, for `group = "player"`.
    Persons(Vec<String>),
}

/// The id of an output pane. It names one pane while the core lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct PaneId(u32);

impl PaneId {
    /// The id of the first pane.
    pub(crate) const FIRST: Self = Self(0);

    /// The id of the pane at `index` of the list of the panes.
    pub(crate) fn at(index: usize) -> Self {
        Self(u32::try_from(index).unwrap_or(u32::MAX))
    }

    /// The index of the pane in the list of the panes.
    pub(crate) fn index(self) -> usize {
        usize::try_from(self.0).unwrap_or(usize::MAX)
    }
}

/// The numbers of the lines that a pane holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    /// The number of the oldest line. In a pane with no line, it is the number of the next line.
    pub oldest: u64,
    /// The number of the newest line, or none in a pane with no line.
    pub newest: Option<u64>,
}

/// The level of a notice of the client.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Level {
    /// A fact that the user can read or skip.
    Info,
    /// The client or the server refused what the user asked, or a result does not show.
    Warning,
    /// A call to the server failed, the server sent bad data, or the event stream ended.
    Error,
}

/// Who sent the line that an echo shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sender {
    /// The player.
    Player,
    /// The server, with an anti-idle line.
    System,
}

/// What a line is. A view adds the leader and the style of its theme for the kind.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineKind {
    /// A line of a game.
    Game,
    /// A line that went to a game.
    Echo(Sender),
    /// An event of the system or a credential.
    System,
    /// A notice of the client.
    Notice(Level),
    /// A picture that a line of the game names. Its line comes after the text of that line, and the
    /// text of this line is the URL.
    Image {
        /// The number of the event, which [`Core::ask_picture`](crate::Core::ask_picture) needs.
        event: u64,
    },
}

/// The style that a text has of its own: two colors and the attributes.
#[expect(
    clippy::struct_excessive_bools,
    reason = "each attribute is on or off, and no two exclude each other"
)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TextStyle {
    /// The foreground color.
    pub fg: Color,
    /// The background color.
    pub bg: Color,
    /// Bold text.
    pub bold: bool,
    /// Dim text.
    pub dim: bool,
    /// Italic text.
    pub italic: bool,
    /// Underlined text.
    pub underline: bool,
    /// The two colors change places.
    pub reverse: bool,
    /// Text that blinks slowly.
    pub slow_blink: bool,
    /// Text that blinks fast.
    pub rapid_blink: bool,
    /// Text that does not show.
    pub hidden: bool,
    /// Text with a line through it.
    pub crossed_out: bool,
}

/// A part of a text with one style. The text between two runs has the default style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct StyleRun {
    /// The byte of the text where the run starts.
    pub start: u32,
    /// The byte of the text after the run.
    pub end: u32,
    /// The style.
    pub style: TextStyle,
}

/// A text with its styles.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct StyledText {
    /// The text. A text that the core gives has no control character and no hidden character.
    /// [`clean_styled`](crate::text::clean_styled) makes any other text so.
    pub text: String,
    /// The runs of the text with a style, in order.
    pub runs: Vec<StyleRun>,
    /// Whether the core left a hidden character out of the text.
    pub left_out: bool,
}

/// The boundary between a line and the line directly above it in its pane. A client can draw a row
/// for it. The row is no line, and it has no number.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Divider {
    /// The new date, if the date of the line is not the date of the last line of an event above
    /// it. A notice is of no event, so the comparison skips it.
    pub day: Option<NewDay>,
    /// The reconnect, if the world of the line was away for 5 minutes or more, in all, since its
    /// last line in the pane.
    pub reconnect: Option<Reconnect>,
}

/// The first line of another date.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct NewDay {
    /// The time of the line, in milliseconds since the Unix epoch.
    pub time_ms: i64,
    /// Whether the line that [`Divider::day`] compares it with is of another year.
    pub other_year: bool,
}

/// The first line of a world after it was away. [`Line::owner`] names the world in a shared pane.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Reconnect {
    /// The time of the last connect, in milliseconds since the Unix epoch.
    pub connected_ms: i64,
    /// Whether the day of the connect is not the day of the line.
    pub other_day: bool,
    /// How long the world was away in all since its last line in the pane, in milliseconds.
    pub away_ms: i64,
}

/// One line of a pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Line {
    /// The number of the line in its pane.
    pub number: u64,
    /// The owner of the line, in the shared pane of an output with `worlds`: the name of its world,
    /// or `client` for a line of no world. None in each other pane.
    pub owner: Option<String>,
    /// What the line is.
    pub kind: LineKind,
    /// The text, with no control character and no hidden character. The URL of an image line can
    /// hold a hidden character, because the server knows the picture by that URL.
    pub text: String,
    /// The runs of the text with a style, in order: the styles of the game with the styles of the
    /// line rules over them.
    pub runs: Vec<StyleRun>,
    /// Whether the core left a hidden character out of the text. Only a line of the kind
    /// [`LineKind::Game`] says so.
    pub left_out: bool,
    /// The boundary directly above the line, if there is one.
    pub divider: Option<Divider>,
}

/// Some lines of a pane, oldest first.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Page {
    /// The lines. Their numbers have no gap.
    pub lines: Vec<Line>,
    /// The unfinished line of the pane, such as a prompt, if this is the page of the newest
    /// lines.
    pub unfinished: Option<StyledText>,
}

/// The present state of the core. It holds no text of a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Snapshot {
    /// The number of the last change that the snapshot includes.
    pub revision: u64,
    /// The worlds that show, in their order.
    pub worlds: Vec<WorldInfo>,
    /// Whether the core waits for its first list of the worlds. There is no current world then.
    pub listing: bool,
    /// The reason of the last list of the worlds, if it failed.
    pub list_failure: Option<String>,
    /// The cause of the loss of the server, if the core lost it.
    pub lost: Option<String>,
    /// The count of the texts that the server did not answer yet, of all the worlds. It holds the
    /// typed texts that wait for the end of a paced send, and the texts of a paced send that did
    /// not go yet.
    pub unsent: u32,
    /// The current world.
    pub focus: Option<WorldId>,
    /// The last moves of a world to another id, the oldest first. A client moves what it holds for
    /// a world, such as the text of its editor, for each one whose number it did not see.
    pub moves: Vec<WorldMove>,
    /// The layout on the screen: the layout of the current world.
    pub layout: LayoutInfo,
    /// The id of the layout on the screen.
    pub layout_id: LayoutId,
    /// The target of each editor of the layout on the screen that has a binding, by its block.
    pub targets: BTreeMap<BlockName, Target>,
    /// The block of the pane of the current world, or of no world, in the layout on the screen.
    /// A client finds that pane with [`Snapshot::world_pane`].
    pub world_block: BlockName,
    /// The edit of the layout that runs.
    pub edit: Option<EditInfo>,
    /// Each output pane, also a pane that no layout shows now.
    pub panes: Vec<PaneInfo>,
    /// The names of the streams of the lines that the client got, at most 64, those seen last, in
    /// the order of the text, with no internal stream. No [`Changed`] names them, so a client reads
    /// a new snapshot when it needs them.
    pub streams: Vec<String>,
    /// The info notice that shows now.
    pub status: Option<NoticeInfo>,
    /// The warning or the error that shows now.
    pub alert: Option<AlertInfo>,
    /// The load of the journal that runs.
    pub load: Option<LoadInfo>,
    /// The count of the loads that ended the edits of the client. A load can start and end between
    /// two snapshots, and only this count then shows it. A load after a change of the streams of the
    /// same journal ends no edit, so it does not count.
    pub loads: u64,
    /// The configuration of the client.
    pub configuration: Configuration,
    /// The worlds with a returned text, which [`Core::take_returned`](crate::Core::take_returned)
    /// gives.
    pub returned: Vec<ReturnedFor>,
    /// The count of the answers that [`Core::take_pictures`](crate::Core::take_pictures) gives.
    pub pictures: u32,
    /// The count of the notifications that
    /// [`Core::take_notifications`](crate::Core::take_notifications) gives.
    pub notifications: u32,
    /// The count of the answers that [`Core::take_drafts`](crate::Core::take_drafts) gives.
    pub drafts_found: u32,
    /// The count of the writes of the drafts that did not end. A failed write ended too.
    pub drafts_waiting: u32,
    /// The drafts that are not saved: each one whose last write failed and did not work since, and
    /// each one of a client without a file. A write that still runs is no failure.
    pub unsaved_drafts: HashSet<DraftId>,
    /// The search of the journal, if one is open.
    pub search: Option<SearchInfo>,
    /// The lines around a line of the journal, if they are open.
    pub around: Option<AroundInfo>,
    /// Whether the reason of a failed call of the search or of the lines around a line waits for
    /// [`Core::take_search_failure`](crate::Core::take_search_failure).
    pub search_failed: bool,
    /// The name of the surface of this client, if another client runs it now. The client must end.
    pub lost_surface: Option<String>,
}

/// The kinds of line that a search reads.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SearchKinds {
    /// The lines of the game and the lines that the player sent.
    #[default]
    All,
    /// The lines of the game.
    Game,
    /// The lines that the player sent.
    Sent,
    /// The IC lines: the lines of the game that are in character, as the server finds them with the
    /// configuration of their world.
    Ic,
}

/// A line of the journal: one that a search found, or one of the lines around a line.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct FoundLine {
    /// The sequence number of the event of the line.
    pub seq: u64,
    /// The world of the line.
    pub world: WorldId,
    /// The name that the event of the line holds for its world.
    pub world_name: String,
    /// The time of the line, in milliseconds since the Unix epoch.
    pub time_ms: i64,
    /// Whether the player sent the line. If not, the game sent it.
    pub sent: bool,
    /// The text, with no code of a color. A sent line holds a line feed for each line break of
    /// its world, and the text holds no other control character and no hidden character.
    pub text: String,
    /// The runs of the text with a style, in order. A sent line has none.
    pub runs: Vec<StyleRun>,
    /// Whether the core left a hidden character out of the text. A sent line never says so.
    pub left_out: bool,
    /// The places of the characters that match the search text, in order. A place counts the
    /// graphemes of the text. For one of the lines around a line, the search text is the one of
    /// those lines.
    pub matched: Vec<u32>,
}

/// The texts around the lines of a quote. An empty text means none.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct QuoteEnds {
    /// The text that goes before the lines.
    pub header: String,
    /// The text that goes after the lines.
    pub footer: String,
}

/// What a quote sends, before it goes.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct QuotePlan {
    /// The count of the lines that go, with one for a header and one for a footer. It is 0 if the
    /// quote breaks a rule.
    pub lines: u32,
    /// The count of the texts that go to the game. It is 0 if the quote breaks a rule.
    pub texts: u32,
    /// The wait between two texts, in milliseconds.
    pub wait_ms: u32,
    /// The prefix that the world has for a quote.
    pub prefix: String,
    /// The header and the footer that the world has for a quote.
    pub ends: QuoteEnds,
}

/// What the search of the journal holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SearchInfo {
    /// The count of its lines.
    pub lines: u32,
    /// Whether a call of the search runs or waits.
    pub reading: bool,
    /// Whether older lines can match.
    pub more: bool,
    /// The time of the oldest line that the search read, in milliseconds since the Unix epoch.
    pub reached_ms: Option<i64>,
    /// Whether the lines are still the ones of the search before, because no line of this search
    /// came yet.
    pub earlier: bool,
    /// The count of the answers that the search took, so each answer changes this value.
    pub answers: u64,
}

/// What the lines around a line of the journal hold.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AroundInfo {
    /// The count of the lines.
    pub lines: u32,
    /// Whether a call for these lines runs or waits.
    pub reading: bool,
    /// Whether the journal can hold older lines than these.
    pub older: bool,
    /// The count of the answers that these lines and their finds took, and of the changes of
    /// their search text. So each answer and each new search text changes this value.
    pub answers: u64,
    /// Whether a find runs or waits.
    pub finding: bool,
    /// What the last find gave. None before the first find, while a find runs, and after a find
    /// that a failed call or a new search text ended.
    pub found: Option<FindResult>,
}

/// What a find in the lines around a line gave.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FindResult {
    /// The line of the event with this sequence number, which the lines around a line hold.
    Line(u64),
    /// No line on this side.
    NoLine(Toward),
}

/// A side of the lines around a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Toward {
    /// The lines before the oldest line.
    Older,
    /// The lines after the newest line.
    Newer,
}

/// What a client showed when its user gave a command. The state of the core can be newer, and a
/// command acts on what the user saw. So a client takes this value from the snapshot that it
/// showed, and never from a new one. In Rust, [`Snapshot::seen`] gives it with none in
/// [`Seen::scroll`] and [`Seen::editor`], and the client fills both fields.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Seen {
    /// The current world.
    pub focus: Option<WorldId>,
    /// The worlds, in their order.
    pub worlds: Vec<WorldId>,
    /// The id of the warning or the error.
    pub alert: Option<AlertId>,
    /// The id of the layout.
    pub layout: LayoutId,
    /// The tab in front of each pane with a group that showed.
    pub tabs: Vec<ShownTab>,
    /// The block in front of the pane that the scroll keys of the client move, or none for a client
    /// with no such pane. [`Command::TabNext`] says when a tab step takes this block.
    pub scroll: Option<BlockName>,
    /// The editor with the input focus, whose text a send takes. An editor that the layout binds
    /// sends to its target. With none, a text goes to the current world, and the core refuses it
    /// if [`Seen::bound`] holds an editor.
    pub editor: Option<BlockName>,
    /// The editors that showed as bound. A send from one of them never goes as an ordinary line,
    /// also after its binding went.
    pub bound: Vec<BlockName>,
}

/// The tab in front of a pane with a group, as a client showed it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ShownTab {
    /// The output block of the pane.
    pub block: BlockName,
    /// The tab in front.
    pub tab: TabId,
}

/// A world with a returned text. It can be a world that left the list, so that
/// [`Snapshot::worlds`] does not hold it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReturnedFor {
    /// The world.
    pub world: WorldId,
    /// The name of the world.
    pub name: String,
    /// The editors of the layout of the world with no binding, in the order of the plan. A text
    /// that no bound editor sent goes to one of them. If each editor has a binding, this holds
    /// each editor.
    pub editors: Vec<BlockName>,
    /// The places of bound editors that a returned text goes to.
    pub bound: Vec<Place>,
}

/// One world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WorldInfo {
    /// The name, such as `alpha/aria`.
    pub name: String,
    /// The id that the server gave the world. A rename keeps it. A command names a world by its
    /// name, and each other part of the interface names it by this id.
    pub id: WorldId,
    /// Whether the world has news since its last visit that the person saw on no client, or a text
    /// that came back. The current world never has it.
    pub unseen: bool,
    /// Whether the world is connected.
    pub state: WorldStatus,
    /// The time of the last connect while the world is connected, in milliseconds since the Unix
    /// epoch.
    pub connected_ms: Option<i64>,
    /// The time of the last send to the world from any client.
    pub sent_ms: Option<i64>,
    /// The count of the typed texts that wait: behind the one that is with the server, or for
    /// the end of the paced send of the world. No text of a paced send is in it.
    pub waiting: u32,
    /// The paced send of the world, if it has one.
    pub paced: Option<PacedInfo>,
    /// Whether a list of the worlds held the world, so that `line_break` is known.
    pub listed: bool,
    /// The text that the game reads as a line break inside one command, if the world has one.
    pub line_break: Option<String>,
    /// The editors of the layout of the world, in the order of the plan.
    pub editors: Vec<BlockName>,
}

/// The paced send of a world: several texts that go to the server one after the other, with a
/// wait between two of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PacedInfo {
    /// The count of the texts.
    pub total: u32,
    /// The number, from 1, of the text that is with the server or that goes next.
    pub current: u32,
}

/// Whether a world is connected.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum WorldStatus {
    /// No list of the worlds and no event gave the state yet.
    #[default]
    Unknown,
    /// The server opens the connection.
    Connecting,
    /// The world is connected.
    Connected,
    /// The world is not connected.
    Disconnected,
    /// The server waits for its next attempt.
    Reconnecting,
}

/// A move of a world to another id: after a restore of the journal, the server gives the name of
/// a held world another id, and the world keeps what the core holds for it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WorldMove {
    /// The number of the move, one more than the one before it.
    pub number: u64,
    /// The id before the move.
    pub from: WorldId,
    /// The id after the move.
    pub to: WorldId,
}

/// A rename of a block that swapped what two keys name.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaneSwap {
    /// The number of the swap, one more than the one before it.
    pub number: u64,
    /// The key with the old name.
    pub from: PaneKey,
    /// The key with the new name.
    pub to: PaneKey,
}

/// The layout on the screen.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LayoutInfo {
    /// The name of the layout.
    pub name: String,
    /// The layout.
    pub layout: Layout,
    /// The block in front of each stack that a client brought another block to the front of.
    pub fronts: Vec<Front>,
    /// The last swaps of panes that renames of blocks made, the oldest first. A client moves what
    /// it holds for a pane, such as the text of an editor, for each one whose number it did not see.
    pub swaps: Vec<PaneSwap>,
    /// The names of the layouts that the server knows, or the built-in names before the first
    /// list of them.
    pub names: Vec<String>,
}

/// The block in front of a stack.
#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Front {
    /// The first block of the stack, which names it.
    pub stack: BlockName,
    /// The block that shows.
    pub shown: BlockName,
}

/// An output pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaneInfo {
    /// The id of the pane.
    pub id: PaneId,
    /// The owner of the pane and the name of its block.
    pub key: PaneKey,
    /// The numbers of its lines.
    pub bounds: Bounds,
    /// A number that rises when the line rules can give the lines of the pane other styles. A client
    /// then reads the lines that it holds again.
    pub styles: u64,
    /// The tabs of the pane, with the tab `all` first, or none for a pane whose output has no
    /// group and for the pane of a tab.
    pub tabs: Vec<TabInfo>,
}

/// A tab of a pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabInfo {
    /// The id of the tab.
    pub id: TabId,
    /// The name of the tab: `all`, a stream, or names joined by `+`, after the character part of
    /// the world and `:` in a pane of an output with `worlds`.
    pub name: String,
    /// The world of the key, in a pane of an output with `worlds`.
    pub world: Option<WorldId>,
    /// The other persons of the tab, as they were spelled first. An empty list is the tab `all`.
    /// `None` is the tab of a stream.
    pub persons: Option<Vec<String>>,
    /// Whether the tab is in front.
    pub front: bool,
    /// The pane that holds the lines of the tab.
    pub pane: PaneId,
}

/// The id of a tab. It names one tab while the core lives.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct TabId(u64);

counts_up!(TabId);

/// A notice that shows now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NoticeInfo {
    /// The level.
    pub level: Level,
    /// The full text, with no leader. It can hold a control character of the server.
    pub text: String,
}

/// The id of a warning or an error. Two of them never have the same id, also with the same text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct AlertId(u64);

counts_up!(AlertId);

/// The warning or the error that shows now.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct AlertInfo {
    /// The id.
    pub id: AlertId,
    /// The notice.
    pub notice: NoticeInfo,
}

/// The load of the journal that runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LoadInfo {
    /// The count of the events that the core read. No change comes when it moves, so a client that
    /// shows the progress takes a new snapshot for each frame.
    pub read: u64,
    /// The count of all events of the load.
    pub all: u64,
}

/// The configuration of the client, as the server gave it. The core checks no key and no color of
/// the theme, because only a client knows its keys and its parts.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Configuration {
    /// The revision of the configuration, or an empty text before the first one.
    pub revision: String,
    /// The store hash of the configuration.
    pub store_hash: String,
    /// The keys of the panes that shadow a default key.
    pub shadowed_keys: Vec<String>,
    /// The key bindings.
    pub bindings: Vec<KeyBinding>,
    /// The fields of the theme, by their names.
    pub theme: BTreeMap<String, String>,
    /// The label of a world tab.
    pub label: Label,
    /// The segments of the statusline from the left edge.
    pub left: Vec<Segment>,
    /// The segments of the statusline to the right edge.
    pub right: Vec<Segment>,
    /// Which parts of a [`Divider`] a client shows. A line carries its boundary either way.
    pub dividers: TimeDividers,
    /// The ways in which the client notifies about a line.
    pub notify: Ways,
    /// The readout that each editor shows about its text.
    pub counts: EditorCounts,
    /// The words of a bound editor, and the draft mark.
    pub target: EditorTarget,
}

impl Default for Configuration {
    /// The configuration before the first one of the server: no key, no theme, and the default
    /// label and segments.
    fn default() -> Self {
        Self {
            revision: String::new(),
            store_hash: String::new(),
            shadowed_keys: Vec::new(),
            bindings: Vec::new(),
            theme: BTreeMap::new(),
            label: Label::default(),
            left: Segment::LEFT_DEFAULT.to_vec(),
            right: Segment::RIGHT_DEFAULT.to_vec(),
            dividers: TimeDividers::default(),
            notify: Ways::ALL,
            counts: EditorCounts::default(),
            target: EditorTarget::default(),
        }
    }
}

/// The binding of a key.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct KeyBinding {
    /// The keymap of the binding.
    pub context: KeyContext,
    /// The name of the key.
    pub key: String,
    /// The entry, with its argument after a space if the binding gives one, or `none`.
    pub entry: String,
}

/// A change of the state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Change {
    /// The number of the change, one more than the number of the change before it.
    pub revision: u64,
    /// What changed.
    pub what: Changed,
}

/// What a change names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Changed {
    /// A pane got lines.
    Lines(NewLines),
    /// Some parts of the state changed, each named one time. A new pane is also such a part, and
    /// its first lines come after this change.
    Parts(Vec<StatePart>),
}

/// The new lines of a pane.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NewLines {
    /// The pane.
    pub pane: PaneId,
    /// The number of the oldest line that the pane holds after these lines.
    pub oldest: u64,
    /// The new lines, oldest first.
    pub lines: Vec<Line>,
    /// Whether one of the lines ends the unfinished line of the pane, so that it goes. With `false`,
    /// the unfinished line stays after the new lines.
    pub ends_unfinished: bool,
}

/// A part of the state.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum StatePart {
    /// The worlds, the list of them, the moves of a world to another id, the cause of a loss of
    /// the server, and the texts that the server did not answer yet.
    Worlds,
    /// The current world.
    Focus,
    /// The layout on the screen, the block of the pane of the world, and the names of the
    /// layouts.
    Layout,
    /// The edit of the layout.
    Edit,
    /// The notices that show.
    Notices,
    /// The load of the journal: it started or ended. No change gives its progress.
    Load,
    /// The configuration of the client.
    Configuration,
    /// The returned texts.
    Returned,
    /// The answers for pictures that wait for the client.
    Pictures,
    /// The notifications that wait for the client.
    Notifications,
    /// The drafts: the answers that wait for the client, and the saves that did not end.
    Drafts,
    /// The search of the journal: it opened or closed, it got lines, its read started or ended, or
    /// the reason of a failed call waits. The change holds none of the lines.
    Search,
    /// The lines around a line of the journal: they opened or closed, they got lines, or their
    /// read started or ended. The change holds none of the lines.
    Around,
    /// The sets of streams that the lines of the current world had: a line that reached no pane
    /// gave a new one.
    Streams,
    /// Another client runs the surface of this client.
    Surface,
    /// The entries of a history: the fill of a history added texts, a text of another client
    /// joined one, or a Reset cleared a history that held entries. A send and a command give no
    /// such change.
    History,
    /// A pane: it is new, its lines went, its unfinished line changed, or it got lines during a load
    /// of the journal. The change holds none of the lines, so a client reads the pane again.
    Pane(PaneId),
}

/// How [`Core::send`](crate::Core::send) sends a text with a line break.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SendMode {
    /// The text goes as one command.
    Whole,
    /// Each line goes as its own command, in order.
    EachLine,
}

/// What the core did with a typed text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sent {
    /// The core took the text: it ran a command, or sent the text to the world.
    Taken,
    /// The core took the text, and the client runs this entry of its own.
    Entry(EntryCall),
    /// The core did not take the text. A notice says why, but not for a step of a stack whose layout
    /// changed.
    Refused,
}

/// An entry of the client with its argument.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryCall {
    /// The name of the entry.
    pub name: String,
    /// The argument, or none for no argument.
    pub arg: Option<String>,
}

/// The value of [`ArgKind::WorldOrAll`] that means all worlds.
pub const ALL_WORLDS: &str = "*";

/// The kind of value that an argument takes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArgKind {
    /// The name of a world, such as `alpha/aria`.
    World,
    /// The name of a world, or its place in the list that the client showed, from `1` to `9`.
    WorldOrPlace,
    /// The name of a world, or [`ALL_WORLDS`]. With no argument, the entry chooses.
    WorldOrAll,
    /// Free text, such as a placement sentence.
    Text,
    /// The name of a block of the layout on the screen.
    Block,
    /// The name of a layout.
    Layout,
}

/// The argument of an entry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Arg {
    /// The kind of its value.
    pub kind: ArgKind,
    /// Whether the entry refuses to run without it.
    pub required: bool,
}

/// An entry that a client adds to the commands.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntryInfo {
    /// The name, in lowercase words joined with `-`.
    pub name: String,
    /// The argument, or none for an entry that takes none.
    pub arg: Option<Arg>,
    /// Why the entry does not run as a command, such as `it edits the text`, or none for a
    /// command.
    pub no_command: Option<String>,
}

/// A command that each client has. Most of them are entries with a name that a user types.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Command {
    /// Make the next world current, after the last world the first.
    FocusNext,
    /// Make the previous world current, before the first world the last.
    FocusPrev,
    /// Make current the world at this place, from 1, of the list that the client showed. With
    /// no world at that place, do nothing. For a world that left the list, add a notice.
    FocusIndex(u8),
    /// Make this world current. For a world that the core does not hold, add a notice.
    Focus(String),
    /// Remove the warning or the error that the client showed.
    AlertDismiss,
    /// Ask the server to connect this world, or for none, the world that the client showed as the
    /// current world.
    Connect(Option<String>),
    /// Ask the server to disconnect this world, or for none, the world that the client showed as
    /// the current world.
    Disconnect(Option<String>),
    /// Ask the game of a world for the list of its players. By default, it is the world that the
    /// client showed as the current world.
    RefreshPlayerNames(Option<String>),
    /// End the paced send of the world that the client showed as the current world. Its texts that
    /// did not go to the server go away. With no paced send of that world, add a notice.
    SendStop,
    /// Ask the server for the list of the worlds, unless a list is with the server.
    ListWorlds,
    /// Put the block of this sentence on the screen.
    Place(String),
    /// Take the block with this name off the screen.
    PaneHide(String),
    /// Set the size of a block: its name, then the size.
    PaneSize(String),
    /// Rename a block: its name, then the new name.
    BlockRename(String),
    /// Print or change the table of an output: its name, then a field and a value.
    Output(String),
    /// Bind an editor: its name, then `to`, then an output or `none`.
    EditorSet(String),
    /// Print or set the quiet streams.
    Quiet(Option<String>),
    /// Show the next block of the first stack.
    PaneNext,
    /// Show a block of a stack.
    PaneFront(Front),
    /// Set the layout of this surface to the layout of this name.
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
    /// Set the layout of the current world to the layout of this name.
    LayoutUseWorld(String),
    /// Remove the layout of the current world, so another layout of the settings shows.
    LayoutForget,
    /// Show the next tab of the pane of this block, after the last tab the tab `all`. With no name,
    /// the pane is the one of the output of [`Seen::editor`] if that editor is bound, and else the
    /// one of [`Seen::scroll`]. If that is none or has no tabs, it is the first pane with tabs, in
    /// the order of the lines of the plan.
    TabNext(Option<String>),
    /// Show the tab before in the pane that [`Command::TabNext`] takes, and before the tab `all` the
    /// last tab.
    TabPrev(Option<String>),
    /// Show a tab of a pane.
    TabFront(TabFront),
    /// Send this text as a page to the persons of the tab in front of the pane of persons.
    TabSend(String),
}

/// A tab to show: the block in front of its pane, and the id of the tab.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TabFront {
    /// The block in front of the pane.
    pub block: BlockName,
    /// The tab.
    pub tab: TabId,
}

/// The matches of the word under the cursor of a command or of a list of names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Matches {
    /// The byte of the text where the word starts.
    pub start: u32,
    /// The byte of the text after the word.
    pub end: u32,
    /// The text of the word.
    pub word: String,
    /// The matches, best first.
    pub found: Vec<Match>,
}

/// One match of a word.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match {
    /// The text of the match.
    pub text: String,
    /// What the replacement of the word has after the text: a space after the name of a command
    /// that takes an argument, or a comma after the name of a player with a space.
    pub after: String,
}

/// Where the text of a bound editor belongs: the block of the editor and the tab of its target.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Place {
    /// The block of the editor.
    pub block: BlockName,
    /// The key that [`Target::tab_key`](crate::Target::tab_key) gives.
    pub tab: TabKey,
}

/// The text that an editor of a world holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Held {
    /// The world.
    pub world: WorldId,
    /// The place of a bound editor, or none for the editor of the texts that no bound editor
    /// sent.
    pub bound: Option<Place>,
    /// The text of its editor.
    pub text: String,
}

/// A text that goes back to the editor of a world.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Returned {
    /// The world, by the id that the client gave in its [`Held`].
    pub world: WorldId,
    /// The place that the client gave in its [`Held`].
    pub bound: Option<Place>,
    /// The text.
    pub text: String,
}

/// The number of an ask for the drafts. A rename of the editor or another id of its world keeps it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct DraftAsk(pub(crate) u64);

/// The answer to an ask for the drafts. If a list, a pull or a delete did not work, a warning of
/// the snapshot says why. Of the failed reads for editors in a row, only the first one gives a
/// warning.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DraftReply {
    /// The answer to [`Core::ask_draft`](crate::Core::ask_draft).
    Found {
        /// The number of the ask.
        ask: DraftAsk,
        /// The draft, which this client holds from now on, or none.
        draft: Option<Draft>,
    },
    /// The answer to [`Core::list_drafts`](crate::Core::list_drafts).
    Listed {
        /// The number of the ask.
        ask: DraftAsk,
        /// Each draft of the file, the newest first, or why the list did not load.
        result: Result<Vec<ListedDraft>, String>,
    },
    /// The answer to [`Core::pull_draft`](crate::Core::pull_draft).
    Pulled {
        /// The number of the ask.
        ask: DraftAsk,
        /// The draft, which this client holds from now on, or why nothing changed.
        result: Result<Draft, DraftRefusal>,
    },
    /// The answer to [`Core::delete_draft`](crate::Core::delete_draft).
    Deleted {
        /// The number of the ask.
        ask: DraftAsk,
        /// Nothing if the delete worked, or why it did not.
        result: Result<(), DraftRefusal>,
    },
}

/// Why a client did not pull or delete a draft.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DraftRefusal {
    /// Another running client holds the draft.
    InUse,
    /// The file does not hold the draft any more.
    Gone,
    /// The text of the draft is not the one that the list showed. Only a delete gives it.
    Changed,
    /// The draft is of this target, and the target of the editor or its world is another one. Only
    /// a pull gives it.
    OtherTarget(DraftTarget),
    /// The file did not work, for this reason.
    Failed(String),
}

/// The warning for a pull of a draft with `target` into an editor with another one.
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "the interface of the core takes owned values"
)]
pub fn other_target(target: DraftTarget) -> String {
    let whose = match target {
        DraftTarget::Missing => "an editor with no target".to_owned(),
        DraftTarget::Persons(ref names) if names.is_empty() => "the tab all".to_owned(),
        DraftTarget::Persons(ref names) => clean(&names.join("+")),
    };
    format!("this draft belongs to {whose}")
}

/// A notification about a line of the game that a line rule with `notify` matched.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Notification {
    /// The id of the world.
    pub world: WorldId,
    /// The name that the world has when the notification shows.
    pub name: String,
    /// The text of the newest line, with no control character and no hidden character. It has 200
    /// characters at most.
    pub text: String,
    /// The count of the other lines that the notification stands for.
    pub more: u32,
    /// The ways to show it. The core itself shows the way `notice`.
    pub ways: Ways,
}

impl Notification {
    /// The text, and the count of the other lines if there are any.
    #[must_use]
    pub fn body(&self) -> String {
        if self.more == 0 {
            self.text.clone()
        } else {
            format!("{} (+{} more)", self.text, self.more)
        }
    }
}

/// The answer to a request for a picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PictureAnswer {
    /// The URL of the request.
    pub url: String,
    /// The picture, or why there is none.
    pub result: PictureResult,
}

/// What a request for a picture gave.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum PictureResult {
    /// The picture.
    Picture(Picture),
    /// No picture.
    Failure(PictureFailure),
}

/// A picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    /// The id of the content. Two URLs with the same picture have the same id.
    pub content_id: String,
    /// The width in pixels.
    pub width: u32,
    /// The height in pixels.
    pub height: u32,
    /// The bytes of the picture, a PNG file.
    pub png: Vec<u8>,
}

/// Why a request gave no picture.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PictureFailure {
    /// The reason, for the user. It can hold a control character of the server.
    pub reason: String,
    /// Whether a later request can give the picture.
    pub can_retry: bool,
}

/// The id of the layout on the screen. A layout with another name or another content has another id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct LayoutId(u64);

counts_up!(LayoutId);

/// The id of an edit of the layout. A later edit has another id.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct EditId(u64);

counts_up!(EditId);

/// What an edit of the layout is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EditKind {
    /// Arrange mode.
    Arrange,
    /// The drag of a border.
    Drag,
}

/// The edit of the layout that runs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct EditInfo {
    /// The id.
    pub id: EditId,
    /// What the edit is.
    pub kind: EditKind,
}
