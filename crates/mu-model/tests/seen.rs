//! What a client showed, and what a command then acts on.

mod support;

use mu_client::ClientEvent;
use mu_config::{Choice, Kind};
use mu_model::{
    AlertId, Changed, Command, ControlError, Conversation, Effect, Front, Input, Level, NextLayout,
    NoticeInfo, Seen, Sent, Setup, ShownTab, StatePart, TabFront, TabId, TabInfo, Target,
};
use mu_proto::{GetClientConfigResponse, NamedLayout};
use support::{
    ARIA, BRYN, Rig, block, chosen, id, listed, listed_as, named, notice, parts, plan, reply,
    world_layout,
};

const GIL: &str = "gamma/gil";

/// A core with `worlds`, where the first one is the current world.
fn with_worlds(worlds: &[&str]) -> Rig {
    Rig::of(Setup {
        configuration: Some(reply("1")),
        worlds: Some(worlds.iter().map(|name| named(name)).collect()),
        ..Setup::new(Kind::Tui)
    })
}

/// Gives the layout `name` with the sentences `lines` to `alpha/aria`, as a new configuration.
fn serve(rig: &Rig, name: &str, lines: &[&str]) {
    serve_all(rig, vec![world_layout(ARIA, name, lines)]);
}

/// Gives a new configuration with the layouts `world_layouts` to the core.
fn serve_all(rig: &Rig, world_layouts: Vec<NamedLayout>) {
    thread_local! {
        static COUNT: std::cell::Cell<u32> = const { std::cell::Cell::new(1) };
    }
    COUNT.set(COUNT.get() + 1);
    let config = GetClientConfigResponse {
        world_layouts,
        ..reply(&COUNT.get().to_string())
    };
    apply(rig, config);
}

/// Gives the configuration `config` to the core, as the fetch after a new store hash does.
fn apply(rig: &Rig, config: GetClientConfigResponse) {
    rig.feed(ClientEvent::StoreHash(config.store_hash.clone().into()));
    rig.port.feed(Input::Config(Ok(Box::new(config))));
}

const TALL: &[&str] = &["output", "editor above main"];

/// The id of the alert that shows now.
fn alert_id(rig: &Rig) -> AlertId {
    rig.snapshot().alert.expect("an alert").id
}

#[test]
fn two_alerts_with_one_text_have_two_ids() {
    let rig = Rig::new();
    rig.send("/nosuch");
    let first = rig.snapshot().alert.expect("an alert");
    rig.take();
    rig.send("/nosuch");
    let second = rig.snapshot().alert.expect("an alert");
    assert_eq!(first.notice, warning("unknown command /nosuch"));
    assert_eq!(first.notice, second.notice);
    assert_ne!(first.id, second.id);
    let changed = rig.changed();
    assert!(
        changed.contains(&parts(&[StatePart::Notices])),
        "{changed:?}"
    );
}

#[test]
fn alerts_of_two_worlds_have_two_ids() {
    let rig = Rig::new();
    rig.send("/nosuch");
    let aria = alert_id(&rig);
    rig.focus(BRYN);
    rig.send("/nosuch");
    assert_ne!(aria, alert_id(&rig));
    rig.focus(ARIA);
    assert_eq!(aria, alert_id(&rig));
}

#[test]
fn another_content_is_another_layout() {
    let rig = Rig::new();
    let before = rig.snapshot().layout_id;
    rig.send("/block-place output as side right of main");
    assert_ne!(before, rig.snapshot().layout_id);
}

#[test]
fn another_name_is_another_layout() {
    let rig = Rig::new();
    serve(&rig, "mine", TALL);
    let before = rig.snapshot();
    serve(&rig, "other", TALL);
    let after = rig.snapshot();
    assert_eq!(before.layout.layout, after.layout.layout);
    assert_eq!(
        (before.layout.name.as_str(), after.layout.name.as_str()),
        ("mine", "other")
    );
    assert_ne!(before.layout_id, after.layout_id);
}

#[test]
fn a_line_keeps_the_ids() {
    let rig = Rig::new();
    rig.send("/nosuch");
    let ids = || (alert_id(&rig), rig.snapshot().layout_id);
    let before = ids();
    rig.line(ARIA, "hi");
    assert_eq!(before, ids());
}

/// A connect fails for `reason`, which gives an error of the current world.
fn fail(rig: &Rig, reason: &str) {
    rig.port.feed(Input::Control {
        world: id(ARIA),
        result: Err(ControlError::Failed(reason.to_owned())),
    });
}

#[test]
fn a_dismiss_removes_the_shown_alert() {
    let rig = Rig::new();
    fail(&rig, "boom");
    assert!(rig.alert().is_some());
    rig.run(Command::AlertDismiss);
    assert_eq!(rig.alert(), None);
}

#[test]
fn a_dismiss_leaves_a_newer_alert() {
    let rig = Rig::new();
    rig.send("/nosuch");
    let seen = rig.seen();
    fail(&rig, "boom");
    let newer = rig.alert();
    rig.take();
    rig.core.run(seen, Command::AlertDismiss);
    assert_eq!((rig.changed(), rig.alert()), (vec![], newer));
}

#[test]
fn a_dismiss_leaves_a_newer_alert_with_the_same_text() {
    let rig = Rig::new();
    rig.send("/nosuch");
    let seen = rig.seen();
    rig.send("/nosuch");
    rig.core.run(seen, Command::AlertDismiss);
    assert_eq!(rig.alert(), Some(warning("unknown command /nosuch")));
}

#[test]
fn a_dismiss_reaches_an_alert_behind_a_newer_one() {
    let rig = with_worlds(&[ARIA]);
    fail(&rig, "boom");
    let seen = rig.seen();
    // While no world shows, a warning belongs to no world.
    rig.list(&[]);
    rig.tick(1000);
    rig.send("/nosuch");
    rig.list(&[ARIA]);
    let newer = Some(warning("unknown command /nosuch"));
    rig.core.run(seen, Command::AlertDismiss);
    rig.tick(10_999);
    assert_eq!(rig.alert(), newer);
    rig.tick(11_000);
    assert_eq!(rig.alert(), None);
}

#[test]
fn a_dismiss_reaches_an_alert_of_a_world_without_the_focus() {
    let rig = Rig::new();
    fail(&rig, "boom");
    let seen = rig.seen();
    rig.focus(BRYN);
    rig.core.run(seen, Command::AlertDismiss);
    rig.focus(ARIA);
    assert_eq!(rig.alert(), None);
}

#[test]
fn a_dismiss_with_no_shown_alert_changes_nothing() {
    let rig = Rig::new();
    let seen = rig.seen();
    fail(&rig, "boom");
    let alert = rig.alert();
    assert!(alert.is_some());
    rig.take();
    rig.core.run(seen, Command::AlertDismiss);
    assert_eq!((rig.changed(), rig.alert()), (vec![], alert));
}

/// The three commands of a world, with the argument `world`.
fn world_commands(world: Option<&str>) -> [Command; 3] {
    let world = world.map(str::to_owned);
    [
        Command::Connect(world.clone()),
        Command::Disconnect(world.clone()),
        Command::RefreshPlayerNames(world),
    ]
}

