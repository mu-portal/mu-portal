//! The edits of the layout.

mod support;

use mu_client::ClientEvent;
use mu_config::layout::Layout;
use mu_config::stream::Patterns;
use mu_model::{Command, EditId, EditKind, Effect, Input, LayoutError, Level, Owner};
use mu_proto::GetClientConfigResponse;
use support::{
    ARIA, BRYN, Rig, block, id, listed, listed_as, other_id, reply, with_side, world_layout,
};

/// A core where an edit showed a layout with `side`, with the layout from before it.
fn editing() -> (Rig, EditId, Layout) {
    editing_in(Rig::new())
}

/// The edit of [`editing`] in the core of `rig`.
fn editing_in(rig: Rig) -> (Rig, EditId, Layout) {
    let before = rig.layout();
    let edit = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    rig.core.show_edit(edit, with_side(&before), Vec::new());
    assert_eq!(rig.layout(), with_side(&before));
    rig.take();
    (rig, edit, before)
}

fn saves(rig: &Rig) -> Vec<Effect> {
    let mut effects = rig.take().0;
    effects.retain(|effect| matches!(effect, Effect::SaveLayout { .. }));
    effects
}

/// Whether the core ended the edit with no save, with the layout from before it and the cause
/// `why` in a notice of `world`.
fn assert_dropped(rig: &Rig, before: &Layout, world: &str, why: &str) {
    let snapshot = rig.snapshot();
    assert_eq!((snapshot.edit, &snapshot.layout.layout), (None, before));
    assert_eq!(
        rig.notices(world, Level::Info),
        [format!("{why}, so arrange mode ended with no save")]
    );
    assert_eq!(saves(rig), []);
}

#[test]
fn an_edit_ends_with_a_save() {
    let (rig, edit, before) = editing();
    rig.core.end_edit(edit, true);
    let plans: Vec<_> = saves(&rig)
        .into_iter()
        .map(|effect| match effect {
            Effect::SaveLayout { plan, .. } => plan,
            other => panic!("{other:?}"),
        })
        .collect();
    assert_eq!(plans, [with_side(&before).file()]);
    assert_eq!(rig.snapshot().edit, None);
}

#[test]
fn an_edit_ends_with_no_save() {
    let (rig, edit, before) = editing();
    rig.core.end_edit(edit, false);
    assert_eq!((rig.layout(), saves(&rig)), (before, vec![]));
}

#[test]
fn an_edit_runs_alone() {
    let (rig, _, _) = editing();
    assert_eq!(rig.core.begin_edit(EditKind::Drag), None);
}

#[test]
fn a_move_of_the_focus_ends_an_edit() {
    let layouts = vec![world_layout(ARIA, "tall", &["output", "editor above main"])];
    let (rig, _, before) = editing_in(Rig::with_config(GetClientConfigResponse {
        world_layouts: layouts,
        ..reply("1")
    }));
    rig.focus(BRYN);
    // The world that gets the focus keeps its own layout.
    let other = rig.layout();
    assert_ne!(other, before);
    assert_dropped(&rig, &other, BRYN, "the current world changed");
    rig.focus(ARIA);
    assert_eq!(rig.layout(), before);
}

#[test]
fn a_rename_that_gives_another_layout_ends_an_edit() {
    let layouts = vec![world_layout(ARIA, "tall", &["output", "editor above main"])];
    let (rig, _, before) = editing_in(Rig::with_config(GetClientConfigResponse {
        world_layouts: layouts,
        ..reply("1")
    }));
    let worlds = vec![listed_as("alpha/cara", id(ARIA)), listed(BRYN)];
    rig.port.feed(Input::Listed(Ok(worlds)));
    let other = rig.layout();
    assert_ne!(other, before);
    // The rig finds the pane of a world by the id that it gives the name `alpha/aria`.
    assert_dropped(&rig, &other, ARIA, "the current world has another name");
}

#[test]
fn a_swap_of_a_world_that_moves_names_its_new_id() {
    let rig = Rig::new();
    let edit = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    let game = rig
        .layout()
        .apply(mu_config::layout::Change::Rename(
            block("main"),
            block("game"),
        ))
        .expect("a rename")
        .layout;
    rig.core
        .show_edit(edit, game, vec![(block("main"), block("game"))]);
    rig.reset(0);
    let worlds = vec![listed_as(ARIA, other_id(ARIA)), listed(BRYN)];
    rig.port.feed(Input::Listed(Ok(worlds)));
    let owners: Vec<_> = rig
        .snapshot()
        .layout
        .swaps
        .into_iter()
        .flat_map(|swap| [swap.from.owner, swap.to.owner])
        .collect();
    let of = |world| owners.contains(&Owner::World(world));
    assert_eq!((of(id(ARIA)), of(other_id(ARIA))), (false, true));
}

