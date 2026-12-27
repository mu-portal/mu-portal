//! The snapshot of the core.

mod support;

use mu_config::Kind;
use mu_model::{Bounds, Command, Input, Owner, PaneKey, Setup};
use mu_proto::{GetClientConfigResponse, NamedLayout};
use support::{ARIA, BRYN, Rig, block, plan, reply, world_layout};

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
        .map(|each| each.name.as_str())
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

/// The server lists `alpha/aria` with `id`.
fn list_with_id(rig: &Rig, id: &str) {
    let aria = mu_proto::World {
        name: ARIA.to_owned(),
        id: id.to_owned(),
        ..Default::default()
    };
    rig.port.feed(Input::Listed(Ok(vec![aria])));
}

/// The id of `alpha/aria` in a snapshot of `rig`.
fn id_of_aria(rig: &Rig) -> Option<String> {
    let snapshot = rig.snapshot();
    let aria = snapshot.worlds.iter().find(|world| world.name == ARIA);
    aria.expect("the world alpha/aria").id.clone()
}

#[test]
fn the_id_of_a_world() {
    let rig = Rig::new();
    list_with_id(&rig, "01JG3ZK0A1B2C3D4E5F6G7H8J9");
    assert_eq!(
        id_of_aria(&rig).as_deref(),
        Some("01JG3ZK0A1B2C3D4E5F6G7H8J9")
    );
}

#[test]
fn a_new_list_gives_another_id() {
    let rig = Rig::new();
    list_with_id(&rig, "01JG3ZK0A1B2C3D4E5F6G7H8J9");
    assert_eq!(rig.snapshot().focus.as_deref(), Some(ARIA));
    list_with_id(&rig, "01JG3ZK0A1B2C3D4E5F6G7H8JA");
    assert_eq!(
        (id_of_aria(&rig).as_deref(), rig.snapshot().focus.as_deref()),
        (Some("01JG3ZK0A1B2C3D4E5F6G7H8JA"), Some(ARIA))
    );
}

#[test]
fn a_server_that_gives_no_id() {
    let rig = Rig::new();
    list_with_id(&rig, "");
    assert_eq!(id_of_aria(&rig), None);
}

#[test]
fn an_unseen_world() {
    let rig = Rig::new();
    rig.line(BRYN, "hi");
    let unseen: Vec<(String, bool)> = rig
        .snapshot()
        .worlds
        .into_iter()
        .map(|world| (world.name, world.unseen))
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
        &[("side", &["pages"], &[])],
    );
    for _ in 0..5 {
        rig.line_in(ARIA, "a page", &["pages"]);
    }
    let (side, lines) = (rig.pane("side"), rig.lines(rig.pane("side")));
    rig.run(Command::PaneHide("side".to_owned()));
    assert!(
        !rig.layout()
            .steps()
            .iter()
            .any(|step| step.name.as_str() == "side")
    );
    rig.run(Command::Place("output as side right of main".to_owned()));
    let snapshot = rig.snapshot();
    let with_the_id = snapshot.panes.iter().filter(|pane| pane.id == side).count();
    assert_eq!((rig.pane("side"), with_the_id), (side, 1));
    assert_eq!((rig.lines(side).len(), rig.lines(side)), (5, lines));
}

// The pane of a world.

/// The key of the pane of the world that the snapshot names. It fails when the pane is not in the
/// list of panes of the snapshot.
fn world_pane(rig: &Rig) -> PaneKey {
    let snapshot = rig.snapshot();
    let id = snapshot
        .pane_of(&snapshot.world_block)
        .expect("the pane of the world exists");
    let pane = snapshot.panes.into_iter().find(|pane| pane.id == id);
    pane.expect("the pane of the world is in the list").key
}

fn key(world: Option<&str>, name: &str) -> PaneKey {
    PaneKey::new(Owner::of(world), block(name))
}

const NO_MAIN: &[&str] = &["output as side", "editor below side"];
const SIDE: (&str, &[&str], &[&str]) = ("side", &["pages", "notices"], &[]);

