//! What a client showed, and what a command then acts on.

mod support;

use mu_client::ClientEvent;
use mu_model::{AlertId, Input, Level, StatePart};
use mu_proto::{GetClientConfigResponse, NamedLayout};
use support::{ARIA, BRYN, Rig, notice, parts, reply, world_layout};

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
    assert_eq!(
        first.notice,
        notice(Level::Warning, "unknown command /nosuch")
    );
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
