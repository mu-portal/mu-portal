//! A rename of a block: the panes keep their lines, tabs and place, on the client that renames and
//! on each other client.

mod support;

use mu_client::{ClientEvent, LayoutVersion};
use mu_config::layout::{Change, Layout, PartSize, Size};
use mu_model::{Command, EditKind, Front, Input, LayoutError, PaneId};
use mu_proto::{GetClientConfigResponse, LayoutStep, NamedLayout};
use support::{ARIA, BRYN, Rig, block, plan, reply};

/// The lines of the player layout `mine`.
const MINE: &[&str] = &[
    "output",
    "editor below main",
    "output as main-2 right of main",
];

/// The layout `name` of `lines` with `version`, and the steps that led to it.
fn config(
    revision: &str,
    name: &str,
    lines: &[&str],
    version: &str,
    steps: Vec<LayoutStep>,
) -> GetClientConfigResponse {
    GetClientConfigResponse {
        layout_name: name.to_owned(),
        layout: plan(lines, &[("main-2", &["chan-*"], &[])]).into(),
        layout_version: version.to_owned(),
        layout_steps: steps,
        ..reply(revision)
    }
}

/// A core that shows the player layout `mine`, whose pane `main-2` holds a line.
fn on_mine() -> Rig {
    let rig = Rig::with_config(config("1", "mine", MINE, "v1", Vec::new()));
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    rig
}

fn step(before: &str, after: &str, renames: &[(&str, &str)]) -> LayoutStep {
    LayoutStep {
        started_from: "mine".to_owned(),
        version_before: before.to_owned(),
        version: after.to_owned(),
        renames: renames
            .iter()
            .map(|(from, to)| mu_proto::Rename {
                from: (*from).to_owned(),
                to: (*to).to_owned(),
                ..Default::default()
            })
            .collect(),
        ..Default::default()
    }
}

fn configure(rig: &Rig, config: GetClientConfigResponse) {
    let hash = config.store_hash.clone();
    rig.feed(ClientEvent::StoreHash(hash.into()));
    rig.port.feed(Input::Config(Ok(Box::new(config))));
}

fn texts(rig: &Rig, pane: PaneId) -> Vec<String> {
    rig.lines(pane).into_iter().map(|(_, text)| text).collect()
}

fn renamed(layout: &Layout, old: &str, new: &str) -> Layout {
    let change = Change::Rename(block(old), block(new));
    layout.apply(change).expect("a rename").layout
}

/// A rename of `old` to `new` in arrange mode, with a save.
fn rename(rig: &Rig, old: &str, new: &str) {
    let edit = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    let layout = renamed(&rig.layout(), old, new);
    rig.core
        .show_edit(edit, layout, vec![(block(old), block(new))]);
    rig.core.end_edit(edit, true);
}

#[test]
fn the_lines_stay() {
    let rig = on_mine();
    let pane = rig.pane("main-2");
    rename(&rig, "main-2", "channels");
    assert_eq!(rig.pane("channels"), pane);
    assert_eq!(texts(&rig, pane), ["[Public] Bob: hi"]);
}

#[test]
fn a_failed_save_gives_the_lines_back() {
    let rig = on_mine();
    let pane = rig.pane("main-2");
    rename(&rig, "main-2", "channels");
    let reason = LayoutError::Failed("no room".to_owned());
    rig.port.feed(Input::LayoutSaved(Err(reason)));
    assert_eq!(rig.pane("main-2"), pane);
    assert_eq!(texts(&rig, pane), ["[Public] Bob: hi"]);
}

#[test]
fn an_edit_that_ends_with_no_save_gives_the_lines_back() {
    let rig = on_mine();
    let pane = rig.pane("main-2");
    let edit = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    let layout = renamed(&rig.layout(), "main-2", "channels");
    rig.core
        .show_edit(edit, layout, vec![(block("main-2"), block("channels"))]);
    rig.core.end_edit(edit, false);
    assert_eq!(rig.pane("main-2"), pane);
    assert_eq!(texts(&rig, pane), ["[Public] Bob: hi"]);
}

