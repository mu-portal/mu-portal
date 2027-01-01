//! The order of the saves and the choices of a layout, the version that each save names, and the
//! configuration that waits for them.

mod support;

use mu_client::{ClientEvent, LayoutVersion};
use mu_model::{Command, EditKind, Effect, Input, LayoutError, Level};
use mu_proto::{GetClientConfigResponse, NamedLayout};
use support::{ARIA, BRYN, Rig, down, plan, reply, world_layout};

/// The lines of the player layout `mine`.
const MINE: &[&str] = &["output", "tabs above main", "editor below main"];

fn version(text: &str) -> Option<LayoutVersion> {
    LayoutVersion::named(text.to_owned())
}

/// A configuration with the revision `revision`, whose layout is `name` of `lines` with the
/// version `version`.
fn config(revision: &str, name: &str, lines: &[&str], version: &str) -> GetClientConfigResponse {
    GetClientConfigResponse {
        layout_name: name.to_owned(),
        layout: plan(lines, &[]).into(),
        layout_version: version.to_owned(),
        ..reply(revision)
    }
}

/// A core that shows the player layout `mine` with the version `v1`.
fn on_mine() -> Rig {
    Rig::with_config(config("1", "mine", MINE, "v1"))
}

/// The entry of the world `key` that names the layout `name` of `lines` with `version`.
fn entry(key: &str, name: &str, lines: &[&str], version: &str) -> NamedLayout {
    NamedLayout {
        version: version.to_owned(),
        ..world_layout(key, name, lines)
    }
}

/// What one effect asks the server for.
#[derive(Clone, Debug, PartialEq, Eq)]
enum Asked {
    /// A save: the name, the lines and the base.
    Save(String, Vec<String>, Option<LayoutVersion>),
    /// A choice of a name.
    Use(Option<String>),
    Config,
    Wait,
}

fn save(name: &str, lines: &[&str], base: &str) -> Asked {
    let lines = lines.iter().map(ToString::to_string).collect();
    Asked::Save(name.to_owned(), lines, version(base))
}

fn choice(name: &str) -> Asked {
    Asked::Use(Some(name.to_owned()))
}

/// What the core asks the server for since the last call.
fn asked(rig: &Rig) -> Vec<Asked> {
    let effects = rig.take().0.into_iter();
    effects
        .map(|effect| match effect {
            Effect::SaveLayout {
                name, plan, base, ..
            } => Asked::Save(name, plan.place, base),
            Effect::UseLayout { name, .. } => Asked::Use(name),
            Effect::FetchConfig { .. } => Asked::Config,
            Effect::RetryConfig { .. } => Asked::Wait,
            other => panic!("{other:?}"),
        })
        .collect()
}

fn hide(rig: &Rig, name: &str) {
    rig.run(Command::PaneHide(name.to_owned()));
}

fn place(rig: &Rig, sentence: &str) {
    rig.run(Command::Place(sentence.to_owned()));
}

fn choose(rig: &Rig, name: &str) {
    rig.run(Command::LayoutUse(name.to_owned()));
}

/// The server took the save that is out, and wrote `text` as the version.
fn saved(rig: &Rig, text: &str) {
    rig.port.feed(Input::LayoutSaved(Ok(version(text))));
}

/// The server took the choice that is out.
fn chosen(rig: &Rig) {
    rig.port.feed(Input::LayoutSaved(Ok(None)));
}

/// The server refuses the save that is out, because the file has the version `existing`, or
/// because no file exists for an empty text.
fn conflict(rig: &Rig, existing: &str) {
    rig.port.feed(Input::LayoutSaved(Err(LayoutError::Conflict {
        existing: version(existing),
        reason: "the layout mine is gone, so nothing is saved".to_owned(),
    })));
}

fn fail(rig: &Rig, reason: &str) {
    rig.port.feed(Input::LayoutSaved(Err(LayoutError::Failed(
        reason.to_owned(),
    ))));
}

#[test]
fn a_failure_with_no_write_out_shows_as_a_warning() {
    let rig = Rig::new();
    rig.take();

    fail(&rig, "the disk is full");

    let warnings = warnings(&rig);
    assert!(
        warnings
            .iter()
            .any(|text| text.contains("the disk is full")),
        "{warnings:?}"
    );
}

