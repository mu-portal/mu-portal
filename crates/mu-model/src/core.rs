//! The interface of each client: [`Core`], and the [`Listener`] that gets its changes.
//!
//! Each argument and each result is an owned value of [`edge`](crate::edge) with no type parameter,
//! so a generated binding can carry it. A source rule of the workspace holds that.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use mu_config::layout::BlockName;
use mu_config::layout::Layout;
use mu_config::stream::StreamName;
use mu_drafts::{DraftId, DraftTarget};
use tokio::sync::Notify;

use crate::WorldId;
use crate::edge::{
    Change, Command, DraftAsk, DraftReply, EditId, EditKind, EntryInfo, FoundLine, Held, Level,
    Matches, Notification, Page, PaneId, PictureAnswer, QuoteEnds, QuotePlan, Returned,
    SearchKinds, Seen, SendMode, Sent, Snapshot, TabKey, Toward,
};
use crate::input::{Effect, Input};
use crate::state::State;
use crate::state::pictures::Request;

/// The screen rules of one client. A clone is another handle to the same core.
///
/// A call changes the state or reads it, and returns. No call waits for the server, so the result
/// of a call to the server comes later, as a change.
#[derive(Clone, Debug)]
pub struct Core {
    pub(crate) shared: Arc<Shared>,
}

/// What a [`Core`] and its [`Port`](crate::Port) share.
#[derive(Debug)]
pub(crate) struct Shared {
    state: Mutex<State>,
    /// The time, in milliseconds since the Unix epoch.
    pub(crate) clock: fn() -> i64,
    /// Wakes the driver after each call that can give it work.
    pub(crate) wake: Notify,
    /// Whether the client ended.
    pub(crate) closed: AtomicBool,
}

impl Shared {
    pub(crate) const fn new(state: State, clock: fn() -> i64) -> Self {
        Self {
            state: Mutex::new(state),
            clock,
            wake: Notify::const_new(),
            closed: AtomicBool::new(false),
        }
    }

    /// The state. A panic under the lock ends the program through its panic hook, so a state that
    /// such a panic left is only read on the way out.
    pub(crate) fn state(&self) -> MutexGuard<'_, State> {
        self.state.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub(crate) fn now(&self) -> i64 {
        (self.clock)()
    }

    /// Gives `input` to the state, at the time of the clock.
    pub(crate) fn feed(&self, input: Input) {
        self.state().step(input, self.now());
    }
}

#[expect(
    clippy::needless_pass_by_value,
    reason = "a generated binding can carry only owned arguments"
)]
impl Core {
    /// Runs `act` on the state, and wakes the driver for its changes and its effects.
    fn act<T>(&self, act: impl FnOnce(&mut State) -> T) -> T {
        let result = self.shared.state().call(self.shared.now(), act);
        self.shared.wake.notify_one();
        result
    }

    /// Ends the core: [`drive`](crate::drive) tells the server the last use of the client, and ends.
    /// A program calls this one time, after its last other call.
    pub fn close(&self) {
        self.shared.closed.store(true, Ordering::Release);
        self.shared.wake.notify_one();
    }

    /// The present state, with the number of the last change that it includes.
    #[must_use]
    pub fn snapshot(&self) -> Snapshot {
        self.shared.state().snapshot()
    }

    /// The sets of streams of the lines of the current world that the client got, each set one
    /// time, at most 256 of all worlds. With no current world, none.
    #[must_use]
    pub fn stream_sets(&self) -> Vec<Vec<StreamName>> {
        self.shared.state().stream_sets()
    }

    /// At most `count` lines of `pane` directly before the line `before`, or its newest lines for
    /// none. A page holds at most 1000 lines, in order. The page of the newest lines also holds
    /// the unfinished line. A pane that the core does not hold gives an empty page, and so does a
    /// count of 0.
    ///
    /// A line of a game has the styles of the line rules of its world. If a rule fails on a line of
    /// the page, it goes off with a warning, which comes as a change.
    #[must_use]
    pub fn lines(&self, pane: PaneId, before: Option<u64>, count: u32) -> Page {
        let now = self.shared.now();
        let (lines, has_failed) = self.shared.state().page(now, pane, before, count);
        if has_failed {
            self.shared.wake.notify_one();
        }
        lines
    }