#[test]
fn the_front_of_a_stack_stays() {
    let rig = Rig::with_layout(
        &["output", "editor below main", "output as main-2 with main"],
        &[],
    );
    rig.line_in(ARIA, "two", &["main-2"]);
    rig.run(Command::PaneFront(Front {
        stack: block("main"),
        shown: block("main-2"),
    }));
    let pane = rig.pane("main-2");
    rename(&rig, "main-2", "channels");
    rename(&rig, "main", "game");
    assert_eq!(
        rig.snapshot().layout.fronts,
        [Front {
            stack: block("game"),
            shown: block("channels"),
        }]
    );
    assert_eq!(rig.pane("channels"), pane);
}

#[test]
fn a_tab_stays_over_a_rename_and_its_undo() {
    let rig = Rig::with_groups(
        &[
            "output",
            "editor below main",
            "output as comms right of main",
        ],
        &[("comms", &["chan-*"], &[], "stream")],
    );
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    let tabs = |name: &str| {
        let snapshot = rig.snapshot();
        let pane = snapshot.pane_of(&block(name)).expect("a pane");
        let info = snapshot.panes.iter().find(|info| info.id == pane);
        info.map_or_else(Vec::new, |info| info.tabs.clone())
    };
    rig.run(Command::TabNext(None));
    let before = tabs("comms");
    assert_eq!(before.len(), 2);

    let edit = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    let talk = renamed(&rig.layout(), "comms", "talk");
    let renames = vec![(block("comms"), block("talk"))];
    rig.core.show_edit(edit, talk.clone(), renames.clone());
    assert_eq!(tabs("talk"), before);
    rig.core.show_edit(edit, renamed(&talk, "talk", "comms"), {
        let mut renames = renames.clone();
        renames.push((block("talk"), block("comms")));
        renames
    });
    assert_eq!(tabs("comms"), before);
    rig.core.show_edit(edit, talk, renames);
    assert_eq!(tabs("talk"), before);
}

#[test]
fn a_tab_stays_over_a_rename_of_an_output_with_no_show() {
    let lines = [
        "output",
        "editor below main",
        "output as pages right of main",
    ];
    let mut plan = support::grouped(&lines, &[("pages", &[], &[], "player")]);
    let table = plan.outputs.get_mut("pages").expect("the table of pages");
    table.show.clear();
    let rig = Rig::with_plan(plan);
    rig.page(ARIA, "Bob pages: hi", &["pages"], &["Bob"]);
    let tabs = |name: &str| {
        let snapshot = rig.snapshot();
        let pane = snapshot.pane_of(&block(name)).expect("a pane");
        let info = snapshot.panes.iter().find(|info| info.id == pane);
        info.map_or_else(Vec::new, |info| info.tabs.clone())
    };
    let before = tabs("pages");
    assert_eq!(before.len(), 2);

    let edit = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    let old = rig.layout();
    let renames = vec![(block("pages"), block("talk"))];
    rig.core
        .show_edit(edit, renamed(&old, "pages", "talk"), renames);
    assert_eq!(tabs("talk"), before);
    rig.core.end_edit(edit, false);
    assert_eq!(tabs("pages"), before);
}

#[test]
fn a_rename_and_a_resize_taken_back_keep_the_tabs() {
    let rig = Rig::with_groups(
        &[
            "output",
            "editor below main",
            "output as comms right of main",
        ],
        &[("comms", &["chan-*"], &[], "stream")],
    );
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    let tabs = |name: &str| {
        let snapshot = rig.snapshot();
        let pane = snapshot.pane_of(&block(name)).expect("a pane");
        let info = snapshot.panes.iter().find(|info| info.id == pane);
        info.map_or_else(Vec::new, |info| info.tabs.clone())
    };
    rig.run(Command::TabNext(None));
    let before = tabs("comms");
    let edit = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    let talk = renamed(&rig.layout(), "comms", "talk");
    let resize = Change::Size(block("talk"), Size::Part(PartSize::Percent(30)));
    let talk = talk.apply(resize).expect("a size").layout;
    rig.core
        .show_edit(edit, talk, vec![(block("comms"), block("talk"))]);
    assert_eq!(tabs("talk"), before);
    rig.core.end_edit(edit, false);
    assert_eq!(tabs("comms"), before);
}

