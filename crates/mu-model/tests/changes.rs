//! The changes that the listener gets, their numbers, and what a client makes of them.

mod support;

use std::collections::{BTreeMap, BTreeSet};

use mu_client::{ClientEvent, Send};
use mu_config::layout::Change as LayoutChange;
use mu_config::{Choice, Kind};
use mu_model::{
    Bounds, Change, Changed, Command, Core, EditId, EditKind, Effect, Input, LayoutError, Level,
    Line, NewLines, PaneId, SearchKinds, SendMode, Setup, Snapshot, StatePart, StyledText, Toward,
};
use mu_proto::{Event, EventKind, GetClientConfigResponse, Source, Way};
use proptest::prelude::*;
use support::store::{Store, content, version};
use support::{
    ARIA, BRYN, Rig, down, event_of, game_line, game_lines, id, notice, parts, reply, searches_of,
    send_of, texts, with_side,
};

/// The store whose layout `mine` has two outputs that show the stream `pages`.
fn two_pages() -> Store {
    let plan = support::plan(
        &[
            "output",
            "output as west right of main",
            "output as east right of west",
            "editor below main",
        ],
        &[
            ("west", &["pages"], &[]),
            ("east", &["pages"], &[]),
            ("main", &["main", "notices"], &[]),
        ],
    );
    Store::new("mine", &plan)
}

/// A core with the configuration of [`two_pages`].
fn with_two_pages() -> Rig {
    let rig = Rig::with_config(two_pages().config());
    // A bad layout gives a notice, and the default layout stays.
    assert_eq!(rig.port.kept_notices(), []);
    rig
}

/// A core with no world and with a kept notice, which the first world takes.
fn with_a_kept_notice() -> Rig {
    let rig = Rig::of(Setup {
        worlds: Some(Vec::new()),
        ..Setup::new(Kind::Tui)
    });
    rig.core.say(Level::Warning, "kept".to_owned(), true);
    rig.take();
    rig
}

#[test]
fn two_changes_have_two_numbers() {
    let rig = Rig::new();
    let revision = rig.snapshot().revision;
    rig.focus(BRYN);
    rig.line(BRYN, "hi");
    let numbers: Vec<u64> = rig.take().1.iter().map(|each| each.revision).collect();
    assert_eq!(numbers, [revision + 1, revision + 2]);
}

#[test]
fn a_snapshot_holds_a_waiting_change() {
    let rig = Rig::new();
    rig.focus(BRYN);
    let snapshot = rig.snapshot();
    let numbers: Vec<u64> = rig.take().1.iter().map(|each| each.revision).collect();
    assert_eq!(
        (snapshot.focus, numbers),
        (Some(id(BRYN)), vec![snapshot.revision])
    );
}

#[test]
fn a_prompt_after_a_notice_of_one_step() {
    let rig = with_a_kept_notice();
    // The first event of the world gives it the focus, so the notice goes into its pane before the
    // prompt.
    rig.prompt(ARIA, "HP>");
    let main = rig.main(ARIA);
    let changed = rig.changed();
    let got: Vec<_> = changed.iter().skip(1).collect();
    // The prompt is the last row of the pane, so its change comes after the one of the new line.
    assert_eq!(texts(got[0]), Some((main, vec!["kept"])));
    assert_eq!(got[1..], [&parts(&[StatePart::Pane(main)])]);
}

#[test]
fn a_command_with_no_effect_gives_no_change() {
    let rig = Rig::new();
    rig.focus(ARIA);
    assert_eq!(rig.changed(), []);
}

#[test]
fn a_line_in_two_panes() {
    let rig = with_two_pages();
    rig.line_in(ARIA, "hi", &["pages"]);
    let (west, east) = (rig.pane("west"), rig.pane("east"));
    let changed = rig.changed();
    let got: Vec<_> = changed.iter().skip(1).map(texts).collect();
    // The line makes the two panes, so the first change names them.
    assert_eq!(changed[0], parts(&[west, east].map(StatePart::Pane)));
    assert_eq!(got, [west, east].map(|pane| Some((pane, vec!["hi"]))));
}

#[test]
fn two_lines_in_two_panes_are_four_changes() {
    let rig = with_two_pages();
    rig.line_in(ARIA, "one", &["pages"]);
    rig.line_in(ARIA, "two", &["pages"]);
    let (west, east) = (rig.pane("west"), rig.pane("east"));
    let changed = rig.changed();
    let got: Vec<_> = changed.iter().skip(1).map(texts).collect();
    assert_eq!(changed[0], parts(&[west, east].map(StatePart::Pane)));
    let want = [(west, "one"), (east, "one"), (west, "two"), (east, "two")];
    assert_eq!(got, want.map(|(pane, text)| Some((pane, vec![text]))));
}

#[test]
fn waiting_lines_are_one_change() {
    let rig = Rig::new();
    for text in ["one", "two", "three"] {
        rig.line(ARIA, text);
    }
    let changed = rig.changed();
    let got: Vec<_> = changed.iter().map(texts).collect();
    assert_eq!(got, [Some((rig.main(ARIA), vec!["one", "two", "three"]))]);
}

#[test]
fn a_snapshot_closes_a_change() {
    let rig = Rig::new();
    rig.line(ARIA, "one");
    let revision = rig.snapshot().revision;
    rig.line(ARIA, "two");
    let changes = rig.take().1;
    let got: Vec<_> = changes
        .iter()
        .map(|each| (each.revision, texts(&each.what)))
        .collect();
    let main = rig.main(ARIA);
    assert_eq!(
        got,
        [
            (revision, Some((main, vec!["one"]))),
            (revision + 1, Some((main, vec!["two"])))
        ]
    );
}

#[test]
fn a_move_of_the_focus_names_its_parts() {
    let rig = Rig::new();
    rig.line(BRYN, "hi");
    rig.take();
    rig.focus(BRYN);
    assert_eq!(
        rig.changed(),
        [parts(&[StatePart::Worlds, StatePart::Focus])]
    );
}

