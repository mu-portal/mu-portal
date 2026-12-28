//! The read positions: which lines count as seen, and which position the core then reports.

mod support;

use mu_client::ClientEvent;
use mu_model::{Input, Owner, PaneId, PaneKey};
use mu_proto::{
    Event, EventKind, GetClientConfigResponse, ReadPosition, SeenRules, Source,
    WatchPresenceResponse,
};
use proptest::prelude::*;
use support::{ARIA, BRYN, JOURNAL, Rig, block, game_line, grouped, id, plan, reply, typed_event};

const MINUTE: i64 = 60_000;

/// The line `seq` of the game of `world` in `streams`.
fn line(rig: &Rig, seq: u64, world: &str, streams: &[&str]) {
    rig.give_event(Event {
        streams: streams.iter().map(ToString::to_string).collect(),
        ..game_line(world, seq, "news")
    });
}

/// The position that the core reports for `stream` of `world`.
fn position(rig: &Rig, world: &str, stream: &str) -> Option<u64> {
    let key = (id(world), stream.to_owned());
    rig.port.presence().positions.get(&key).copied()
}

/// The pane of the output `name` of `world`, if the core made it.
fn find_pane(rig: &Rig, world: &str, name: &str) -> Option<PaneId> {
    let key = PaneKey::new(Owner::of(Some(id(world))), block(name));
    rig.snapshot().pane(&key)
}

/// The pane of the tab `name` of the output `block_name` on the screen.
fn tab(rig: &Rig, block_name: &str, name: &str) -> PaneId {
    let snapshot = rig.snapshot();
    let pane = snapshot.pane_of(&block(block_name)).expect("the pane");
    let panes = snapshot.panes.iter();
    let tabs = panes.filter(|each| each.id == pane).flat_map(|p| &p.tabs);
    tabs.into_iter()
        .find(|tab| tab.name == name)
        .expect("the tab")
        .pane
}

/// A configuration with the rules `idle_minutes` and `terminal_focus`.
fn rules(revision: &str, idle_minutes: u32, terminal_focus: bool) -> GetClientConfigResponse {
    GetClientConfigResponse {
        seen: SeenRules {
            idle_minutes,
            terminal_focus,
            ..Default::default()
        }
        .into(),
        ..reply(revision)
    }
}

/// A core where the pane of `main` of `alpha/aria` shows its newest row.
fn visible(rig: Rig) -> Rig {
    rig.core.shows(vec![rig.main(ARIA)]);
    rig
}

#[test]
fn a_visible_pane() {
    let rig = visible(Rig::new());
    line(&rig, 10, ARIA, &["main"]);
    assert_eq!(position(&rig, ARIA, "main"), Some(10));
}

#[test]
fn a_pane_that_is_scrolled_back() {
    let rig = visible(Rig::new());
    rig.core.shows(vec![]);
    line(&rig, 10, ARIA, &["main"]);
    assert_eq!(position(&rig, ARIA, "main"), None);
}

#[test]
fn a_window_with_no_focus() {
    let rig = visible(Rig::new());
    rig.core.window_focus(false);
    line(&rig, 10, ARIA, &["main"]);
    assert_eq!(position(&rig, ARIA, "main"), None);
    rig.core.window_focus(true);
    assert_eq!(position(&rig, ARIA, "main"), Some(10));
}

#[test]
fn a_client_that_nobody_uses() {
    let rig = visible(Rig::new());
    for (minutes, seq, seen) in [(9, 10, 10), (10, 11, 11), (11, 12, 11)] {
        rig.tick(minutes * MINUTE);
        line(&rig, seq, ARIA, &["main"]);
        assert_eq!(position(&rig, ARIA, "main"), Some(seen), "{minutes}");
    }
    rig.core.used();
    assert_eq!(position(&rig, ARIA, "main"), Some(12));
}

#[test]
fn a_clock_that_goes_back() {
    let rig = visible(Rig::new());
    rig.tick(60 * MINUTE);
    rig.core.used();
    rig.tick(0);
    for (minutes, seq, seen) in [(10, 10, 10), (11, 11, 10)] {
        rig.tick(minutes * MINUTE);
        line(&rig, seq, ARIA, &["main"]);
        assert_eq!(position(&rig, ARIA, "main"), Some(seen), "{minutes}");
    }
}

#[test]
fn both_rules_are_off() {
    let rig = visible(Rig::with_config(rules("1", 0, false)));
    rig.core.window_focus(false);
    rig.tick(60 * MINUTE);
    line(&rig, 10, ARIA, &["main"]);
    assert_eq!(position(&rig, ARIA, "main"), Some(10));
}