/// The watch gives the store hash of the configuration with the revision `revision`.
fn announce(rig: &Rig, revision: &str) {
    rig.feed(ClientEvent::StoreHash(reply(revision).store_hash.into()));
}

fn configure(rig: &Rig, config: GetClientConfigResponse) {
    rig.port.feed(Input::Config(Ok(Box::new(config))));
}

/// The lines of the layout on the screen.
fn lines(rig: &Rig) -> Vec<String> {
    rig.layout().lines()
}

fn warnings(rig: &Rig) -> Vec<String> {
    rig.notices(ARIA, Level::Warning)
}

const CHANGED_FIRST: &str =
    "the layout mine changed on the server first, so this change is not saved";
const LAPTOP_EXISTS: &str =
    "a layout named laptop exists. Do the same again to replace it, or use /layout-save <name>";

/// The lines of the built-in layout.
const DEFAULT: &[&str] = &[
    "output",
    "tabs above main",
    "editor below main",
    "statusline below editor",
];
/// The lines of the built-in layout with no tabs.
const NO_TABS: &[&str] = &["output", "editor below main", "statusline below editor"];
/// The lines of the built-in layout with no statusline.
const NO_STATUSLINE: &[&str] = &["output", "tabs above main", "editor below main"];

// The order of the writes.

#[test]
fn two_quick_changes_go_one_after_the_other() {
    let rig = on_mine();
    hide(&rig, "tabs");
    place(&rig, "output as side right of main");
    let both = [
        "output",
        "editor below main",
        "output as side right of main",
    ];
    assert_eq!(asked(&rig), [save("mine", &both[..2], "v1")]);
    assert_eq!(lines(&rig), both);
    saved(&rig, "v2");
    assert_eq!(asked(&rig), [save("mine", &both, "v2")]);
}

#[test]
fn a_rename_of_the_device_names_the_next_saved_layout() {
    let rig = Rig::new();
    rig.feed(ClientEvent::DeviceName("desk".to_owned()));
    // A reply from before the rename still holds the old name.
    announce(&rig, "1");
    configure(
        &rig,
        GetClientConfigResponse {
            device_name: "laptop".to_owned(),
            ..reply("1")
        },
    );
    hide(&rig, "tabs");
    assert_eq!(asked(&rig), [save("desk", NO_TABS, "")]);
}

#[test]
fn two_quick_changes_of_a_built_in_layout() {
    let rig = Rig::new();
    hide(&rig, "tabs");
    hide(&rig, "statusline");
    assert_eq!(asked(&rig), [save("laptop", NO_TABS, "")]);
    saved(&rig, "v1");
    assert_eq!(asked(&rig), [save("laptop", &NO_TABS[..2], "v1")]);
    saved(&rig, "v2");
    assert_eq!(warnings(&rig), [""; 0]);
}

#[test]
fn a_choice_goes_after_a_change() {
    let rig = on_mine();
    hide(&rig, "tabs");
    choose(&rig, "default");
    assert_eq!(
        asked(&rig),
        [save("mine", &["output", "editor below main"], "v1")]
    );
    saved(&rig, "v2");
    assert_eq!(asked(&rig), [choice("default")]);
}

#[test]
fn a_change_in_another_world_keeps_the_first_one() {
    let rig = Rig::with_config(GetClientConfigResponse {
        world_layouts: [ARIA, BRYN]
            .map(|world| entry(world, "mine", MINE, "v1"))
            .to_vec(),
        ..reply("1")
    });
    hide(&rig, "tabs");
    rig.focus(BRYN);
    place(&rig, "output as side right of main");
    assert_eq!(
        asked(&rig),
        [save("mine", &["output", "editor below main"], "v1")]
    );
    saved(&rig, "v2");
    let both = [
        "output",
        "editor below main",
        "output as side right of main",
    ];
    assert_eq!(asked(&rig), [save("mine", &both, "v2")]);
}

#[test]
fn a_focus_move_keeps_the_base_of_a_waiting_save() {
    let rig = Rig::with_config(GetClientConfigResponse {
        world_layouts: vec![
            entry(ARIA, "mine", MINE, "v1"),
            entry(BRYN, "other", MINE, "o1"),
        ],
        ..reply("1")
    });
    hide(&rig, "tabs");
    place(&rig, "output as side right of main");
    rig.focus(BRYN);
    asked(&rig);
    saved(&rig, "v2");
    let both = [
        "output",
        "editor below main",
        "output as side right of main",
    ];
    assert_eq!(asked(&rig), [save("mine", &both, "v2")]);
}

