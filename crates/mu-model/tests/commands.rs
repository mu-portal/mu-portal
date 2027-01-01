//! The texts that run a command or go to a world, and the matches of a command.

mod support;

use mu_config::Kind;
use mu_model::{Arg, ArgKind, Effect, EntryCall, EntryInfo, Input, Level, Sent, Setup};
use support::{ARIA, BRYN, Rig, grouped, id, named, notice};

/// A core whose client has the commands `names`, with no argument.
fn with_entries(names: &[&str]) -> Rig {
    let rig = Rig::new();
    let entries = names.iter().map(|name| EntryInfo {
        name: (*name).to_owned(),
        arg: None,
        no_command: None,
    });
    rig.core.add_entries(entries.collect());
    rig
}

/// The texts of the matches of `text` with the cursor at `cursor`.
fn matches(rig: &Rig, text: &str, cursor: u32) -> Option<Vec<String>> {
    let matches = rig.core.matches(text.to_owned(), cursor)?;
    Some(matches.found.into_iter().map(|each| each.text).collect())
}

#[test]
fn a_whole_name_before_a_longer_name() {
    // The client names the longer entry first, so only the rank puts the whole name first.
    let rig = with_entries(&["layout-use-world", "layout-use"]);
    let found = rig
        .core
        .matches("/layout-use".to_owned(), 11)
        .unwrap()
        .found;
    let first = found
        .first()
        .map(|each| (each.text.as_str(), each.after.as_str()));
    assert_eq!(first, Some(("layout-use", " ")));
}

#[test]
fn a_line_goes_to_the_world_in_focus() {
    let rig = Rig::new();
    assert_eq!(rig.send("look"), Sent::Taken);
    let sends: Vec<(String, String)> = rig
        .take()
        .0
        .iter()
        .filter_map(|effect| match effect {
            Effect::Send(send) => Some((send.world().name().to_owned(), send.text().to_owned())),
            _ => None,
        })
        .collect();
    assert_eq!(sends, [(ARIA.to_owned(), "look".to_owned())]);
    assert_eq!(rig.core.history(id(ARIA), None), ["look"]);
}

#[test]
fn a_line_goes_to_the_world_of_its_editor() {
    let rig = Rig::new();
    rig.focus(BRYN);
    assert_eq!(rig.send_for(Some(ARIA), "look"), Sent::Taken);
    let sent = support::send_of(&rig.take().0).map(|send| send.world().clone());
    assert_eq!(
        (sent, rig.core.history(id(BRYN), None)),
        (Some(named(ARIA)), vec![])
    );
}

#[test]
fn a_line_of_a_world_that_left_the_list_is_refused() {
    let rig = Rig::new();
    rig.list(&[BRYN]);
    assert_eq!(
        (rig.send_for(Some(ARIA), "look"), rig.alert()),
        (
            Sent::Refused,
            Some(notice(
                Level::Warning,
                "no world is named alpha/aria, so the line goes nowhere"
            ))
        )
    );
}

#[test]
fn a_command_with_no_world_is_for_the_world_of_its_editor() {
    let rig = Rig::new();
    rig.focus(BRYN);
    rig.take();
    assert_eq!(rig.send_for(Some(ARIA), "/world-connect"), Sent::Taken);
    let world = named(ARIA);
    assert_eq!(rig.take().0, [Effect::Connect { world }]);
}

#[test]
fn a_shared_command_runs() {
    let rig = Rig::new();
    assert_eq!(
        (rig.send("/world-switch beta/bryn"), rig.snapshot().focus),
        (Sent::Taken, Some(id(BRYN)))
    );
}

#[test]
fn a_place_for_world_switch() {
    let rig = Rig::new();
    assert_eq!(
        (
            rig.send("/world-switch 2"),
            rig.snapshot().focus,
            rig.alert()
        ),
        (Sent::Taken, Some(id(BRYN)), None)
    );
}

#[test]
fn a_digit_for_another_command() {
    let rig = Rig::new();
    rig.take();
    assert_eq!(
        (rig.send("/world-connect 2"), rig.alert(), rig.take().0),
        (
            Sent::Refused,
            Some(notice(Level::Warning, "no world is named 2")),
            vec![]
        )
    );
}