#[test]
fn a_reload_that_turns_a_rule_off() {
    let rig = visible(Rig::with_config(rules("1", 10, true)));
    rig.core.window_focus(false);
    line(&rig, 10, ARIA, &["main"]);
    assert_eq!(position(&rig, ARIA, "main"), None);
    rig.feed(ClientEvent::StoreHash("hash 2".to_owned().into()));
    let changed = Box::new(rules("2", 10, false));
    rig.port.feed(Input::Config(Ok(changed)));
    assert_eq!(position(&rig, ARIA, "main"), Some(10));
}

#[test]
fn a_tab_of_a_stream() {
    let lines = [
        "output",
        "editor below main",
        "output as comms right of main",
    ];
    let rig = Rig::with_groups(&lines, &[("comms", &["chan-*"], &[], "stream")]);
    line(&rig, 10, ARIA, &["chan-public"]);
    rig.core.shows(vec![tab(&rig, "comms", "chan-public")]);
    line(&rig, 11, ARIA, &["chan-public"]);
    line(&rig, 12, ARIA, &["chan-weather"]);
    assert_eq!(
        ["chan-public", "chan-weather"].map(|stream| position(&rig, ARIA, stream)),
        [Some(11), None]
    );
}

#[test]
fn a_tab_of_persons() {
    let lines = [
        "output",
        "editor below main",
        "output as pages right of main",
    ];
    let rig = Rig::with_groups(&lines, &[("pages", &["pages"], &[], "player")]);
    rig.page(ARIA, "Bob pages: hi", &["pages"], &["Bob"]);
    rig.core.shows(vec![tab(&rig, "pages", "Bob")]);
    rig.page(ARIA, "Bob pages: hi", &["pages"], &["Bob"]);
    assert_eq!(position(&rig, ARIA, "pages"), None);
    // The tab `all` shows each page of the output.
    rig.core.shows(vec![tab(&rig, "pages", "all")]);
    assert_eq!(position(&rig, ARIA, "pages"), Some(2));
}

#[test]
fn a_prompt_and_an_output_of_all_worlds() {
    let lines = ["output", "editor below main", "output as all right of main"];
    let shown: [(&str, &[&str], &[&str]); 2] =
        [("main", &["main", "notices"], &[]), ("all", &["*"], &["*"])];
    let rig = Rig::with_layout(&lines, &shown);
    // The pane of an output exists after its first line.
    rig.line(ARIA, "news");
    rig.core.shows(vec![rig.pane("all")]);
    rig.prompt(BRYN, "> ");
    assert_eq!(position(&rig, BRYN, "main"), None);
    rig.core.shows(vec![rig.main(BRYN)]);
    assert_eq!(position(&rig, BRYN, "main"), Some(2));
}

/// A core whose output `main` shows `main` but no line of `combat`, and whose output `log` shows
/// `combat`. Only the pane of `main` shows.
fn with_a_hidden_log() -> Rig {
    let mut layout = plan(
        &["output", "editor below main", "output as log right of main"],
        &[
            ("main", &["main", "notices"], &[]),
            ("log", &["combat"], &[]),
        ],
    );
    let main = layout.outputs.get_mut("main").expect("the table");
    main.omit = vec!["combat".to_owned()];
    visible(Rig::with_plan(layout))
}

#[test]
fn a_position_stops_before_an_unseen_line() {
    let rig = with_a_hidden_log();
    line(&rig, 10, ARIA, &["combat", "main"]);
    line(&rig, 11, ARIA, &["main"]);
    assert_eq!(
        ["main", "combat"].map(|stream| position(&rig, ARIA, stream)),
        [Some(9), None]
    );
    // Before the first event, there is no position.
    let rig = with_a_hidden_log();
    line(&rig, 1, ARIA, &["combat", "main"]);
    line(&rig, 2, ARIA, &["main"]);
    assert_eq!(position(&rig, ARIA, "main"), None);
}

/// The person read the stream `stream` of `world` up to the event `seq`.
fn read(rig: &Rig, world: &str, stream: &str, seq: u64) {
    let read = ReadPosition {
        world: world.to_owned(),
        world_id: id(world).to_string(),
        stream: stream.to_owned(),
        seq,
        ..Default::default()
    };
    rig.port
        .feed(Input::Presence(Box::new(WatchPresenceResponse {
            journal_id: JOURNAL.to_owned(),
            positions: vec![read],
            ..Default::default()
        })));
}