/// The calls to the server for a world, which wait in the core.
fn world_calls(rig: &Rig) -> Vec<Effect> {
    let mut effects = rig.take().0;
    effects.retain(|effect| {
        matches!(
            effect,
            Effect::Connect { .. } | Effect::Disconnect { .. } | Effect::RefreshPlayerNames { .. }
        )
    });
    effects
}

fn warning(text: &str) -> NoticeInfo {
    notice(Level::Warning, text)
}

#[test]
fn a_world_command_is_for_the_shown_world() {
    let rig = Rig::new();
    let seen = rig.seen();
    rig.focus(BRYN);
    for command in world_commands(None) {
        rig.core.run(seen.clone(), command);
    }
    let world = named(ARIA);
    assert_eq!(
        world_calls(&rig),
        [
            Effect::Connect {
                world: world.clone()
            },
            Effect::Disconnect {
                world: world.clone()
            },
            Effect::RefreshPlayerNames { world }
        ]
    );
}

#[test]
fn a_world_command_for_a_gone_world_is_refused() {
    for command in world_commands(None) {
        let rig = Rig::new();
        let seen = rig.seen();
        rig.list(&[BRYN]);
        rig.core.run(seen, command);
        assert_eq!(
            (world_calls(&rig), rig.alert()),
            (vec![], Some(warning("no world is named alpha/aria")))
        );
    }
}

#[test]
fn a_world_command_with_no_shown_world_is_refused() {
    for command in world_commands(None) {
        let rig = with_worlds(&[]);
        let seen = rig.seen();
        rig.list(&[ARIA]);
        assert_eq!(rig.seen().focus, Some(id(ARIA)));
        rig.core.run(seen, command);
        let alert = rig.alert().expect("a warning");
        assert_eq!(world_calls(&rig), []);
        assert!(
            alert.text.contains("there is no current world"),
            "{alert:?}"
        );
    }
}

#[test]
fn a_named_world_wins_over_the_shown_one() {
    let rig = Rig::new();
    let seen = rig.seen();
    rig.core.run(seen, Command::Connect(Some(BRYN.to_owned())));
    let world = named(BRYN);
    assert_eq!(world_calls(&rig), [Effect::Connect { world }]);
}

/// The name of the current world in the core.
fn focus(rig: &Rig) -> Option<String> {
    let snapshot = rig.snapshot();
    snapshot.focused().map(|world| world.name.clone())
}

#[test]
fn a_place_counts_in_the_shown_list() {
    let rig = Rig::new();
    let seen = rig.seen();
    rig.list(&[ARIA, "alpha/zed", BRYN]);
    rig.core.run(seen, Command::FocusIndex(2));
    assert_eq!(focus(&rig).as_deref(), Some(BRYN));
}

#[test]
fn a_typed_place_counts_in_the_shown_list() {
    let rig = Rig::new();
    let seen = rig.seen();
    rig.list(&[ARIA, "alpha/zed", BRYN]);
    assert_eq!(rig.send_seen(&seen, "/world-switch 2"), Sent::Taken);
    assert_eq!(focus(&rig).as_deref(), Some(BRYN));
}

#[test]
fn a_place_of_a_gone_world_is_refused() {
    let rig = Rig::new();
    let seen = rig.seen();
    rig.list(&[ARIA]);
    rig.core.run(seen, Command::FocusIndex(2));
    assert_eq!(
        (focus(&rig).as_deref(), rig.alert()),
        (Some(ARIA), Some(warning("no world is named beta/bryn")))
    );
}

#[test]
fn a_place_past_the_shown_list_changes_nothing() {
    let rig = Rig::new();
    let seen = rig.seen();
    rig.list(&[ARIA, BRYN, GIL]);
    rig.take();
    rig.core.run(seen, Command::FocusIndex(3));
    assert_eq!(
        (rig.changed(), focus(&rig).as_deref()),
        (vec![], Some(ARIA))
    );
}

#[test]
fn a_step_starts_at_the_shown_world() {
    let rig = with_worlds(&[ARIA, BRYN, GIL]);
    let seen = rig.seen();
    rig.focus(BRYN);
    rig.core.run(seen, Command::FocusNext);
    assert_eq!(focus(&rig).as_deref(), Some(BRYN));
}

#[test]
fn a_step_skips_a_gone_world() {
    let rig = with_worlds(&[ARIA, BRYN, GIL]);
    let seen = rig.seen();
    rig.list(&[ARIA, GIL]);
    rig.core.run(seen, Command::FocusNext);
    assert_eq!(focus(&rig).as_deref(), Some(GIL));
}

#[test]
fn a_step_starts_at_a_gone_world() {
    let rig = with_worlds(&[ARIA, BRYN, GIL]);
    let seen = rig.seen();
    rig.list(&[BRYN, GIL]);
    assert_eq!(focus(&rig).as_deref(), Some(BRYN));
    rig.core.run(seen, Command::FocusPrev);
    assert_eq!(focus(&rig).as_deref(), Some(GIL));
}

#[test]
fn a_step_back_goes_over_the_start() {
    let rig = with_worlds(&[ARIA, BRYN, GIL]);
    let seen = rig.seen();
    rig.list(&[ARIA, BRYN]);
    rig.core.run(seen, Command::FocusPrev);
    assert_eq!(focus(&rig).as_deref(), Some(BRYN));
}

#[test]
fn a_step_back_takes_the_nearest_world() {
    let rig = with_worlds(&[ARIA, BRYN, GIL]);
    rig.focus(GIL);
    rig.run(Command::FocusPrev);
    assert_eq!(focus(&rig).as_deref(), Some(BRYN));
}

#[test]
fn a_step_with_no_other_world_changes_nothing() {
    let rig = Rig::new();
    let seen = rig.seen();
    rig.list(&[ARIA]);
    rig.take();
    rig.core.run(seen, Command::FocusNext);
    assert_eq!(
        (rig.changed(), focus(&rig).as_deref()),
        (vec![], Some(ARIA))
    );
}

/// The warning of a layout command that stops.
const STOPPED: &str = "the layout on the screen changed first, so this command changed nothing";

const RIGHT: &[&str] = &[
    "output",
    "editor below main",
    "output as side right of main",
];
const LEFT: &[&str] = &["output", "editor below main", "output as side left of main"];

/// Each command that needs the shown layout and warns, with an argument that is good for the layouts
/// [`RIGHT`] and [`LEFT`].
fn layout_commands() -> Vec<Command> {
    let text = str::to_owned;
    vec![
        Command::Place(text("output as west above main")),
        Command::PaneHide(text("side")),
        Command::PaneSize(text("side 30%")),
        Command::Output(text("side worlds all")),
        Command::Quiet(Some(text("pages"))),
        Command::BlockRename(text("side comms")),
        Command::LayoutInsert(text("3 output as west above main")),
        Command::LayoutDelete(text("3")),
        Command::LayoutEdit(text("3 output as side above main")),
        Command::LayoutSave(text("evening")),
        Command::LayoutUseWorld(text("mine")),
        Command::LayoutForget,
        Command::LayoutNext,
    ]
}