#[test]
fn a_bad_layout_keeps_the_known_version() {
    let rig = on_mine();
    announce(&rig, "2");
    // The client cannot read the layout, so the screen keeps the content of `v1`.
    configure(&rig, config("2", "mine", &["bogus"], "v2"));
    assert_eq!(lines(&rig), MINE);
    asked(&rig);
    hide(&rig, "tabs");
    assert_eq!(
        asked(&rig),
        [save("mine", &["output", "editor below main"], "v1")]
    );
}

#[test]
fn a_layout_that_stays_after_a_bad_one_takes_the_content_of_its_entry() {
    let rig = on_mine();
    announce(&rig, "2");
    let newer = ["output", "editor below main"];
    configure(
        &rig,
        GetClientConfigResponse {
            world_layouts: vec![entry(BRYN, "mine", &newer, "v2")],
            ..config("2", "other", &["bogus"], "o1")
        },
    );
    // The field `layout` keeps the name `mine`, and `v2` is now the version of that name.
    assert_eq!(lines(&rig), newer);
}

#[test]
fn a_save_while_an_edit_runs_stays_after_the_edit() {
    let rig = on_mine();
    let edit = rig.core.begin_edit(EditKind::Drag).expect("an edit");
    hide(&rig, "tabs");
    rig.core.end_edit(edit, false);
    assert_eq!(lines(&rig), ["output", "editor below main"]);
}

// The configuration waits for the writes.

#[test]
fn a_configuration_waits_for_the_second_save() {
    let rig = on_mine();
    hide(&rig, "tabs");
    place(&rig, "output as side right of main");
    let both = lines(&rig);
    saved(&rig, "v2");
    asked(&rig);
    announce(&rig, "2");
    assert_eq!((asked(&rig), lines(&rig)), (vec![], both.clone()));
    saved(&rig, "v3");
    assert_eq!((asked(&rig), lines(&rig)), (vec![Asked::Config], both));
}

#[test]
fn a_configuration_from_before_a_save_does_not_apply() {
    let rig = on_mine();
    announce(&rig, "2");
    assert_eq!(asked(&rig), [Asked::Config]);
    hide(&rig, "tabs");
    saved(&rig, "v2");
    asked(&rig);
    // The server made this reply before the save.
    configure(&rig, config("2", "mine", MINE, "v1"));
    assert_eq!(
        (asked(&rig), lines(&rig)),
        (
            vec![Asked::Config],
            vec!["output".to_owned(), "editor below main".to_owned()]
        )
    );
}

#[test]
fn a_failed_configuration_while_a_save_runs_gives_no_notice() {
    let rig = on_mine();
    announce(&rig, "2");
    hide(&rig, "tabs");
    asked(&rig);
    rig.port.feed(Input::Config(Err(down())));
    assert_eq!(
        (asked(&rig), rig.notices(ARIA, Level::Error)),
        (vec![], vec![])
    );
    saved(&rig, "v2");
    assert_eq!(asked(&rig), [Asked::Config]);
}

#[test]
fn the_end_of_a_wait_while_a_save_runs_starts_no_call() {
    let rig = on_mine();
    announce(&rig, "2");
    rig.port.feed(Input::Config(Err(down())));
    assert_eq!(asked(&rig), [Asked::Config, Asked::Wait]);
    hide(&rig, "tabs");
    asked(&rig);
    rig.port.feed(Input::RetryConfig);
    assert_eq!(asked(&rig), []);
    saved(&rig, "v2");
    assert_eq!(asked(&rig), [Asked::Config]);
}

#[test]
fn a_change_that_came_back_leaves_the_screen() {
    let rig = on_mine();
    announce(&rig, "1");
    hide(&rig, "tabs");
    saved(&rig, "v2");
    // Another device saved the content from before the change, so the hash and the revision are
    // the old ones again.
    announce(&rig, "2");
    announce(&rig, "1");
    configure(&rig, config("1", "mine", MINE, "v1"));
    assert_eq!(lines(&rig), MINE);
}