#[test]
fn a_position_of_the_person_between_two_unseen_lines() {
    let rig = with_a_hidden_log();
    rig.reset(0);
    line(&rig, 10, ARIA, &["combat", "main"]);
    line(&rig, 20, ARIA, &["combat", "main"]);
    read(&rig, ARIA, "main", 10);
    line(&rig, 21, ARIA, &["main"]);
    assert_eq!(position(&rig, ARIA, "main"), Some(19));
}

#[test]
fn a_line_that_held_a_position_back_was_read_elsewhere() {
    for first in [1, 10] {
        let rig = with_a_hidden_log();
        rig.reset(0);
        line(&rig, first, ARIA, &["combat", "main"]);
        line(&rig, first + 1, ARIA, &["main"]);
        // No pane counts from here on.
        rig.core.window_focus(false);
        read(&rig, ARIA, "combat", first);
        assert_eq!(
            ["main", "combat"].map(|stream| position(&rig, ARIA, stream)),
            [Some(first + 1), None]
        );
    }
}

#[test]
fn each_line_is_seen() {
    let rig = visible(Rig::new());
    line(&rig, 10, ARIA, &["main"]);
    line(&rig, 11, ARIA, &["main"]);
    assert_eq!(position(&rig, ARIA, "main"), Some(11));
}

#[test]
fn a_typed_text_moves_no_position() {
    let rig = visible(Rig::new());
    line(&rig, 10, ARIA, &["main"]);
    rig.give_event(typed_event(ARIA, 11, "look"));
    assert_eq!(position(&rig, ARIA, "main"), Some(10));
}

#[test]
fn a_line_that_no_output_shows() {
    let rig = visible(Rig::with_layout(
        &["output", "editor below main"],
        &[("main", &["main", "notices"], &[])],
    ));
    line(&rig, 10, ARIA, &["chat"]);
    assert_eq!(position(&rig, ARIA, "chat"), None);
}

#[test]
fn a_quiet_stream_has_a_position() {
    let mut layout = plan(
        &["output", "editor below main"],
        &[("main", &["main", "chat", "notices"], &[])],
    );
    layout.quiet = vec!["chat".to_owned()];
    let rig = visible(Rig::with_plan(layout));
    line(&rig, 10, ARIA, &["chat"]);
    assert_eq!(position(&rig, ARIA, "chat"), Some(10));
}

#[test]
fn nothing_counts_before_the_load_ends() {
    let rig = Rig::new();
    rig.reset(3);
    rig.core.shows(vec![rig.main(ARIA)]);
    line(&rig, 1, ARIA, &["main"]);
    line(&rig, 2, ARIA, &["main"]);
    rig.core.used();
    assert_eq!(position(&rig, ARIA, "main"), None);
    line(&rig, 3, ARIA, &["main"]);
    assert_eq!(position(&rig, ARIA, "main"), Some(3));
}

#[test]
fn a_layout_with_no_line_of_the_disconnect() {
    let rig = visible(Rig::with_layout(
        &["output", "editor below main"],
        &[("main", &["chat", "notices"], &[])],
    ));
    for (seq, kind) in [
        (19, EventKind::EVENT_KIND_CONNECTED),
        (20, EventKind::EVENT_KIND_DISCONNECTED),
    ] {
        rig.give_event(Event {
            kind: kind.into(),
            source: Source::SOURCE_SYSTEM.into(),
            streams: vec!["main".to_owned()],
            ..game_line(BRYN, seq, "the connection")
        });
    }
    assert_eq!(position(&rig, BRYN, "main"), None);
    rig.focus(BRYN);
    rig.core.shows(vec![rig.main(BRYN)]);
    assert_eq!(position(&rig, BRYN, "main"), Some(20));
}

const WORLDS: [&str; 2] = [ARIA, BRYN];
/// The streams of the lines, and the outputs that show each of them.
const LINES: [(&[&str], &[&str]); 5] = [
    (&["main"], &["main"]),
    (&["combat"], &["log"]),
    (&["combat", "main"], &["log"]),
    (&["chat"], &["comms"]),
    (&["chat", "main"], &["main", "comms"]),
];
const OUTPUTS: [&str; 3] = ["main", "log", "comms"];
const STREAMS: [&str; 3] = ["main", "combat", "chat"];