#[test]
fn a_prompt_names_its_pane() {
    let rig = Rig::new();
    rig.prompt(ARIA, "HP: 10>");
    assert_eq!(rig.changed(), [parts(&[StatePart::Pane(rig.main(ARIA))])]);
}

#[test]
fn a_theme_names_the_configuration() {
    let rig = Rig::new();
    let themed = GetClientConfigResponse {
        theme: [("alert".to_owned(), "red".to_owned())]
            .into_iter()
            .collect(),
        ..reply("2")
    };
    apply(&rig, themed);
    assert_eq!(rig.changed(), [parts(&[StatePart::Configuration])]);
}

/// Gives the configuration `reply` to the core, as the fetch after a new store hash does.
fn apply(rig: &Rig, reply: GetClientConfigResponse) {
    rig.feed(ClientEvent::StoreHash(reply.store_hash.clone().into()));
    rig.port.feed(Input::Config(Ok(Box::new(reply))));
}

#[test]
fn the_lines_of_a_search_come() {
    let rig = Rig::new();
    rig.core
        .search(Some(id(ARIA)), "dragon".to_owned(), SearchKinds::All);
    rig.take();
    rig.found(vec![game_line(ARIA, 1, "a dragon")], 0, 1);
    assert_eq!(rig.changed(), [parts(&[StatePart::Search])]);
}

#[test]
fn an_expired_notice_names_the_notices() {
    let rig = Rig::new();
    rig.send("/nosuch");
    rig.take();
    let end = rig.port.next_end().expect("the end of the warning");
    rig.tick(end - 1);
    let warning = Some(notice(Level::Warning, "unknown command /nosuch"));
    assert_eq!((rig.changed(), rig.alert()), (vec![], warning));
    rig.tick(end);
    assert_eq!(
        (end, rig.changed(), rig.alert()),
        (10_000, vec![parts(&[StatePart::Notices])], None)
    );
}

/// What a client knows of one pane.
#[derive(Clone, Debug, PartialEq)]
struct Pane {
    bounds: Bounds,
    lines: Vec<Line>,
    unfinished: Option<StyledText>,
}

impl Pane {
    fn read(core: &Core, id: PaneId, bounds: Bounds) -> Self {
        let page = core.lines(id, None, 1000);
        Self {
            bounds,
            lines: page.lines,
            unfinished: page.unfinished,
        }
    }

    fn add(&mut self, new: NewLines) {
        let Bounds { oldest, newest } = self.bounds;
        let next = newest.map_or(oldest, |last| last + 1);
        assert_eq!(new.lines.first().map(|line| line.number), Some(next));
        self.bounds = Bounds {
            oldest: new.oldest,
            newest: new.lines.last().map(|line| line.number),
        };
        self.lines.extend(new.lines);
        self.lines.retain(|line| line.number >= new.oldest);
        if new.ends_unfinished {
            self.unfinished = None;
        }
    }
}

/// A client that took one snapshot, and that follows each later change. For a change with parts it
/// reads only the parts that the change names.
#[derive(Clone, Debug)]
struct Follower {
    snapshot: Snapshot,
    panes: BTreeMap<PaneId, Pane>,
    /// The revision of the core at the last read of each pane, which holds the lines up to it.
    read: BTreeMap<PaneId, u64>,
}

impl Follower {
    fn new(core: &Core) -> Self {
        let snapshot = core.snapshot();
        let panes = snapshot.panes.iter();
        Self {
            panes: panes
                .map(|pane| (pane.id, Pane::read(core, pane.id, pane.bounds)))
                .collect(),
            read: BTreeMap::new(),
            snapshot,
        }
    }

    /// Takes `change`. The core can have later changes already, so a read can hold them too.
    fn take(&mut self, core: &Core, change: Change) {
        if change.revision <= self.snapshot.revision {
            return;
        }
        assert_eq!(change.revision, self.snapshot.revision + 1);
        self.snapshot.revision = change.revision;
        match change.what {
            Changed::Lines(new) => {
                if self
                    .read
                    .get(&new.pane)
                    .is_none_or(|read| *read < change.revision)
                {
                    let pane = self.panes.get_mut(&new.pane).expect("a known pane");
                    pane.add(new);
                }
            }
            Changed::Parts(parts) => {
                let now = core.snapshot();
                for part in parts {
                    self.copy(core, part, &now);
                }
            }
        }
    }

    fn copy(&mut self, core: &Core, part: StatePart, now: &Snapshot) {
        let mine = &mut self.snapshot;
        match part {
            StatePart::Worlds => {
                mine.worlds.clone_from(&now.worlds);
                mine.moves.clone_from(&now.moves);
                mine.list_failure.clone_from(&now.list_failure);
                (mine.listing, mine.unsent) = (now.listing, now.unsent);
                mine.lost.clone_from(&now.lost);
            }
            StatePart::Focus => mine.focus = now.focus,
            StatePart::Layout => {
                mine.layout.clone_from(&now.layout);
                mine.layout_id = now.layout_id;
                mine.world_block.clone_from(&now.world_block);
            }
            StatePart::Edit => mine.edit = now.edit,
            StatePart::Notices => {
                mine.status.clone_from(&now.status);
                mine.alert.clone_from(&now.alert);
            }
            StatePart::Load => (mine.load, mine.loads) = (now.load, now.loads),
            StatePart::Configuration => mine.configuration.clone_from(&now.configuration),
            StatePart::Returned => mine.returned.clone_from(&now.returned),
            StatePart::Pictures => mine.pictures = now.pictures,
            StatePart::Notifications => mine.notifications = now.notifications,
            StatePart::Drafts => {
                mine.drafts_found = now.drafts_found;
                mine.drafts_waiting = now.drafts_waiting;
                mine.unsaved_drafts.clone_from(&now.unsaved_drafts);
            }
            StatePart::Search => {
                (mine.search, mine.search_failed) = (now.search, now.search_failed);
            }
            StatePart::Around => mine.around = now.around,
            StatePart::Surface => mine.lost_surface.clone_from(&now.lost_surface),
            StatePart::Streams => mine.streams.clone_from(&now.streams),
            // The snapshot holds no history.
            StatePart::History => {}
            StatePart::Pane(id) => {
                let pane = now.panes.iter().find(|pane| pane.id == id);
                let bounds = pane.expect("a named pane").bounds;
                self.panes.insert(id, Pane::read(core, id, bounds));
                self.read.insert(id, now.revision);
            }
        }
    }

