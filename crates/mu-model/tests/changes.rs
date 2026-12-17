//! The changes that the listener gets, their numbers, and what a client makes of them.

mod support;

use std::collections::{BTreeMap, BTreeSet};

use mu_client::{ClientEvent, Send};
use mu_config::Kind;
use mu_config::layout::Change as LayoutChange;
use mu_model::{
    Bounds, Change, Changed, Command, Core, EditId, EditKind, Effect, Input, Level, Line, NewLines,
    PaneId, SendMode, Setup, Snapshot, StatePart, StyledText,
};
use mu_proto::GetClientConfigResponse;
use proptest::prelude::*;
use support::{ARIA, BRYN, Rig, notice, parts, reply, send_of, texts, with_side, world_layout};

/// The layout of two outputs that show the stream `pages`.
fn with_two_pages() -> Rig {
    Rig::with_layout(
        &[
            "output",
            "output as west right of main",
            "output as east right of west",
            "editor below main",
        ],
        &[
            ("west", &["pages"], false),
            ("east", &["pages"], false),
            ("main", &["main", "notices"], false),
        ],
    )
}

/// A core with no world and with a kept notice, which the first world takes.
fn with_a_kept_notice() -> Rig {
    let rig = Rig::of(Setup {
        worlds: Some(Vec::new()),
        ..Setup::new(Kind::Tui, "laptop".to_owned())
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
        (snapshot.focus.as_deref(), numbers),
        (Some(BRYN), vec![snapshot.revision])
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
    // New lines remove the unfinished line, so the prompt comes after them.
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
        self.unfinished = None;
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
                mine.list_failure.clone_from(&now.list_failure);
                (mine.listing, mine.lost, mine.unsent) = (now.listing, now.lost, now.unsent);
            }
            StatePart::Focus => mine.focus.clone_from(&now.focus),
            StatePart::Layout => {
                mine.layout.clone_from(&now.layout);
                mine.layout_id = now.layout_id;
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

/// One input of the core, from its server or its client.
#[derive(Clone, Debug)]
enum Act {
    Line(&'static str, &'static str),
    Prompt(&'static str),
    Reset(u64),
    Resume,
    Lose,
    Apply(u8),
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

fn act() -> impl Strategy<Value = Act> {
    let world = prop::sample::select(vec![ARIA, BRYN, "gamma/gil"]);
    let stream = prop::sample::select(vec!["main", "pages", "other"]);
    let text = prop::sample::select(vec![
        "look",
        "/nosuch",
        "/focus beta/bryn",
        "/focus alpha/aria",
        "/pane hide west",
        "/output west worlds all",
        "/connect",
        "/layout next",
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
    prop_oneof![
        8 => (world.clone(), stream).prop_map(|(world, stream)| Act::Line(world, stream)),
        2 => world.clone().prop_map(Act::Prompt),
        2 => (0..6u64).prop_map(Act::Reset),
        1 => Just(Act::Resume),
        1 => Just(Act::Lose),
        1 => (0..3u8).prop_map(Act::Apply),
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
    asked: Vec<String>,
    edits: Vec<EditId>,
    /// The snapshot directly before each command.
    before: Vec<Snapshot>,
}

impl Run {
    fn new(rig: Rig) -> Self {
        Self {
            rig,
            now: 0,
            lines: 0,
            sent: None,
            asked: Vec::new(),
            edits: Vec::new(),
            before: Vec::new(),
        }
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

    /// Does `act`. For a command or a text, the result is what its client showed.
    fn act(&mut self, act: Act) -> Option<Snapshot> {
        let shown = match act {
            Act::Send { world, back, .. } => Some(Snapshot {
                focus: world.map(str::to_owned),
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
            Act::Prompt(world) => rig.prompt(world, "HP>"),
            Act::Reset(events) => rig.reset(events),
            Act::Resume => rig.resume(),
            Act::Lose => rig.lose(),
            Act::Apply(revision) => {
                let layouts = vec![world_layout(BRYN, "chat", &["output", "editor below main"])];
                apply(
                    rig,
                    GetClientConfigResponse {
                        world_layouts: if revision == 1 { layouts } else { Vec::new() },
                        ..reply(&revision.to_string())
                    },
                );
            }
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
                if let Some(url) = self.asked.pop() {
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
                    rig.core.show_edit(edit, step);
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

    /// Takes the effects and the changes of the core.
    fn take(&mut self) -> (Vec<Effect>, Vec<Change>) {
        let (effects, changes) = self.rig.take();
        if let Some(send) = send_of(&effects) {
            self.sent = Some(send);
        }
        self.asked.extend(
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
        let before = core.snapshot();
        let of_journal = before.load.is_some() && matches!(act, Act::Line(..) | Act::Prompt(_));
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

proptest! {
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
                        prop_assert_eq!(Some(&world), shown.focus.as_ref());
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