/// Whether `command` of a client that showed `seen` stopped with the warning: no call goes to the
/// server, and the layout stays.
fn stops(rig: &Rig, seen: &Seen, command: Command) -> bool {
    let before = rig.snapshot().layout;
    rig.take();
    rig.core.run(seen.clone(), command);
    let effects = rig.take().0;
    let after = rig.snapshot().layout;
    (effects, after, rig.alert()) == (vec![], before, Some(warning(STOPPED)))
}

#[test]
fn each_layout_command_stops_after_a_change_of_the_layout() {
    let bad = Command::LayoutDelete("0".to_owned());
    for command in layout_commands().into_iter().chain([bad]) {
        let rig = Rig::new();
        serve(&rig, "mine", RIGHT);
        let seen = rig.seen();
        serve(&rig, "mine", LEFT);
        assert!(stops(&rig, &seen, command.clone()), "{command:?}");
    }
}

#[test]
fn each_layout_command_stops_after_a_move_of_the_focus() {
    for command in layout_commands() {
        let rig = Rig::new();
        let both = [ARIA, BRYN].map(|world| world_layout(world, "mine", RIGHT));
        serve_all(&rig, both.to_vec());
        let seen = rig.seen();
        rig.focus(BRYN);
        assert_eq!(seen.layout, rig.seen().layout);
        assert!(stops(&rig, &seen, command.clone()), "{command:?}");
    }
}

#[test]
fn each_layout_command_runs_on_the_shown_layout() {
    for command in layout_commands() {
        let rig = Rig::new();
        serve(&rig, "mine", LEFT);
        rig.take();
        rig.run(command.clone());
        assert_eq!((rig.take().0.len(), rig.alert()), (1, None), "{command:?}");
    }
}

#[test]
fn a_typed_layout_command_stays_in_the_editor() {
    let rig = Rig::new();
    serve(&rig, "mine", RIGHT);
    let seen = rig.seen();
    serve(&rig, "mine", LEFT);
    let layout = rig.layout();
    assert_eq!(rig.send_seen(&seen, "/plan-delete 3"), Sent::Refused);
    assert_eq!(
        (rig.layout(), rig.alert()),
        (layout, Some(warning(STOPPED)))
    );
    assert_eq!(rig.core.history(id(ARIA), None), [""; 0]);
}

#[test]
fn a_typed_layout_command_with_no_shown_world_stays_in_the_editor() {
    let rig = with_worlds(&[]);
    let seen = rig.seen();
    rig.list(&[ARIA]);
    assert_eq!(rig.send_seen(&seen, "/plan-delete 2"), Sent::Refused);
    assert_eq!(rig.alert(), Some(warning(STOPPED)));
}

#[test]
fn a_layout_of_the_device_needs_no_shown_layout() {
    let rig = Rig::new();
    let seen = rig.seen();
    serve(&rig, "mine", RIGHT);
    rig.take();
    rig.core.run(seen, Command::LayoutUse("mine".to_owned()));
    assert_eq!(rig.take().0, [use_of("mine", Choice::Default)]);
    // The use gives a warning of its own here, which takes the place of an older one.
    let warnings = rig.notices(ARIA, Level::Warning);
    assert!(
        !warnings.iter().any(|text| text.contains(STOPPED)),
        "{warnings:?}"
    );
}

#[test]
fn a_line_and_an_unseen_mark_stop_no_layout_command() {
    let rig = Rig::new();
    let seen = rig.seen();
    rig.line(ARIA, "hi");
    rig.line(BRYN, "hi");
    assert!(rig.snapshot().world(BRYN).expect("a world").unseen);
    rig.take();
    rig.core.run(
        seen,
        Command::Place("output as side right of main".to_owned()),
    );
    let effects = rig.take().0;
    assert!(
        matches!(&effects[..], [Effect::SaveLayout { .. }]),
        "{effects:?}"
    );
    assert!(holds_side(&rig));
}

/// Whether the layout on the screen holds the output `side`.
fn holds_side(rig: &Rig) -> bool {
    rig.layout()
        .lines()
        .iter()
        .any(|line| line.contains("side"))
}

#[test]
fn a_layout_that_came_back_stops_no_command() {
    let rig = Rig::new();
    serve(&rig, "mine", RIGHT);
    let seen = rig.seen();
    serve(&rig, "mine", LEFT);
    serve(&rig, "mine", RIGHT);
    rig.core.run(seen, Command::PaneHide("side".to_owned()));
    assert!(!holds_side(&rig));
}

/// The layout `mine` of `alpha/aria` with the sentences `lines`, where the stream `stream` is quiet and
/// is the one that the output `side` shows.
fn with_stream(lines: &[&str], stream: &str) -> NamedLayout {
    let mut plan = plan(lines, &[("side", &[stream], &[])]);
    plan.quiet = vec![stream.to_owned()];
    NamedLayout {
        plan: plan.into(),
        ..world_layout(ARIA, "mine", lines)
    }
}

#[test]
fn a_command_that_prints_needs_no_shown_layout() {
    let plan = [
        "1. output",
        "2. editor below main",
        "3. output as side left of main",
        "quiet = [\"pages\"]",
        "[outputs.side]",
        "show = [\"pages\"]",
    ];
    let commands = [
        (Command::LayoutPlan, &plan[..]),
        (Command::Quiet(None), &plan[3..4]),
        (Command::Output("side".to_owned()), &plan[4..]),
    ];
    for (command, answer) in commands {
        let rig = Rig::new();
        serve_all(&rig, vec![with_stream(RIGHT, "other")]);
        let seen = rig.seen();
        serve_all(&rig, vec![with_stream(LEFT, "pages")]);
        let before = rig.notices(ARIA, Level::Info).len();
        rig.core.run(seen, command.clone());
        assert_eq!(rig.notices(ARIA, Level::Info)[before..], *answer);
        assert_eq!(rig.alert(), None, "{command:?}");
    }
}

const STACK_BELOW: &[&str] = &["output", "editor below main", "output as pages with main"];
const STACK_ABOVE: &[&str] = &["output", "editor above main", "output as pages with main"];

#[test]
fn a_stack_stays_after_a_change_of_the_layout() {
    let front = Front {
        stack: block("main"),
        shown: block("pages"),
    };
    for command in [Command::PaneNext, Command::PaneFront(front)] {
        let rig = Rig::new();
        serve(&rig, "mine", STACK_BELOW);
        let seen = rig.seen();
        serve(&rig, "mine", STACK_ABOVE);
        let before = rig.snapshot().layout;
        rig.take();
        rig.core.run(seen, command.clone());
        assert_eq!(rig.changed(), [], "{command:?}");
        assert_eq!(rig.snapshot().layout, before, "{command:?}");
    }
}

#[test]
fn a_typed_step_of_a_stack_stays_in_the_editor() {
    let rig = Rig::new();
    serve(&rig, "mine", STACK_BELOW);
    let seen = rig.seen();
    serve(&rig, "mine", STACK_ABOVE);
    rig.take();
    assert_eq!(rig.send_seen(&seen, "/pane-next"), Sent::Refused);
    assert_eq!((rig.changed(), rig.alert()), (vec![], None));
    assert_eq!(rig.core.history(id(ARIA), None), [""; 0]);
}

