//! The snapshot of the core.

mod support;

use mu_config::Kind;
use mu_model::{Bounds, Command, Input, PaneKey, Setup};
use support::{ARIA, BRYN, Rig};

fn bounds(rig: &Rig, key: &PaneKey) -> Option<Bounds> {
    let panes = rig.snapshot().panes;
    let pane = panes.into_iter().find(|pane| pane.key == *key);
    pane.map(|pane| pane.bounds)
}

#[test]
fn a_world_with_lines() {
    let rig = Rig::new();
    rig.line(ARIA, "one");
    rig.line(ARIA, "two");
    let snapshot = rig.snapshot();
    let worlds: Vec<&str> = snapshot
        .worlds
        .iter()
        .map(|each| each.id.as_str())
        .collect();
    assert_eq!(
        (worlds, snapshot.focus.as_deref()),
        (vec![ARIA, BRYN], Some(ARIA))
    );
    assert_eq!(
        bounds(&rig, &PaneKey::main(Some(ARIA))),
        Some(Bounds {
            oldest: 0,
            newest: Some(1)
        })
    );
}

#[test]
fn no_world() {
    let rig = Rig::of(Setup::new(Kind::Tui, "laptop".to_owned()));
    rig.port.feed(Input::Listed(Ok(Vec::new())));
    let snapshot = rig.snapshot();
    assert_eq!((snapshot.worlds, snapshot.focus), (Vec::new(), None));
    assert_eq!(
        bounds(&rig, &PaneKey::main(None)),
        Some(Bounds {
            oldest: 0,
            newest: None
        })
    );
}

#[test]
fn an_unseen_world() {
    let rig = Rig::new();
    rig.line(BRYN, "hi");
    let unseen: Vec<(String, bool)> = rig
        .snapshot()
        .worlds
        .into_iter()
        .map(|world| (world.id, world.unseen))
        .collect();
    assert_eq!(unseen, [(ARIA.to_owned(), false), (BRYN.to_owned(), true)]);
}

#[test]
fn a_pane_that_a_reset_cleared() {
    let rig = Rig::new();
    rig.reset(0);
    for _ in 0..10 {
        rig.line(ARIA, "a line");
    }
    let before = rig.main(ARIA);
    rig.reset(0);
    assert_eq!(rig.main(ARIA), before);
    assert_eq!(
        bounds(&rig, &PaneKey::main(Some(ARIA))),
        Some(Bounds {
            oldest: 10,
            newest: None
        })
    );
}

#[test]
fn a_hidden_pane_keeps_its_id() {
    let rig = Rig::with_layout(
        &[
            "output",
            "output as side right of main",
            "editor below main",
        ],
        &[("side", &["pages"], false)],
    );
    for _ in 0..5 {
        rig.line_in(ARIA, "a page", &["pages"]);
    }
    let (side, lines) = (rig.pane("side"), rig.lines(rig.pane("side")));
    rig.core.run(Command::PaneHide("side".to_owned()));
    assert!(
        !rig.layout()
            .steps()
            .iter()
            .any(|step| step.id.as_str() == "side")
    );
    rig.core
        .run(Command::Place("output as side right of main".to_owned()));
    let snapshot = rig.snapshot();
    let with_the_id = snapshot.panes.iter().filter(|pane| pane.id == side).count();
    assert_eq!((rig.pane("side"), with_the_id), (side, 1));
    assert_eq!((rig.lines(side).len(), rig.lines(side)), (5, lines));
}