#[test]
fn a_second_client_follows_a_rename() {
    let rig = on_mine();
    let pane = rig.pane("main-2");
    let lines = [MINE[0], MINE[1], "output as channels right of main"];
    let steps = vec![step("v1", "v2", &[("main-2", "channels")])];
    let mut next = config("2", "mine", &lines, "v2", steps);
    next.layout = plan(&lines, &[("channels", &["chan-*"], &[])]).into();
    configure(&rig, next);
    assert_eq!(rig.pane("channels"), pane);
    assert_eq!(texts(&rig, pane), ["[Public] Bob: hi"]);
}

#[test]
fn a_second_client_follows_two_renames_of_one_save() {
    let lines = [MINE[0], MINE[1], MINE[2], "output as main-3 below main-2"];
    let rig = Rig::with_config(config("1", "mine", &lines, "v1", Vec::new()));
    rig.line_in(ARIA, "[Public] Bob: hi", &["chan-public"]);
    rig.line_in(ARIA, "three", &["main-3"]);
    let (two, three) = (rig.pane("main-2"), rig.pane("main-3"));
    let next = [
        MINE[0],
        MINE[1],
        "output as news right of main",
        "output as chat below news",
    ];
    let steps = vec![step("v1", "v2", &[("main-2", "news"), ("main-3", "chat")])];
    configure(&rig, config("2", "mine", &next, "v2", steps));
    assert_eq!((rig.pane("news"), rig.pane("chat")), (two, three));
    assert_eq!(texts(&rig, two), ["[Public] Bob: hi"]);
    assert_eq!(texts(&rig, three), ["three"]);
}

#[test]
fn a_later_save_with_no_rename_keeps_the_lines() {
    let rig = on_mine();
    let pane = rig.pane("main-2");
    let lines = [MINE[0], MINE[1], "output as channels right of main, 30%"];
    let steps = vec![
        step("v1", "v2", &[("main-2", "channels")]),
        step("v2", "v3", &[]),
    ];
    configure(&rig, config("2", "mine", &lines, "v3", steps));
    assert_eq!(rig.pane("channels"), pane);
    assert_eq!(texts(&rig, pane), ["[Public] Bob: hi"]);
}

#[test]
fn a_layout_that_the_client_did_not_show_moves_no_pane() {
    let rig = on_mine();
    rig.line_in(ARIA, "one", &["main"]);
    let main = rig.pane("main");
    let pane = rig.pane("main-2");
    let lines = [MINE[0], MINE[1], "output as main-2 right of main"];
    // A new file, which a save of the built-in `default` made.
    let steps = vec![LayoutStep {
        started_from: "default".to_owned(),
        ..step("", "w1", &[("main", "game")])
    }];
    configure(&rig, config("2", "theirs", &lines, "w1", steps));
    assert_eq!(rig.pane("main-2"), pane);
    assert_eq!(texts(&rig, pane), ["[Public] Bob: hi"]);
    assert_eq!(rig.pane("main"), main);
    assert_eq!(texts(&rig, main), ["one"]);
}

#[test]
fn a_return_to_a_layout_applies_the_renames_of_the_meantime() {
    let rig = on_mine();
    let pane = rig.pane("main-2");
    configure(&rig, config("2", "theirs", MINE, "t1", Vec::new()));
    let lines = [MINE[0], MINE[1], "output as channels right of main"];
    let steps = vec![step("v1", "v2", &[("main-2", "channels")])];
    configure(&rig, config("3", "mine", &lines, "v2", steps));
    assert_eq!(rig.pane("channels"), pane);
    assert_eq!(texts(&rig, pane), ["[Public] Bob: hi"]);
}