/// A core whose client has the command `list`, which takes a world or all worlds.
fn with_a_list() -> Rig {
    let rig = Rig::new();
    let kind = ArgKind::WorldOrAll;
    rig.core.add_entries(vec![EntryInfo {
        name: "list".to_owned(),
        arg: Some(Arg {
            kind,
            required: false,
        }),
        no_command: None,
    }]);
    rig
}

#[test]
fn a_command_for_a_world_or_all_worlds() {
    let rig = with_a_list();
    for (text, arg) in [
        ("/list", None),
        ("/list *", Some("*")),
        ("/list beta/bryn", Some(BRYN)),
    ] {
        let call = EntryCall {
            name: "list".to_owned(),
            arg: arg.map(str::to_owned),
        };
        assert_eq!(rig.send(text), Sent::Entry(call));
    }
    assert_eq!(rig.send("/list nobody"), Sent::Refused);
    let warning = notice(Level::Warning, "no world is named nobody");
    assert_eq!(rig.alert(), Some(warning));
}

#[test]
fn the_matches_of_a_world_or_all_worlds() {
    let rig = with_a_list();
    let found = matches(&rig, "/list ", 6).unwrap();
    assert_eq!(found, [ARIA, BRYN, "*"]);
}

#[test]
fn the_id_of_a_world_by_its_name() {
    let rig = Rig::new();
    assert_eq!(rig.core.world_named(BRYN.to_owned()), Some(id(BRYN)));
    assert_eq!(rig.alert(), None);
    rig.list(&[ARIA]);
    assert_eq!(rig.core.world_named(BRYN.to_owned()), None);
    let warning = notice(Level::Warning, "no world is named beta/bryn");
    assert_eq!(rig.alert(), Some(warning));
}

#[test]
fn a_word_after_the_name_of_a_world_does_not_show() {
    let rig = Rig::new();
    rig.take();
    assert_eq!(
        (
            rig.send("/world-connect alpha/aria s3cret"),
            rig.alert(),
            rig.take().0
        ),
        (
            Sent::Refused,
            Some(notice(Level::Warning, "no world has a name with a space")),
            vec![]
        )
    );
}

#[test]
fn a_switch_to_a_name_with_a_space_names_the_text() {
    let rig = Rig::new();
    rig.take();
    assert_eq!(
        (rig.send("/world-switch gamma gil"), rig.alert()),
        (
            Sent::Refused,
            Some(notice(Level::Warning, "no world is named gamma gil"))
        )
    );
}

#[test]
fn an_unknown_command_is_refused() {
    let rig = Rig::new();
    assert_eq!(
        (rig.send("/nosuch"), rig.alert()),
        (
            Sent::Refused,
            Some(notice(Level::Warning, "unknown command /nosuch"))
        )
    );
}

#[test]
fn a_line_with_no_world_is_refused() {
    let rig = Rig::of(Setup::new(Kind::Tui));
    rig.port.feed(Input::Listed(Ok(Vec::new())));
    let sent = rig.send("look");
    let alert = rig.alert().expect("a warning");
    assert_eq!((sent, alert.level), (Sent::Refused, Level::Warning));
    assert!(alert.text.contains("the line goes nowhere"), "{alert:?}");
}

#[test]
fn an_entry_of_the_client_comes_back() {
    let rig = with_entries(&["scroll-top"]);
    let call = EntryCall {
        name: "scroll-top".to_owned(),
        arg: None,
    };
    assert_eq!(rig.send("/scroll-top"), Sent::Entry(call));
}

#[test]
fn an_entry_of_the_client_takes_no_argument() {
    let rig = with_entries(&["scroll-top"]);
    assert_eq!(
        (rig.send("/scroll-top 3"), rig.alert()),
        (
            Sent::Refused,
            Some(notice(Level::Warning, "/scroll-top takes no argument"))
        )
    );
}

#[test]
fn two_words_are_no_entry_name() {
    let rig = Rig::new();
    assert_eq!(
        (rig.send("/block hide main"), rig.alert()),
        (
            Sent::Refused,
            Some(notice(Level::Warning, "unknown command /block"))
        )
    );
}

#[test]
fn an_old_name_with_a_word_after_it_is_unknown() {
    let rig = with_entries(&["search-open"]);
    assert_eq!(
        (rig.send("/search open door"), rig.alert()),
        (
            Sent::Refused,
            Some(notice(Level::Warning, "unknown command /search"))
        )
    );
}

