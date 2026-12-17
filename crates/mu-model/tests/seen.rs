//! What a client showed, and what a command then acts on.

mod support;

use mu_client::ClientEvent;
use mu_config::Kind;
use mu_model::{
    AlertId, Command, ControlError, Effect, Input, Level, NoticeInfo, Sent, Setup, StatePart,
};
use mu_proto::{GetClientConfigResponse, NamedLayout};
use support::{ARIA, BRYN, Rig, notice, parts, reply, world_layout};

const GIL: &str = "gamma/gil";

/// A core with `worlds`, where the first one has the focus.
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
    rig.send("/place output as side right of main");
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

/// A connect fails for `reason`, which gives an error of the world in focus.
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
        assert!(alert.text.contains("no world has the focus"), "{alert:?}");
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

/// The world in focus in the core.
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
    assert_eq!(rig.send_seen(&seen, "/focus-2"), Sent::Taken);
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