/// A configuration whose field `layout` names the layout of `lines` with the tables `outputs`.
fn layout_reply(lines: &[&str], outputs: &[(&str, &[&str], &[&str])]) -> GetClientConfigResponse {
    GetClientConfigResponse {
        layout_name: "mine".to_owned(),
        layout: plan(lines, outputs).into(),
        ..reply("1")
    }
}

#[test]
fn a_layout_with_main() {
    let rig = Rig::new();
    assert_eq!(world_pane(&rig), PaneKey::main(Some(ARIA)));
}

#[test]
fn a_layout_with_no_main() {
    let rig = Rig::with_layout(NO_MAIN, &[SIDE]);
    assert_eq!(world_pane(&rig), key(Some(ARIA), "side"));
}

#[test]
fn no_world_and_a_layout_with_no_main() {
    let rig = Rig::of(Setup {
        configuration: Some(layout_reply(NO_MAIN, &[SIDE])),
        ..Setup::new(Kind::Tui, "laptop".to_owned())
    });
    // Before its first list of the worlds, the core already names a pane that exists.
    assert_eq!(world_pane(&rig), key(None, "side"));
    rig.list(&[]);
    assert_eq!(world_pane(&rig), key(None, "side"));
}

#[test]
fn a_hide_of_main_moves_the_pane_of_the_world() {
    let rig = Rig::with_layout(
        &[
            "output",
            "editor below main",
            "output as notices right of main",
        ],
        &[],
    );
    rig.run(Command::PaneHide("main".to_owned()));
    assert_eq!(world_pane(&rig), key(Some(ARIA), "notices"));
}

#[test]
fn a_move_of_the_focus_to_a_world_with_no_main() {
    let side = NamedLayout {
        plan: plan(NO_MAIN, &[SIDE]).into(),
        ..world_layout(BRYN, "side", NO_MAIN)
    };
    let rig = Rig::with_config(GetClientConfigResponse {
        world_layouts: vec![side],
        ..reply("1")
    });
    rig.run(Command::FocusNext);
    assert_eq!(world_pane(&rig), key(Some(BRYN), "side"));
}

const STACK: &[&str] = &[
    "output as side",
    "editor below side",
    "output as chat with side",
];

#[test]
fn a_new_block_in_front_of_the_stack() {
    let rig = Rig::with_layout(STACK, &[SIDE]);
    rig.run(Command::PaneNext);
    assert_eq!(world_pane(&rig), key(Some(ARIA), "chat"));
}

#[test]
fn the_lowest_numbered_output_line() {
    let rig = Rig::with_layout(
        &[
            "editor",
            "output as chat above editor",
            "output as side left of chat",
        ],
        &[("chat", &["chan-*", "notices"], &[])],
    );
    assert_eq!(world_pane(&rig), key(Some(ARIA), "chat"));
}

#[test]
fn the_main_output_beats_the_order_of_the_lines() {
    let rig = Rig::with_layout(
        &[
            "editor",
            "output as side above editor",
            "output left of side",
        ],
        &[],
    );
    assert_eq!(world_pane(&rig), PaneKey::main(Some(ARIA)));
}

#[test]
fn the_output_in_front_of_the_stack() {
    let rig = Rig::with_layout(STACK, &[SIDE]);
    assert_eq!(world_pane(&rig), key(Some(ARIA), "side"));
    rig.run(Command::PaneNext);
    assert_eq!(world_pane(&rig), key(Some(ARIA), "chat"));
}

#[test]
fn the_first_output_shows_all_the_worlds() {
    let rig = Rig::with_layout(NO_MAIN, &[("side", &["pages", "notices"], &["*"])]);
    assert_eq!(
        world_pane(&rig),
        PaneKey::new(Owner::Worlds(vec!["*".to_owned()]), block("side"))
    );
}

#[test]
fn the_pane_of_no_world() {
    let rig = Rig::of(Setup {
        configuration: Some(layout_reply(NO_MAIN, &[SIDE])),
        ..Setup::new(Kind::Tui, "laptop".to_owned())
    });
    rig.list(&[]);
    assert_eq!(world_pane(&rig), key(None, "side"));
}