    /// The state that the follower knows, with no number. The panes are beside it.
    fn state(&self) -> (Snapshot, BTreeMap<PaneId, Pane>) {
        let mut state = self.snapshot.clone();
        // No change names the streams.
        state.streams.clear();
        state.revision = 0;
        state.panes.clear();
        (state, self.panes.clone())
    }
}

/// The text of each line of each pane, by the pane and the number of the line.
fn numbers(core: &Core) -> BTreeMap<(PaneId, u64), String> {
    let panes = core.snapshot().panes.into_iter();
    let lines = panes.flat_map(|pane| {
        let lines = core.lines(pane.id, None, 1000).lines.into_iter();
        lines.map(move |line| ((pane.id, line.number), line.text))
    });
    lines.collect()
}

/// A step of the search of the journal or of the lines around a line, from the client or the
/// server.
#[derive(Clone, Copy, Debug)]
enum Searching {
    /// A search of `alpha/aria`, or of each world.
    Start {
        text: &'static str,
        all: bool,
    },
    More,
    Close,
    Around(u64),
    /// The newest lines, as the lines around a line.
    AroundNewest,
    AroundMore(Toward),
    /// A search text for the lines around a line.
    AroundText(&'static str),
    /// A find from an event, or from the newest line.
    AroundFind(Option<u64>, Toward),
    AroundClose,
    /// The answer to the call that is out: `lines` lines, the place of the next call, and whether
    /// another journal gave it.
    Give {
        lines: u64,
        next: u64,
        other: bool,
    },
    Fail,
    TakeFailure,
}

/// One input of the core, from its server or its client.
#[derive(Clone, Debug)]
enum Act {
    Searching(Searching),
    Line(&'static str, &'static str),
    /// A line of a world that notifies in each way.
    Notify(&'static str),
    TakeNotifications,
    Prompt(&'static str),
    /// The event of a connect or a disconnect of a world.
    Connection(&'static str, EventKind),
    Reset(u64),
    Resume,
    Lose,
    /// Another device or an editor changes the store.
    Elsewhere(Elsewhere),
    /// The watch gives the store hash of the store.
    Watch,
    /// The end of the save or the choice of a layout that runs.
    EndWrite(End),
    /// The end of one of the calls for the configuration that run.
    EndConfig {
        at: usize,
        end: End,
    },
    /// The end of the wait for a new call for the configuration.
    EndWait,
    Tick(u16),
    /// A text from the editor of a world. It can be a world that does not have the focus.
    Send {
        world: Option<&'static str>,
        text: &'static str,
        back: usize,
    },
    /// A command from a client that shows an older snapshot: the one `back` commands ago, or the
    /// newest one for 0.
    Run {
        command: Command,
        back: usize,
    },
    Answer {
        refuse: bool,
    },
    TakeReturned,
    AskPicture(&'static str),
    GivePicture,
    TakePictures,
    BeginEdit(EditKind),
    ShowEdit {
        late: bool,
    },
    EndEdit {
        late: bool,
        save: bool,
    },
}

/// How a call ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum End {
    /// The server does the call now, and its answer comes.
    Now,
    /// The call fails, and the server did nothing.
    Failed,
    /// For a write, the server does it, and then the call fails. For the configuration, the
    /// answer of the moment of the call comes only now.
    Late,
}

/// A change of the store that does not come from the core.
#[derive(Clone, Copy, Debug)]
enum Elsewhere {
    Put(&'static str, &'static [&'static str]),
    Remove(&'static str),
    Use(&'static str),
    /// The layout of the entry of the world `beta/bryn`.
    Entry(Option<&'static str>),
}

/// The acts that change a layout, and the ones that the writes of the layouts wait for.
fn layout_act() -> impl Strategy<Value = Act> {
    let name = || prop::sample::select(vec!["mine", "laptop", "evening", "chat"]);
    let lines = prop::sample::select(vec![
        &["output", "editor below main"][..],
        &["output", "tabs above main", "editor below main"],
        &[
            "output",
            "editor below main",
            "output as notices right of main",
        ],
        &["no sentence"],
    ]);
    let elsewhere = prop_oneof![
        4 => (name(), lines).prop_map(|(name, lines)| Elsewhere::Put(name, lines)),
        1 => name().prop_map(Elsewhere::Remove),
        1 => prop_oneof![name(), Just("default")].prop_map(Elsewhere::Use),
        1 => prop::option::of(name()).prop_map(Elsewhere::Entry),
    ];
    let end = || {
        prop_oneof![
            5 => Just(End::Now),
            1 => Just(End::Failed),
            2 => Just(End::Late),
        ]
    };
    let command = prop::sample::select(vec![
        Command::FocusNext,
        Command::LayoutUse("chat".to_owned()),
        Command::LayoutUse("default".to_owned()),
        Command::LayoutSave("evening".to_owned()),
        Command::LayoutSave("mine".to_owned()),
        Command::Place("output as west right of main".to_owned()),
        Command::Place("tabs above main".to_owned()),
        Command::PaneHide("west".to_owned()),
        Command::PaneHide("tabs".to_owned()),
        Command::PaneHide("main".to_owned()),
    ]);
    let kind = prop::sample::select(vec![EditKind::Arrange, EditKind::Drag]);
    prop_oneof![
        6 => command.prop_map(|command| Act::Run { command, back: 0 }),
        2 => elsewhere.prop_map(Act::Elsewhere),
        2 => Just(Act::Watch),
        5 => end().prop_map(Act::EndWrite),
        4 => (0..3_usize, end()).prop_map(|(at, end)| Act::EndConfig { at, end }),
        1 => Just(Act::EndWait),
        1 => kind.prop_map(Act::BeginEdit),
        1 => Just(Act::ShowEdit { late: false }),
        1 => any::<bool>().prop_map(|save| Act::EndEdit { late: false, save }),
    ]
}

fn searching() -> impl Strategy<Value = Searching> {
    let toward = prop::sample::select(vec![Toward::Older, Toward::Newer]);
    prop_oneof![
        3 => (prop::sample::select(vec!["", "t", "T"]), any::<bool>())
            .prop_map(|(text, all)| Searching::Start { text, all }),
        1 => Just(Searching::More),
        1 => Just(Searching::Close),
        2 => (0..9u64).prop_map(Searching::Around),
        1 => Just(Searching::AroundNewest),
        1 => toward.clone().prop_map(Searching::AroundMore),
        2 => prop::sample::select(vec!["", "t", "t1"]).prop_map(Searching::AroundText),
        3 => (prop::option::of(0..9u64), toward)
            .prop_map(|(from, toward)| Searching::AroundFind(from, toward)),
        1 => Just(Searching::AroundClose),
        6 => (0..3u64, 0..9u64, prop::bool::weighted(0.1))
            .prop_map(|(lines, next, other)| Searching::Give { lines, next, other }),
        1 => Just(Searching::Fail),
        1 => Just(Searching::TakeFailure),
    ]
}

fn act() -> impl Strategy<Value = Act> {
    let world = prop::sample::select(vec![ARIA, BRYN, "gamma/gil"]);
    let stream = prop::sample::select(vec!["main", "pages", "other"]);
    let text = prop::sample::select(vec![
        "look",
        "/nosuch",
        "/world-switch beta/bryn",
        "/world-switch alpha/aria",
        "/block-hide west",
        "/output-set west worlds all",
        "/world-connect",
        "/layout-next",
        "/scroll-top",
        "one\ntwo",
    ]);
    let command = prop::sample::select(vec![
        Command::FocusNext,
        Command::FocusPrev,
        Command::FocusIndex(1),
        Command::AlertDismiss,
        Command::PaneNext,
        Command::LayoutPlan,
        Command::ListWorlds,
        Command::Connect(None),
        Command::Disconnect(None),
        Command::LayoutUse("chat".to_owned()),
        Command::LayoutSave("evening".to_owned()),
        Command::LayoutNext,
        Command::Place("output as west right of main".to_owned()),
    ]);
    let kind = prop::sample::select(vec![EditKind::Arrange, EditKind::Drag]);
    let back = prop_oneof![2 => Just(0_usize), 1 => 1..4_usize];
    let connection = prop::sample::select(vec![
        EventKind::EVENT_KIND_CONNECTED,
        EventKind::EVENT_KIND_DISCONNECTED,
    ]);
    prop_oneof![
        8 => (world.clone(), stream).prop_map(|(world, stream)| Act::Line(world, stream)),
        2 => world.clone().prop_map(Act::Notify),
        1 => Just(Act::TakeNotifications),
        2 => world.clone().prop_map(Act::Prompt),
        1 => (world.clone(), connection).prop_map(|(world, kind)| Act::Connection(world, kind)),
        4 => searching().prop_map(Act::Searching),
        2 => (0..6u64).prop_map(Act::Reset),
        1 => Just(Act::Resume),
        1 => Just(Act::Lose),
        8 => layout_act(),
        1 => (0..12_000u16).prop_map(Act::Tick),
        3 => (prop::option::of(world), text, back.clone())
            .prop_map(|(world, text, back)| Act::Send { world, text, back }),
        3 => (command, back).prop_map(|(command, back)| Act::Run { command, back }),
        3 => any::<bool>().prop_map(|refuse| Act::Answer { refuse }),
        1 => Just(Act::TakeReturned),
        1 => prop::sample::select(vec!["a", "b"]).prop_map(Act::AskPicture),
        1 => Just(Act::GivePicture),
        1 => Just(Act::TakePictures),
        1 => kind.prop_map(Act::BeginEdit),
        1 => any::<bool>().prop_map(|late| Act::ShowEdit { late }),
        1 => any::<(bool, bool)>().prop_map(|(late, save)| Act::EndEdit { late, save }),
    ]
}

/// A core under random inputs, with what the inputs need.
struct Run {
    rig: Rig,
    now: i64,
    lines: u32,
    /// The send that is with the server.
    sent: Option<Send>,
    /// The URLs of the pictures that the server did not answer.
    pictures: Vec<String>,
    /// Whether a call of `SearchLines` is with the server.
    searches: bool,
    edits: Vec<EditId>,
    /// The snapshot directly before each command.
    before: Vec<Snapshot>,
    store: Store,
    /// The save or the choice of a layout that is with the server.
    write: Option<Effect>,
    /// The calls for the configuration that are with the server.
    asked: Vec<Asked>,
    /// Whether the core waits before its next call for the configuration.
    waits: bool,
}

/// A call for the configuration.
struct Asked {
    /// The answer of the moment of the call.
    then: GetClientConfigResponse,
    /// Whether a write went out after the call.
    old: bool,
}

impl Run {
    fn new(rig: Rig) -> Self {
        Self {
            rig,
            now: 0,
            lines: 0,
            sent: None,
            pictures: Vec::new(),
            searches: false,
            edits: Vec::new(),
            before: Vec::new(),
            store: two_pages(),
            write: None,
            asked: Vec::new(),
            waits: false,
        }
    }

    /// Whether a write is with the server, or a call for the configuration from before the last
    /// write.
    fn holds(&self) -> bool {
        self.write.is_some() || self.asked.iter().any(|asked| asked.old)
    }

    /// The name and the content of the layout on the screen.
    fn screen(&self) -> (String, String) {
        let shown = self.rig.snapshot().layout;
        (shown.name, content(&shown.layout))
    }

    /// Ends the calls that run until none is left, and the configuration of the store is the one
    /// of the core.
    fn settle(&mut self) {
        for _ in 0..1000 {
            self.act(Act::Watch);
            self.take();
            if self.write.is_some() {
                self.act(Act::EndWrite(End::Now));
            } else if !self.asked.is_empty() {
                self.act(Act::EndConfig {
                    at: 0,
                    end: End::Now,
                });
            } else if self.waits {
                self.act(Act::EndWait);
            } else {
                return;
            }
        }
        panic!("the calls have no end");
    }

    /// The last edit, or the first one if `late`.
    fn edit(&self, late: bool) -> Option<EditId> {
        let edits = &self.edits;
        if late { edits.first() } else { edits.last() }.copied()
    }

    /// What the client of a command shows: the snapshot `back` commands ago. The core gives a
    /// snapshot first, so 0 is the present state.
    fn shown(&mut self, back: usize) -> Snapshot {
        self.before.push(self.rig.snapshot());
        let at = self.before.len().saturating_sub(back + 1);
        self.before[at].clone()
    }

    /// Does `act`, a step of the server or of another writer of the configuration.
    fn serve(&mut self, act: &Act) {
        let rig = &self.rig;
        match *act {
            Act::Elsewhere(Elsewhere::Put(name, lines)) => self.store.put(name, lines),
            Act::Elsewhere(Elsewhere::Remove(name)) => self.store.remove(name),
            Act::Elsewhere(Elsewhere::Use(name)) => {
                self.store.choose(&Choice::Default, Some(name));
            }
            Act::Elsewhere(Elsewhere::Entry(name)) => {
                let bryn = Choice::Entry(BRYN.parse().expect("a key"));
                self.store.choose(&bryn, name);
            }
            Act::Watch => rig.feed(ClientEvent::StoreHash(self.store.hash().into())),
            Act::EndWrite(end) => {
                if let Some(write) = self.write.take() {
                    let down = LayoutError::Failed("down".to_owned());
                    let result = match end {
                        End::Now => self.store.take(&write),
                        End::Failed => Err(down),
                        End::Late => self.store.take(&write).and(Err(down)),
                    };
                    rig.port.feed(Input::LayoutSaved(result));
                }
            }
            Act::EndConfig { at, end } => {
                if at < self.asked.len() {
                    let asked = self.asked.remove(at);
                    let result = match end {
                        End::Now => Ok(Box::new(self.store.config())),
                        End::Failed => Err(down()),
                        End::Late => Ok(Box::new(asked.then)),
                    };
                    rig.port.feed(Input::Config(result));
                }
            }
            Act::EndWait if std::mem::take(&mut self.waits) => rig.port.feed(Input::RetryConfig),
            _ => {}
        }
    }

    /// Does `act`. For a command or a text, the result is what its client showed.
    fn act(&mut self, act: Act) -> Option<Snapshot> {
        let shown = match act {
            Act::Send { world, back, .. } => Some(Snapshot {
                focus: world.map(id),
                ..self.shown(back)
            }),
            Act::Run { back, .. } => Some(self.shown(back)),
            _ => None,
        };
        let seen = shown.as_ref().map(Snapshot::seen);
        let rig = &self.rig;
        match act {
            Act::Line(world, stream) => {
                self.lines += 1;
                rig.line_in(world, &format!("line {}", self.lines), &[stream]);
            }
            Act::Notify(world) => rig.next_event(Event {
                ways: vec![
                    Way::WAY_NOTICE.into(),
                    Way::WAY_BELL.into(),
                    Way::WAY_DESKTOP.into(),
                ],
                ..event_of(
                    world,
                    EventKind::EVENT_KIND_LINE,
                    Source::SOURCE_GAME,
                    "news",
                )
            }),
            Act::TakeNotifications => {
                let _ = rig.core.take_notifications();
            }
            Act::Prompt(world) => rig.prompt(world, "HP>"),
            Act::Connection(world, kind) => {
                rig.next_event(event_of(world, kind, Source::SOURCE_SYSTEM, "a connection"));
            }
            Act::Searching(step) => self.searching(step),
            Act::Reset(events) => rig.reset(events),
            Act::Resume => rig.resume(),
            Act::Lose => rig.lose(),
            act @ (Act::Elsewhere(_)
            | Act::Watch
            | Act::EndWrite(_)
            | Act::EndConfig { .. }
            | Act::EndWait) => self.serve(&act),
            Act::Tick(time) => {
                self.now += i64::from(time);
                rig.tick(self.now);
            }
            Act::Send { text, .. } => {
                let seen = seen.expect("what the client showed");
                let _ = rig.core.send(seen, text.to_owned(), SendMode::EachLine);
            }
            Act::Run { command, .. } => {
                rig.core.run(seen.expect("what the client showed"), command);
            }
            Act::Answer { refuse } => {
                if let Some(send) = self.sent.take() {
                    if refuse {
                        rig.refuse(&send, "down");
                    } else {
                        rig.accept(&send);
                    }
                }
            }
            Act::TakeReturned => {
                rig.take_returned(&[(ARIA, "held"), (BRYN, "")]);
            }
            Act::AskPicture(url) => {
                let _ = rig.core.ask_picture(1, url.to_owned());
            }
            Act::GivePicture => {
                if let Some(url) = self.pictures.pop() {
                    rig.give_failure(&url, "down", true);
                }
            }
            Act::TakePictures => {
                let _ = rig.core.take_pictures();
            }
            Act::BeginEdit(kind) => self.edits.extend(rig.core.begin_edit(kind)),
            Act::ShowEdit { late } => {
                if let Some(edit) = self.edit(late) {
                    let layout = rig.layout();
                    let hidden = LayoutChange::Hide(support::block("side"));
                    let step = layout
                        .apply(hidden)
                        .map_or_else(|_| with_side(&layout), |changed| changed.layout);
                    rig.core.show_edit(edit, step, Vec::new());
                }
            }
            Act::EndEdit { late, save } => {
                if let Some(edit) = self.edit(late) {
                    rig.core.end_edit(edit, save);
                }
            }
        }
        shown
    }

    /// Does `step` of the search or of the lines around a line.
    fn searching(&mut self, step: Searching) {
        let core = &self.rig.core;
        match step {
            Searching::Start { text, all } => {
                let world = (!all).then(|| id(ARIA));
                core.search(world, text.to_owned(), SearchKinds::All);
            }
            Searching::More => core.search_more(),
            Searching::Close => core.search_close(),
            Searching::Around(event) => core.around(id(BRYN), event, SearchKinds::All),
            Searching::AroundNewest => core.around_newest(id(BRYN), SearchKinds::All),
            Searching::AroundMore(toward) => core.around_more(toward),
            Searching::AroundText(text) => core.around_text(text.to_owned()),
            Searching::AroundFind(from, toward) => core.around_find(from, toward),
            Searching::AroundClose => core.around_close(),
            Searching::Give { lines, next, other } => {
                if std::mem::take(&mut self.searches) {
                    let journal = if other { "other" } else { support::JOURNAL };
                    let events = game_lines((next + 1..=next + lines).rev());
                    self.rig.found_in(journal, events, next, 5);
                }
            }
            Searching::Fail => {
                if std::mem::take(&mut self.searches) {
                    self.rig.search_fails("down");
                }
            }
            Searching::TakeFailure => {
                let _ = core.take_search_failure();
            }
        }
    }

    /// Takes the effects and the changes of the core.
    fn take(&mut self) -> (Vec<Effect>, Vec<Change>) {
        let (effects, changes) = self.rig.take();
        let calls = searches_of(&effects).len();
        // The core has at most one call of a search out.
        assert!(calls <= usize::from(!self.searches), "{effects:?}");
        self.searches |= calls > 0;
        if let Some(send) = send_of(&effects) {
            self.sent = Some(send);
        }
        for effect in &effects {
            match effect {
                Effect::SaveLayout { .. } | Effect::UseLayout { .. } => {
                    self.write = Some(effect.clone());
                    for asked in &mut self.asked {
                        asked.old = true;
                    }
                }
                Effect::FetchConfig { .. } => self.asked.push(Asked {
                    then: self.store.config(),
                    old: false,
                }),
                Effect::RetryConfig { .. } => self.waits = true,
                _ => {}
            }
        }
        self.pictures.extend(
            support::pictures_of(&effects)
                .into_iter()
                .map(|(_, url)| url),
        );
        (effects, changes)
    }
}

/// Each line comes one time with its text. Only the lines that an event adds while a journal
/// loads come with no text.
fn lines_come_with_their_text(empty: bool, acts: Vec<Act>) -> Result<(), TestCaseError> {
    let mut run = Run::new(if empty {
        with_a_kept_notice()
    } else {
        with_two_pages()
    });
    let core = run.rig.core.clone();
    let mut known = numbers(&core).into_keys().collect::<BTreeSet<_>>();
    // Whether the load that runs ended an edit. A Reset keeps that from the load that it replaces.
    let mut ended_edit = false;
    for act in acts {
        // The event that ends a load can also show a notification, whose line has its text. Here
        // no line notifies, so each line of such an event comes with no text.
        let act = match act {
            Act::Notify(world) => Act::Line(world, "main"),
            act => act,
        };
        let before = core.snapshot();
        let of_journal = before.load.is_some()
            && matches!(act, Act::Line(..) | Act::Prompt(_) | Act::Connection(..));
        if matches!(act, Act::Reset(_)) {
            ended_edit = before.edit.is_some() || (before.load.is_some() && ended_edit);
        }
        run.act(act);
        let mut came = BTreeSet::new();
        for change in run.take().1 {
            if let Changed::Lines(new) = change.what {
                for line in new.lines {
                    prop_assert!(came.insert((new.pane, line.number)), "{line:?} came twice");
                }
            }
        }
        let new: Vec<_> = numbers(&core)
            .into_iter()
            .filter(|(number, _)| known.insert(*number))
            .collect();
        let want: BTreeSet<_> = if !of_journal {
            new.into_iter().map(|(number, _)| number).collect()
        } else if ended_edit && core.snapshot().load.is_none() {
            // The end of the load adds this notice, and not the event. An event that makes a pane
            // can add the same notice of an earlier load before it, so the last one counts.
            let last: BTreeMap<_, _> = new
                .into_iter()
                .filter(|(_, text)| text.starts_with("the journal loaded again"))
                .map(|(number, _)| number)
                .collect();
            last.into_iter().collect()
        } else {
            BTreeSet::new()
        };
        prop_assert_eq!(came, want);
    }
    Ok(())
}

/// The first line of a world makes its pane, and the pane takes the notice of an earlier load. Only
/// the notice of the load that this line ends comes with its text.
#[test]
fn an_old_notice_in_a_new_pane_comes_with_no_text() {
    let earlier = [
        Act::BeginEdit(EditKind::Arrange),
        Act::Reset(1),
        Act::Reset(0),
    ];
    let later = [Act::Reset(1), Act::Line(ARIA, "main")];
    for edit in [None, Some(Act::BeginEdit(EditKind::Arrange))] {
        let acts = earlier.iter().cloned().chain(edit).chain(later.clone());
        lines_come_with_their_text(true, acts.collect()).expect("each line as the rule says");
    }
}

/// A change of the layouts that the user made.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Made {
    /// The name and the content of the layout on the screen after the change.
    Save(String, String),
    /// The name that a command chose.
    Use(Option<String>),
}

impl Made {
    /// The write that `effect` asks the server for.
    fn of(effect: &Effect) -> Option<Self> {
        match effect {
            Effect::SaveLayout { name, plan, .. } => {
                let content = version(plan).as_str().to_owned();
                Some(Self::Save(name.clone(), content))
            }
            Effect::UseLayout { name, .. } => Some(Self::Use(name.clone())),
            _ => None,
        }
    }
}

/// Does `act`. If it is one that can write a layout, the result is the write that it can make.
fn make(run: &mut Run, act: Act) -> Option<Made> {
    let used = match &act {
        Act::Run {
            command: Command::LayoutUse(name),
            ..
        } => Some(Made::Use(Some(name.clone()))),
        _ => None,
    };
    let writes = matches!(act, Act::Run { .. } | Act::EndEdit { .. });
    run.act(act);
    writes.then(|| {
        used.unwrap_or_else(|| {
            let (name, content) = run.screen();
            Made::Save(name, content)
        })
    })
}

proptest! {
    #[test]
    fn the_layout_writes_go_one_after_the_other(
        acts in prop::collection::vec(layout_act(), 1..60),
    ) {
        let mut run = Run::new(with_two_pages());
        let mut made = Vec::new();
        let mut next = 0;
        for act in acts {
            made.extend(make(&mut run, act));
            let out = usize::from(run.write.is_some());
            let writes: Vec<_> = run.take().0.iter().filter_map(Made::of).collect();
            prop_assert!(out + writes.len() <= 1, "{out} is out, and then {writes:?}");
            for write in writes {
                let at = made[next..].iter().position(|each| *each == write);
                prop_assert!(at.is_some(), "{write:?} is not in {:?}", &made[next..]);
                next += at.unwrap_or_default() + 1;
            }
        }
    }

    #[test]
    fn no_configuration_applies_while_a_write_is_out(
        acts in prop::collection::vec(layout_act(), 1..60),
    ) {
        let mut run = Run::new(with_two_pages());
        // Whether a write went out since the last call for the configuration.
        let mut owes = false;
        for act in acts {
            let held = matches!(act, Act::EndConfig { .. }) && run.holds();
            let before = run.rig.snapshot();
            run.act(act);
            if held {
                let after = run.rig.snapshot();
                prop_assert_eq!(after.configuration, before.configuration);
                prop_assert_eq!(after.layout, before.layout);
            }
            let holds = run.holds();
            for effect in run.take().0 {
                match effect {
                    Effect::FetchConfig { .. } => {
                        prop_assert!(!holds, "a call while a write is out");
                        owes = false;
                    }
                    Effect::SaveLayout { .. } | Effect::UseLayout { .. } => owes = true,
                    _ => {}
                }
            }
            prop_assert!(!owes || run.holds(), "no call after the last write");
        }
        if let Some(edit) = run.edit(false) {
            run.rig.core.end_edit(edit, false);
        }
        run.settle();
        let shown = run.rig.snapshot();
        prop_assert_eq!(shown.configuration.store_hash, run.store.hash());
        let served = Rig::with_config(run.store.config());
        if served.port.kept_notices().is_empty() {
            if shown.focus == Some(id(BRYN)) {
                served.focus(BRYN);
            }
            prop_assert_eq!(shown.layout.layout, served.layout());
        }
    }

    #[test]
    fn each_save_names_the_version_of_its_content(
        acts in prop::collection::vec(layout_act(), 1..60),
    ) {
        let mut run = Run::new(with_two_pages());
        // The layout on the screen, without the steps of an edit after the last save.
        let mut start = run.screen();
        // Each change, with the layout that it started from.
        let mut made = Vec::new();
        // The save that the last warning was about, and the version that it named.
        let mut warned = None;
        for act in acts {
            let lands = match act {
                Act::EndWrite(End::Now | End::Late) => run.write.clone(),
                _ => None,
            };
            if let Some(Effect::SaveLayout { name, base: Some(base), .. }) = &lands
                && run.store.version_of(name).as_ref() == Some(base)
            {
                let write = lands.as_ref().and_then(Made::of);
                let replaced = (name.clone(), base.as_str().to_owned());
                prop_assert!(
                    made.contains(&(replaced.clone(), write.clone()))
                        || warned == Some((write.clone(), base.clone())),
                    "{write:?} replaces {replaced:?}"
                );
            }
            let existing = match &lands {
                Some(Effect::SaveLayout { name, base, .. }) => {
                    run.store.version_of(name).filter(|found| Some(found) != base.as_ref())
                }
                _ => None,
            };
            let names = matches!(&act, Act::Run { command: Command::LayoutSave(_), .. });
            let runs = matches!(act, Act::Run { .. });
            let before = run.screen();
            if let Some(write) = make(&mut run, act) {
                made.push((start.clone(), Some(write)));
            }
            let saves = names || (runs && run.screen() != before);
            let asks = |text: &str| text.contains("Do the same again to replace it");
            if let Some(existing) = existing
                && run.rig.alert().is_some_and(|alert| asks(&alert.text))
            {
                warned = Some((lands.as_ref().and_then(Made::of), existing));
            }
            if saves || run.rig.snapshot().edit.is_none() {
                start = run.screen();
            }
            run.take();
        }
    }

    #[test]
    fn a_snapshot_and_the_later_changes_give_the_state(
        acts in prop::collection::vec((act(), any::<bool>()), 1..60),
        at in 0..60_usize,
        empty: bool,
    ) {
        let mut run = Run::new(if empty { with_a_kept_notice() } else { with_two_pages() });
        let core = run.rig.core.clone();
        let mut follower = None;
        // The last events end a load that still runs. Until the end of a load, no change names what
        // its events changed.
        let end = std::iter::repeat_n((Act::Line(ARIA, "main"), false), 8);
        for (index, (act, waits)) in acts.into_iter().chain(end).enumerate() {
            run.act(act);
            // A snapshot here closes the last change, and that change can still wait.
            if index == at {
                follower = Some(Follower::new(&core));
            }
            if waits {
                continue;
            }
            for change in run.take().1 {
                if let Some(follower) = &mut follower {
                    follower.take(&core, change);
                }
            }
            let Some(follower) = follower.as_ref().filter(|_| core.snapshot().load.is_none())
            else {
                continue;
            };
            let ((state, panes), want) = (follower.state(), Follower::new(&core));
            let (want, want_panes) = want.state();
            prop_assert_eq!(state, want);
            prop_assert_eq!(panes, want_panes);
        }
        prop_assert_eq!(core.snapshot().load, None);
    }

    #[test]
    fn each_line_comes_with_its_text(
        acts in prop::collection::vec(act(), 1..60),
        empty: bool,
    ) {
        lines_come_with_their_text(empty, acts)?;
    }

    /// A call for a world with no name in the command goes to the world that the client showed. A
    /// call of a layout command goes only if the client showed the layout of the core.
    #[test]
    fn a_command_acts_only_on_what_the_client_showed(
        acts in prop::collection::vec(act(), 1..60),
    ) {
        let mut run = Run::new(with_two_pages());
        for act in acts {
            // A use names its layout, so it needs no shown one.
            let names_its_layout =
                matches!(&act, Act::Run { command: Command::LayoutUse(_), .. });
            run.take();
            let Some(shown) = run.act(act) else {
                continue;
            };
            let before = run.before.last().expect("the snapshot before the command").clone();
            for effect in run.take().0 {
                match effect {
                    Effect::Connect { world } | Effect::Disconnect { world } => {
                        prop_assert_eq!(Some(world.id()), shown.focus);
                    }
                    Effect::SaveLayout { .. }
                    | Effect::UseLayout { .. }
                    | Effect::ListLayouts { next: Some(_) } if !names_its_layout => {
                        prop_assert_eq!(&shown.focus, &before.focus);
                        prop_assert_eq!(&shown.layout.name, &before.layout.name);
                        prop_assert_eq!(&shown.layout.layout, &before.layout.layout);
                    }
                    _ => {}
                }
            }
        }
    }

    #[test]
    fn the_numbers_have_no_gap(
        acts in prop::collection::vec((act(), any::<bool>(), any::<bool>()), 1..60),
    ) {
        let mut run = Run::new(with_two_pages());
        let mut last = run.rig.snapshot().revision;
        for (act, waits, snapshot) in acts {
            run.act(act);
            if snapshot {
                run.rig.snapshot();
            }
            if waits {
                continue;
            }
            for change in run.take().1 {
                prop_assert_eq!(change.revision, last + 1);
                last = change.revision;
            }
        }
    }
}

/// The streams and the other persons of a line for the tabs: each stream is `chan-a`, `chan-b`,
/// `chan-c`, `pages` or `main`, and each person is one of three names, in any case.
fn tab_line() -> impl Strategy<Value = (Vec<&'static str>, Vec<&'static str>)> {
    (
        prop::sample::subsequence(vec!["chan-a", "chan-b", "chan-c", "pages", "main"], 1..=3),
        prop::sample::subsequence(vec!["Bob", "bob", "Ann", "Cy"], 0..=3),
    )
}

/// The texts of the pane `pane` of `rig`, and how often each one shows.
fn text_counts(rig: &Rig, pane: PaneId) -> BTreeMap<String, usize> {
    let mut counts = BTreeMap::new();
    for (_, text) in rig.lines(pane) {
        *counts.entry(text).or_default() += 1;
    }
    counts
}

proptest! {
    #[test]
    fn each_line_is_in_all_and_in_its_tabs(lines in prop::collection::vec(tab_line(), 1..30)) {
        let rig = Rig::with_groups(
            &[
                "output",
                "editor below main",
                "output as comms right of main",
                "output as talk below comms",
            ],
            &[
                ("comms", &["chan-*"], &[], "stream"),
                ("talk", &["pages"], &[], "player"),
            ],
        );
        for (at, (streams, persons)) in lines.iter().enumerate() {
            rig.page(ARIA, &format!("l{at}"), streams, persons);
        }
        let snapshot = rig.snapshot();
        for (block, stream_tabs) in [("comms", true), ("talk", false)] {
            let pane = snapshot.pane_of(&mu_config::layout::BlockName::new(block).expect("a name"));
            let Some(pane) = pane else { continue };
            let info = snapshot.panes.iter().find(|info| info.id == pane).expect("the pane");
            let keyed: BTreeSet<Vec<String>> = lines
                .iter()
                .flat_map(|(streams, persons)| {
                    if stream_tabs {
                        let chans = streams.iter().filter(|stream| stream.starts_with("chan-"));
                        chans.map(|stream| vec![(*stream).to_owned()]).collect::<Vec<_>>()
                    } else if streams.contains(&"pages") && !persons.is_empty() {
                        let mut key: Vec<String> =
                            persons.iter().map(|name| name.to_lowercase()).collect();
                        key.sort();
                        key.dedup();
                        vec![key]
                    } else {
                        Vec::new()
                    }
                })
                .collect();
            let tabbed: BTreeSet<Vec<String>> = info.tabs[1..]
                .iter()
                .map(|tab| {
                    let mut names: Vec<String> = tab.name.split('+').map(str::to_lowercase).collect();
                    names.sort();
                    names
                })
                .collect();
            prop_assert_eq!(&tabbed, &keyed, "the tabs of {}", block);
            for tab in &info.tabs {
                let counts = text_counts(&rig, tab.pane);
                for (at, (streams, persons)) in lines.iter().enumerate() {
                    let shown = if stream_tabs {
                        streams.iter().any(|stream| stream.starts_with("chan-"))
                    } else {
                        streams.contains(&"pages")
                    };
                    let mut key: Vec<String> = persons.iter().map(|name| name.to_lowercase()).collect();
                    key.sort();
                    key.dedup();
                    let tab_key: Vec<String> = {
                        let mut names: Vec<String> =
                            tab.name.split('+').map(str::to_lowercase).collect();
                        names.sort();
                        names
                    };
                    let wanted = if tab.name == "all" {
                        shown
                    } else if stream_tabs {
                        streams.contains(&tab.name.as_str())
                    } else {
                        shown && key == tab_key
                    };
                    let count = counts.get(&format!("l{at}")).copied().unwrap_or_default();
                    prop_assert_eq!(count, usize::from(wanted), "l{} in {} of {}", at, &tab.name, block);
                }
            }
        }
    }
}