#[test]
fn a_refused_save_under_a_new_name_gives_the_lines_back() {
    let rig = Rig::new();
    rig.line_in(ARIA, "one", &["main"]);
    let pane = rig.pane("main");
    rig.run(Command::BlockRename("main game".to_owned()));
    assert_eq!(rig.pane("game"), pane);
    let reason = LayoutError::Failed("no room".to_owned());
    rig.port.feed(Input::LayoutSaved(Err(reason)));
    assert_eq!(rig.pane("main"), pane);
    assert_eq!(texts(&rig, pane).first().map(String::as_str), Some("one"));
}

/// A core whose worlds `ARIA` and `BRYN` each have an entry of the player layout `mine`. The
/// current world is `ARIA`, and the pane of `main-2` of `BRYN` holds a line.
fn two_worlds() -> (Rig, PaneId) {
    let rig = Rig::with_config(GetClientConfigResponse {
        world_layouts: [ARIA, BRYN]
            .map(|world| NamedLayout {
                key: world.to_owned(),
                name: "mine".to_owned(),
                plan: plan(MINE, &[("main-2", &["chan-*"], &[])]).into(),
                version: "v1".to_owned(),
                ..Default::default()
            })
            .into(),
        ..reply("1")
    });
    rig.line_in(BRYN, "[Public] Bob: hi", &["chan-public"]);
    rig.focus(BRYN);
    let pane = rig.pane("main-2");
    rig.focus(ARIA);
    (rig, pane)
}

#[test]
fn another_world_of_the_layout_follows_the_save() {
    let (rig, pane) = two_worlds();
    let edit = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    let layout = renamed(&rig.layout(), "main-2", "channels");
    rig.core
        .show_edit(edit, layout, vec![(block("main-2"), block("channels"))]);
    rig.line_in(BRYN, "[Public] Bob: there", &["chan-public"]);
    rig.core.end_edit(edit, true);
    rig.focus(BRYN);
    assert_eq!(rig.pane("channels"), pane);
    assert_eq!(
        texts(&rig, pane),
        ["[Public] Bob: hi", "[Public] Bob: there"]
    );
}

#[test]
fn another_world_keeps_its_pane_after_an_edit_with_no_save() {
    let (rig, pane) = two_worlds();
    let edit = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    let layout = renamed(&rig.layout(), "main-2", "channels");
    rig.core
        .show_edit(edit, layout, vec![(block("main-2"), block("channels"))]);
    rig.core.end_edit(edit, false);
    rig.focus(BRYN);
    assert_eq!(rig.pane("main-2"), pane);
}

#[test]
fn a_refused_save_gives_each_world_its_lines_back() {
    let (rig, pane) = two_worlds();
    rig.run(Command::BlockRename("main-2 channels".to_owned()));
    let reason = LayoutError::Failed("no room".to_owned());
    rig.port.feed(Input::LayoutSaved(Err(reason)));
    rig.focus(BRYN);
    assert_eq!(rig.pane("main-2"), pane);
    assert_eq!(texts(&rig, pane), ["[Public] Bob: hi"]);
}

#[test]
fn a_save_under_the_name_on_the_screen_keeps_the_lines_of_another_world() {
    let (rig, pane) = two_worlds();
    let edit = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    let layout = renamed(&rig.layout(), "main-2", "channels");
    rig.core
        .show_edit(edit, layout, vec![(block("main-2"), block("channels"))]);
    rig.run(Command::LayoutSave("mine".to_owned()));
    rig.core.end_edit(edit, false);
    rig.focus(BRYN);
    assert_eq!(rig.pane("channels"), pane);
    assert_eq!(texts(&rig, pane), ["[Public] Bob: hi"]);
}

#[test]
fn a_taken_save_leaves_no_rename_to_take_back() {
    let (rig, _) = two_worlds();
    rig.line_in(ARIA, "[Public] Ann: yo", &["chan-public"]);
    let pane = rig.pane("main-2");
    let edit = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    let layout = renamed(&rig.layout(), "main-2", "channels");
    rig.core
        .show_edit(edit, layout, vec![(block("main-2"), block("channels"))]);
    rig.core.end_edit(edit, false);
    rig.focus(BRYN);
    rig.run(Command::BlockRename("main-2 x".to_owned()));
    rig.port.feed(Input::LayoutSaved(Ok(None)));
    let lines = [MINE[0], MINE[1], "output as x right of main"];
    let entries = [ARIA, BRYN].map(|world| NamedLayout {
        key: world.to_owned(),
        name: "mine".to_owned(),
        plan: plan(&lines, &[("x", &["chan-*"], &[])]).into(),
        version: "v2".to_owned(),
        ..Default::default()
    });
    configure(
        &rig,
        GetClientConfigResponse {
            world_layouts: entries.into(),
            ..reply("2")
        },
    );
    rig.focus(ARIA);
    assert_eq!(rig.pane("x"), pane);
    assert_eq!(texts(&rig, pane), ["[Public] Ann: yo"]);
}