#[test]
fn a_stack_steps_with_the_shown_layout() {
    let rig = Rig::new();
    serve(&rig, "mine", STACK_BELOW);
    rig.run(Command::PaneNext);
    let front = Front {
        stack: block("main"),
        shown: block("pages"),
    };
    assert_eq!(rig.snapshot().layout.fronts, [front]);
}

/// The call that sets `name` for `choice`.
fn use_of(name: &str, choice: Choice) -> Effect {
    Effect::UseLayout {
        name: Some(name.to_owned()),
        choice: chosen(choice),
    }
}

/// Runs `layout-next`, and gives the start of the step that goes to the server.
fn ask_next(rig: &Rig) -> NextLayout {
    rig.take();
    rig.run(Command::LayoutNext);
    match &rig.take().0[..] {
        [Effect::ListLayouts { next: Some(next) }] => next.clone(),
        other => panic!("{other:?}"),
    }
}

/// The server answers with `names`. The result is each call that the core then makes.
fn answer_next(rig: &Rig, next: NextLayout, names: &[&str]) -> Vec<Effect> {
    rig.take();
    rig.port.feed(Input::Layouts {
        next: Some(next),
        names: Ok(names.iter().map(ToString::to_string).collect()),
    });
    rig.take().0
}

#[test]
fn the_next_layout_keeps_the_world_of_the_key_press() {
    let rig = Rig::new();
    serve(&rig, "default", TALL);
    let next = ask_next(&rig);
    rig.focus(BRYN);
    let entry = Choice::Entry(ARIA.parse().expect("a key"));
    assert_eq!(
        answer_next(&rig, next, &["default", "mine"]),
        [use_of("mine", entry)]
    );
}

#[test]
fn the_next_layout_keeps_the_layout_of_the_key_press() {
    let rig = Rig::new();
    let next = ask_next(&rig);
    apply(
        &rig,
        GetClientConfigResponse {
            layout_name: "mine".to_owned(),
            layout: plan(TALL, &[]).into(),
            ..reply("2")
        },
    );
    assert_eq!(rig.snapshot().layout.name, "mine");
    assert_eq!(
        answer_next(&rig, next, &["default", "mine", "wide"]),
        [use_of("mine", Choice::Default)]
    );
}

#[test]
fn the_next_layout_of_the_device() {
    let rig = Rig::new();
    let next = ask_next(&rig);
    assert_eq!(
        answer_next(&rig, next, &["default", "mine"]),
        [use_of("mine", Choice::Default)]
    );
}

/// The plan with the output `comms` right of `main`.
const COMMS: &[&str] = &[
    "output",
    "editor below main",
    "output as comms right of main",
];

/// A core whose layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`.
fn with_comms() -> Rig {
    Rig::with_groups(COMMS, &[("comms", &["chan-*"], &[], "stream")])
}

/// The tabs of the pane of the output `name` on the screen.
fn tabs(rig: &Rig, name: &str) -> Vec<TabInfo> {
    let snapshot = rig.snapshot();
    let pane = snapshot.pane_of(&block(name)).expect("a pane");
    let info = snapshot.panes.into_iter().find(|info| info.id == pane);
    info.map_or_else(Vec::new, |info| info.tabs)
}

/// The name of each tab of the pane of `block`, the one in front in square brackets.
fn tab_names(rig: &Rig, block: &str) -> Vec<String> {
    let name = |tab: TabInfo| {
        if tab.front {
            format!("[{}]", tab.name)
        } else {
            tab.name
        }
    };
    tabs(rig, block).into_iter().map(name).collect()
}

/// The tab `name` of the pane of `block`.
fn tab(rig: &Rig, block: &str, name: &str) -> TabInfo {
    let found = tabs(rig, block).into_iter().find(|tab| tab.name == name);
    found.expect("the tab")
}

/// The text of each line of the tab `name` of the pane of `block`.
fn tab_texts(rig: &Rig, block: &str, name: &str) -> Vec<String> {
    let lines = rig.lines(tab(rig, block, name).pane);
    lines.into_iter().map(|(_, text)| text).collect()
}

/// Sends the line `[C<n>] hi` of the stream `chan-c<n>` for each `n` of `range`.
fn channels(rig: &Rig, range: std::ops::RangeInclusive<u32>) {
    for n in range {
        rig.line_in(ARIA, &format!("[C{n}] hi"), &[&format!("chan-c{n}")]);
    }
}

#[test]
fn the_tabs_of_a_pane() {
    let rig = with_comms();
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    rig.line_in(ARIA, "[Weather] Rain", &["chan-weather"]);
    rig.line_in(ARIA, "[Public] Ann: yo", &["chan-public"]);
    assert_eq!(
        tab_names(&rig, "comms"),
        ["[all]", "chan-public", "chan-weather"]
    );
    assert_eq!(
        tab_texts(&rig, "comms", "chan-public"),
        ["[Public] Bob: hi", "[Public] Ann: yo"]
    );
    assert_eq!(
        tab_texts(&rig, "comms", "all"),
        ["[Public] Bob: hi", "[Weather] Rain", "[Public] Ann: yo"]
    );
}

#[test]
fn an_output_with_no_group_has_no_tabs() {
    let rig = with_comms();
    rig.line_in(ARIA, "hi", &["main"]);
    assert_eq!(tabs(&rig, "main"), []);
}

#[test]
fn a_new_tab_gives_a_change() {
    let rig = with_comms();
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    let comms = rig.pane("comms");
    rig.take();
    rig.line_in(ARIA, "[Weather] Rain", &["chan-weather"]);
    assert!(rig.changed().contains(&parts(&[StatePart::Pane(comms)])));
    assert_eq!(
        tab_names(&rig, "comms"),
        ["[all]", "chan-public", "chan-weather"]
    );
}

#[test]
fn a_line_in_an_existing_tab_gives_no_change_of_the_tabs() {
    let rig = with_comms();
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    let comms = rig.pane("comms");
    rig.take();
    rig.line_in(ARIA, "[Public] Ann: yo", &["chan-public"]);
    assert!(!rig.changed().contains(&parts(&[StatePart::Pane(comms)])));
}

#[test]
fn the_shown_tabs_in_a_snapshot() {
    let rig = with_comms();
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    rig.run(Command::TabNext(None));
    let shown = ShownTab {
        block: block("comms"),
        tab: tab(&rig, "comms", "chan-public").id,
    };
    assert_eq!(rig.seen().tabs, [shown]);
}

#[test]
fn a_shared_pane_of_another_layout_is_not_on_the_screen() {
    let rig = with_comms();
    let shared = NamedLayout {
        key: BRYN.to_owned(),
        name: "shared".to_owned(),
        plan: support::grouped(COMMS, &[("comms", &["chan-*"], &["*"], "stream")]).into(),
        ..Default::default()
    };
    serve_all(&rig, vec![shared]);
    rig.line_in(BRYN, "[Weather] Rain", &["chan-weather"]);
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    rig.run(Command::TabNext(None));
    assert_eq!(tab_names(&rig, "comms"), ["all", "[chan-public]"]);
}