#[test]
fn an_entry_of_another_client_is_unknown() {
    let rig = Rig::new();
    assert_eq!(
        (rig.send("/scroll-top"), rig.alert()),
        (
            Sent::Refused,
            Some(notice(Level::Warning, "unknown command /scroll-top"))
        )
    );
}

#[test]
fn the_matches_hold_both_tables() {
    let rig = with_entries(&["editor-next"]);
    let found = matches(&rig, "/next", 5).expect("matches");
    assert!(
        ["editor-next", "world-next"]
            .iter()
            .all(|name| found.iter().any(|each| each == name)),
        "{found:?}"
    );
}

#[test]
fn a_cursor_inside_a_character_gives_no_matches() {
    let rig = Rig::new();
    assert_eq!(matches(&rig, "/é", 2), None);
}

#[test]
fn a_cursor_past_the_end_gives_no_matches() {
    let rig = Rig::new();
    assert_eq!(matches(&rig, "/world-switch", 14), None);
}

#[test]
fn entries_that_come_twice_match_once() {
    let rig = with_entries(&["scroll-top"]);
    rig.core.add_entries(vec![EntryInfo {
        name: "scroll-top".to_owned(),
        arg: None,
        no_command: None,
    }]);
    assert_eq!(
        matches(&rig, "/scroll-top", 11),
        Some(vec!["scroll-top".to_owned()])
    );
}

#[test]
fn a_client_cannot_hide_a_shared_command() {
    let rig = Rig::new();
    rig.core.add_entries(vec![EntryInfo {
        name: "world-next".to_owned(),
        arg: None,
        no_command: Some("it is a key".to_owned()),
    }]);
    assert_eq!(
        (
            matches(&rig, "/world-next", 11),
            rig.send("/world-next"),
            rig.snapshot().focus
        ),
        (
            Some(vec!["world-next".to_owned()]),
            Sent::Taken,
            Some(id(BRYN))
        )
    );
}

/// A core with the player layout `mine` of `lines` and `outputs`.
fn renaming(lines: &[&str], outputs: &[(&str, &[&str], &[&str])]) -> Rig {
    let rig = Rig::with_layout(lines, outputs);
    rig.take();
    rig
}

/// Runs `command`, and says whether it asked the server for a save.
fn saves(rig: &Rig, command: &str) -> bool {
    assert_eq!(rig.send(command), Sent::Taken);
    let effects = rig.take().0;
    effects
        .iter()
        .any(|effect| matches!(effect, Effect::SaveLayout { .. }))
}

const MAIN_2: &[&str] = &[
    "output",
    "editor below main",
    "output as main-2 right of main",
];

#[test]
fn block_rename_moves_the_anchors() {
    let rig = renaming(
        &[
            "output",
            "output as side right of main",
            "editor below side",
        ],
        &[],
    );
    assert!(saves(&rig, "/block-rename side comms"));
    assert_eq!(
        rig.layout().lines(),
        [
            "output",
            "output as comms right of main",
            "editor below comms"
        ]
    );
}

#[test]
fn block_rename_moves_the_table() {
    let rig = renaming(MAIN_2, &[]);
    assert!(saves(&rig, "/output-set main-2 omit pages"));
    rig.port.feed(Input::LayoutSaved(Ok(None)));
    assert!(saves(&rig, "/block-rename main-2 channels"));
    let tables = rig.layout().tables_text();
    assert!(
        tables.iter().any(|line| line.contains("outputs.channels")),
        "{tables:?}"
    );
    assert!(
        !tables.iter().any(|line| line.contains("main-2")),
        "{tables:?}"
    );
}

#[test]
fn block_rename_renames_an_editor() {
    let rig = renaming(
        &[
            "output",
            "editor below main",
            "editor as scratch right of editor",
        ],
        &[],
    );
    assert!(saves(&rig, "/block-rename scratch notes"));
    assert_eq!(rig.layout().lines()[2], "editor as notes right of editor");
}

#[test]
fn block_rename_of_a_hidden_block_changes_nothing() {
    let rig = Rig::new();
    rig.take();
    assert!(!saves(&rig, "/block-rename side comms"));
    let warnings = rig.notices(ARIA, Level::Warning);
    assert!(warnings.last().is_some_and(|text| text.contains("side")));
}

