//! The rename of a block: its line, its anchors, its table and what the output shows.

use std::collections::BTreeMap;

use mu_config::layout::{
    Area, BLOCKS, BlockKind, BlockName, Change, Changed, EditorFile, Layout, LayoutFile, Leftover,
    Side, Step, TableFile, new_block_name, solve,
};
use proptest::prelude::*;
use support::name_of;

mod support;

/// The layout of the lines of `place` with the editor tables `(editor, output)`.
fn bound(place: &[&str], editors: &[(&str, &str)]) -> Layout {
    let file = LayoutFile {
        place: place.iter().map(ToString::to_string).collect(),
        editors: editors
            .iter()
            .map(|(editor, to)| {
                let table = EditorFile {
                    to: (*to).to_owned(),
                };
                ((*editor).to_owned(), table)
            })
            .collect(),
        ..LayoutFile::default()
    };
    Layout::from_file(&file).expect("a good layout")
}

/// Each binding of `layout` as `(editor, output)`.
fn bindings(layout: &Layout) -> Vec<(&str, &str)> {
    layout
        .editors()
        .iter()
        .map(|(editor, output)| (editor.as_str(), output.as_str()))
        .collect()
}

const PAGES: &[&str] = &[
    "output",
    "output as pages right of main",
    "editor as reply below pages",
];

#[test]
fn rename_the_output_of_a_binding() {
    let plan = bound(PAGES, &[("reply", "pages")]);
    let renamed = rename(&plan, "pages", "talk").layout;
    assert_eq!(bindings(&renamed), [("reply", "talk")]);
}

#[test]
fn rename_a_bound_editor() {
    let plan = bound(PAGES, &[("reply", "pages")]);
    let renamed = rename(&plan, "reply", "answer").layout;
    assert_eq!(bindings(&renamed), [("answer", "pages")]);
}

#[test]
fn a_rename_onto_a_leftover_table() {
    let plan = bound(PAGES, &[("reply", "pages"), ("answer", "main")]);
    let changed = rename(&plan, "reply", "answer");
    assert_eq!(changed.leftover, Some(Leftover::Replaced));
    assert_eq!(bindings(&changed.layout), [("answer", "pages")]);
    let notice = changed
        .layout
        .leftover_notice(&name_of("answer"), Leftover::Replaced);
    assert!(notice.contains("[editors.answer]"), "{notice}");

    let plan = bound(PAGES, &[("answer", "pages")]);
    let changed = rename(&plan, "reply", "answer");
    assert_eq!(changed.leftover, Some(Leftover::Taken));
    assert_eq!(bindings(&changed.layout), [("answer", "pages")]);
}

type Table<'a> = (&'a str, &'a [&'a str], &'a [&'a str], &'a [&'a str]);