#[test]
fn a_shared_pane_with_no_group_on_the_screen_has_no_tabs() {
    let rig = Rig::with_groups(COMMS, &[("comms", &["chan-*"], &["*"], "")]);
    let grouped = NamedLayout {
        key: BRYN.to_owned(),
        name: "grouped".to_owned(),
        plan: support::grouped(COMMS, &[("comms", &["chan-*"], &["*"], "stream")]).into(),
        ..Default::default()
    };
    serve_all(&rig, vec![grouped]);
    rig.line_in(BRYN, "[Weather] Rain", &["chan-weather"]);
    assert_eq!(tabs(&rig, "comms"), []);
}

#[test]
fn the_33rd_channel_shows_only_in_all() {
    let rig = with_comms();
    channels(&rig, 1..=33);
    let names = tab_names(&rig, "comms");
    assert_eq!(names.len(), 33);
    assert!(!names.contains(&"chan-c33".to_owned()));
    assert_eq!(
        tab_texts(&rig, "comms", "all").last().map(String::as_str),
        Some("[C33] hi")
    );
}

#[test]
fn a_full_pane_keeps_a_line_in_its_existing_tab() {
    let rig = with_comms();
    channels(&rig, 1..=32);
    rig.line_in(ARIA, "both", &["chan-c40", "chan-c1"]);
    assert_eq!(tab_texts(&rig, "comms", "chan-c1"), ["[C1] hi", "both"]);
    assert!(!tab_names(&rig, "comms").contains(&"chan-c40".to_owned()));
}

/// The layout `mine` of `comms` whose output `comms` has the table that `change` gives, as a new
/// configuration.
fn another_comms_layout(rig: &Rig, change: impl FnOnce(&mut mu_proto::OutputTable)) {
    let mut plan = support::grouped(COMMS, &[("comms", &["chan-*"], &[], "stream")]);
    change(plan.outputs.get_mut("comms").expect("the table of comms"));
    apply(
        rig,
        GetClientConfigResponse {
            layout_name: "mine".to_owned(),
            layout: plan.into(),
            ..reply("2")
        },
    );
}

#[test]
fn a_new_layout_drops_the_tabs() {
    let rig = with_comms();
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    rig.run(Command::TabNext(None));
    another_comms_layout(&rig, |comms| comms.show = vec!["chan-p*".to_owned()]);
    assert_eq!(tab_names(&rig, "comms"), ["[all]"]);
    assert_eq!(tab_texts(&rig, "comms", "all"), ["[Public] Bob: hi"]);
}

#[test]
fn a_new_layout_gives_new_tab_ids() {
    let rig = with_comms();
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    let before: Vec<TabId> = tabs(&rig, "comms").iter().map(|tab| tab.id).collect();
    assert_eq!(before.len(), 2);
    // Other `worlds` give the pane another owner, so only the way back shows that its tabs went.
    another_comms_layout(&rig, |comms| comms.worlds = vec!["*".to_owned()]);
    rig.snapshot();
    let first = support::grouped(COMMS, &[("comms", &["chan-*"], &[], "stream")]);
    let back = GetClientConfigResponse {
        layout_name: "mine".to_owned(),
        layout: first.into(),
        ..reply("3")
    };
    apply(&rig, back);
    assert_eq!(tab_names(&rig, "comms"), ["[all]"]);
    rig.line_in(ARIA, "[Public] Bob: yo", &["chan-public"]);
    let after = tabs(&rig, "comms");
    assert_eq!(after.len(), 2);
    assert!(after.iter().all(|tab| !before.contains(&tab.id)));
}

#[test]
fn a_line_after_a_layout_change_keeps_its_tab() {
    let rig = with_comms();
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    rig.snapshot();
    another_comms_layout(&rig, |comms| comms.omit = vec!["chan-public".to_owned()]);
    rig.line_in(ARIA, "[Weather] Rain", &["chan-weather"]);
    assert_eq!(tab_names(&rig, "comms"), ["[all]", "chan-weather"]);
    assert_eq!(tab_texts(&rig, "comms", "chan-weather"), ["[Weather] Rain"]);
}

#[test]
fn a_resize_keeps_the_tabs() {
    let rig = with_comms();
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    rig.run(Command::TabNext(None));
    rig.run(Command::PaneSize("comms 40%".to_owned()));
    assert_eq!(tab_names(&rig, "comms"), ["all", "[chan-public]"]);
    assert_eq!(
        tab_texts(&rig, "comms", "chan-public"),
        ["[Public] Bob: hi"]
    );
}

#[test]
fn a_binding_keeps_the_tabs() {
    let lines = [
        "output",
        "output as pages right of main",
        "editor as reply below pages",
    ];
    let rig = Rig::with_groups(&lines, &[("pages", &["pages"], &[], "player")]);
    rig.page(ARIA, "Bob pages: hi", &["pages"], &["Bob"]);
    rig.run(Command::TabNext(None));
    let before = tab_names(&rig, "pages");
    rig.run(Command::EditorSet("reply to pages".to_owned()));
    assert_eq!(rig.layout().editors().len(), 1);
    assert_eq!(tab_names(&rig, "pages"), before);
    assert_eq!(before.len(), 2);
}

#[test]
fn a_notice_keys_no_tab() {
    let rig = Rig::with_groups(COMMS, &[("comms", &["*"], &["*"], "stream")]);
    rig.core.say(Level::Warning, "a bell".to_owned(), false);
    assert_eq!(tab_names(&rig, "comms"), ["[all]"]);
    assert!(tab_texts(&rig, "comms", "all").contains(&"a bell".to_owned()));
}

#[test]
fn a_line_of_two_shown_streams() {
    let rig = Rig::with_groups(
        COMMS,
        &[
            ("main", &["main", "chan-*"], &[], "stream"),
            ("comms", &["notices"], &[], ""),
        ],
    );
    rig.line_in(ARIA, "[Public] Bob: hi", &["main", "chan-public"]);
    for name in ["all", "main", "chan-public"] {
        assert_eq!(
            tab_texts(&rig, "main", name),
            ["[Public] Bob: hi"],
            "{name}"
        );
    }
}

#[test]
fn a_tab_of_an_output_with_worlds_names_its_world() {
    let rig = Rig::with_groups(COMMS, &[("comms", &["pages"], &["*"], "player")]);
    rig.page(ARIA, "Bob pages: hi", &["pages"], &["Bob"]);
    rig.page(BRYN, "Bob pages: yo", &["pages"], &["Bob"]);
    assert_eq!(tab_names(&rig, "comms"), ["[all]", "aria:Bob", "bryn:Bob"]);
    assert_eq!(tab(&rig, "comms", "bryn:Bob").world, Some(id(BRYN)));
}

#[test]
fn a_tab_of_persons_takes_the_first_spelling() {
    let rig = Rig::with_groups(COMMS, &[("comms", &["pages"], &[], "player")]);
    rig.page(
        ARIA,
        "To (Aria, Carol), Bob pages: hi",
        &["pages"],
        &["Carol", "Bob"],
    );
    rig.page(
        ARIA,
        "You paged (bob, carol) with 'yes'",
        &["pages"],
        &["bob", "carol"],
    );
    rig.page(ARIA, "A bell rings.", &["pages"], &[]);
    assert_eq!(tab_names(&rig, "comms"), ["[all]", "Carol+Bob"]);
    assert_eq!(tab_texts(&rig, "comms", "Carol+Bob").len(), 2);
}