#[test]
fn a_block_rename_with_no_new_name() {
    let rig = Rig::new();
    rig.take();
    assert!(!saves(&rig, "/block-rename main"));
    let warnings = rig.notices(ARIA, Level::Warning);
    assert!(
        warnings.last().is_some_and(
            |text| text.contains("/block-rename needs the name of a block and a new name")
        ),
        "{warnings:?}"
    );
}

#[test]
fn a_bad_or_taken_name_renames_nothing() {
    let rig = renaming(MAIN_2, &[]);
    let lines = rig.layout().lines();
    for (command, named) in [
        ("/block-rename main-2 main", "main"),
        ("/block-rename main-2 with", "with"),
    ] {
        assert!(!saves(&rig, command), "{command}");
        let warnings = rig.notices(ARIA, Level::Warning);
        assert!(
            warnings.last().is_some_and(|text| text.contains(named)),
            "{command}: {warnings:?}"
        );
        assert_eq!(rig.layout().lines(), lines);
    }
}

#[test]
fn a_main_with_worlds_keeps_its_name() {
    let rig = renaming(
        &["output as all", "editor below all"],
        &[("all", &["main", "notices"], &["*"])],
    );
    let lines = rig.layout().lines();
    assert!(!saves(&rig, "/block-rename all main"));
    let alert = rig.alert().expect("a warning");
    assert!(alert.text.contains("worlds"), "{}", alert.text);
    assert_eq!(rig.layout().lines(), lines);
}

#[test]
fn the_same_name_saves_nothing() {
    let rig = renaming(MAIN_2, &[]);
    assert!(!saves(&rig, "/block-rename main-2 MAIN-2"));
    let rig = renaming(
        &[
            "output",
            "editor below main",
            "output as notices right of main",
        ],
        &[],
    );
    assert!(!saves(&rig, "/block-rename notices NOTICES"));
    assert!(!saves(&rig, "/block-rename main MAIN"));
    assert_eq!(rig.layout().tables_text(), Vec::<String>::new());
    assert_eq!(rig.notices(ARIA, Level::Warning), Vec::<String>::new());
}

#[test]
fn block_rename_onto_a_leftover_table_says_so() {
    let rig = renaming(MAIN_2, &[("channels", &["chan-*"], &[])]);
    assert!(saves(&rig, "/block-rename main-2 channels"));
    let notices = rig.notices(ARIA, Level::Info);
    assert!(
        notices.iter().any(|text| text.contains("channels")),
        "{notices:?}"
    );
}

#[test]
fn block_rename_completes_the_name_of_a_block() {
    let rig = renaming(MAIN_2, &[]);
    let text = "/block-rename main-";
    let found = matches(&rig, text, 19).expect("matches");
    assert!(
        found.iter().any(|each| each.contains("main-2")),
        "{found:?}"
    );
}

const PAGES: &[&str] = &[
    "output",
    "output as pages right of main",
    "editor as reply below pages",
];

/// The bindings of the layout of `rig`, as `(editor, output)`.
fn bindings(rig: &Rig) -> Vec<(String, String)> {
    let layout = rig.layout();
    let editors = layout.editors().iter();
    editors
        .map(|(editor, output)| (editor.to_string(), output.to_string()))
        .collect()
}

#[test]
fn bind_an_editor() {
    let rig = Rig::with_groups(PAGES, &[("pages", &["pages"], &[], "player")]);
    rig.take();
    assert!(saves(&rig, "/editor-set reply to pages"));
    assert_eq!(bindings(&rig), [("reply".to_owned(), "pages".to_owned())]);

    let mut plan = grouped(PAGES, &[("pages", &["pages"], &[], "player")]);
    plan.editors.insert(
        "reply".to_owned(),
        mu_proto::EditorTable {
            to: "pages".to_owned(),
            ..Default::default()
        },
    );
    let rig = Rig::with_plan(plan);
    rig.take();
    assert!(saves(&rig, "/editor-set reply to none"));
    assert_eq!(bindings(&rig), []);
}

#[test]
fn an_output_with_no_group_of_pages() {
    let rig = renaming(&["output", "editor below main"], &[]);
    assert!(!saves(&rig, "/editor-set editor to main"));
    assert!(!saves(&rig, "/editor-set reply to main"));
    assert_eq!(bindings(&rig), []);
    let warnings = rig.warnings();
    assert!(
        warnings.iter().any(|text| text.contains("main")),
        "{warnings:?}"
    );
    assert!(
        warnings.iter().any(|text| text.contains("reply")),
        "{warnings:?}"
    );
}
