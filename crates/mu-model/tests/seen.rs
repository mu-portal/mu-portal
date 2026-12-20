//! What a client showed, and what a command then acts on.

mod support;

use mu_client::ClientEvent;
use mu_config::{Choice, Kind};
use mu_model::{
    AlertId, Command, ControlError, Effect, Front, Input, Level, NextLayout, NoticeInfo, Seen,
    Sent, Setup, StatePart,
};
use mu_proto::{GetClientConfigResponse, NamedLayout};
use support::{ARIA, BRYN, Rig, block, notice, parts, plan, reply, world_layout};

const GIL: &str = "gamma/gil";

/// A core with `worlds`, where the first one is the current world.
fn with_worlds(worlds: &[&str]) -> Rig {
    Rig::of(Setup {
        configuration: Some(reply("1")),
        worlds: Some(worlds.iter().map(ToString::to_string).collect()),
        ..Setup::new(Kind::Tui, "laptop".to_owned())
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
        world: ARIA.to_owned(),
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
    let world = ARIA.to_owned();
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
        assert_eq!(rig.seen().focus.as_deref(), Some(ARIA));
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
    let world = BRYN.to_owned();
    assert_eq!(world_calls(&rig), [Effect::Connect { world }]);
}

/// The current world in the core.
fn focus(rig: &Rig) -> Option<String> {
    rig.snapshot().focus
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
    assert_eq!(rig.send_seen(&seen, "/world-switch-2"), Sent::Taken);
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
    assert_eq!(rig.core.history(ARIA.to_owned()), [""; 0]);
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
    let mut plan = plan(lines, &[("side", &[stream], false)]);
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
    assert_eq!(rig.core.history(ARIA.to_owned()), [""; 0]);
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
        device: "laptop".to_owned(),
        name: Some(name.to_owned()),
        choice,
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