/// The page form of the worlds of the tests of a reply.
const FORM: &str = "page {names}={text}";

/// A core whose layout has the output `pages` with `show = ["pages"]` and `group = "player"`, and
/// whose worlds have the page form `form`. The game of `alpha/aria` sent a page of Bob and one of
/// Carol.
fn with_pages(form: &str) -> Rig {
    let rig = Rig::with_groups(
        &[
            "output",
            "editor below main",
            "output as pages right of main",
        ],
        &[("pages", &["pages"], &[], "player")],
    );
    let worlds = [ARIA, BRYN].map(|name| mu_proto::World {
        reply_form: form.to_owned(),
        ..listed(name)
    });
    rig.port.feed(Input::Listed(Ok(worlds.to_vec())));
    rig.page(ARIA, "Bob pages: hi", &["pages"], &["Bob"]);
    rig.page(ARIA, "Carol pages: yo", &["pages"], &["Carol"]);
    rig
}

/// Shows the tab `name` of the pane of `block_name`.
fn show_tab(rig: &Rig, block_name: &str, name: &str) {
    let front = TabFront {
        block: block(block_name),
        tab: tab(rig, block_name, name).id,
    };
    rig.run(Command::TabFront(front));
}

/// The texts that go to the server, each with its world.
fn sends(rig: &Rig) -> Vec<(String, String)> {
    support::sends_of(&rig.take().0)
}

#[test]
fn the_layout_changed_before_a_tab_step() {
    let rig = with_comms();
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    rig.line_in(ARIA, "[Weather] Rain", &["chan-weather"]);
    let seen = rig.seen();
    let front = TabFront {
        block: block("comms"),
        tab: tab(&rig, "comms", "chan-weather").id,
    };
    // No snapshot follows the new layout, so no client saw it yet. A size keeps the tabs.
    rig.run(Command::PaneSize("comms 40%".to_owned()));
    rig.take();
    for command in [
        Command::TabNext(None),
        Command::TabPrev(None),
        Command::TabFront(front),
    ] {
        rig.core.run(seen.clone(), command.clone());
        assert_eq!(rig.changed(), [], "{command:?}");
    }
}

#[test]
fn two_tab_steps_from_one_snapshot() {
    let rig = with_comms();
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    rig.line_in(ARIA, "[Weather] Rain", &["chan-weather"]);
    let seen = rig.seen();
    rig.core.run(seen.clone(), Command::TabNext(None));
    rig.core.run(seen, Command::TabNext(None));
    assert_eq!(
        tab_names(&rig, "comms"),
        ["all", "[chan-public]", "chan-weather"]
    );
}

#[test]
fn a_tab_step_goes_back_to_all() {
    let rig = with_comms();
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    rig.run(Command::TabNext(None));
    rig.run(Command::TabNext(None));
    assert_eq!(tab_names(&rig, "comms"), ["[all]", "chan-public"]);
}

#[test]
fn a_tab_step_with_no_tabs() {
    let rig = Rig::new();
    rig.run(Command::TabNext(None));
    let alert = rig.alert().expect("a warning");
    assert!(alert.text.contains("no tabs"), "{}", alert.text);
}

/// A core of the world `alpha/aria`, whose layout has the outputs `chat` and then `dm`, each with a
/// `group`, and no line yet.
fn with_chat_and_dm() -> Rig {
    Rig::with_groups(
        &[
            "output",
            "editor below main",
            "output as chat right of main",
            "output as dm below chat",
        ],
        &[
            ("chat", &["chan-*"], &[], "stream"),
            ("dm", &["pages"], &[], "player"),
        ],
    )
}

/// The game sent the first line of the tab `chan-public` of `chat`.
fn chat_line(rig: &Rig) {
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
}

/// The game sent the first line of the tab `Bob` of `dm`.
fn dm_line(rig: &Rig) {
    rig.page(ARIA, "Bob pages: hi", &["pages"], &["Bob"]);
}

/// What a client shows that has the newest snapshot, and whose scroll keys move the pane of `name`.
fn scrolls(rig: &Rig, name: &str) -> Seen {
    Seen {
        scroll: Some(block(name)),
        ..rig.seen()
    }
}

/// The two commands of a tab step, for the block `name`.
fn steps(name: Option<&str>) -> [Command; 2] {
    let name = name.map(ToOwned::to_owned);
    [Command::TabNext(name.clone()), Command::TabPrev(name)]
}

#[test]
fn the_shown_pane_has_tabs() {
    let rig = with_chat_and_dm();
    chat_line(&rig);
    dm_line(&rig);
    rig.core.run(scrolls(&rig, "dm"), Command::TabNext(None));
    assert_eq!(tab_names(&rig, "dm"), ["all", "[Bob]"]);
    assert_eq!(tab_names(&rig, "chat"), ["[all]", "chan-public"]);
}

#[test]
fn the_shown_pane_has_no_tabs() {
    let rig = with_chat_and_dm();
    chat_line(&rig);
    dm_line(&rig);
    rig.core.run(scrolls(&rig, "main"), Command::TabNext(None));
    assert_eq!(tab_names(&rig, "chat"), ["all", "[chan-public]"]);
    assert_eq!(tab_names(&rig, "dm"), ["[all]", "Bob"]);
}

#[test]
fn the_client_gives_no_block() {
    let rig = with_chat_and_dm();
    chat_line(&rig);
    dm_line(&rig);
    let seen = rig.seen();
    assert_eq!(seen.scroll, None);
    rig.core.run(seen, Command::TabPrev(None));
    assert_eq!(tab_names(&rig, "chat"), ["all", "[chan-public]"]);
    assert_eq!(tab_names(&rig, "dm"), ["[all]", "Bob"]);
}

#[test]
fn two_steps_of_a_named_pane_from_one_snapshot() {
    let rig = with_chat_and_dm();
    channels(&rig, 1..=2);
    dm_line(&rig);
    rig.page(ARIA, "Carol pages: yo", &["pages"], &["Carol"]);
    let seen = rig.seen();
    let step = Command::TabNext(Some("dm".to_owned()));
    rig.core.run(seen.clone(), step.clone());
    rig.core.run(seen, step);
    assert_eq!(tab_names(&rig, "dm"), ["all", "[Bob]", "Carol"]);
}

#[test]
fn a_name_with_no_tabs_in_front() {
    let rig = Rig::with_groups(
        &[
            "output",
            "editor below main",
            "output as chat right of main",
            "output as dm with chat",
        ],
        &[
            ("chat", &["chan-*"], &[], "stream"),
            ("dm", &["pages"], &[], "player"),
        ],
    );
    chat_line(&rig);
    for (name, reason) in [
        ("notes", "no block on the screen is named notes"),
        ("2", "no block on the screen is named 2"),
        ("dm", "dm is behind another block"),
        ("main", "main has no tabs"),
        ("editor", "editor has no tabs"),
    ] {
        for (command, entry) in steps(Some(name))
            .into_iter()
            .zip(["pane-tab-next", "pane-tab-prev"])
        {
            rig.run(command);
            assert_eq!(
                rig.alert().expect("a warning").text,
                format!("{reason}, so /{entry} changed nothing")
            );
            assert_eq!(tab_names(&rig, "chat"), ["[all]", "chan-public"], "{name}");
        }
    }
}