#[test]
fn a_new_hash_after_a_save_asks_again() {
    let rig = on_mine();
    announce(&rig, "1");
    hide(&rig, "tabs");
    saved(&rig, "v2");
    asked(&rig);
    // The reply holds the hash of the save, which the watch did not give yet, so it does not
    // apply. The watch then gives a hash, also the one of the last applied configuration.
    configure(
        &rig,
        config("2", "mine", &["output", "editor below main"], "v2"),
    );
    assert_eq!(asked(&rig), []);
    announce(&rig, "1");
    assert_eq!(asked(&rig), [Asked::Config]);
}

#[test]
fn a_failed_configuration_after_a_save_is_asked_again() {
    let rig = on_mine();
    announce(&rig, "1");
    hide(&rig, "tabs");
    saved(&rig, "v2");
    asked(&rig);
    rig.port.feed(Input::Config(Err(down())));
    assert_eq!(asked(&rig), [Asked::Wait]);
    rig.port.feed(Input::RetryConfig);
    assert_eq!(asked(&rig), [Asked::Config]);
}

#[test]
fn a_configuration_with_no_save_applies_at_once() {
    let rig = on_mine();
    announce(&rig, "2");
    assert_eq!(asked(&rig), [Asked::Config]);
    let newer = ["output", "editor below main"];
    configure(&rig, config("2", "mine", &newer, "v2"));
    assert_eq!(lines(&rig), newer);
}

// A write that the server does not take.

#[test]
fn an_older_layout_is_not_saved() {
    let rig = on_mine();
    hide(&rig, "tabs");
    asked(&rig);
    conflict(&rig, "v9");
    assert_eq!(warnings(&rig), [CHANGED_FIRST]);
    assert_eq!(lines(&rig), MINE);
    assert_eq!(asked(&rig), [Asked::Config]);
}

#[test]
fn a_gone_layout_is_not_saved() {
    let rig = on_mine();
    hide(&rig, "tabs");
    conflict(&rig, "");
    assert_eq!(
        warnings(&rig),
        [
            "the server did not take the change of the layout: the layout mine is gone, so nothing is saved"
        ]
    );
    assert_eq!(lines(&rig), MINE);
}

#[test]
fn a_refusal_drops_the_saves_and_sends_the_choices() {
    let rig = on_mine();
    hide(&rig, "tabs");
    place(&rig, "output as side right of main");
    choose(&rig, "bare");
    asked(&rig);
    conflict(&rig, "v9");
    assert_eq!(asked(&rig), [choice("bare")]);
    assert_eq!(warnings(&rig), [CHANGED_FIRST]);
    chosen(&rig);
    assert_eq!(asked(&rig), [Asked::Config]);
}

#[test]
fn a_refusal_keeps_the_save_that_the_server_took() {
    let rig = on_mine();
    hide(&rig, "tabs");
    saved(&rig, "v2");
    asked(&rig);
    place(&rig, "output as side right of main");
    fail(&rig, "the disk is full");
    assert_eq!(lines(&rig), ["output", "editor below main"]);
    assert_eq!(
        warnings(&rig),
        ["the server did not take the change of the layout: the disk is full"]
    );
}

#[test]
fn a_refused_choice_keeps_the_screen_and_the_saves() {
    let rig = on_mine();
    choose(&rig, "evenig");
    hide(&rig, "tabs");
    assert_eq!(asked(&rig), [choice("evenig")]);
    fail(&rig, "no good layout is named \"evenig\"");
    let changed = ["output", "editor below main"];
    assert_eq!(asked(&rig), [save("mine", &changed, "v1")]);
    assert_eq!(lines(&rig), changed);
    assert_eq!(
        warnings(&rig),
        ["the server did not take the change of the layout: no good layout is named \"evenig\""]
    );
}

#[test]
fn a_change_before_the_next_configuration_names_the_old_version() {
    let rig = on_mine();
    hide(&rig, "tabs");
    conflict(&rig, "v9");
    asked(&rig);
    // The screen still shows the content of `v1`.
    hide(&rig, "tabs");
    assert_eq!(
        asked(&rig),
        [save("mine", &["output", "editor below main"], "v1")]
    );
    conflict(&rig, "v9");
    assert_eq!(warnings(&rig), [CHANGED_FIRST; 2]);
}