    /// Runs the typed `text` as a command, or sends it: to the target of a bound editor, and else
    /// to the current world of `seen`, which is what the client showed. The current world of the
    /// core can be another one already, and the text never goes to that one. A command acts on
    /// `seen`, as [`Self::run`] says. If the core did not refuse the text, the client clears its
    /// editor.
    #[must_use]
    pub fn send(&self, seen: Seen, text: String, mode: SendMode) -> Sent {
        self.act(|state| state.send(&seen, &text, mode))
    }

    /// Starts a paced send of `texts` to `world`: the first text goes now, and each next text goes
    /// `wait_ms` milliseconds after the server took the text before it. A paced send takes 1 to
    /// 10,000 texts and a wait of at most 60,000 ms. Each text goes as it is, so none runs as a
    /// command, and none goes into the history. A text that the client gives for `world` while the
    /// paced send runs waits for its end.
    ///
    /// False if the paced send did not start, and a warning says why: a limit, a world that the
    /// core does not have or that is not connected, or a world that has a paced send or a text
    /// with no answer of the server.
    #[must_use]
    pub fn send_paced(&self, world: WorldId, texts: Vec<String>, wait_ms: u32) -> bool {
        self.act(|state| state.send_paced(state.session.moved(world), texts, wait_ms))
    }

    /// What [`Self::quote`] sends for the same values: the count of the lines and of the texts, with
    /// the wait, the prefix, the header and the footer of the world. It sends nothing and gives no
    /// notice. The counts are 0 if the values break a rule of a quote. The plan does
    /// not look at the sends of the world, nor at whether the world shows and is connected, so
    /// [`Self::quote`] can still refuse a paced send.
    #[must_use]
    pub fn quote_plan(
        &self,
        world: WorldId,
        lines: Vec<FoundLine>,
        prefix: String,
        ends: QuoteEnds,
    ) -> QuotePlan {
        let state = self.shared.state();
        state.quote_plan(state.session.moved(world), &lines, &prefix, &ends)
    }

    /// Sends `lines` of the journal of `world` back to its game, with `prefix` before each text.
    /// The lines are lines of the game that a page of the core gave, at most 1000, and they go in
    /// the order of the journal, each one time, as plain text. The prefix has at most 64
    /// characters and no control character. By the quote values of the world, the lines join into
    /// groups under a size limit, and the texts go as a paced send, as [`Self::send_paced`] says.
    /// The header of `ends` goes as the first text and its footer as the last one, each with the
    /// prefix before it. An empty one does not go. Each has at most 256 characters without the
    /// prefix, and no control character.
    ///
    /// False if the core did not take the quote, and a warning says why: a limit, a line that the
    /// player sent, a line of another world, no line with a character other than white space, or
    /// a paced send that does not start.
    #[must_use]
    pub fn quote(
        &self,
        world: WorldId,
        lines: Vec<FoundLine>,
        prefix: String,
        ends: QuoteEnds,
    ) -> bool {
        self.act(|state| state.quote(state.session.moved(world), &lines, &prefix, &ends))
    }

    /// Runs `command` of a client that showed `seen`. A command that names no target is for the
    /// world, the alert or the layout of `seen`, and never for a newer one. If that target is gone,
    /// the command does nothing, and a notice can say so. A step of a tab with no name takes the block
    /// that [`Command::TabNext`] describes. A step of the focus goes to the next world
    /// of `seen` that still shows. A command that only prints gives the present state.
    ///
    /// The command can change the state, so the client takes a new snapshot before it gives the
    /// next command. Otherwise the next command names the state from before this one.
    pub fn run(&self, seen: Seen, command: Command) {
        self.act(|state| state.run(&seen, command));
    }

    /// Adds a notice of the client. With `keep`, its line comes back after a Reset of the journal.
    /// Otherwise it is about one moment, and does not come back.
    pub fn say(&self, level: Level, text: String, keep: bool) {
        self.act(|state| {
            if keep {
                state.notice(level, &text);
            } else {
                state.hint(level, &text);
            }
        });
    }