/// The layout of the lines `place` with the tables `(name, show, omit, worlds)`.
fn layout(place: &[&str], tables: &[Table<'_>]) -> Layout {
    let texts = |list: &[&str]| -> Vec<String> { list.iter().map(ToString::to_string).collect() };
    let outputs = tables
        .iter()
        .map(|(name, show, omit, worlds)| {
            let table = TableFile {
                show: (!show.is_empty()).then(|| texts(show)),
                omit: texts(omit),
                worlds: (!worlds.is_empty()).then(|| texts(worlds)),
                group: None,
            };
            ((*name).to_owned(), table)
        })
        .collect();
    let file = LayoutFile {
        place: texts(place),
        quiet: Vec::new(),
        outputs,
        editors: BTreeMap::new(),
    };
    Layout::from_file(&file).expect("a good layout")
}

fn rename(layout: &Layout, old: &str, new: &str) -> Changed {
    layout
        .apply(Change::Rename(name_of(old), name_of(new)))
        .expect("the rename is good")
}

fn refused(layout: &Layout, old: &str, new: &str) -> String {
    layout
        .apply(Change::Rename(name_of(old), name_of(new)))
        .expect_err("the rename is refused")
        .to_string()
}

fn show(layout: &Layout, name: &str) -> Option<Vec<String>> {
    layout.table(&name_of(name)).file().show
}

const TWO: &[&str] = &[
    "output",
    "editor below main",
    "output as main-2 right of main",
];

#[test]
fn the_anchors_follow() {
    let plan = layout(
        &[
            "output",
            "output as side right of main",
            "editor below side",
        ],
        &[],
    );
    let lines = rename(&plan, "side", "comms").layout.lines();
    assert_eq!(lines[1], "output as comms right of main");
    assert_eq!(lines[2], "editor below comms");
}

#[test]
fn the_table_goes_with_the_name() {
    let plan = layout(TWO, &[("main-2", &[], &["pages"], &[])]);
    let renamed = rename(&plan, "main-2", "channels").layout;
    let table = renamed.table(&name_of("channels")).file();
    assert_eq!(table.omit, ["pages"]);
    assert!(!renamed.outputs().contains_key(&name_of("main-2")));
}

#[test]
fn an_editor() {
    let plan = layout(
        &[
            "output",
            "editor below main",
            "editor as scratch right of editor",
        ],
        &[],
    );
    let renamed = rename(&plan, "scratch", "notes").layout;
    assert_eq!(renamed.lines()[2], "editor as notes right of editor");
    assert!(renamed.outputs().is_empty());
}

#[test]
fn a_hidden_block() {
    let plan = layout(&["output", "editor below main"], &[]);
    assert!(refused(&plan, "side", "comms").contains("side"));
}

#[test]
fn a_name_that_mu_gave() {
    let renamed = rename(&layout(TWO, &[]), "main-2", "pages").layout;
    assert_eq!(show(&renamed, "pages"), None);
}

#[test]
fn a_name_that_mu_did_not_give_is_written() {
    for old in ["main-1", "main-0", "main-02", "main-x"] {
        let line = format!("output as {old} right of main");
        let renamed = rename(
            &layout(&["output", "editor below main", &line], &[]),
            old,
            "pages",
        )
        .layout;
        assert_eq!(show(&renamed, "pages"), Some(vec![old.to_owned()]), "{old}");
    }
}

#[test]
fn a_name_that_the_player_chose() {
    let plan = layout(
        &[
            "output",
            "editor below main",
            "output as notices right of main",
        ],
        &[],
    );
    let renamed = rename(&plan, "notices", "alerts").layout;
    assert_eq!(show(&renamed, "alerts"), Some(vec!["notices".to_owned()]));
}

#[test]
fn the_output_main() {
    let plan = layout(&["output", "editor below main"], &[]);
    let renamed = rename(&plan, "main", "game").layout;
    assert_eq!(renamed.lines(), ["output as game", "editor below game"]);
    assert_eq!(
        show(&renamed, "game"),
        Some(vec!["main".to_owned(), "notices".to_owned()])
    );
}

#[test]
fn a_block_with_no_table() {
    let plan = layout(TWO, &[("channels", &["chan-*"], &[], &[])]);
    let changed = rename(&plan, "main-2", "channels");
    assert_eq!(changed.leftover, Some(Leftover::Taken));
    assert_eq!(
        show(&changed.layout, "channels"),
        Some(vec!["chan-*".to_owned()])
    );
}

#[test]
fn a_block_with_a_table() {
    let plan = layout(
        TWO,
        &[
            ("main-2", &["pages"], &[], &[]),
            ("channels", &["chan-*"], &[], &[]),
        ],
    );
    let changed = rename(&plan, "main-2", "channels");
    assert_eq!(changed.leftover, Some(Leftover::Replaced));
    assert_eq!(
        show(&changed.layout, "channels"),
        Some(vec!["pages".to_owned()])
    );
    let notice = changed
        .layout
        .leftover_notice(&name_of("channels"), Leftover::Replaced);
    assert!(notice.contains("[outputs.channels]"), "{notice}");
}

#[test]
fn a_chosen_name_onto_a_leftover() {
    let plan = layout(
        &[
            "output",
            "editor below main",
            "output as notices right of main",
        ],
        &[("alerts", &["chan-*"], &[], &[])],
    );
    let changed = rename(&plan, "notices", "alerts");
    assert_eq!(changed.leftover, Some(Leftover::Replaced));
    assert_eq!(
        show(&changed.layout, "alerts"),
        Some(vec!["notices".to_owned()])
    );
}

#[test]
fn the_output_main_onto_a_leftover() {
    let plan = layout(
        &["output", "editor below main"],
        &[("game", &["chan-*"], &[], &[])],
    );
    let renamed = rename(&plan, "main", "game").layout;
    assert_eq!(
        show(&renamed, "game"),
        Some(vec!["main".to_owned(), "notices".to_owned()])
    );
}

#[test]
fn a_taken_name() {
    assert!(refused(&layout(TWO, &[]), "main-2", "main").contains("main"));
}

#[test]
fn a_word_of_the_sentences() {
    let reason = BlockName::new("with").expect_err("no name");
    assert!(reason.contains("word"), "{reason}");
}

#[test]
fn a_main_with_worlds() {
    let plan = layout(
        &["output as all", "editor below all"],
        &[("all", &["main", "notices"], &[], &["*"])],
    );
    assert!(refused(&plan, "all", "main").contains("worlds"));
}

#[test]
fn the_same_name() {
    let plan = layout(TWO, &[]);
    let changed = rename(&plan, "main-2", "MAIN-2");
    assert_eq!(changed.layout, plan);
}

#[test]
fn the_same_name_that_the_player_chose() {
    let plan = layout(
        &[
            "output",
            "editor below main",
            "output as notices right of main",
        ],
        &[],
    );
    for (old, new) in [("notices", "NOTICES"), ("main", "MAIN")] {
        assert_eq!(rename(&plan, old, new).layout, plan, "{old}");
    }
}

#[test]
fn the_new_name_of_a_block_counts_from_2() {
    assert_eq!(new_block_name(BlockKind::Output, 1), "main");
    assert_eq!(new_block_name(BlockKind::Output, 2), "main-2");
}

proptest! {
    /// A rename keeps the shape of the screen.
    #[test]
    fn a_rename_keeps_the_screen(
        further in prop::collection::vec(
            (any::<prop::sample::Index>(), prop::sample::select(Side::ALL.to_vec())),
            0..6,
        ),
        renamed in any::<prop::sample::Index>(),
    ) {
        let mut lines = vec!["output".to_owned(), "editor below main".to_owned()];
        let mut names = vec!["main".to_owned(), "editor".to_owned()];
        let output = BLOCKS
            .iter()
            .find(|row| row.kind == BlockKind::Output)
            .expect("a row");
        for (number, (anchor, side)) in further.iter().enumerate().take(output.max - 1) {
            let name = format!("o{number}");
            let line = format!("output as {name} {} {}", side.words(), anchor.get(&names));
            lines.push(Step::parse(&line).expect("a step").to_string());
            names.push(name);
        }
        let plan = Layout::parse(&lines);
        prop_assume!(plan.is_ok());
        let plan = plan.expect("checked above");
        let old = renamed.get(&names).clone();
        let new = name_of("renamed");
        let after = rename(&plan, &old, new.as_str()).layout;

        let area = Area { x: 0, y: 0, width: 200, height: 60 };
        let rows = |_: &BlockName, _: u16| 3;
        let panes = |layout: &Layout, from: &str| -> Vec<(Area, Vec<String>)> {
            solve(layout, area, &rows)
                .panes
                .iter()
                .map(|pane| {
                    let names = pane
                        .blocks
                        .iter()
                        .map(|block| {
                            let name = block.name.as_str();
                            if name == from { new.to_string() } else { name.to_owned() }
                        })
                        .collect();
                    (pane.area, names)
                })
                .collect()
        };
        prop_assert_eq!(panes(&plan, &old), panes(&after, new.as_str()));
    }
}