#[test]
fn a_taken_name_with_another_world_in_focus() {
    let rig = Rig::with_config(GetClientConfigResponse {
        world_layouts: vec![entry(BRYN, "other", MINE, "o1")],
        ..reply("1")
    });
    hide(&rig, "tabs");
    rig.focus(BRYN);
    conflict(&rig, "v9");
    assert_eq!(rig.notices(BRYN, Level::Warning), [LAPTOP_EXISTS]);
}

#[test]
fn a_taken_name_ends_arrange_mode_with_a_warning() {
    let rig = Rig::new();
    let before = rig.layout();
    let edit = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    rig.core
        .show_edit(edit, support::with_side(&before), Vec::new());
    rig.core.end_edit(edit, true);
    conflict(&rig, "v9");
    let snapshot = rig.snapshot();
    assert_eq!((snapshot.edit, snapshot.layout.layout), (None, before));
    assert_eq!(warnings(&rig), [LAPTOP_EXISTS]);
}

// The confirmation.

/// A core that warned that the layout `laptop` exists with the version `v9`, after a change that
/// took the tabs off the built-in layout.
fn warned() -> Rig {
    let rig = Rig::new();
    hide(&rig, "tabs");
    assert_eq!(asked(&rig), [save("laptop", NO_TABS, "")]);
    conflict(&rig, "v9");
    assert_eq!(warnings(&rig), [LAPTOP_EXISTS]);
    asked(&rig);
    rig
}

#[test]
fn the_same_save_again_names_the_existing_version() {
    let rig = warned();
    hide(&rig, "tabs");
    assert_eq!(asked(&rig), [save("laptop", NO_TABS, "v9")]);
}

#[test]
fn another_content_asks_again() {
    let rig = warned();
    hide(&rig, "statusline");
    assert_eq!(asked(&rig), [save("laptop", NO_STATUSLINE, "")]);
    conflict(&rig, "v9");
    assert_eq!(warnings(&rig), [LAPTOP_EXISTS; 2]);
}

#[test]
fn a_save_under_a_taken_name_shows_the_old_layout_again() {
    let rig = Rig::new();
    rig.run(Command::LayoutSave("evening".to_owned()));
    assert_eq!(rig.snapshot().layout.name, "evening");
    conflict(&rig, "v9");
    assert_eq!(rig.snapshot().layout.name, "default");
    assert_eq!(lines(&rig), DEFAULT);
}

#[test]
fn another_name_asks_again() {
    let rig = Rig::new();
    let save_as = |name: &str| rig.run(Command::LayoutSave(name.to_owned()));
    save_as("evening");
    conflict(&rig, "v9");
    asked(&rig);
    save_as("morning");
    assert_eq!(asked(&rig), [save("morning", DEFAULT, "")]);
    conflict(&rig, "v9");
    asked(&rig);
    // The save of the other name ended the confirmation of the first one.
    save_as("evening");
    assert_eq!(asked(&rig), [save("evening", DEFAULT, "")]);
}

#[test]
fn a_choice_in_between_asks_again() {
    let rig = warned();
    choose(&rig, "default");
    chosen(&rig);
    asked(&rig);
    hide(&rig, "tabs");
    assert_eq!(asked(&rig), [save("laptop", NO_TABS, "")]);
    conflict(&rig, "v9");
    assert_eq!(warnings(&rig), [LAPTOP_EXISTS; 2]);
}

#[test]
fn a_save_that_waits_at_the_warning_does_not_count() {
    let rig = Rig::new();
    hide(&rig, "tabs");
    hide(&rig, "statusline");
    assert_eq!(asked(&rig), [save("laptop", NO_TABS, "")]);
    conflict(&rig, "v9");
    assert_eq!(warnings(&rig), [LAPTOP_EXISTS]);
    asked(&rig);
    hide(&rig, "tabs");
    assert_eq!(asked(&rig), [save("laptop", NO_TABS, "v9")]);
}

#[test]
fn a_choice_that_waits_at_the_warning_asks_again() {
    let rig = Rig::new();
    hide(&rig, "tabs");
    choose(&rig, "default");
    assert_eq!(asked(&rig), [save("laptop", NO_TABS, "")]);
    conflict(&rig, "v9");
    assert_eq!(warnings(&rig), [LAPTOP_EXISTS]);
    assert_eq!(asked(&rig), [choice("default")]);
    chosen(&rig);
    asked(&rig);
    hide(&rig, "tabs");
    assert_eq!(asked(&rig), [save("laptop", NO_TABS, "")]);
    conflict(&rig, "v9");
    assert_eq!(warnings(&rig), [LAPTOP_EXISTS; 2]);
}