    /// Adds the entries of the client to the commands. The matches of the same rank come in the
    /// order of the list. An entry with the name of a shared entry only gives the place of that
    /// entry, so its argument and its `no_command` do not count. An entry with the name of an
    /// entry that the core got before changes nothing.
    pub fn add_entries(&self, entries: Vec<EntryInfo>) {
        self.shared.state().add_entries(entries);
    }

    /// The matches of the word of `text` under the cursor, which counts bytes and can be at the end
    /// of the text. A word of a command that matches nothing gives an empty list. None if the name
    /// of the command is empty, if the text is no command and the cursor is in no list of names, or
    /// if the cursor is inside a character or past the end.
    #[must_use]
    pub fn matches(&self, text: String, cursor: u32) -> Option<Matches> {
        let cursor = usize::try_from(cursor).ok()?;
        self.shared.state().matches(&text, cursor)
    }

    /// The input history of `world`, the oldest entry first: the part of the bound editors with the
    /// tab key `tab`, or with none the part of the editors with no binding.
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "the interface of the core takes owned values"
    )]
    pub fn history(&self, world: WorldId, tab: Option<TabKey>) -> Vec<String> {
        let state = self.shared.state();
        state.history(state.session.moved(world), tab.as_ref())
    }

    /// The next older text of the part `tab` of the history of `world`. The first step keeps
    /// `draft`, the text of the editor of that world.
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "the interface of the core takes owned values"
    )]
    pub fn older(&self, world: WorldId, tab: Option<TabKey>, draft: String) -> Option<String> {
        let mut state = self.shared.state();
        let world = state.session.moved(world);
        state.older(world, tab.as_ref(), draft)
    }

    /// The next newer text of the part `tab` of the history of `world`. After the newest one, it is
    /// the draft of the first step.
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "the interface of the core takes owned values"
    )]
    pub fn newer(&self, world: WorldId, tab: Option<TabKey>) -> Option<String> {
        let mut state = self.shared.state();
        let world = state.session.moved(world);
        state.newer(world, tab.as_ref())
    }

    /// The text at `place` of the part `tab` of the history of `world`, from 0 for the oldest. The
    /// next step of [`Self::older`] or [`Self::newer`] starts there. If no walk is open, `draft` is
    /// the draft.
    #[must_use]
    #[expect(
        clippy::needless_pass_by_value,
        reason = "the interface of the core takes owned values"
    )]
    pub fn walk_to(
        &self,
        world: WorldId,
        tab: Option<TabKey>,
        place: u32,
        draft: String,
    ) -> Option<String> {
        let mut state = self.shared.state();
        let world = state.session.moved(world);
        state.walk_to(world, tab.as_ref(), place, draft)
    }

    /// Ends the walk through the history of `world`, for an editor that got another text. The next
    /// [`Self::newer`] then gives nothing, and the next [`Self::older`] starts at the newest text.
    /// The draft of the walk goes into the history, unless it is one of `known`, the texts that the
    /// client keeps or deletes itself.
    #[expect(
        clippy::needless_pass_by_value,
        reason = "the interface of the core takes owned values"
    )]
    pub fn end_walk(&self, world: WorldId, tab: Option<TabKey>, known: Vec<String>) {
        self.act(|state| {
            let world = state.session.moved(world);
            state.end_walk(world, tab.as_ref(), &known);
        });
    }

    /// The id of the world with the name `name`, for an entry of the client whose argument is a
    /// name. For no such world, it gives none and adds a warning.
    #[must_use]
    pub fn world_named(&self, name: String) -> Option<WorldId> {
        self.act(|state| state.world_named(&name))
    }

    /// Takes the texts that came back for the worlds of `held`, each one time. The client puts
    /// each result into the editor of its world, which the result names by the id that `held`
    /// gave, or into the editor of the place of a bound editor. The other texts of a world and the
    /// text that the editor held go into its history. The texts that came back together wait until
    /// `held` names the place of each of them.
    #[must_use]
    pub fn take_returned(&self, held: Vec<Held>) -> Vec<Returned> {
        self.act(|state| state.take_returned(held))
    }

    /// Takes the panes that the client drew last and that show their newest row. A pane that is
    /// scrolled back, or that is behind another one, is not one of them. While the rules of the
    /// configuration allow it, each line of these panes counts as seen, except in a tab of persons.
    /// The client calls this after each change of the list.
    pub fn shows(&self, panes: Vec<PaneId>) {
        self.act(|state| {
            state.sight.show(panes);
            state.look(None);
        });
    }

    /// Takes whether the window of the client has the focus. Until the first call, it has it.
    pub fn window_focus(&self, has: bool) {
        self.act(|state| {
            state.sight.focus_window(has);
            state.look(None);
        });
    }

    /// Says that the person uses the client now, such as with a key.
    pub fn used(&self) {
        self.act(|state| {
            state.sight.note_use(state.now);
            state.look(None);
        });
    }

    /// Says that this client draws pictures. From then on, each picture that a line names gets a
    /// line of the kind [`Image`](crate::LineKind::Image). The client calls this before the first
    /// event comes, because the lines before this call get none.
    pub fn draw_pictures(&self) {
        self.shared.state().pictures.draw();
    }

    /// Asks the server for the picture at `url`, which the event `event` names.
    /// [`Self::take_pictures`] gives the answer. If a call for `url` runs already, or its answer
    /// waits, this makes no second call. False if 4 calls run or wait, so the client must ask again
    /// after it took an answer.
    #[must_use]
    pub fn ask_picture(&self, event: u64, url: String) -> bool {
        self.act(|state| {
            let request = state.pictures.ask(&url);
            if request == Request::New {
                state.outbox.effect(Effect::AskPicture { event, url });
            }
            request != Request::Refused
        })
    }

    /// Takes the answers for pictures, each one time, the oldest first.
    #[must_use]
    pub fn take_pictures(&self) -> Vec<PictureAnswer> {
        self.act(|state| state.pictures.take())
    }

    /// Takes the notifications about the lines of the games, each one time, the oldest first. The
    /// client shows the ways `bell` and `desktop`, and the core shows the way `notice`.
    #[must_use]
    pub fn take_notifications(&self) -> Vec<Notification> {
        self.act(|state| std::mem::take(&mut state.notifications))
    }

    /// Asks for the newest draft of the editor `editor` of `world` with the target `target` that
    /// no running client holds.
    /// [`Self::take_drafts`] gives the answer with the number that this gives. The client asks one
    /// time for each of its editors.
    #[must_use]
    pub fn ask_draft(
        &self,
        world: WorldId,
        editor: BlockName,
        target: Option<DraftTarget>,
    ) -> DraftAsk {
        self.act(|state| state.ask_draft(world, editor, target))
    }

    /// Takes the answers for the drafts, each one time, the oldest first.
    #[must_use]
    pub fn take_drafts(&self) -> Vec<DraftReply> {
        self.act(|state| state.drafts.take())
    }

    /// Saves `text`, the unsent text of the editor `editor` of `world`, as the draft `id`, or as a
    /// new draft for none. Gives the id for the next save. An empty text ends the draft and gives
    /// none. A text over 1 MiB saves nothing and gives `id`. In a client whose saves cannot work, it
    /// gets an id as each other text does. The snapshot counts the saves that did not end.
    #[must_use]
    pub fn save_draft(
        &self,
        id: Option<DraftId>,
        world: WorldId,
        editor: BlockName,
        target: Option<DraftTarget>,
        text: String,
    ) -> Option<DraftId> {
        self.act(|state| state.save_draft(id, world, editor, target, text))
    }

    /// Asks for each draft of this device. The answer holds each save before this call that
    /// worked.
    #[must_use]
    pub fn list_drafts(&self) -> DraftAsk {
        self.act(State::list_drafts)
    }

    /// Asks to give the draft `id` to the editor `editor` of `world`. The draft `leave`, which
    /// this editor held, gets free and stays in the file. If a save of one of the two still fails,
    /// another client holds the draft, or the draft has another target than `target`, nothing
    /// changes. A draft with no target goes to each editor.
    #[must_use]
    pub fn pull_draft(
        &self,
        id: DraftId,
        world: WorldId,
        editor: BlockName,
        target: Option<DraftTarget>,
        leave: Option<DraftId>,
    ) -> DraftAsk {
        self.act(|state| state.pull_draft(id, world, editor, target, leave))
    }

    /// Asks to delete the draft `id`, whose text in the list is `shown`. A draft that another
    /// client holds stays. So does a draft that this client does not hold and whose text changed.
    #[must_use]
    pub fn delete_draft(&self, id: DraftId, shown: String) -> DraftAsk {
        self.act(|state| state.delete_draft(id, shown))
    }

    /// Why a draft is not saved, or none if each one is: a failed save is left, a save did not end,
    /// or this client has no file, or a file that did not open, and an editor holds a text. With an
    /// open file, a text over [`DRAFT_MAX`](crate::DRAFT_MAX) is not in it, because the core does
    /// not write it.
    #[must_use]
    pub fn unsaved_draft(&self) -> Option<String> {
        self.shared.state().drafts.unsaved()
    }

    /// Runs each save of a draft that failed one more time. The client calls it before it quits.
    pub fn flush_drafts(&self) {
        self.act(State::flush_drafts);
    }

    /// Starts a search of the journal for the lines of `world` that match `text`, or for the lines
    /// of each world for none. An empty text matches each line. The search replaces the one
    /// before it, whose lines stay until a line of this search comes or its read reaches the
    /// oldest line. A step of the read gives 100 lines, the newest ones first, and each answer is
    /// a change of [`Search`](crate::StatePart::Search). The search and the lines around a line
    /// have at most one call out together. A search that comes while a call runs waits, and a
    /// newer search replaces the one that waits. It does nothing for a world that the core does
    /// not hold.
    pub fn search(&self, world: Option<WorldId>, text: String, kinds: SearchKinds) {
        self.act(|state| {
            let named = world.map(|world| state.named(state.session.moved(world)));
            let world = match named {
                Some(None) => return,
                Some(Some(world)) => Some(world),
                None => None,
            };
            let call = state.searches.search(world, text, kinds);
            state.outbox.effects(call);
        });
    }

    /// Reads 100 more lines of the search, older ones. It does nothing while the search reads, if
    /// no older line can match, and if the search holds 1000 lines. After a failed call, it makes
    /// that call again.
    pub fn search_more(&self) {
        self.act(|state| {
            let call = state.searches.search_more();
            state.outbox.effects(call);
        });
    }

    /// At most `count` lines of the search directly before the event `before`, or its newest
    /// lines for none. The newest line is the last one. With no search, the page is empty.
    #[must_use]
    pub fn search_page(&self, before: Option<u64>, count: u32) -> Vec<FoundLine> {
        self.shared.state().searches.search_page(before, count)
    }

    /// Closes the search.
    pub fn search_close(&self) {
        self.act(|state| state.searches.search_close());
    }

    /// Opens the lines of `kinds` around the event `event` of `world`: the 100 lines that end with
    /// it, and then the 100 lines after it. They replace the lines around another line, whose
    /// search text stays and whose find ends. The search stays. Each answer is a change of
    /// [`Around`](crate::StatePart::Around). It does nothing for a world that does not show,
    /// because the server has no lines of it to give.
    pub fn around(&self, world: WorldId, event: u64, kinds: SearchKinds) {
        self.open_around(world, Some(event), kinds);
    }

    /// Opens the 100 newest lines of `kinds` of `world`, as the lines around a line. Each rule of
    /// [`Self::around`] holds for them.
    pub fn around_newest(&self, world: WorldId, kinds: SearchKinds) {
        self.open_around(world, None, kinds);
    }

    /// Opens the lines around `event` of `world`, or its newest lines for no event.
    fn open_around(&self, world: WorldId, event: Option<u64>, kinds: SearchKinds) {
        self.act(|state| {
            let world = state.session.moved(world);
            let Some(index) = state.session.find_shown(world) else {
                return;
            };
            let world = state.session.at(index).named().clone();
            let call = state.searches.around(world, event, kinds);
            state.outbox.effects(call);
        });
    }

    /// Gives the open lines around a line the search text `text`. Each line of a page then holds
    /// the characters that match it, by the rule of a search, and an empty text marks none. The
    /// core makes no call for it, and it is a change of [`Around`](crate::StatePart::Around). A
    /// find for the text before ends, and its answer changes nothing.
    pub fn around_text(&self, text: String) {
        self.act(|state| state.searches.around_text(text));
    }

    /// Starts a find in the lines around a line: a read of the journal for the next line that
    /// matches their search text and has their kinds. It goes from the event `from` to the side
    /// `toward`, or from the newest line to older lines for no event. If the core does not hold
    /// the line that the find gives, it opens the lines around that line, with the same kinds and
    /// the same text. [`AroundInfo`](crate::AroundInfo) says whether a find runs and what the last
    /// one gave. A find replaces the find before it, whose answer then changes nothing. With an
    /// empty search text and with no open lines, it does nothing.
    pub fn around_find(&self, from: Option<u64>, toward: Toward) {
        self.act(|state| {
            let call = state.searches.around_find(from, toward);
            state.outbox.effects(call);
        });
    }

    /// Reads 100 more lines around the line, on the side `toward`. The core holds at most 1000 of
    /// these lines, and drops lines of the other side past that. While a read runs, the step
    /// waits behind it, unless the read already holds that side. It does nothing for older lines
    /// if the journal holds none.
    pub fn around_more(&self, toward: Toward) {
        self.act(|state| {
            let call = state.searches.around_more(toward);
            state.outbox.effects(call);
        });
    }

    /// At most `count` of the lines around a line directly before the event `before`, or the
    /// newest ones for none, in the order of the journal. Each line holds the characters that match
    /// the search text of [`Self::around_text`]. With no open lines, the page is empty.
    #[must_use]
    pub fn around_page(&self, before: Option<u64>, count: u32) -> Vec<FoundLine> {
        self.shared.state().searches.around_page(before, count)
    }

    /// Closes the lines around a line.
    pub fn around_close(&self) {
        self.act(|state| state.searches.around_close());
    }

    /// Takes the reason of a failed call of the search or of the lines around a line, one time.
    /// The lines stay, and the core makes no call again until the client asks.
    #[must_use]
    pub fn take_search_failure(&self) -> Option<String> {
        self.act(|state| state.searches.take_failure())
    }

    /// Asks the server for the names of the layouts, which the next state then holds. It shows
    /// nothing.
    pub fn learn_layouts(&self) {
        self.act(|state| state.outbox.effect(Effect::LearnLayouts));
    }

    /// Starts an edit of the layout on the screen. None while another edit runs.
    #[must_use]
    pub fn begin_edit(&self, kind: EditKind) -> Option<EditId> {
        self.act(|state| state.begin_edit(kind))
    }

    /// Shows `layout`, a step of `edit`, and saves nothing. `renames` holds the renames of blocks
    /// from the start of the edit to this step, old and new, so the panes go with their blocks. A step of an edit that ended changes
    /// nothing.
    pub fn show_edit(&self, edit: EditId, layout: Layout, renames: Vec<(BlockName, BlockName)>) {
        self.act(|state| state.show_edit(edit, layout, renames));
    }

    /// Ends `edit`. With `save`, the server gets the layout, if the edit changed it. If the layout
    /// has no name to save it under, a notice says so. With no `save`, the layout from before the
    /// edit comes back, or the one of the last save while the edit ran. The end of an edit that
    /// ended changes nothing.
    pub fn end_edit(&self, edit: EditId, save: bool) {
        self.act(|state| state.end_edit(edit, save));
    }
}

/// What gets the changes of a [`Core`].
///
/// The core gives the changes one at a time, in the order of their numbers. It holds no lock then,
/// so the listener can call the core. The next change and the next answer of the server wait until
/// the listener returns, so it must return at once. A listener that cannot take a change can drop
/// it, and its client must then take a new snapshot. The gap in the numbers shows only with the
/// next change, which can come much later. So the listener itself must tell its client of the drop.
pub trait Listener: Send + Sync {
    /// Takes `change`.
    fn changed(&self, change: Change);
}