/// The configuration `hash`, with the entry of each of `worlds`: the layout `name` at `version`,
/// with the second pane as `pane`.
fn entries(hash: &str, worlds: &[(&str, &str, &str, &str)]) -> GetClientConfigResponse {
    let entries = worlds.iter().map(|&(world, name, version, pane)| {
        let line = format!("output as {pane} right of main");
        NamedLayout {
            key: world.to_owned(),
            name: name.to_owned(),
            plan: plan(&[MINE[0], MINE[1], &line], &[(pane, &["chan-*"], &[])]).into(),
            version: version.to_owned(),
            steps: match version {
                "v2" => vec![step("v1", "v2", &[("main-2", "channels")])],
                _ => Vec::new(),
            },
            ..Default::default()
        }
    });
    GetClientConfigResponse {
        world_layouts: entries.collect(),
        ..reply(hash)
    }
}

#[test]
fn a_world_that_left_the_list_takes_the_rename_too() {
    let (rig, _) = two_worlds();
    rig.line_in(ARIA, "[Public] Ann: yo", &["chan-public"]);
    let pane = rig.pane("main-2");
    rig.list(&[BRYN]);
    rig.run(Command::BlockRename("main-2 channels".to_owned()));
    rig.port.feed(Input::LayoutSaved(Ok(None)));
    rig.list(&[ARIA, BRYN]);
    rig.focus(ARIA);
    assert_eq!(rig.pane("channels"), pane);
    assert_eq!(texts(&rig, pane), ["[Public] Ann: yo"]);
}

#[test]
fn a_world_that_leaves_the_list_in_arrange_mode_takes_the_rename_back() {
    let (rig, _) = two_worlds();
    rig.line_in(ARIA, "[Public] Ann: yo", &["chan-public"]);
    let pane = rig.pane("main-2");
    let edit = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    let layout = renamed(&rig.layout(), "main-2", "channels");
    rig.core
        .show_edit(edit, layout, vec![(block("main-2"), block("channels"))]);
    rig.list(&[BRYN]);
    rig.list(&[ARIA, BRYN]);
    rig.focus(ARIA);
    assert_eq!(rig.pane("main-2"), pane);
    assert_eq!(texts(&rig, pane), ["[Public] Ann: yo"]);
}

#[test]
fn a_world_that_returns_to_the_layout_takes_the_rename() {
    let (rig, pane) = two_worlds();
    let on = |hash, aria: (&str, &str), bryn: (&str, &str, &str)| {
        configure(
            &rig,
            entries(
                hash,
                &[
                    (ARIA, "mine", aria.0, aria.1),
                    (BRYN, bryn.0, bryn.1, bryn.2),
                ],
            ),
        );
    };
    on("2", ("v1", "main-2"), ("theirs", "t1", "main-2"));
    on("3", ("v2", "channels"), ("theirs", "t1", "main-2"));
    on("4", ("v2", "channels"), ("mine", "v2", "channels"));
    rig.focus(BRYN);
    assert_eq!(rig.pane("channels"), pane);
    assert_eq!(texts(&rig, pane), ["[Public] Bob: hi"]);
}