#[test]
fn a_configuration_ends_an_edit() {
    let (rig, _, before) = editing();
    rig.feed(ClientEvent::StoreHash("hash 2".to_owned().into()));
    rig.port.feed(Input::Config(Ok(Box::new(reply("2")))));
    assert_dropped(&rig, &before, ARIA, "the configuration changed");
}

#[test]
fn a_load_ends_an_edit() {
    let (rig, _, before) = editing();
    rig.reset(1);
    assert_eq!((rig.layout(), rig.snapshot().edit), (before.clone(), None));
    // The load fills the panes, so the notice comes after it.
    rig.line(ARIA, "a line");
    assert_dropped(&rig, &before, ARIA, "the journal loaded again");
}

#[test]
fn a_refused_layout_ends_an_edit() {
    let rig = Rig::new();
    let before = rig.layout();
    rig.run(Command::PaneHide("tabs".to_owned()));
    let (rig, ..) = editing_in(rig);
    rig.port.feed(Input::LayoutSaved(Err(LayoutError::Failed(
        "the disk is full".to_owned(),
    ))));
    assert_dropped(&rig, &before, ARIA, "the server did not take the change");
}

#[test]
fn a_late_step_changes_nothing() {
    let (rig, edit, before) = editing();
    rig.focus(BRYN);
    rig.take();
    rig.core.show_edit(edit, with_side(&before), Vec::new());
    assert_eq!((rig.layout(), rig.changed()), (before, vec![]));
}

#[test]
fn a_late_step_leaves_a_new_edit() {
    let (rig, first, before) = editing();
    rig.focus(BRYN);
    let second = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    rig.take();
    rig.core.show_edit(first, with_side(&before), Vec::new());
    rig.core.end_edit(first, true);
    let snapshot = rig.snapshot();
    assert_eq!(
        (snapshot.layout.layout, snapshot.edit.map(|edit| edit.id)),
        (before, Some(second))
    );
    assert_eq!(saves(&rig), []);
}

// A hide of `main`.

/// Whether the plan of the layout on the screen places `main`.
fn places_main(rig: &Rig) -> bool {
    rig.layout()
        .steps()
        .iter()
        .any(|step| step.name == block("main"))
}

#[test]
fn hide_main_while_another_output_shows_the_notices() {
    let rig = Rig::with_layout(
        &[
            "output",
            "editor below main",
            "output as notices right of main",
        ],
        &[],
    );
    rig.take();
    rig.run(Command::PaneHide("main".to_owned()));
    assert!(!places_main(&rig), "{:?}", rig.layout().lines());
    assert_eq!(saves(&rig).len(), 1);
}

#[test]
fn hide_main_while_no_other_output_shows_the_notices() {
    let rig = Rig::with_layout(
        &[
            "output",
            "editor below main",
            "output as pages right of main",
        ],
        &[],
    );
    rig.run(Command::PaneHide("main".to_owned()));
    assert!(places_main(&rig), "{:?}", rig.layout().lines());
    let warnings = rig.notices(ARIA, Level::Warning);
    let last = warnings.last().expect("a warning");
    assert!(last.contains("notices"), "{last}");
}

#[test]
fn place_main_again() {
    let rig = Rig::with_layout(
        &["output as notices", "editor below notices"],
        &[("main", &["main"], &[])],
    );
    rig.run(Command::Place("output left of notices".to_owned()));
    assert!(places_main(&rig), "{:?}", rig.layout().lines());
    let show = rig
        .layout()
        .outputs()
        .get(&block("main"))
        .and_then(|table| table.show.clone());
    assert_eq!(show, Some(Patterns::new(&["main"]).unwrap()));
    rig.line(ARIA, "one");
    let texts: Vec<String> = rig
        .lines(rig.pane("main"))
        .into_iter()
        .map(|(_, text)| text)
        .collect();
    assert_eq!(texts, ["one"]);
}

#[test]
fn a_rename_and_back_keeps_each_line() {
    let rig = Rig::new();
    rig.line(ARIA, "one");
    let pane = rig.pane("main");
    let lines = rig.lines(pane);
    let edit = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    let before = rig.layout();
    let game = before
        .apply(mu_config::layout::Change::Rename(
            block("main"),
            block("game"),
        ))
        .expect("a rename")
        .layout;
    let renames = vec![(block("main"), block("game"))];
    rig.core.show_edit(edit, game, renames);
    assert_eq!((rig.pane("game"), rig.lines(pane)), (pane, lines.clone()));
    rig.core.show_edit(edit, before, Vec::new());
    assert_eq!((rig.pane("main"), rig.lines(pane)), (pane, lines));
}