/// What can happen to a client.
#[derive(Clone, Debug)]
enum Step {
    /// A line of a world, by its index in [`LINES`].
    Line(usize, usize),
    /// The outputs of a world that show their newest row.
    Shows(usize, Vec<usize>),
    WindowFocus(bool),
    Used,
    /// Some minutes pass.
    Wait(i64),
    /// A world becomes the current world.
    Visit(usize),
    /// Another client showed a stream of a world, by its index in [`STREAMS`], up to a part of the
    /// lines.
    Read(usize, usize, prop::sample::Index),
}

fn step() -> impl Strategy<Value = Step> {
    let outputs = prop::sample::subsequence(vec![0, 1, 2], 0..=3);
    prop_oneof![
        4 => (0..2usize, 0..LINES.len()).prop_map(|(world, line)| Step::Line(world, line)),
        2 => (0..2usize, outputs).prop_map(|(world, outputs)| Step::Shows(world, outputs)),
        1 => any::<bool>().prop_map(Step::WindowFocus),
        1 => Just(Step::Used),
        1 => (1..15i64).prop_map(Step::Wait),
        1 => (0..2usize).prop_map(Step::Visit),
        1 => (0..2usize, 0..STREAMS.len(), any::<prop::sample::Index>())
            .prop_map(|(world, stream, last)| Step::Read(world, stream, last)),
    ]
}

/// A line that the client got.
struct Got {
    world: &'static str,
    seq: u64,
    streams: &'static [&'static str],
    outputs: &'static [&'static str],
    seen: bool,
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(256))]

    /// No order of lines, looks, visits and positions of the person gives a position at or past a line that an output shows
    /// and that nobody saw.
    #[test]
    fn no_position_passes_an_unseen_line(steps in prop::collection::vec(step(), 1..40)) {
        let mut layout = grouped(
            &["output", "editor below main", "output as log right of main", "output as comms right of log"],
            &[
                ("main", &["main", "notices"], &[], ""),
                ("log", &["combat"], &[], ""),
                ("comms", &["chat"], &[], ""),
            ],
        );
        layout.outputs.get_mut("main").expect("the table").omit = vec!["combat".to_owned()];
        let rig = Rig::with_plan(layout);
        rig.reset(0);
        let mut got: Vec<Got> = Vec::new();
        let (mut shown, mut focus, mut used, mut now) = ((ARIA, Vec::new()), true, 0, 0);
        for step in steps {
            match step {
                Step::Line(world, index) => {
                    let (streams, outputs) = LINES[index];
                    let seq = u64::try_from(got.len()).expect("a small number") + 1;
                    let world = WORLDS[world];
                    got.push(Got { world, seq, streams, outputs, seen: false });
                    line(&rig, seq, world, streams);
                }
                Step::Shows(world, outputs) => {
                    let world = WORLDS[world];
                    // A pane exists after its first line.
                    let found: Vec<(&str, PaneId)> = outputs
                        .into_iter()
                        .filter_map(|index| {
                            Some((OUTPUTS[index], find_pane(&rig, world, OUTPUTS[index])?))
                        })
                        .collect();
                    rig.core.shows(found.iter().map(|(_, pane)| *pane).collect());
                    shown = (world, found.into_iter().map(|(output, _)| output).collect());
                }
                Step::WindowFocus(has) => {
                    rig.core.window_focus(has);
                    focus = has;
                }
                Step::Used => {
                    rig.core.used();
                    used = now;
                }
                Step::Wait(minutes) => {
                    now += minutes * MINUTE;
                    rig.tick(now);
                }
                Step::Visit(world) => rig.focus(WORLDS[world]),
                Step::Read(world, stream, last) => {
                    let (world, stream) = (WORLDS[world], STREAMS[stream]);
                    let last = u64::try_from(last.index(got.len() + 1)).expect("a small number");
                    read(&rig, world, stream, last);
                    for each in &mut got {
                        each.seen |= each.world == world
                            && each.seq <= last
                            && each.streams.contains(&stream);
                    }
                }
            }
            if focus && now - used <= 10 * MINUTE {
                for each in &mut got {
                    each.seen |= each.world == shown.0
                        && each.outputs.iter().any(|output| shown.1.contains(output));
                }
            }
            for ((world, stream), read) in rig.port.presence().positions.iter() {
                let passed = got.iter().find(|each| {
                    !each.seen
                        && id(each.world) == *world
                        && each.seq <= *read
                        && each.streams.contains(&stream.as_str())
                });
                prop_assert!(
                    passed.is_none(),
                    "{world} {stream} {read} passes {:?}",
                    passed.map(|each| each.seq)
                );
            }
        }
    }
}