/// The configuration `hash`, with the entry of each of `worlds`: the layout `name` at `version`,
/// whose second pane `pane` is shared by all worlds.
fn shared(hash: &str, worlds: &[(&str, &str, &str, &str)]) -> GetClientConfigResponse {
    let entries = worlds.iter().map(|&(world, name, version, pane)| {
        let line = format!("output as {pane} right of main");
        let mut renamed = step("v1", "v2", &[("main-2", "channels")]);
        name.clone_into(&mut renamed.started_from);
        NamedLayout {
            key: world.to_owned(),
            name: name.to_owned(),
            plan: plan(&[MINE[0], MINE[1], &line], &[(pane, &["chan-*"], &["*"])]).into(),
            version: version.to_owned(),
            steps: if version == "v2" {
                vec![renamed]
            } else {
                Vec::new()
            },
            ..Default::default()
        }
    });
    GetClientConfigResponse {
        world_layouts: entries.collect(),
        ..reply(hash)
    }
}

/// Renames the shared pane in the layouts of `before` while BRYN is the current world, and checks
/// that ARIA has its lines under the new name.
fn shared_pane_follows(
    before: [(&str, &str, &str, &str); 2],
    after: [(&str, &str, &str, &str); 2],
) {
    let rig = Rig::with_config(shared("1", &before));
    rig.line_in(ARIA, "[Public] Ann: yo", &["chan-public"]);
    rig.focus(ARIA);
    let pane = rig.pane("main-2");
    rig.focus(BRYN);
    configure(&rig, shared("2", &after));
    rig.focus(ARIA);
    assert_eq!(rig.pane("channels"), pane);
    assert_eq!(texts(&rig, pane), ["[Public] Ann: yo"]);
}

#[test]
fn a_shared_pane_follows_a_rename_of_a_layout_that_is_not_current() {
    shared_pane_follows(
        [
            (ARIA, "mine", "v1", "main-2"),
            (BRYN, "theirs", "t1", "side"),
        ],
        [
            (ARIA, "mine", "v2", "channels"),
            (BRYN, "theirs", "t1", "side"),
        ],
    );
}

#[test]
fn two_layouts_with_the_same_rename_swap_a_shared_pane_one_time() {
    shared_pane_follows(
        [
            (ARIA, "mine", "v1", "main-2"),
            (BRYN, "other", "v1", "main-2"),
        ],
        [
            (ARIA, "mine", "v2", "channels"),
            (BRYN, "other", "v2", "channels"),
        ],
    );
}

#[test]
fn a_shared_pane_moves_one_time_when_a_layout_has_one_more_rename() {
    let rig = Rig::with_config(shared(
        "1",
        &[
            (ARIA, "mine", "v1", "main-2"),
            (BRYN, "other", "v1", "main-2"),
        ],
    ));
    rig.line_in(ARIA, "[Public] Ann: yo", &["chan-public"]);
    let mut next = shared(
        "2",
        &[
            (ARIA, "mine", "v2", "channels"),
            (BRYN, "other", "v2", "channels"),
        ],
    );
    let more = [("main-2", "channels"), ("scratch", "notes")];
    next.world_layouts[1].steps[0].renames = step("v1", "v2", &more).renames;
    configure(&rig, next);
    for world in [ARIA, BRYN] {
        rig.focus(world);
        assert_eq!(texts(&rig, rig.pane("channels")), ["[Public] Ann: yo"]);
    }
}

#[test]
fn a_shared_pane_moves_one_time_over_two_configurations() {
    let on = |hash, aria: (&str, &str), bryn: (&str, &str)| {
        let aria = (ARIA, "mine", aria.0, aria.1);
        shared(hash, &[aria, (BRYN, "other", bryn.0, bryn.1)])
    };
    let rig = Rig::with_config(on("1", ("v1", "main-2"), ("v1", "main-2")));
    rig.line_in(ARIA, "[Public] Ann: yo", &["chan-public"]);
    configure(&rig, on("2", ("v2", "channels"), ("v1", "main-2")));
    configure(&rig, on("3", ("v2", "channels"), ("v2", "channels")));
    for world in [ARIA, BRYN] {
        rig.focus(world);
        assert_eq!(texts(&rig, rig.pane("channels")), ["[Public] Ann: yo"]);
    }
}