#[test]
fn a_new_version_of_the_existing_layout_asks_again() {
    let rig = warned();
    hide(&rig, "tabs");
    conflict(&rig, "v10");
    assert_eq!(warnings(&rig), [LAPTOP_EXISTS; 2]);
    asked(&rig);
    hide(&rig, "tabs");
    assert_eq!(asked(&rig), [save("laptop", NO_TABS, "v10")]);
}

#[test]
fn a_taken_name_that_another_world_uses_asks() {
    // The core knows the version of `laptop` from the entry of the other world.
    let rig = Rig::with_config(GetClientConfigResponse {
        world_layouts: vec![entry(BRYN, "laptop", MINE, "v9")],
        ..reply("1")
    });
    hide(&rig, "tabs");
    assert_eq!(asked(&rig), [save("laptop", NO_TABS, "")]);
    conflict(&rig, "v9");
    assert_eq!(warnings(&rig), [LAPTOP_EXISTS]);
}

#[test]
fn a_replaced_layout_shows_in_each_world_that_uses_it() {
    let rig = Rig::with_config(GetClientConfigResponse {
        world_layouts: vec![entry(BRYN, "laptop", MINE, "v9")],
        ..reply("1")
    });
    hide(&rig, "tabs");
    conflict(&rig, "v9");
    hide(&rig, "tabs");
    saved(&rig, "v10");
    asked(&rig);
    rig.focus(BRYN);
    hide(&rig, "statusline");
    assert_eq!(asked(&rig), [save("laptop", &NO_TABS[..2], "v10")]);
}

#[test]
fn a_taken_name_that_was_on_the_screen_asks() {
    let rig = Rig::with_config(config("1", "laptop", MINE, "v9"));
    choose(&rig, "default");
    chosen(&rig);
    announce(&rig, "2");
    configure(&rig, config("2", "default", DEFAULT, ""));
    asked(&rig);
    hide(&rig, "tabs");
    assert_eq!(asked(&rig), [save("laptop", NO_TABS, "")]);
    conflict(&rig, "v9");
    assert_eq!(warnings(&rig), [LAPTOP_EXISTS]);
}

#[test]
fn a_save_under_the_name_on_the_screen_asks_nothing() {
    let rig = on_mine();
    rig.run(Command::LayoutSave("mine".to_owned()));
    assert_eq!(asked(&rig), [save("mine", MINE, "v1")]);
    saved(&rig, "v1");
    assert_eq!(warnings(&rig), [""; 0]);
}

#[test]
fn an_own_rename_is_not_applied_twice() {
    let rig = on_mine();
    rig.line(ARIA, "one");
    let pane = rig.pane("main");
    let edit = rig.core.begin_edit(EditKind::Arrange).expect("an edit");
    let layout = rig
        .layout()
        .apply(mu_config::layout::Change::Rename(
            support::block("main"),
            support::block("game"),
        ))
        .expect("a rename")
        .layout;
    let renames = vec![(support::block("main"), support::block("game"))];
    rig.core.show_edit(edit, layout.clone(), renames.clone());
    rig.core.end_edit(edit, true);
    let sent = rig.take().0.into_iter().find_map(|effect| match effect {
        Effect::SaveLayout { renames, .. } => Some(renames),
        _ => None,
    });
    assert_eq!(sent, Some(renames));
    saved(&rig, "v2");
    let mut next = config("2", "mine", &[], "v2");
    next.layout = mu_model::plan_message(layout.file()).into();
    next.layout_steps = vec![mu_proto::LayoutStep {
        started_from: "mine".to_owned(),
        version_before: "v1".to_owned(),
        version: "v2".to_owned(),
        renames: vec![mu_proto::Rename {
            from: "main".to_owned(),
            to: "game".to_owned(),
            ..Default::default()
        }],
        ..Default::default()
    }];
    announce(&rig, "2");
    configure(&rig, next);
    assert_eq!(rig.layout(), layout);
    assert_eq!(rig.pane("game"), pane);
}