#[test]
fn a_step_and_a_step_back() {
    let [next, prev] = steps(None);
    for beside in [0, 1, 32] {
        let rig = with_comms();
        channels(&rig, 1..=beside);
        // The first step gives a pane with no line its tab `all`.
        rig.run(next.clone());
        let count = tabs(&rig, "comms").len();
        assert_eq!(count, usize::try_from(beside).expect("a count") + 1);
        for start in 0..count {
            let before = rig.seen().tabs;
            for [first, second] in [[&next, &prev], [&prev, &next]] {
                rig.run(first.clone());
                let moved = rig.seen().tabs != before;
                assert_eq!(moved, count > 1, "{count} tabs, start {start}");
                rig.run(second.clone());
                assert_eq!(rig.seen().tabs, before, "{count} tabs, start {start}");
            }
            rig.run(next.clone());
        }
    }
}

#[test]
fn the_check_reads_the_stepped_pane() {
    let named = |rig: &Rig| (rig.seen(), Some("dm"));
    let scrolled = |rig: &Rig| (scrolls(rig, "dm"), None);
    for shown in [named, scrolled] as [fn(&Rig) -> (Seen, Option<&'static str>); 2] {
        for place in 0..2 {
            // The first line of `dm` came after the snapshot, so the client showed no tab there.
            let rig = with_chat_and_dm();
            chat_line(&rig);
            let (seen, name) = shown(&rig);
            dm_line(&rig);
            rig.core.run(seen, steps(name)[place].clone());
            assert_eq!(tab_names(&rig, "dm"), ["[all]", "Bob"]);
            assert_eq!(tab_names(&rig, "chat"), ["[all]", "chan-public"]);
            assert_eq!(rig.alert(), None);

            // The first line of `chat` came after the snapshot, and `dm` is as the client showed it.
            let rig = with_chat_and_dm();
            dm_line(&rig);
            let (seen, name) = shown(&rig);
            chat_line(&rig);
            rig.core.run(seen, steps(name)[place].clone());
            assert_eq!(tab_names(&rig, "dm"), ["all", "[Bob]"]);
        }
    }
}

#[test]
fn a_click_shows_a_tab() {
    let rig = with_comms();
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    rig.line_in(ARIA, "[Weather] Rain", &["chan-weather"]);
    show_tab(&rig, "comms", "chan-weather");
    assert_eq!(
        tab_names(&rig, "comms"),
        ["all", "chan-public", "[chan-weather]"]
    );
}

#[test]
fn another_tab_in_front_before_a_reply() {
    let rig = with_pages(FORM);
    show_tab(&rig, "pages", "Bob");
    let seen = rig.seen();
    show_tab(&rig, "pages", "Carol");
    rig.take();
    assert_eq!(rig.send_seen(&seen, "/pane-tab-send hi"), Sent::Refused);
    assert_eq!(sends(&rig), []);
    let alert = rig.alert().expect("a warning");
    assert_eq!(
        alert.text,
        "the tab on the screen changed first, so this command sent nothing"
    );
}

/// A core whose layout shares the output `comms` with `group = "player"` between the worlds. The
/// worlds have the page form [`FORM`], and the game of `beta/bryn` sent a page of Bob.
fn with_shared_pages() -> Rig {
    let rig = Rig::with_groups(COMMS, &[("comms", &["pages"], &["*"], "player")]);
    let worlds = [ARIA, BRYN].map(|name| mu_proto::World {
        reply_form: FORM.to_owned(),
        ..listed(name)
    });
    rig.port.feed(Input::Listed(Ok(worlds.to_vec())));
    rig.page(BRYN, "Bob pages: hi", &["pages"], &["Bob"]);
    rig
}

#[test]
fn a_tab_of_a_shared_pane_after_a_rename_of_its_world() {
    let rig = with_shared_pages();
    let renamed = listed_as("beta/bo", id(BRYN));
    let comms = rig.pane("comms");
    rig.take();
    rig.port
        .feed(Input::Listed(Ok(vec![listed(ARIA), renamed])));
    assert!(rig.changed().iter().any(
        |changed| matches!(changed, Changed::Parts(parts) if parts.contains(&StatePart::Pane(comms)))
    ));
    assert_eq!(tab_names(&rig, "comms"), ["[all]", "bo:Bob"]);
}

#[test]
fn a_click_on_a_tab_after_a_change_of_the_current_world() {
    let rig = with_shared_pages();
    let seen = rig.seen();
    let front = TabFront {
        block: block("comms"),
        tab: tab(&rig, "comms", "bryn:Bob").id,
    };
    rig.focus(BRYN);
    rig.core.run(seen, Command::TabFront(front));
    assert_eq!(tab_names(&rig, "comms"), ["all", "[bryn:Bob]"]);
}

#[test]
fn the_pane_of_another_world() {
    let rig = with_comms();
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    rig.line_in(BRYN, "[Weather] Rain", &["chan-weather"]);
    let seen = rig.seen();
    let front = TabFront {
        block: block("comms"),
        tab: tab(&rig, "comms", "chan-public").id,
    };
    rig.focus(BRYN);
    rig.take();
    for command in [
        Command::TabNext(None),
        Command::TabPrev(None),
        Command::TabFront(front),
    ] {
        rig.core.run(seen.clone(), command.clone());
        assert_eq!(rig.changed(), [], "{command:?}");
    }
    assert_eq!(tab_names(&rig, "comms"), ["[all]", "chan-weather"]);
    rig.focus(ARIA);
    assert_eq!(tab_names(&rig, "comms"), ["[all]", "chan-public"]);
}

#[test]
fn a_reply_after_a_change_of_the_current_world() {
    let rig = with_shared_pages();
    show_tab(&rig, "comms", "bryn:Bob");
    let seen = rig.seen();
    rig.focus(BRYN);
    rig.take();
    assert_eq!(rig.send_seen(&seen, "/pane-tab-send hi"), Sent::Taken);
    assert_eq!(sends(&rig), [(BRYN.to_owned(), "page Bob=hi".to_owned())]);
}

#[test]
fn a_reply_for_the_pane_of_another_world() {
    let rig = with_pages(FORM);
    rig.page(BRYN, "Bob pages: yo", &["pages"], &["Bob"]);
    rig.focus(BRYN);
    show_tab(&rig, "pages", "Bob");
    rig.focus(ARIA);
    show_tab(&rig, "pages", "Bob");
    let seen = rig.seen();
    rig.focus(BRYN);
    rig.take();
    assert_eq!(rig.send_seen(&seen, "/pane-tab-send hi"), Sent::Refused);
    assert_eq!(sends(&rig), []);
    let alert = rig.alert().expect("a warning");
    assert_eq!(
        alert.text,
        "the tab on the screen changed first, so this command sent nothing"
    );
}

#[test]
fn the_world_of_the_tab_left_the_list() {
    let rig = with_shared_pages();
    rig.focus(BRYN);
    show_tab(&rig, "comms", "bryn:Bob");
    let before = rig.seen();
    rig.list(&[ARIA]);
    let after = rig.seen();
    assert_eq!(after.focus, Some(id(ARIA)));
    rig.take();
    for seen in [before, after] {
        assert_eq!(rig.send_seen(&seen, "/pane-tab-send hi"), Sent::Refused);
        assert_eq!(sends(&rig), []);
        let alert = rig.alert().expect("a warning");
        assert_eq!(
            alert.text,
            "no world is named beta/bryn, so /pane-tab-send sent nothing"
        );
    }
}

#[test]
fn a_reply_acts_only_on_the_shown_tab() {
    let rig = with_pages(FORM);
    show_tab(&rig, "pages", "Bob");
    rig.take();
    assert_eq!(rig.send("/pane-tab-send see you"), Sent::Taken);
    assert_eq!(
        sends(&rig),
        [(ARIA.to_owned(), "page Bob=see you".to_owned())]
    );
}

#[test]
fn a_reply_to_two_persons() {
    let rig = with_pages(FORM);
    rig.page(
        ARIA,
        "To (Aria, Jo Ann), Bob pages: hi",
        &["pages"],
        &["Jo Ann", "Bob"],
    );
    show_tab(&rig, "pages", "Jo Ann+Bob");
    rig.take();
    assert_eq!(rig.send("/pane-tab-send :waves"), Sent::Taken);
    assert_eq!(
        sends(&rig),
        [(ARIA.to_owned(), "page Jo Ann, Bob=:waves".to_owned())]
    );
}

#[test]
fn a_reply_goes_to_the_world_of_the_tab() {
    let rig = with_shared_pages();
    show_tab(&rig, "comms", "bryn:Bob");
    rig.take();
    assert_eq!(rig.send("/pane-tab-send hi"), Sent::Taken);
    assert_eq!(sends(&rig), [(BRYN.to_owned(), "page Bob=hi".to_owned())]);
}

#[test]
fn a_reply_with_a_seen_from_before_the_first_tab() {
    let rig = Rig::with_groups(
        &[
            "output",
            "editor below main",
            "output as pages right of main",
        ],
        &[("pages", &["pages"], &[], "player")],
    );
    let worlds = [ARIA].map(|name| mu_proto::World {
        reply_form: FORM.to_owned(),
        ..listed(name)
    });
    rig.port.feed(Input::Listed(Ok(worlds.to_vec())));
    let seen = rig.seen();
    rig.page(ARIA, "Bob pages: hi", &["pages"], &["Bob"]);
    show_tab(&rig, "pages", "Bob");
    rig.take();
    assert_eq!(rig.send_seen(&seen, "/pane-tab-send hi"), Sent::Refused);
    assert_eq!(sends(&rig), []);
}

/// Sends `text` and gives the answer, the sends, the warning and the history of `alpha/aria`.
fn refused(rig: &Rig, text: &str) -> (Sent, Vec<(String, String)>, String, Vec<String>) {
    rig.take();
    let sent = rig.send(text);
    let alert = rig.alert().map_or_else(String::new, |alert| alert.text);
    (sent, sends(rig), alert, rig.core.history(id(ARIA), None))
}

#[test]
fn each_refusal_of_a_reply_keeps_the_text() {
    let all = with_pages(FORM);
    let no_pane = Rig::new();
    let two_panes = Rig::with_groups(
        &[
            "output",
            "editor below main",
            "output as pages right of main",
            "output as talk below pages",
        ],
        &[
            ("pages", &["pages"], &[], "player"),
            ("talk", &["pages"], &[], "player"),
        ],
    );
    let no_form = with_pages("");
    show_tab(&no_form, "pages", "Bob");
    let no_text = with_pages(FORM);
    show_tab(&no_text, "pages", "Bob");
    // A form with no `{names}` breaks a rule of a page form.
    let bad_form = with_pages("page {text}");
    show_tab(&bad_form, "pages", "Bob");
    for (rig, text, word) in [
        (&all, "/pane-tab-send hi", "all"),
        (&no_pane, "/pane-tab-send hi", "group = \"player\""),
        (&two_panes, "/pane-tab-send hi", "pages and talk"),
        (&no_form, "/pane-tab-send hi", "names.reply"),
        (&no_text, "/pane-tab-send", "pane-tab-send"),
        (&bad_form, "/pane-tab-send hi", "breaks a rule"),
    ] {
        let (sent, sends, alert, history) = refused(rig, text);
        assert_eq!(sent, Sent::Refused, "{word}");
        assert_eq!(sends, [], "{word}");
        assert!(alert.contains(word), "{word}: {alert}");
        assert_eq!(history, [""; 0], "{word}");
    }
}

const BOUND: &[&str] = &[
    "output",
    "output as pages right of main",
    "output as talk with pages",
    "editor as reply below pages",
];

/// A core of [`BOUND`] that binds `reply` to `pages`, whose game sent a page of Bob and one of Joe.
fn bound() -> Rig {
    let rig = Rig::with_groups(BOUND, &[("pages", &["pages"], &[], "player")]);
    rig.run(Command::EditorSet("reply to pages".to_owned()));
    rig.page(ARIA, "Bob pages: hi", &["pages"], &["Bob"]);
    rig.page(ARIA, "Joe pages: yo", &["pages"], &["Joe"]);
    rig
}

fn reply_target(rig: &Rig) -> Option<Target> {
    rig.snapshot().targets.remove(&block("reply"))
}

/// The target of the conversation with `person` in `alpha/aria`.
fn with(person: &str) -> Target {
    Target::Conversation(Conversation {
        world: id(ARIA),
        persons: vec![person.to_owned()],
        tab: person.to_owned(),
    })
}

#[test]
fn the_target_follows_a_click() {
    let rig = bound();
    assert_eq!(reply_target(&rig), Some(Target::All));
    show_tab(&rig, "pages", "Bob");
    assert_eq!(reply_target(&rig), Some(with("Bob")));
    show_tab(&rig, "pages", "Joe");
    assert_eq!(reply_target(&rig), Some(with("Joe")));
}

#[test]
fn a_hidden_output_keeps_the_target() {
    let rig = bound();
    let world = mu_proto::World {
        reply_form: FORM.to_owned(),
        ..listed(ARIA)
    };
    rig.port.feed(Input::Listed(Ok(vec![world])));
    show_tab(&rig, "pages", "Bob");
    rig.run(Command::PaneNext);
    assert_eq!(rig.warnings(), Vec::<String>::new());
    assert_eq!(reply_target(&rig), Some(with("Bob")));
    let mut seen = rig.seen();
    seen.editor = Some(block("reply"));
    rig.take();
    assert_eq!(rig.send_seen(&seen, "yes"), Sent::Taken);
    assert_eq!(sends(&rig), [(ARIA.to_owned(), "page Bob=yes".to_owned())]);
}

#[test]
fn no_output_of_the_binding() {
    let lines = ["output", "editor as reply below main"];
    let mut plan = support::grouped(&lines, &[]);
    let table = mu_proto::EditorTable {
        to: "pages".to_owned(),
        ..Default::default()
    };
    plan.editors.insert("reply".to_owned(), table);
    let rig = Rig::with_plan(plan);
    assert_eq!(reply_target(&rig), Some(Target::Missing));
}