#[test]
fn a_shared_pane_follows_a_save_under_a_new_name() {
    let rig = Rig::with_config(shared(
        "1",
        &[
            (ARIA, "aaa", "a1", "main-2"),
            (BRYN, "mine", "v1", "main-2"),
        ],
    ));
    rig.line_in(ARIA, "[Public] Ann: yo", &["chan-public"]);
    let mut next = shared(
        "2",
        &[
            (ARIA, "aaa", "a1", "main-2"),
            (BRYN, "night", "n1", "channels"),
        ],
    );
    next.world_layouts[1].steps = vec![step("", "n1", &[("main-2", "channels")])];
    configure(&rig, next);
    rig.focus(BRYN);
    assert_eq!(texts(&rig, rig.pane("channels")), ["[Public] Ann: yo"]);
}

/// A client with one line in the shared pane `main-2` of the layouts `mine` of ARIA and `other` of
/// BRYN, where ARIA is the current world.
fn shared_by_two() -> Rig {
    let rig = Rig::with_config(shared(
        "1",
        &[
            (ARIA, "mine", "v1", "main-2"),
            (BRYN, "other", "v1", "main-2"),
        ],
    ));
    rig.line_in(ARIA, "[Public] Ann: yo", &["chan-public"]);
    rig.focus(ARIA);
    rig
}

#[test]
fn the_same_rename_in_a_second_layout_joins_the_shared_pane() {
    let rig = shared_by_two();
    for world in [ARIA, BRYN] {
        rig.focus(world);
        rig.run(Command::BlockRename("main-2 channels".to_owned()));
        rig.port.feed(Input::LayoutSaved(Ok(None)));
    }
    for world in [ARIA, BRYN] {
        rig.focus(world);
        assert_eq!(texts(&rig, rig.pane("channels")), ["[Public] Ann: yo"]);
    }
}

#[test]
fn an_edit_with_no_save_leaves_the_shared_pane_that_it_joined() {
    let rig = shared_by_two();
    rig.run(Command::BlockRename("main-2 channels".to_owned()));
    rig.port.feed(Input::LayoutSaved(Ok(None)));
    rig.focus(BRYN);
    let edit = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    let layout = renamed(&rig.layout(), "main-2", "channels");
    rig.core
        .show_edit(edit, layout, vec![(block("main-2"), block("channels"))]);
    rig.core.end_edit(edit, false);
    rig.focus(ARIA);
    assert_eq!(texts(&rig, rig.pane("channels")), ["[Public] Ann: yo"]);
}

#[test]
fn an_edit_with_no_save_gives_a_shared_pane_its_lines_back() {
    let rig = shared_by_two();
    let edit = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    let layout = renamed(&rig.layout(), "main-2", "channels");
    rig.core
        .show_edit(edit, layout, vec![(block("main-2"), block("channels"))]);
    rig.line_in(BRYN, "[Public] Bob: hi", &["chan-public"]);
    rig.core.end_edit(edit, false);
    assert_eq!(texts(&rig, rig.pane("main-2")), ["[Public] Ann: yo"]);
}

#[test]
fn a_world_that_left_by_a_save_as_takes_the_rename_when_it_returns() {
    let (rig, pane) = two_worlds();
    rig.focus(BRYN);
    rig.run(Command::LayoutSave("night".to_owned()));
    let saved = |version: &str| Input::LayoutSaved(Ok(LayoutVersion::named(version.to_owned())));
    rig.port.feed(saved("n1"));
    let away = [
        (ARIA, "mine", "v1", "main-2"),
        (BRYN, "night", "n1", "main-2"),
    ];
    configure(&rig, entries("2", &away));
    rig.focus(ARIA);
    rig.run(Command::BlockRename("main-2 channels".to_owned()));
    rig.port.feed(saved("v2"));
    let back = [
        (ARIA, "mine", "v2", "channels"),
        (BRYN, "mine", "v2", "channels"),
    ];
    // The client drops the answer to the call that it made before the last save.
    configure(&rig, entries("2", &away));
    configure(&rig, entries("3", &back));
    rig.focus(BRYN);
    assert_eq!(rig.pane("channels"), pane);
    assert_eq!(texts(&rig, pane), ["[Public] Bob: hi"]);
}
