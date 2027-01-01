//! The catalog of blocks, the plan of a layout, its tree, the reader and the writer.

use std::collections::BTreeSet;

use mu_config::WorldPatterns;
use mu_config::layout::{
    BLOCKS, BUILT_IN, BlockKind, BlockName, Dir, Edge, Group, LINE_MAX, Layout, LayoutFile,
    LineRef, Node, OutputTable, PartSize, Place, Side, Size, SizeRule, Step, TableChange,
    TableFile, WORDS,
};
use mu_config::stream::{Patterns, StreamName};
use proptest::prelude::*;
use support::{glob, name_of};

mod support;

fn layout(lines: &[&str]) -> Layout {
    Layout::parse(lines).unwrap_or_else(|error| panic!("{lines:?}: {error}"))
}

fn error(lines: &[&str]) -> String {
    Layout::parse(lines)
        .expect_err("the plan is bad")
        .to_string()
}

fn kind() -> impl Strategy<Value = BlockKind> {
    prop_oneof![
        Just(BlockKind::Tabs),
        Just(BlockKind::Output),
        Just(BlockKind::Editor),
        Just(BlockKind::Statusline),
    ]
}

fn block_name() -> impl Strategy<Value = BlockName> {
    "[a-z][a-z0-9_-]{0,63}"
        .prop_filter("a word of the sentences", |text| {
            !WORDS.contains(&text.as_str())
        })
        .prop_map(|text| BlockName::new(&text).expect("the pattern gives a name"))
}

fn place() -> impl Strategy<Value = Place> {
    prop_oneof![
        Just(Place::First),
        (
            prop::sample::select(Side::ALL.to_vec()),
            prop::collection::vec(block_name(), 1..4)
        )
            .prop_map(|(side, anchors)| Place::Beside { side, anchors }),
        prop::sample::select(Edge::ALL.to_vec()).prop_map(Place::At),
        block_name().prop_map(Place::With),
    ]
}

fn percent(percent: u8) -> Size {
    Size::Part(PartSize::Percent(percent))
}

fn cells(cells: u16) -> Size {
    Size::Part(PartSize::Cells(cells))
}

fn part_size() -> impl Strategy<Value = PartSize> {
    prop_oneof![
        (10_u8..=90).prop_map(PartSize::Percent),
        (1_u16..=u16::MAX).prop_map(PartSize::Cells),
    ]
}

fn max() -> impl Strategy<Value = Option<u16>> {
    prop::option::of(1_u16..=100)
}

fn size() -> impl Strategy<Value = Size> {
    prop_oneof![
        3 => part_size().prop_map(Size::Part),
        1 => (1_u16..=100).prop_map(Size::Max),
    ]
}

fn step() -> impl Strategy<Value = Step> {
    (
        kind(),
        prop::option::of(block_name()),
        place(),
        prop::option::of(part_size()),
        max(),
    )
        .prop_map(|(kind, block, place, size, max)| Step {
            size,
            max,
            ..Step::new(kind, block.unwrap_or_else(|| BlockName::of(kind)), place)
        })
}

fn globs(sizes: std::ops::Range<usize>) -> impl Strategy<Value = Vec<String>> {
    prop::collection::vec(glob(), sizes)
}

/// A table of an output that is not `main`, which the layout rules always take.
fn table() -> impl Strategy<Value = TableFile> {
    (
        prop::option::of(globs(1..3)),
        globs(0..3),
        any::<bool>(),
        prop::option::of(prop_oneof![Just("stream"), Just("player")]),
    )
        .prop_map(|(show, omit, every, group)| TableFile {
            show,
            omit,
            worlds: every.then(|| vec!["*".to_owned()]),
            group: group.map(str::to_owned),
        })
}

/// `layout` with quiet streams, a table for some of its outputs, an `omit` of `main` and a
/// table of an output that no line places.
fn tables() -> impl Strategy<Value = (Vec<String>, Vec<Option<TableFile>>, Vec<String>, TableFile)>
{
    (
        globs(0..3),
        prop::collection::vec(prop::option::of(table()), 8),
        prop::collection::vec("[a-c][a-c0-9*?-]{0,3}", 0..3),
        table(),
    )
}

fn with_tables(
    layout: &Layout,
    (quiet, tables, main_omit, gone): (Vec<String>, Vec<Option<TableFile>>, Vec<String>, TableFile),
) -> Layout {
    let mut file = layout.file();
    file.quiet = quiet;
    let others = layout
        .names_of(BlockKind::Output)
        .filter(|block| block.as_str() != "main");
    for (block, table) in others.zip(tables) {
        if let Some(table) = table {
            file.outputs.insert(block.to_string(), table);
        }
    }
    let main = TableFile {
        omit: main_omit,
        ..TableFile::default()
    };
    file.outputs.insert("main".to_owned(), main);
    file.outputs.insert("gone".to_owned(), gone);
    Layout::from_file(&file).expect("good tables of a good plan")
}

/// One try to add a line to a plan. Each number picks by its rest after a division.
#[derive(Clone, Debug)]
struct Move {
    kind: BlockKind,
    form: u8,
    side: Side,
    edge: Edge,
    anchors: Vec<usize>,
    size: Option<PartSize>,
    max: Option<u16>,
}

fn a_move() -> impl Strategy<Value = Move> {
    (
        kind(),
        0_u8..8,
        prop::sample::select(Side::ALL.to_vec()),
        prop::sample::select(Edge::ALL.to_vec()),
        prop::collection::vec(0_usize..64, 1..4),
        prop::option::of(part_size()),
        max(),
    )
        .prop_map(|(kind, form, side, edge, anchors, size, max)| Move {
            kind,
            form,
            side,
            edge,
            anchors,
            size,
            // Each other kind refuses a `max`, so it would only throw the move away.
            max: max.filter(|_| kind == BlockKind::Editor),
        })
}

/// A good layout from `moves`: each move that gives a bad plan is left out.
fn grown(moves: &[Move]) -> Layout {
    grown_from(moves, false)
}

/// As `grown`, and with `notices` the plan also places the output `notices` right of `main`, so
/// a change can hide `main`.
fn grown_from(moves: &[Move], notices: bool) -> Layout {
    let main = BlockName::of(BlockKind::Output);
    let mut steps = vec![
        Step::new(BlockKind::Output, main.clone(), Place::First),
        Step::new(
            BlockKind::Editor,
            BlockName::of(BlockKind::Editor),
            Place::Beside {
                side: Side::Below,
                anchors: vec![main.clone()],
            },
        ),
    ];
    if notices {
        steps.push(Step::new(
            BlockKind::Output,
            name_of("notices"),
            Place::Beside {
                side: Side::Right,
                anchors: vec![main],
            },
        ));
    }
    for (number, each) in moves.iter().enumerate() {
        let pick = |index: usize| steps[index % steps.len()].name.clone();
        let place = match each.form {
            0 => Place::At(each.edge),
            1 => Place::With(pick(each.anchors[0])),
            2 | 3 => Place::Beside {
                side: each.side,
                anchors: each.anchors.iter().map(|index| pick(*index)).collect(),
            },
            _ => Place::Beside {
                side: each.side,
                anchors: vec![pick(each.anchors[0])],
            },
        };
        let mut next = steps.clone();
        let block = BlockName::new(&format!("b{number}")).expect("a name");
        next.push(Step {
            size: each.size,
            max: each.max,
            ..Step::new(each.kind, block, place)
        });
        if Layout::from_steps(next.clone()).is_ok() {
            steps = next;
        }
    }
    Layout::from_steps(steps).expect("each kept plan is good")
}

proptest! {
    #[test]
    fn a_step_reads_back(step in step()) {
        let text = step.to_string();
        prop_assume!(text.chars().count() <= LINE_MAX);
        prop_assert_eq!(Step::parse(&text), Ok(step), "{}", text);
    }

    #[test]
    fn any_layout_reads_back(
        moves in prop::collection::vec(a_move(), 0..24),
        tables in tables(),
    ) {
        let layout = with_tables(&grown(&moves), tables);
        let written = layout.written();
        prop_assert!(written.is_ok(), "{:?}: {:?}", layout.lines(), written);
        let written = written.expect("checked");
        prop_assert_eq!(written.tree(), layout.tree(), "{:?} -> {:?}", layout.lines(), written.lines());
        prop_assert_eq!(written.quiet(), layout.quiet());
        prop_assert_eq!(written.outputs(), layout.outputs());
        let text = written.file_text();
        let file: LayoutFile = toml::from_str(&text).expect("the text of a layout file is TOML");
        prop_assert_eq!(Layout::from_file(&file), Ok(written), "{}", text);
    }

    #[test]
    fn a_stream_of_omit_always_keeps_a_line_out(
        show in prop::option::of(globs(1..4)),
        omit in globs(1..4),
        mut streams in prop::collection::vec("[a-c][a-c0-9-]{0,4}", 1..6),
    ) {
        let list = |texts: &[String]| Patterns::new(texts).expect("good");
        let table = OutputTable {
            show: show.map(|texts| list(&texts)),
            omit: list(&omit),
            worlds: None,
            group: None,
        };
        let block = name_of("a");
        let names = |texts: &[String]| -> Vec<StreamName> {
            texts.iter().map(|text| StreamName::new(text).expect("a name")).collect()
        };
        let line = names(&streams);
        let shown = table.shows(&block, &line);
        if line.iter().any(|name| table.omit.matches(name)) {
            prop_assert!(!shown);
        }
        streams.reverse();
        prop_assert_eq!(table.shows(&block, &names(&streams)), shown);
    }
}

/// The tree as text, such as `rows[tabs, cols[main, notices:30%], editor]`.
fn shape(node: &Node) -> String {
    match node {
        Node::Pane(blocks) => blocks
            .iter()
            .map(|block| match block.max {
                Some(rows) => format!("{}:max{rows}", block.name),
                None => block.name.to_string(),
            })
            .collect::<Vec<_>>()
            .join("+"),
        Node::Split { dir, parts } => {
            let name = match dir {
                Dir::Rows => "rows",
                Dir::Columns => "cols",
            };
            let parts: Vec<String> = parts
                .iter()
                .map(|part| match part.size {
                    Some(PartSize::Percent(percent)) => format!("{}:{percent}%", shape(&part.node)),
                    Some(PartSize::Cells(cells)) => format!("{}:{cells}", shape(&part.node)),
                    None => shape(&part.node),
                })
                .collect();
            format!("{name}[{}]", parts.join(", "))
        }
    }
}

fn shape_of(lines: &[&str]) -> String {
    shape(layout(lines).tree())
}

fn step_of(text: &str) -> Step {
    Step::parse(text).unwrap_or_else(|error| panic!("{text}: {error}"))
}

fn names(layout: &Layout) -> BTreeSet<String> {
    layout
        .tree()
        .blocks()
        .map(|block| block.name.to_string())
        .collect()
}

/// The lines of the layout file `sidebar` of the scenarios.
fn sidebar_lines() -> &'static [&'static str] {
    &[
        "output",
        "tabs above main",
        "editor below main",
        "statusline below editor",
        "output as notices right of main, 30%",
    ]
}

// The catalog.

#[test]
fn the_editor_is_required() {
    let text = error(&["output", "tabs above main"]);
    assert!(text.contains("editor"), "{text}");
}

#[test]
fn a_second_editor_with_no_id() {
    let text = error(&["editor", "editor above editor"]);
    assert!(text.contains("line 2") && text.contains("editor"), "{text}");
}

fn editors(count: usize) -> Vec<String> {
    let mut lines = vec!["editor".to_owned(), "output above editor".to_owned()];
    lines.extend((1..count).map(|number| format!("editor as e{number} above editor")));
    lines
}

fn outputs(count: usize) -> Vec<String> {
    let mut lines = vec!["editor".to_owned()];
    lines.extend((0..count).map(|number| out(number, "above editor")));
    lines
}

/// The line of output `number` at `place`. Output 0 is `main`.
fn out(number: usize, place: &str) -> String {
    if number == 0 {
        format!("output {place}")
    } else {
        format!("output as o{number} {place}")
    }
}

#[test]
fn four_editors() {
    assert!(Layout::parse(&editors(4)).is_ok());
}

#[test]
fn five_editors() {
    let text = Layout::parse(&editors(5)).expect_err("five").to_string();
    assert!(text.contains("line 6") && text.contains("editor"), "{text}");
}

#[test]
fn eight_outputs() {
    assert!(Layout::parse(&outputs(8)).is_ok());
}

#[test]
fn nine_outputs() {
    let text = Layout::parse(&outputs(9)).expect_err("nine").to_string();
    assert!(
        text.contains("line 10") && text.contains("output"),
        "{text}"
    );
}

#[test]
fn only_outputs_stack() {
    let stacking: Vec<&str> = BLOCKS
        .iter()
        .filter(|row| row.stacks)
        .map(|row| row.word)
        .collect();
    assert_eq!(stacking, ["output"]);
}

#[test]
fn tabs_and_statusline_are_one_row() {
    let one_row: Vec<&str> = BLOCKS
        .iter()
        .filter(|row| row.size == SizeRule::OneRow)
        .map(|row| row.word)
        .collect();
    assert_eq!(one_row, ["tabs", "statusline"]);
}

// The reader and the build.

#[test]
fn an_unknown_block() {
    let text = error(&["editor", "spawns above editor"]);
    assert!(text.contains("line 2") && text.contains("spawns"), "{text}");
}

#[test]
fn a_block_twice() {
    let text = error(&["editor", "tabs above editor", "tabs below editor"]);
    assert!(text.contains("line 3") && text.contains("tabs"), "{text}");
}

#[test]
fn a_block_that_is_not_placed_yet() {
    let text = error(&["editor", "tabs above main", "output above editor"]);
    assert!(text.contains("line 2") && text.contains("main"), "{text}");
}

#[test]
fn an_id_twice() {
    let text = error(&[
        "editor",
        "output as main above editor",
        "output as main at right",
    ]);
    assert!(text.contains("line 3") && text.contains("main"), "{text}");
}

#[test]
fn an_id_that_is_a_word_of_the_sentences() {
    let text = error(&["editor", "output as above above editor"]);
    assert!(text.contains("line 2") && text.contains("above"), "{text}");
}

#[test]
fn a_name_of_64_characters() {
    let line = format!("output as {} above editor", "a".repeat(64));
    assert!(Layout::parse(&["output", "editor below main", line.as_str()]).is_ok());
}

#[test]
fn a_name_of_65_characters() {
    let line = format!("output as {} above editor", "a".repeat(65));
    let text = error(&["editor", line.as_str()]);
    // The error shows the first 64 characters of a word, so it does not hold the whole name.
    assert!(
        text.contains("line 2") && text.contains("at most 64 characters"),
        "{text}"
    );
}

#[test]
fn anchors_that_are_not_neighbors() {
    let text = error(&[
        "output",
        "tabs above main",
        "editor below main",
        "output as notices right of tabs and editor",
    ]);
    assert!(
        text.contains("line 4") && text.contains("tabs") && text.contains("editor"),
        "{text}"
    );
}

#[test]
fn a_size_on_the_first_line() {
    let text = error(&["output, 50%", "editor below main"]);
    assert!(text.contains("line 1") && text.contains("50%"), "{text}");
}

#[test]
fn the_editor_after_the_notices() {
    assert_eq!(
        shape_of(&[
            "output",
            "output as notices right of main",
            "editor below main"
        ]),
        "cols[rows[main, editor], notices]"
    );
}

#[test]
fn the_editor_before_the_notices() {
    assert_eq!(
        shape_of(&[
            "output",
            "editor below main",
            "output as notices right of main"
        ]),
        "rows[cols[main, notices], editor]"
    );
}

#[test]
fn an_id_in_a_later_line() {
    assert_eq!(
        shape_of(&[
            "output",
            "editor below main",
            "output as side right of main",
            "tabs above side"
        ]),
        "rows[cols[main, rows[tabs, side]], editor]"
    );
}

#[test]
fn a_block_beside_two_rows() {
    assert_eq!(
        shape_of(&[
            "output",
            "tabs above main",
            "editor below main",
            "statusline below editor",
            "output as notices right of main and editor, 33%",
        ]),
        "rows[tabs, cols[rows[main, editor], notices:33%], statusline]"
    );
}

#[test]
fn no_editor() {
    let text = error(&["output"]);
    assert!(text.contains("editor"), "{text}");
}

#[test]
fn a_percent_out_of_range() {
    for size in ["9%", "91%", "95%"] {
        let line = format!("output above editor, {size}");
        let text = error(&["editor", line.as_str()]);
        assert!(text.contains("line 2") && text.contains(size), "{text}");
    }
}

#[test]
fn a_percent_of_90() {
    assert_eq!(
        shape_of(&["editor", "output above editor, 90%"]),
        "rows[main:90%, editor]"
    );
}

#[test]
fn a_count_of_zero_cells() {
    let text = error(&["editor", "output above editor, 0"]);
    assert!(text.contains("line 2") && text.contains('0'), "{text}");
}

#[test]
fn a_count_of_65535() {
    assert!(Layout::parse(&["editor", "output above editor, 65535"]).is_ok());
}

#[test]
fn a_count_of_65536() {
    let text = error(&["editor", "output above editor, 65536"]);
    assert!(text.contains("line 2") && text.contains("65536"), "{text}");
}

#[test]
fn thirty_two_lines_are_not_too_many() {
    // The 32 lines are bad for another reason: the second line holds `editor` again.
    let lines = vec!["editor"; 32];
    let text = Layout::parse(&lines).expect_err("a name twice").to_string();
    assert!(text.contains("line 2"), "{text}");
}

#[test]
fn too_many_lines() {
    let lines = vec!["editor"; 33];
    let text = Layout::parse(&lines).expect_err("33 lines").to_string();
    assert!(text.contains("32") && !text.contains("line 2"), "{text}");
}

#[test]
fn the_largest_plan() {
    let mut lines = editors(4);
    lines.extend((1..8).map(|number| out(number, "above editor")));
    lines.push("tabs at top".to_owned());
    lines.push("statusline at bottom".to_owned());
    assert_eq!(lines.len(), 14);
    assert!(Layout::parse(&lines).is_ok());
}

/// A plan whose tree has one more level for each output.
fn nested(outputs: usize) -> Vec<String> {
    let mut lines = vec!["editor".to_owned(), "output right of editor".to_owned()];
    for number in 1..outputs {
        let side = if number % 2 == 1 { "below" } else { "right of" };
        let anchor = if number == 1 {
            "main".to_owned()
        } else {
            format!("o{}", number - 1)
        };
        lines.push(out(number, &format!("{side} {anchor}")));
    }
    lines
}

#[test]
fn a_tree_of_8_levels() {
    let layout = Layout::parse(&nested(8)).expect("8 levels");
    assert_eq!(layout.tree().levels(), 8);
}

#[test]
fn a_tree_too_deep() {
    let mut lines = nested(8);
    lines.push("tabs right of o7".to_owned());
    let text = Layout::parse(&lines).expect_err("9 levels").to_string();
    assert!(text.contains("line 10") && text.contains('8'), "{text}");
}

#[test]
fn the_editor_does_not_stack() {
    let text = error(&["output", "editor with main"]);
    assert!(text.contains("line 2") && text.contains("editor"), "{text}");
}

#[test]
fn a_size_on_the_tabs() {
    let text = error(&["editor", "tabs above editor, 3"]);
    assert!(text.contains("line 2") && text.contains('3'), "{text}");
}

#[test]
fn a_bad_editor_size() {
    for size in ["max 0", "max 101", "30%", "4", "30%, max 3"] {
        let line = format!("editor below main, {size}");
        let text = error(&["output", line.as_str()]);
        assert!(text.contains("line 2"), "{size}: {text}");
    }
}

#[test]
fn a_count_of_rows_on_an_editor() {
    let text = error(&["output", "editor below main, 5"]);
    for part in ["line 2", "`5`", "max", "right"] {
        assert!(text.contains(part), "{part}: {text}");
    }
}

#[test]
fn a_percent_on_an_editor_at_the_bottom_edge() {
    let text = error(&[
        "output",
        "editor below main",
        "editor as scratch at bottom, 20%",
    ]);
    assert!(text.contains("line 3") && text.contains("20%"), "{text}");
}

/// The lines of a layout with the editor `scratch` right of `editor`. `sizes` is the text of its
/// sizes, with each comma.
fn scratch_lines(sizes: &str) -> [String; 3] {
    [
        "output".to_owned(),
        "editor below main".to_owned(),
        format!("editor as scratch right of editor{sizes}"),
    ]
}

#[test]
fn both_sizes_read_back() {
    let layout = Layout::parse(&scratch_lines(",37%,max 3")).expect("good");
    assert_eq!(layout.lines(), scratch_lines(", 37%, max 3"));
    assert_eq!(
        shape(layout.tree()),
        "rows[main, cols[editor, scratch:max3:37%]]"
    );
}

/// Checks that the sizes `sizes` of `scratch` give an error of line 3 that holds each of `parts`.
fn bad_scratch(sizes: &str, parts: &[&str]) {
    let text = Layout::parse(&scratch_lines(sizes))
        .expect_err(sizes)
        .to_string();
    for part in ["line 3"].iter().chain(parts) {
        assert!(text.contains(part), "{sizes}: {part}: {text}");
    }
}

#[test]
fn the_max_before_the_width() {
    bad_scratch(", max 3, 37%", &["`37%`", "before"]);
}

#[test]
fn a_width_out_of_range() {
    bad_scratch(", 95%", &["`95%`", "90%"]);
}

#[test]
fn other_bad_sizes_of_an_editor_beside_a_block() {
    for (sizes, word, reason) in [
        (", max 3, max 5", "`max`", "before"),
        (", 37%, 20", "`20`", "more: `max`"),
        (", 37%, max 0", "`0`", "max"),
        (", 0", "`0`", "from 1"),
    ] {
        bad_scratch(sizes, &[word, reason]);
    }
}

#[test]
fn two_sizes_on_an_output() {
    let text = error(&[
        "output",
        "editor below main",
        "output as side right of main, 30%, max 3",
    ]);
    for part in ["line 3", "max 3", "editor"] {
        assert!(text.contains(part), "{part}: {text}");
    }
}

#[test]
fn an_editor_max_of_1_and_100() {
    assert_eq!(
        shape_of(&["output", "editor below main, max 1"]),
        "rows[main, editor:max1]"
    );
    assert_eq!(
        shape_of(&["output", "editor below main, max 100"]),
        "rows[main, editor:max100]"
    );
}

// The built-in layouts.

#[test]
fn each_built_in_layout_is_valid() {
    for each in BUILT_IN {
        assert!(each.layout().is_ok(), "{}", each.name);
    }
    let names: Vec<&str> = BUILT_IN.iter().map(|each| each.name).collect();
    assert_eq!(names, ["default"]);
}

#[test]
fn a_written_plan_keeps_each_name() {
    for each in BUILT_IN {
        let layout = each.layout().expect("valid");
        let written = layout.written().expect("the writer gives a good plan");
        assert_eq!(names(&written), names(&layout), "{}", each.name);
        assert_eq!(written.tree(), layout.tree(), "{}", each.name);
    }
}

// The line edits.

#[test]
fn an_insert_in_the_middle() {
    let plan = layout(&["output", "editor below main"]);
    let next = plan
        .insert(2, step_of("output as notices right of main"))
        .expect("good");
    assert_eq!(
        next.lines(),
        [
            "output",
            "output as notices right of main",
            "editor below main"
        ]
    );
}

#[test]
fn an_insert_at_zero() {
    let plan = layout(&["output", "editor below main"]);
    let text = plan
        .insert(0, step_of("tabs above main"))
        .expect_err("0")
        .to_string();
    assert!(text.contains('0') && text.contains("1 to 3"), "{text}");
}

#[test]
fn an_insert_at_the_end() {
    let plan = layout(&["output", "editor below main"]);
    let next = plan.insert(3, step_of("tabs above main")).expect("good");
    assert_eq!(next.lines().len(), 3);
}

#[test]
fn an_insert_past_the_end() {
    let plan = layout(&["output", "editor below main"]);
    let text = plan
        .insert(4, step_of("tabs above main"))
        .expect_err("4")
        .to_string();
    assert!(text.contains('4'), "{text}");
}

#[test]
fn a_line_by_its_number_or_its_name() {
    let plan = layout(sidebar_lines());
    let by_number = plan
        .replace(
            &LineRef::Number(5),
            step_of("output as notices right of main, 40%"),
        )
        .expect("good");
    let by_name = plan
        .replace(
            &LineRef::Name(name_of("notices")),
            step_of("output as notices right of main, 40%"),
        )
        .expect("good");
    assert_eq!(by_number, by_name);
    assert_eq!(LineRef::parse("5"), Ok(LineRef::Number(5)));
    assert_eq!(
        LineRef::parse("notices"),
        Ok(LineRef::Name(name_of("notices")))
    );
}

#[test]
fn a_replace_of_line_zero() {
    let text = layout(sidebar_lines())
        .replace(&LineRef::Number(0), step_of("output"))
        .expect_err("0")
        .to_string();
    assert!(text.contains('0') && text.contains("1 to 5"), "{text}");
}

#[test]
fn a_replace_of_a_line_past_the_end() {
    let text = layout(sidebar_lines())
        .replace(&LineRef::Number(6), step_of("output"))
        .expect_err("6")
        .to_string();
    assert!(text.contains('6'), "{text}");
}

#[test]
fn a_delete_of_line_zero() {
    let text = layout(sidebar_lines())
        .delete(&LineRef::Number(0))
        .expect_err("0")
        .to_string();
    assert!(text.contains('0'), "{text}");
}

#[test]
fn a_delete_of_a_line_past_the_end() {
    let text = layout(sidebar_lines())
        .delete(&LineRef::Number(6))
        .expect_err("6")
        .to_string();
    assert!(text.contains('6'), "{text}");
}

#[test]
fn a_delete_of_an_anchor_names_its_lines() {
    let text = layout(sidebar_lines())
        .delete(&LineRef::Name(name_of("editor")))
        .expect_err("an anchor")
        .to_string();
    assert!(text.contains("editor") && text.contains("line 4"), "{text}");
}

// The screen changes.

#[test]
fn hide_refuses_the_editor() {
    let text = layout(sidebar_lines())
        .hide(&name_of("editor"))
        .expect_err("the editor")
        .to_string();
    assert!(text.contains("editor"), "{text}");
}

#[test]
fn a_resize_changes_one_line() {
    let changed = layout(sidebar_lines())
        .resize(&name_of("notices"), percent(40))
        .expect("good");
    assert!(!changed.rewritten);
    let mut wanted: Vec<String> = sidebar_lines().iter().map(ToString::to_string).collect();
    wanted[4] = "output as notices right of main, 40%".to_owned();
    assert_eq!(changed.layout.lines(), wanted);
}

#[test]
fn a_resize_out_of_range_is_refused() {
    let text = layout(sidebar_lines())
        .resize(&name_of("notices"), percent(95))
        .expect_err("95%")
        .to_string();
    assert!(text.contains("95%"), "{text}");
    // The reader of a sentence refuses these sizes too, but a caller can make any size.
    for size in [percent(9), percent(91), cells(0)] {
        assert!(
            layout(sidebar_lines())
                .resize(&name_of("notices"), size)
                .is_err(),
            "{size:?}"
        );
    }
    for size in [Size::Max(0), Size::Max(101)] {
        assert!(
            layout(sidebar_lines())
                .resize(&name_of("editor"), size)
                .is_err(),
            "{size:?}"
        );
    }
}

#[test]
fn a_resize_at_each_end_of_the_range_is_good() {
    for size in [percent(10), percent(90), cells(1)] {
        assert!(
            layout(sidebar_lines())
                .resize(&name_of("notices"), size)
                .is_ok(),
            "{size:?}"
        );
    }
    for size in [percent(10), percent(90), cells(1), Size::Max(1)] {
        let layout = Layout::parse(&scratch_lines(", 30%")).expect("good");
        assert!(layout.resize(&name_of("scratch"), size).is_ok(), "{size:?}");
    }
    for size in [Size::Max(1), Size::Max(100)] {
        assert!(
            layout(sidebar_lines())
                .resize(&name_of("editor"), size)
                .is_ok(),
            "{size:?}"
        );
    }
}

#[test]
fn a_size_of_the_first_block_is_refused() {
    assert!(
        layout(sidebar_lines())
            .resize(&name_of("main"), percent(60))
            .is_err()
    );
}

#[test]
fn a_size_of_the_first_block_names_the_sized_blocks() {
    let text = layout(sidebar_lines())
        .resize(&name_of("main"), percent(60))
        .expect_err("the first block")
        .to_string();
    assert!(text.contains("notices") && !text.contains("tabs"), "{text}");
}

#[test]
fn a_change_of_one_size_of_an_editor_keeps_the_other() {
    let layout = Layout::parse(&scratch_lines(", 37%, max 3")).expect("good");
    let scratch = name_of("scratch");
    let sizes = |changed: Result<mu_config::layout::Changed, _>| {
        let step = changed.expect("good").layout.steps()[2].clone();
        (step.size, step.max)
    };
    assert_eq!(
        sizes(layout.resize(&scratch, percent(20))),
        (Some(PartSize::Percent(20)), Some(3))
    );
    assert_eq!(
        sizes(layout.resize(&scratch, Size::Max(5))),
        (Some(PartSize::Percent(37)), Some(5))
    );
    assert_eq!(sizes(layout.fill(&scratch)), (None, None));
}

#[test]
fn a_move_to_a_later_anchor_goes_to_the_end() {
    let changed = layout(sidebar_lines())
        .place(step_of("tabs below notices"))
        .expect("good");
    assert!(!changed.rewritten);
    assert_eq!(
        changed.layout.lines(),
        [
            "output",
            "editor below main",
            "statusline below editor",
            "output as notices right of main, 30%",
            "tabs below notices",
        ]
    );
}

#[test]
fn a_hide_of_an_anchor_writes_the_plan_again() {
    let plan = layout(&[
        "output",
        "editor below main",
        "output as notices right of main, 30%",
        "output as side below notices",
    ]);
    let changed = plan.hide(&name_of("notices")).expect("good");
    assert!(changed.rewritten);
    assert_eq!(
        names(&changed.layout),
        BTreeSet::from(["main".to_owned(), "editor".to_owned(), "side".to_owned()])
    );
}

const NARROW_SCRATCH: [&str; 3] = [
    "output",
    "editor below main",
    "editor as scratch right of editor, 37%, max 3",
];

fn lost(block: &str, percent: u8) -> Vec<(BlockName, PartSize)> {
    vec![(name_of(block), PartSize::Percent(percent))]
}

#[test]
fn a_hide_names_the_size_of_another_block_that_it_drops() {
    let [main, editor, scratch] = NARROW_SCRATCH;
    let changed = layout(&[
        main,
        editor,
        scratch,
        "output as log above scratch",
        "editor as c right of scratch",
    ])
    .hide(&name_of("log"))
    .expect("good");
    assert_eq!(changed.lost, lost("scratch", 37));
}

#[test]
fn a_hide_that_leaves_a_block_with_no_size_drops_the_size() {
    let [main, editor, scratch] = NARROW_SCRATCH;
    let changed = layout(&[main, editor, scratch, "tabs above scratch"])
        .hide(&name_of("scratch"))
        .expect("good");
    assert_eq!(changed.lost, lost("scratch", 37));
    assert_eq!(
        changed.layout.lines(),
        ["output", "editor below main", "tabs right of editor"]
    );
}

#[test]
fn a_hide_of_the_only_block_with_no_size_drops_the_first_size() {
    let changed = layout(&[
        "output",
        "editor below main",
        "output as notices right of main, 30%",
        "output as b left of main, 20%",
    ])
    .hide(&name_of("main"))
    .expect("good");
    assert_eq!(changed.lost, lost("b", 20));
}

#[test]
fn a_split_left_with_one_part_names_its_size_also_if_a_move_builds_the_split_again() {
    let changed = layout(&[
        "output",
        "editor below main",
        "output as notices right of main, 30%",
    ])
    .place(step_of("output right of notices"))
    .expect("good");
    assert_eq!(changed.lost, lost("notices", 30));
}

#[test]
fn a_size_that_other_blocks_keep_does_not_move() {
    let [main, editor, scratch] = NARROW_SCRATCH;
    let shared = layout(&[main, editor, scratch, "output as log above scratch"]);
    assert_eq!(shared.moving_size(&name_of("scratch")), None);
    let alone = layout(&NARROW_SCRATCH);
    assert_eq!(
        alone.moving_size(&name_of("scratch")),
        Some(PartSize::Percent(37))
    );
}

#[test]
fn a_move_keeps_no_record_of_a_size_that_moves_with_its_block() {
    let [main, editor, scratch] = NARROW_SCRATCH;
    let changed = layout(&[main, editor, scratch, "tabs above scratch"])
        .place(step_of("editor as scratch left of editor, 37%, max 3"))
        .expect("good");
    assert_eq!(changed.lost, []);
}

#[test]
fn a_border_gives_a_whole_percent() {
    let changed = layout(sidebar_lines())
        .resize_border(&name_of("notices"), 40, 80)
        .expect("good");
    assert_eq!(
        changed.layout.lines()[4],
        "output as notices right of main, 50%"
    );
}

#[test]
fn a_border_takes_the_smallest_percent_that_reaches_the_drag() {
    let plan = layout(&[
        "output",
        "editor below main",
        "output as notices below main, 50%",
    ]);
    let changed = plan
        .resize_border(&name_of("notices"), 8, 24)
        .expect("good");
    assert_eq!(
        changed.layout.lines()[2],
        "output as notices below main, 34%"
    );
}

#[test]
fn a_border_stops_at_the_smallest_pane() {
    let changed = layout(sidebar_lines())
        .resize_border(&name_of("notices"), 2, 80)
        .expect("good");
    assert_eq!(
        changed.layout.lines()[4],
        "output as notices right of main, 13%"
    );
}

#[test]
fn a_border_stops_at_ten_percent() {
    let changed = layout(sidebar_lines())
        .resize_border(&name_of("notices"), 5, 300)
        .expect("good");
    assert_eq!(
        changed.layout.lines()[4],
        "output as notices right of main, 10%"
    );
}

#[test]
fn a_border_in_a_split_of_20_columns() {
    let plan = layout(sidebar_lines());
    // No percent gives both panes 10 columns beside the divider.
    let text = plan
        .resize_border(&name_of("notices"), 12, 20)
        .expect_err("no room")
        .to_string();
    assert!(
        text.contains("notices") && text.contains("no room"),
        "{text}"
    );
}

#[test]
fn a_border_in_a_split_of_3_rows() {
    let plan = layout(&[
        "output",
        "editor below main",
        "output as notices below main, 50%",
    ]);
    let text = plan
        .resize_border(&name_of("notices"), 1, 3)
        .expect_err("no room")
        .to_string();
    assert!(
        text.contains("notices") && text.contains("no room"),
        "{text}"
    );
}

/// One change of the screen for the property test.
#[derive(Clone, Debug)]
enum Change {
    Hide(usize),
    Resize(usize, Size),
    Move(usize, Move),
}

fn change() -> impl Strategy<Value = Change> {
    prop_oneof![
        (0_usize..64).prop_map(Change::Hide),
        (0_usize..64, size()).prop_map(|(index, size)| Change::Resize(index, size)),
        (0_usize..64, a_move()).prop_map(|(index, each)| Change::Move(index, each)),
    ]
}

proptest! {
    #[test]
    fn a_screen_change_gives_the_wanted_screen(
        moves in prop::collection::vec(a_move(), 0..16),
        change in change(),
        notices in any::<bool>(),
    ) {
        let before = grown_from(&moves, notices);
        let steps = before.steps();
        let pick = |index: usize| steps[index % steps.len()].clone();
        let (result, gone, moved) = match change {
            Change::Hide(index) => {
                let block = pick(index).name;
                (before.hide(&block), Some(block), None)
            }
            Change::Resize(index, size) => {
                let block = pick(index).name;
                (before.resize(&block, size), None, None)
            }
            Change::Move(index, each) => {
                let old = pick(index);
                let anchor = pick(each.anchors[0]).name;
                let place = match each.form {
                    0 => Place::At(each.edge),
                    1 => Place::With(anchor),
                    _ => Place::Beside { side: each.side, anchors: vec![anchor] },
                };
                let step = Step { place, size: each.size, max: each.max, ..old };
                (before.place(step.clone()), None, Some(step))
            }
        };
        let Ok(changed) = result else { return Ok(()); };
        let after = &changed.layout;
        // The plan is good, and it builds the tree of the result.
        let again = Layout::parse(&after.lines());
        prop_assert_eq!(again.as_ref().map(Layout::tree), Ok(after.tree()));
        // Each name stays, but for a hidden block.
        let mut wanted = names(&before);
        if let Some(block) = &gone {
            wanted.remove(block.as_str());
        }
        prop_assert_eq!(names(after), wanted);
        // A change that mu did not write again keeps each other line.
        if !changed.rewritten {
            let touched = gone.as_ref().or(moved.as_ref().map(|step| &step.name));
            let other = |layout: &Layout| -> BTreeSet<String> {
                layout
                    .steps()
                    .iter()
                    .filter(|step| Some(&step.name) != touched)
                    .map(ToString::to_string)
                    .collect()
            };
            if touched.is_some() {
                prop_assert_eq!(other(after), other(&before));
            }
        }
        // A moved block has the place of its step in the plan that builds the screen.
        if let (Some(step), false) = (&moved, changed.rewritten) {
            prop_assert!(after.steps().contains(step), "{:?}", after.lines());
        }
    }
}

// The solver.

use mu_config::layout::{Area, preview, solve};

fn solved(lines: &[&str], width: u16, height: u16) -> mu_config::layout::Solved {
    solve(&layout(lines), Area::new(width, height), &|_, _| 1)
}

/// The rectangle of the pane of `name` as `(first column, last column, first row, last row)`,
/// each from 1.
fn rect(solved: &mu_config::layout::Solved, name: &str) -> (u16, u16, u16, u16) {
    let area = solved
        .pane_of(&name_of(name))
        .unwrap_or_else(|| panic!("no pane of {name}"))
        .area;
    (
        area.x + 1,
        area.x + area.width,
        area.y + 1,
        area.y + area.height,
    )
}

#[test]
fn the_sidebar_divider_is_in_column_56() {
    let solved = solved(sidebar_lines(), 80, 24);
    assert_eq!(rect(&solved, "notices"), (57, 80, 3, 20));
    assert_eq!(rect(&solved, "main"), (1, 55, 3, 20));
    assert!(
        solved.dividers.contains(&Area {
            x: 55,
            y: 2,
            width: 1,
            height: 18
        }),
        "{:?}",
        solved.dividers
    );
    assert_eq!(rect(&solved, "tabs"), (1, 80, 1, 1));
    assert_eq!(rect(&solved, "statusline"), (1, 80, 24, 24));
}

#[test]
fn a_width_on_a_second_editor() {
    let lines = [
        "output",
        "editor below main",
        "editor as scratch right of editor, 37%",
    ];
    let solved = solved(&lines, 80, 24);
    assert_eq!(rect(&solved, "editor"), (1, 50, 24, 24));
    assert_eq!(rect(&solved, "scratch"), (52, 80, 24, 24));
}

#[test]
fn a_count_of_columns_on_an_editor() {
    let lines = [
        "output",
        "editor below main",
        "editor as scratch left of editor, 20",
    ];
    let solved = solved(&lines, 80, 24);
    assert_eq!(rect(&solved, "scratch"), (1, 20, 24, 24));
    assert_eq!(rect(&solved, "editor"), (22, 80, 24, 24));
}

#[test]
fn an_editor_along_the_left_edge() {
    let lines = [
        "output",
        "editor below main",
        "editor as scratch at left, 25%",
    ];
    assert_eq!(rect(&solved(&lines, 80, 24), "scratch"), (1, 20, 1, 24));
}

#[test]
fn the_width_of_an_editor_in_a_narrow_terminal() {
    let lines = [
        "output",
        "editor below main",
        "editor as scratch right of editor, 10%",
    ];
    assert_eq!(rect(&solved(&lines, 40, 24), "scratch"), (31, 40, 24, 24));
}

#[test]
fn the_width_of_an_editor_inside_a_narrow_column() {
    let lines = [
        "output",
        "editor below main",
        "editor as scratch right of editor, 10%",
        "output as chat right of main and editor, 90%",
    ];
    let solved = solved(&lines, 40, 24);
    let columns = |name| {
        let (first, last, ..) = rect(&solved, name);
        last + 1 - first
    };
    assert_eq!(["editor", "scratch", "chat"].map(columns), [1, 10, 27]);
}

#[test]
fn an_editor_with_no_width_in_a_narrow_terminal() {
    let lines = [
        "output",
        "editor below main",
        "output as side right of editor, 90%",
    ];
    let (first, last, ..) = rect(&solved(&lines, 40, 24), "editor");
    assert_eq!((first, last), (1, 3));
}

#[test]
fn two_percents_past_the_split() {
    let solved = solved(
        &[
            "editor",
            "output right of editor, 60%",
            "output as b right of editor, 60%",
        ],
        100,
        10,
    );
    let (editor, a, b) = (
        rect(&solved, "editor"),
        rect(&solved, "main"),
        rect(&solved, "b"),
    );
    assert!(editor.1 >= editor.0, "{editor:?}");
    assert_eq!(a.1, 100);
    assert!(b.0 > editor.1 && a.0 > b.1, "{editor:?} {b:?} {a:?}");
}

#[test]
fn a_count_past_the_screen() {
    let solved = solved(&["editor", "output above editor, 500"], 80, 24);
    assert_eq!(rect(&solved, "main"), (1, 80, 1, 22));
    assert_eq!(rect(&solved, "editor"), (1, 80, 24, 24));
}

#[test]
fn two_large_counts_in_one_split() {
    let solved = solved(
        &[
            "editor",
            "output above editor, 65535",
            "output as b above editor, 65535",
        ],
        80,
        24,
    );
    assert_eq!(rect(&solved, "editor"), (1, 80, 24, 24));
}

proptest! {
    #[test]
    fn solve_stays_inside_the_area(
        moves in prop::collection::vec(a_move(), 0..24),
        width in 0_u16..=300,
        height in 0_u16..=100,
        rows in 0_u16..=u16::MAX,
    ) {
        let layout = grown(&moves);
        let area = Area::new(width, height);
        let solved = solve(&layout, area, &|_, _| rows);
        let cells = solved
            .panes
            .iter()
            .map(|pane| pane.area)
            .chain(solved.dividers.iter().copied());
        let mut taken = vec![false; usize::from(width) * usize::from(height)];
        for each in cells {
            prop_assert!(
                u32::from(each.x) + u32::from(each.width) <= u32::from(width)
                    && u32::from(each.y) + u32::from(each.height) <= u32::from(height),
                "{:?} in {:?}: {:?}", each, area, layout.lines()
            );
            for row in each.y..each.y + each.height {
                for column in each.x..each.x + each.width {
                    let index = usize::from(row) * usize::from(width) + usize::from(column);
                    prop_assert!(!taken[index], "{:?} twice: {:?}", each, layout.lines());
                    taken[index] = true;
                }
            }
        }
    }
}

/// Whether `divider` lies on the outer edge of a screen of `width` by `height`: a rule of
/// rows on the first or the last row, or a rule of columns on the first or the last column.
fn on_the_edge(divider: Area, width: u16, height: u16) -> bool {
    let rows = divider.y == 0 || divider.y + divider.height >= height;
    let columns = divider.x == 0 || divider.x + divider.width >= width;
    if divider.height == 1 && divider.width == 1 {
        rows && columns
    } else if divider.height == 1 {
        rows
    } else {
        columns
    }
}

proptest! {
    #[test]
    fn no_rule_on_the_outer_edge_of_any_layout(
        moves in prop::collection::vec(a_move(), 0..24),
        width in 0_u16..=300,
        height in 0_u16..=100,
        rows in 0_u16..=u16::MAX,
    ) {
        let layout = grown(&moves);
        let solved = solve(&layout, Area::new(width, height), &|_, _| rows);
        for divider in &solved.dividers {
            prop_assert!(
                !on_the_edge(*divider, width, height),
                "{:?} at {}x{}: {:?}", divider, width, height, layout.lines()
            );
        }
    }

    #[test]
    fn no_rule_cell_in_a_pane(
        moves in prop::collection::vec(a_move(), 0..24),
        width in 0_u16..=300,
        height in 0_u16..=100,
    ) {
        let layout = grown(&moves);
        let solved = solve(&layout, Area::new(width, height), &|_, _| 1);
        for divider in &solved.dividers {
            for row in divider.y..divider.y + divider.height {
                for column in divider.x..divider.x + divider.width {
                    prop_assert!(
                        solved.pane_at(column, row).is_none(),
                        "{},{} of {:?}: {:?}", column, row, divider, layout.lines()
                    );
                }
            }
        }
    }
}

/// The rows of the default layout at 80 columns that hold a rule of rows.
fn rule_rows_of_default(height: u16) -> Vec<u16> {
    let lines = BUILT_IN[0].lines;
    solved(lines, 80, height)
        .dividers
        .iter()
        .filter(|divider| divider.height == 1 && divider.width > 1)
        .map(|divider| divider.y)
        .collect()
}

/// The rows of the default layout at 80 columns that no pane and no divider covers.
fn empty_rows_of_default(height: u16) -> Vec<u16> {
    let solved = solved(BUILT_IN[0].lines, 80, height);
    let areas: Vec<_> = solved
        .panes
        .iter()
        .map(|pane| pane.area)
        .chain(solved.dividers.iter().copied())
        .collect();
    (0..height)
        .filter(|y| {
            !areas
                .iter()
                .any(|area| area.y <= *y && *y < area.y + area.height)
        })
        .collect()
}

#[test]
fn no_empty_row_in_a_short_terminal() {
    for height in 1..=30 {
        assert_eq!(
            empty_rows_of_default(height),
            [] as [u16; 0],
            "height {height}"
        );
    }
}

#[test]
fn the_editor_keeps_its_row_at_a_height_of_2() {
    let solved = solved(BUILT_IN[0].lines, 80, 2);
    let editor = solved
        .pane_of(&BlockName::new("editor").unwrap())
        .expect("a pane of the editor")
        .area;
    assert_eq!((editor.y, editor.height), (1, 1));
}

#[test]
fn no_rule_on_the_last_row_at_a_height_of_2() {
    assert!(
        !rule_rows_of_default(2).contains(&1),
        "{:?}",
        rule_rows_of_default(2)
    );
}

#[test]
fn no_rule_on_the_last_row_at_a_height_of_5() {
    assert!(
        !rule_rows_of_default(5).contains(&4),
        "{:?}",
        rule_rows_of_default(5)
    );
}

#[test]
fn the_rules_of_the_default_layout() {
    // From 0: row 0 is the tabs, row 1 a rule, rows 2 to 19 main, row 20 a rule, row 21 the
    // editor, row 22 a rule and row 23 the statusline.
    assert_eq!(rule_rows_of_default(24), [1, 20, 22]);
}

#[test]
fn the_picture_of_the_sidebar() {
    let picture = preview(&layout(sidebar_lines()), 40, 12).join("\n");
    println!("{picture}");
    assert!(
        picture.contains("notices") && picture.contains('┬'),
        "{picture}"
    );
}

// The name of a layout that a save from a built-in layout writes.

use mu_config::{Choice, DeviceName, LayoutName, SaveTarget, SurfaceName, WorldKey};

/// The name that a save of a change of the built-in layout `default` writes.
fn save_target(choice: &Choice, device: &DeviceName) -> Result<LayoutName, mu_config::NameError> {
    mu_config::save_target(choice, "default", device.as_str()).map(|target| target.name().clone())
}

fn device(name: &str) -> DeviceName {
    DeviceName::new(name).expect("a device name")
}

fn entry(key: &str) -> Choice {
    Choice::Entry(key.parse::<WorldKey>().expect("a world key"))
}

#[test]
fn a_save_from_the_field_takes_the_device_name() {
    let name = save_target(&Choice::Default, &device("laptop")).expect("good");
    assert_eq!(name.as_str(), "laptop");
}

#[test]
fn a_surface_gives_a_name_with_the_device() {
    let name = |surface: &str| {
        let surface = SurfaceName::new(surface).expect("a surface name");
        let base = mu_config::base_name("laptop", surface.as_str());
        let target = mu_config::save_target(&entry("alpha/aria"), "default", &base);
        target.expect("good").name().to_string()
    };
    assert_eq!(name("default"), "laptop.alpha.aria");
    assert_eq!(name("chat"), "laptop-chat.alpha.aria");
}

#[test]
fn a_base_name_of_64_and_of_65_characters() {
    let saved = |device: usize| {
        let surface = SurfaceName::new("chat").expect("a surface name");
        let base = mu_config::base_name(&"a".repeat(device), surface.as_str());
        mu_config::save_target(&Choice::Default, "default", &base)
    };
    assert!(saved(59).is_ok());
    let error = saved(60).expect_err("65 characters");
    assert!(error.to_string().contains("64"), "{error}");
}

#[test]
fn a_world_entry_gives_a_name_with_the_world() {
    let name = save_target(&entry("alpha/aria"), &device("laptop")).expect("good");
    assert_eq!(name.as_str(), "laptop.alpha.aria");
}

#[test]
fn a_game_entry_gives_a_name_with_the_game() {
    let name = save_target(&entry("alpha"), &device("laptop")).expect("good");
    assert_eq!(name.as_str(), "laptop.alpha");
}

#[test]
fn a_name_over_64_characters_is_an_error() {
    let error = save_target(&entry("alpha/aria"), &device(&"a".repeat(60))).expect_err("71");
    assert!(error.to_string().contains("64"), "{error}");
}

#[test]
fn a_saved_name_of_64_characters() {
    // The device name, a dot and the key `alpha` make 64 characters.
    assert!(save_target(&entry("alpha"), &device(&"a".repeat(58))).is_ok());
}

#[test]
fn a_saved_name_of_65_characters() {
    assert!(save_target(&entry("alpha"), &device(&"a".repeat(59))).is_err());
}

#[test]
fn a_device_with_a_built_in_name() {
    let error = save_target(&Choice::Default, &device("default")).expect_err("built in");
    assert!(error.to_string().contains("built-in"), "{error}");
}

#[test]
fn a_device_named_dot() {
    assert!(save_target(&Choice::Default, &device(".")).is_err());
    assert!(save_target(&Choice::Default, &device("..")).is_err());
}

proptest! {
    #[test]
    fn a_save_target_is_a_good_name(
        device_name in "[a-z0-9._-]{1,64}",
        game in "[a-z][a-z0-9-]{0,12}",
        character in proptest::option::of("[a-z][a-z0-9-]{0,12}"),
        with_entry in any::<bool>(),
    ) {
        let key = character.map_or_else(|| game.clone(), |character| format!("{game}/{character}"));
        let choice = if with_entry { entry(&key) } else { Choice::Default };
        // The name that the save rule gives: the device name, then the key with dots.
        let wanted = if with_entry {
            format!("{device_name}.{}", key.replace('/', "."))
        } else {
            device_name.clone()
        };
        match save_target(&choice, &device(&device_name)) {
            Ok(name) => {
                prop_assert_eq!(name.as_str(), wanted.as_str());
                prop_assert!(wanted.chars().count() <= 64);
            }
            Err(_) => prop_assert!(
                wanted.chars().count() > 64
                    || BUILT_IN.iter().any(|each| each.name == wanted)
                    || wanted == "."
                    || wanted == "..",
                "{}", wanted
            ),
        }
    }
}

#[test]
fn a_save_to_a_layout_of_the_player_keeps_its_name() {
    let target = mu_config::save_target(&entry("alpha/aria"), "mine", "laptop");
    assert_eq!(
        target,
        Ok(SaveTarget::Same(LayoutName::new("mine").expect("a name")))
    );
}

#[test]
fn a_save_from_a_built_in_layout_gives_a_new_layout() {
    let target = mu_config::save_target(&Choice::Default, "default", "laptop");
    assert_eq!(
        target,
        Ok(SaveTarget::New(LayoutName::new("laptop").expect("a name")))
    );
}

// The range of a resize.

#[test]
fn a_border_in_a_split_of_21_columns() {
    // 48 to 52 percent of 21 columns give 10 columns to each side of the divider.
    let plan = layout(sidebar_lines());
    let low = plan
        .resize_border(&name_of("notices"), 2, 21)
        .expect("good");
    assert_eq!(
        low.layout.lines()[4],
        "output as notices right of main, 48%"
    );
    let high = plan
        .resize_border(&name_of("notices"), 20, 21)
        .expect("good");
    assert_eq!(
        high.layout.lines()[4],
        "output as notices right of main, 52%"
    );
}

#[test]
fn a_larger_block_in_80_columns_stops_at_87_percent() {
    let plan = layout(sidebar_lines());
    let changed = plan
        .resize_by(&name_of("notices"), 20, 24, 80)
        .expect("good");
    assert_eq!(
        changed.layout.lines()[4],
        "output as notices right of main, 87%"
    );
    // 87 percent of 80 columns is 69 columns, which leaves 10 columns and the divider.
    let solved = solve(&changed.layout, Area::new(80, 24), &|_, _| 1);
    assert_eq!(
        solved.pane_of(&name_of("main")).expect("a pane").area.width,
        10
    );
}

#[test]
fn a_size_text_of_fill_removes_the_size() {
    use mu_config::layout::Change;
    assert_eq!(
        Change::sized(name_of("notices"), "fill"),
        Ok(Change::Fill(name_of("notices")))
    );
    assert_eq!(
        Change::sized(name_of("notices"), " 40% "),
        Ok(Change::Size(name_of("notices"), percent(40)))
    );
    assert!(Change::sized(name_of("notices"), "wide").is_err());
}

/// The name of each block whose pane is a whole part with a width.
fn with_a_width(node: &Node) -> Vec<&BlockName> {
    let Node::Split { dir, parts } = node else {
        return Vec::new();
    };
    parts
        .iter()
        .flat_map(|part| match &part.node {
            Node::Pane(blocks) if *dir == Dir::Columns && part.size.is_some() => {
                blocks.iter().map(|block| &block.name).collect()
            }
            inner => with_a_width(inner),
        })
        .collect()
}

proptest! {
    #[test]
    fn a_text_pane_keeps_its_smallest_size(moves in prop::collection::vec(a_move(), 0..24)) {
        // A screen of 300 by 100 has room for each of at most 8 outputs at 10 by 2.
        let layout = grown(&moves);
        let solved = solve(&layout, Area::new(300, 100), &|_, _| 1);
        for pane in &solved.panes {
            if pane.blocks.iter().any(|block| block.kind == BlockKind::Output) {
                prop_assert!(
                    pane.area.width >= 10 && pane.area.height >= 2,
                    "{:?} in {:?}", pane.area, layout.lines()
                );
            }
        }
        let wide = with_a_width(layout.tree());
        for editor in layout.names_of(BlockKind::Editor) {
            let least = if wide.contains(&editor) { 10 } else { 1 };
            let columns = solved.pane_of(editor).map_or(0, |pane| pane.area.width);
            prop_assert!(columns >= least, "{editor}: {columns} in {:?}", layout.lines());
        }
    }
}

/// A plan with the block `notices` in a split of two text panes, in the direction `dir`.
fn two_panes(dir: Dir) -> Layout {
    // The editor is on the other side, so the split of the two panes takes the whole screen
    // in its direction.
    let (editor, notices) = match dir {
        Dir::Columns => ("below", "right of"),
        Dir::Rows => ("right of", "below"),
    };
    layout(&[
        "output",
        &format!("editor {editor} main"),
        &format!("output as notices {notices} main, 50%"),
    ])
}

/// Whether the percent `percent` of `notices` is good on a screen of `area`: the solver gives
/// the block that percent of the `total` cells of its split, rounded down, and both text panes
/// keep the smallest size. The solver holds each pane at its smallest size, so a percent that
/// is not good shows other cells than the plan says.
fn a_good_percent(plan: &Layout, percent: u8, area: Area, dir: Dir, total: u16) -> bool {
    let sized = plan
        .resize(&name_of("notices"), Size::Part(PartSize::Percent(percent)))
        .expect("a percent from 10 to 90");
    let solved = solve(&sized.layout, area, &|_, _| 1);
    let cells = |name: &str| {
        solved.pane_of(&name_of(name)).map(|pane| match dir {
            Dir::Columns => pane.area.width,
            Dir::Rows => pane.area.height,
        })
    };
    let least = match dir {
        Dir::Columns => 10,
        Dir::Rows => 2,
    };
    let nominal = u32::from(total) * u32::from(percent) / 100;
    cells("notices").is_some_and(|got| u32::from(got) == nominal && got >= least)
        && cells("main").is_some_and(|got| got >= least)
}

proptest! {
    #[test]
    fn a_border_gives_a_percent_that_keeps_both_panes(
        total in prop_oneof![0_u16..400, any::<u16>()],
        cells in any::<u16>(),
        columns in any::<bool>(),
    ) {
        let dir = if columns { Dir::Columns } else { Dir::Rows };
        let area = if columns { Area::new(total, 24) } else { Area::new(80, total) };
        let plan = two_panes(dir);
        // The client takes the cells of the split from the border of the block.
        let solved = solve(&plan, area, &|_, _| 1);
        let Some(border) = solved.borders.iter().find(|border| border.owner == name_of("notices"))
        else {
            return Ok(());
        };
        let total = border.total;
        let good: Vec<u8> = (10..=90)
            .filter(|percent| a_good_percent(&plan, *percent, area, dir, total))
            .collect();
        let changed = plan.resize_border(&name_of("notices"), cells, total);
        if good.is_empty() {
            // No percent keeps both panes, so the change is refused.
            prop_assert!(changed.is_err(), "{:?}", changed);
        } else {
            let changed = changed.expect("a good percent exists");
            let line = changed.layout.lines()[2].clone();
            let percent: u8 = line
                .rsplit_once(", ")
                .and_then(|(_, size)| size.strip_suffix('%'))
                .and_then(|text| text.parse().ok())
                .expect("a percent");
            prop_assert!(good.contains(&percent), "{} of {:?}", percent, good);
            // The percent is the good one that is nearest to the cells of the drag.
            let asked = (u32::from(cells) * 100).div_ceil(u32::from(total.max(1)));
            let nearest = u32::from(percent).abs_diff(asked);
            prop_assert!(good.iter().all(|each| u32::from(*each).abs_diff(asked) >= nearest));
        }
    }
}

#[test]
fn an_output_line_with_no_as_has_the_name_main() {
    let plan = layout(&["output", "editor below main"]);
    assert_eq!(
        plan.names_of(BlockKind::Output).collect::<Vec<_>>(),
        [&name_of("main")]
    );
    // The writer gives the line back with no `as`.
    assert_eq!(plan.lines()[0], "output");
    assert_eq!(step_of("output as main").to_string(), "output");
    assert_eq!(step_of("output as output").to_string(), "output as output");
}

#[test]
fn the_numbered_lines_of_a_plan() {
    let plan = layout(&["output", "editor below main"]);
    assert_eq!(plan.numbered(), ["1. output", "2. editor below main"]);
}

// The limits of a line, and a step that no sentence gives.

#[test]
fn a_line_of_256_characters_is_read() {
    let line = format!("editor below main{}", " ".repeat(239));
    assert_eq!(line.chars().count(), 256);
    assert!(Layout::parse(&["output".to_owned(), line]).is_ok());
}

#[test]
fn a_line_of_257_characters_is_refused() {
    let line = format!("editor{}", " ".repeat(251));
    let text = Layout::parse(&[line]).expect_err("a long line").to_string();
    assert!(text.contains("line 1") && text.contains("256"), "{text}");
}

#[test]
fn an_anchor_twice_in_one_line_is_refused() {
    let text = error(&["output", "editor below main and main"]);
    assert!(text.contains("line 2") && text.contains("twice"), "{text}");
}

#[test]
fn a_step_with_no_anchor_is_an_error() {
    let bad = Step {
        kind: BlockKind::Editor,
        name: BlockName::of(BlockKind::Editor),
        place: Place::Beside {
            side: Side::Below,
            anchors: Vec::new(),
        },
        size: None,
        max: None,
    };
    let text = Layout::from_steps(vec![step_of("output"), bad])
        .expect_err("no anchor")
        .to_string();
    assert!(text.contains("line 2") && text.contains("anchor"), "{text}");
}

/// A plan of `main`, the editor, six outputs with names of 32 characters above the editor, and
/// then the line `last` with a seventh output above all six. `size` is the text of its size, with its comma.
fn seven_outputs(size: &str) -> Vec<String> {
    let names: Vec<String> = "abcdef"
        .chars()
        .map(|first| format!("{first}{}", "x".repeat(31)))
        .collect();
    let mut lines = vec!["output".to_owned(), "editor below main".to_owned()];
    lines.extend(
        names
            .iter()
            .map(|name| format!("output as {name} above editor")),
    );
    let last = format!("g{}", "x".repeat(17));
    lines.push(format!(
        "output as {last} above {}{size}",
        names.join(" and ")
    ));
    lines
}

#[test]
fn a_line_that_mu_writes_with_256_characters_is_read() {
    let lines = seven_outputs(", 30");
    assert_eq!(lines[8].chars().count(), 256);
    let layout = Layout::parse(&lines).expect("good");
    assert_eq!(layout.lines(), lines);
}

#[test]
fn a_line_that_mu_writes_with_more_than_256_characters_is_refused() {
    // The line has 256 characters, and mu writes `,300` as `, 300`, which makes 257.
    let lines = seven_outputs(",300");
    assert_eq!(lines[8].chars().count(), 256);
    let text = Layout::parse(&lines)
        .expect_err("the written line is too long")
        .to_string();
    assert!(text.contains("line 9") && text.contains("256"), "{text}");
}

#[test]
fn a_resize_that_makes_a_line_too_long_is_refused() {
    // The line has 255 characters with the size `, 3`, 256 with `, 30` and 257 with `, 300`.
    let lines = seven_outputs(", 3");
    assert_eq!(lines[8].chars().count(), 255);
    let layout = Layout::parse(&lines).expect("good");
    let last = name_of(&format!("g{}", "x".repeat(17)));
    assert!(layout.resize(&last, cells(30)).is_ok());
    let text = layout
        .resize(&last, cells(300))
        .expect_err("257 characters")
        .to_string();
    assert!(text.contains("256"), "{text}");
}

#[test]
fn a_word_of_an_error_holds_no_control_character() {
    let text = Layout::parse(&["editor", "\u{1b}[2J above editor"])
        .expect_err("no block")
        .to_string();
    assert!(!text.chars().any(char::is_control), "{text:?}");
    let size = Size::parse("\u{1b}[2J").expect_err("no size").to_string();
    assert!(!size.chars().any(char::is_control), "{size:?}");
}

proptest! {
    #[test]
    fn the_lines_of_a_plan_read_back(moves in prop::collection::vec(a_move(), 0..24)) {
        let layout = grown(&moves);
        let read = Layout::parse(&layout.lines());
        prop_assert_eq!(read, Ok(layout));
    }
}

// The tables and the quiet streams.

/// The layout of a file with `lines` and then the TOML text `rest`.
fn file_of(lines: &[&str], rest: &str) -> Result<Layout, String> {
    let quoted: Vec<String> = lines.iter().map(|line| format!("\"{line}\"")).collect();
    let text = format!("place = [{}]\n{rest}", quoted.join(", "));
    let file: LayoutFile = toml::from_str(&text).map_err(|error| error.to_string())?;
    Layout::from_file(&file).map_err(|error| error.to_string())
}

fn good(lines: &[&str], rest: &str) -> Layout {
    file_of(lines, rest).unwrap_or_else(|error| panic!("{rest}: {error}"))
}

fn bad(lines: &[&str], rest: &str) -> String {
    file_of(lines, rest).expect_err("the layout is bad")
}

const COMMS: &[&str] = &["output", "editor below main", "output as comms below main"];

const COMMS_TABLE: &str = "[outputs.comms]\nshow = [\"chan-*\"]\nworlds = [\"*\"]\n";

#[test]
fn a_quiet_pattern_of_65_characters() {
    let text = bad(&COMMS[..2], &format!("quiet = [\"{}\"]\n", "a".repeat(65)));
    assert!(text.contains("quiet") && text.contains("64"), "{text}");
}

#[test]
fn a_table_of_the_editor() {
    let text = bad(&COMMS[..2], "[outputs.editor]\nshow = [\"pages\"]\n");
    assert!(text.contains("outputs.editor"), "{text}");
}

#[test]
fn an_empty_table_of_the_editor() {
    let text = bad(&COMMS[..2], "[outputs.editor]\n");
    assert!(text.contains("outputs.editor"), "{text}");
}

#[test]
fn an_unknown_field_of_a_table() {
    let text = bad(&COMMS[..2], "[outputs.main]\nshows = [\"main\"]\n");
    assert!(text.contains("shows"), "{text}");
}

#[test]
fn a_key_that_is_no_name() {
    let text = bad(&COMMS[..2], "[outputs.\"a.b\"]\n");
    assert!(text.contains("a.b"), "{text}");
}

#[test]
fn two_keys_for_one_id() {
    let text = bad(&COMMS[..2], "[outputs.comms]\n[outputs.Comms]\n");
    assert!(text.contains("comms"), "{text}");
}

#[test]
fn a_table_and_its_patterns_in_upper_case() {
    let layout = good(
        &[
            "output",
            "editor below main",
            "output as Comms right of main",
        ],
        "[outputs.COMMS]\nshow = [\"Chan-*\"]\n",
    );
    assert_eq!(
        (layout.lines()[2].as_str(), layout.tables_text()),
        (
            "output as comms right of main",
            vec![
                "[outputs.comms]".to_owned(),
                "show = [\"chan-*\"]".to_owned()
            ]
        )
    );
}

#[test]
fn a_table_at_its_default_is_not_kept() {
    let layout = good(COMMS, "[outputs.comms]\nomit = []\n");
    assert!(layout.outputs().is_empty());
}

fn tables_of(count: usize) -> String {
    let tables: Vec<String> = (0..count)
        .map(|number| format!("[outputs.o{number}]\nworlds = [\"*\"]\n"))
        .collect();
    tables.concat()
}

#[test]
fn thirty_two_tables_are_not_too_many() {
    assert_eq!(good(&COMMS[..2], &tables_of(32)).outputs().len(), 32);
}

#[test]
fn too_many_tables() {
    let text = bad(&COMMS[..2], &tables_of(33));
    assert!(text.contains("32"), "{text}");
}

#[test]
fn a_bad_list_names_its_field_and_pattern() {
    for (rest, parts) in [
        (
            "[outputs.side]\nshow = [\"chan-*\", \"!chan-ooc\"]\n",
            ["outputs.side.show", "!chan-ooc"],
        ),
        (
            "[outputs.side]\nshow = []\n",
            ["outputs.side.show", "1 pattern"],
        ),
        (
            "[outputs.side]\nomit = [\"re:chan\"]\n",
            ["outputs.side.omit", "re:chan"],
        ),
        (
            "[outputs.side]\nshow = [\"30\"]\n",
            ["outputs.side.show", "30"],
        ),
        ("quiet = [\"at\"]\n", ["quiet", "at"]),
    ] {
        let text = bad(&COMMS[..2], rest);
        assert!(
            parts.iter().all(|part| text.contains(part)),
            "{rest}: {text}"
        );
    }
}

#[test]
fn a_quiet_list_of_33_patterns() {
    let rest = format!("quiet = [{}]\n", vec!["\"a\""; 33].join(", "));
    let text = bad(&COMMS[..2], &rest);
    assert!(text.contains("quiet") && text.contains("32"), "{text}");
}

#[test]
fn a_quiet_line_is_no_line() {
    let text = error(&["output", "editor below main", "quiet sent"]);
    assert!(text.contains("line 3") && text.contains("quiet"), "{text}");
}

#[test]
fn a_sentence_names_no_stream() {
    let text = error(&["editor", "output as comms showing chan-* above editor"]);
    assert!(
        text.contains("line 2") && text.contains("showing"),
        "{text}"
    );
}

#[test]
fn a_sentence_names_no_scope() {
    let text = error(&[
        "output",
        "editor below main",
        "output as chat of all worlds right of main",
    ]);
    assert!(text.contains("line 3") && text.contains("`of`"), "{text}");
}

#[test]
fn the_words_of_the_old_sentences_are_names() {
    for word in ["all", "worlds", "showing"] {
        let line = format!("output as {word} right of main");
        assert_eq!(step_of(&line).to_string(), line);
    }
}

#[test]
fn the_text_of_the_quiet_streams_and_the_tables() {
    let layout = good(
        COMMS,
        "quiet = [\"sent\", \"chan-*\"]\n[outputs.comms]\nshow = [\"pages\"]\nomit = [\"ooc\"]\nworlds = [\"alpha/*\", \"beta/bryn\"]\n[outputs.main]\nomit = [\"pages\"]\n",
    );
    assert_eq!(
        layout.tables_text(),
        [
            "quiet = [\"sent\", \"chan-*\"]",
            "[outputs.comms]",
            "show = [\"pages\"]",
            "omit = [\"ooc\"]",
            "worlds = [\"alpha/*\", \"beta/bryn\"]",
            "[outputs.main]",
            "omit = [\"pages\"]",
        ]
    );
}

#[test]
fn the_default_layout_has_quiet_sent() {
    let default = BUILT_IN[0].layout().expect("valid");
    assert_eq!(default.tables_text(), ["quiet = [\"sent\"]"]);
    assert_eq!(default.lines().len(), 4);
}

fn streams(texts: &[&str]) -> Vec<StreamName> {
    texts
        .iter()
        .map(|text| StreamName::new(text).expect("a name"))
        .collect()
}

#[test]
fn an_omitted_line_names_the_stream_of_no_show_or_else_the_omitted_one() {
    let omit_pages = good(&COMMS[..2], "[outputs.main]\nomit = [\"pages\"]\n");
    let line = streams(&["pages", "main"]);
    assert_eq!(omit_pages.showing(None, &line).count(), 0);
    assert_eq!(omit_pages.unshown(None, &line), [&line[0]]);

    let wildcard = good(
        &COMMS[..2],
        "quiet = [\"chan-ooc\"]\n[outputs.main]\nshow = [\"main\", \"notices\", \"chan-*\"]\nomit = [\"chan-ooc\"]\n",
    );
    let line = streams(&["chan-ooc", "main"]);
    assert_eq!(wildcard.showing(None, &line).count(), 0);
    assert_eq!(wildcard.unshown(None, &line), Vec::<&StreamName>::new());
}

/// The names of the unshown streams of `sets` for `world`, each with the output that omits it.
fn unshown_of(layout: &Layout, world: Option<&str>, sets: &[&[&str]]) -> Vec<String> {
    let seen: Vec<Vec<StreamName>> = sets.iter().map(|set| streams(set)).collect();
    layout
        .unshown_streams(world, &seen)
        .into_iter()
        .map(|unshown| match unshown.omitted_by {
            Some(block) => format!("{} omitted by {block}", unshown.name),
            None => unshown.name.to_string(),
        })
        .collect()
}

const OMIT_PAGES: &str = "[outputs.main]\nomit = [\"pages\"]\n";

#[test]
fn a_quiet_stream_is_not_unshown() {
    let layout = good(&COMMS[..2], "quiet = [\"chan-ooc\"]\n");
    assert_eq!(
        unshown_of(&layout, None, &[&["chan-ooc"]]),
        Vec::<String>::new()
    );
}

#[test]
fn a_shown_line_gives_no_unshown_stream() {
    let layout = good(&COMMS[..2], "");
    assert_eq!(
        unshown_of(&layout, None, &[&["chan-ooc", "main"]]),
        Vec::<String>::new()
    );
}

#[test]
fn an_omitted_stream_names_its_output() {
    let layout = good(&COMMS[..2], OMIT_PAGES);
    assert_eq!(
        unshown_of(&layout, None, &[&["pages", "main"], &["chan-ooc"]]),
        ["chan-ooc", "pages omitted by main"]
    );
}

#[test]
fn a_plain_omit_name_is_unshown_with_no_line() {
    let layout = good(&COMMS[..2], OMIT_PAGES);
    assert_eq!(unshown_of(&layout, None, &[]), ["pages omitted by main"]);
}

#[test]
fn a_plain_omit_name_that_a_line_held_adds_nothing() {
    let layout = good(SIDE, "[outputs.side]\nshow = [\"*\"]\nomit = [\"pages\"]\n");
    assert_eq!(
        unshown_of(&layout, None, &[&["pages", "main"]]),
        Vec::<String>::new()
    );
}

#[test]
fn an_omit_of_another_world_adds_nothing() {
    let layout = good(
        SIDE,
        "[outputs.side]\nworlds = [\"beta/*\"]\nomit = [\"pages\"]\n",
    );
    assert_eq!(
        unshown_of(&layout, Some("alpha/aria"), &[]),
        Vec::<String>::new()
    );
}

#[test]
fn a_pattern_that_is_no_stream_name_adds_nothing() {
    let layout = good(
        &COMMS[..2],
        "[outputs.main]\nomit = [\"-foo\", \"__player_names\", \"chan-*\"]\n",
    );
    assert_eq!(unshown_of(&layout, None, &[]), Vec::<String>::new());
}

#[test]
fn an_output_of_another_world_does_not_show_a_stream() {
    let layout = good(
        SIDE,
        "[outputs.main]\nomit = [\"pages\"]\n[outputs.side]\nshow = [\"pages\"]\nworlds = [\"alpha/*\"]\n",
    );
    assert_eq!(
        unshown_of(&layout, Some("beta/bryn"), &[&["pages"]]),
        ["pages omitted by main"]
    );
}

proptest! {
    #[test]
    fn a_seen_set_that_shows_adds_no_name(
        show in prop::collection::vec(glob(), 1..3),
        omit in prop::collection::vec(glob(), 0..3),
        set in prop::collection::vec("[a-c][a-c0-9-]{0,2}", 1..4),
    ) {
        let table = format!(
            "[outputs.side]\nshow = {show:?}\nomit = {omit:?}\n",
        );
        let Ok(layout) = file_of(SIDE, &table) else {
            return Ok(());
        };
        let set: Vec<StreamName> = set
            .iter()
            .map(|text| StreamName::new(text).expect("the pattern gives a name"))
            .collect();
        prop_assume!(layout.showing(None, &set).next().is_some());
        let before = layout.unshown_streams(None, &[] as &[Vec<StreamName>]);
        for unshown in layout.unshown_streams(None, &[set]) {
            prop_assert!(before.contains(&unshown), "{unshown:?}");
        }
    }
}

#[test]
fn a_table_of_no_line_takes_no_line_and_no_notices() {
    let layout = good(&COMMS[..2], "[outputs.gone]\nshow = [\"pages\"]\n");
    assert_eq!(layout.showing(None, &streams(&["pages"])).count(), 0);
    let text = bad(
        &COMMS[..2],
        "[outputs.main]\nshow = [\"main\"]\n[outputs.gone]\nshow = [\"notices\"]\n",
    );
    assert!(text.contains("notices"), "{text}");
}

#[test]
fn the_only_output_of_the_notices_omits_them() {
    let text = bad(&COMMS[..2], "[outputs.main]\nomit = [\"notices\"]\n");
    assert!(text.contains("notices"), "{text}");
}

#[test]
fn the_main_output_of_all_the_worlds() {
    let text = bad(&COMMS[..2], "[outputs.main]\nworlds = [\"*\"]\n");
    assert!(
        text.contains("outputs.main") && text.contains("worlds"),
        "{text}"
    );
}

const SIDE: &[&str] = &[
    "output",
    "editor below main",
    "output as side right of main",
];

fn side_worlds(patterns: &[String]) -> String {
    let quoted: Vec<String> = patterns.iter().map(|text| format!("\"{text}\"")).collect();
    format!("[outputs.side]\nworlds = [{}]\n", quoted.join(", "))
}

#[test]
fn a_list_of_worlds_at_both_limits() {
    let long = format!("{}/{}", "a".repeat(64), "b".repeat(64));
    let mut patterns: Vec<String> = (0..31).map(|number| format!("g{number}/*")).collect();
    patterns.push(long.clone());
    let layout = good(SIDE, &side_worlds(&patterns));
    let table = layout.table(&name_of("side"));
    let worlds = table.worlds.expect("a list");
    assert_eq!((worlds.as_slice().len(), worlds.matches(&long)), (32, true));
}

#[test]
fn a_list_of_33_worlds() {
    let patterns: Vec<String> = (0..33).map(|number| format!("g{number}/*")).collect();
    let text = bad(SIDE, &side_worlds(&patterns));
    assert!(
        text.contains("outputs.side.worlds") && text.contains("32"),
        "{text}"
    );
}

#[test]
fn a_pattern_of_130_characters() {
    let text = bad(SIDE, &side_worlds(&[format!("{}*", "a".repeat(129))]));
    assert!(
        text.contains("outputs.side.worlds") && text.contains("129"),
        "{text}"
    );
}

#[test]
fn a_game_name_with_no_wildcard() {
    let text = bad(SIDE, &side_worlds(&["alpha".to_owned()]));
    assert!(
        text.contains("outputs.side.worlds") && text.contains("alpha"),
        "{text}"
    );
}

#[test]
fn an_empty_pattern() {
    let text = bad(SIDE, &side_worlds(&[String::new()]));
    assert!(text.contains("outputs.side.worlds"), "{text}");
}

#[test]
fn a_list_of_worlds_takes_only_its_worlds_and_no_world() {
    let layout = good(
        SIDE,
        "[outputs.main]\nomit = [\"pages\"]\n[outputs.side]\nshow = [\"pages\"]\nworlds = [\"alpha/*\"]\n",
    );
    let line = streams(&["pages"]);
    let side = |world| layout.showing(world, &line).cloned().collect::<Vec<_>>();
    assert_eq!(
        (
            side(Some("alpha/aria")),
            side(None),
            side(Some("beta/bryn"))
        ),
        (vec![name_of("side")], vec![name_of("side")], vec![])
    );
    assert_eq!(layout.unshown(Some("beta/bryn"), &line), [&line[0]]);
}

fn output(name: &str, change: TableChange) -> mu_config::layout::Change {
    mu_config::layout::Change::Output(name_of(name), change)
}

fn show(text: &str) -> TableChange {
    TableChange {
        show: Some(Patterns::read(text).expect("good")),
        ..TableChange::default()
    }
}

#[test]
fn a_change_sets_one_field_of_a_table() {
    let changed = good(COMMS, COMMS_TABLE)
        .apply(output(
            "comms",
            TableChange {
                omit: Some(Patterns::read("chan-ooc").expect("good")),
                ..TableChange::default()
            },
        ))
        .expect("good")
        .layout;
    assert_eq!(
        changed.tables_text(),
        [
            "[outputs.comms]",
            "show = [\"chan-*\"]",
            "omit = [\"chan-ooc\"]",
            "worlds = [\"*\"]"
        ]
    );
}

#[test]
fn a_change_back_to_the_default_drops_the_table() {
    let changed = good(COMMS, "[outputs.comms]\nshow = [\"chan-*\"]\n")
        .apply(output("comms", show("")))
        .expect("good")
        .layout;
    assert!(changed.outputs().is_empty());
}

#[test]
fn a_change_refuses_a_mistyped_name_and_the_editor() {
    for name in ["comm", "editor"] {
        let text = layout(COMMS)
            .apply(output(name, show("chan-*")))
            .expect_err("no output")
            .to_string();
        assert!(text.contains(name), "{text}");
    }
}

#[test]
fn a_change_refuses_a_main_with_no_notices() {
    let text = layout(COMMS)
        .apply(output(
            "main",
            TableChange {
                omit: Some(Patterns::read("notices").expect("good")),
                ..TableChange::default()
            },
        ))
        .expect_err("notices")
        .to_string();
    assert!(text.contains("notices"), "{text}");
}

#[test]
fn a_hidden_output_keeps_its_table() {
    let hidden = good(COMMS, COMMS_TABLE)
        .hide(&name_of("comms"))
        .expect("good")
        .layout;
    assert_eq!(
        hidden.table(&name_of("comms")).worlds,
        Some(WorldPatterns::every())
    );
    // Its table can still change.
    assert!(hidden.apply(output("comms", show("pages"))).is_ok());
    let text = hidden
        .place(step_of("editor as comms right of main"))
        .expect_err("a table names it")
        .to_string();
    assert!(text.contains("comms"), "{text}");
}

#[test]
fn a_move_and_a_rewrite_keep_the_tables_and_the_quiet_streams() {
    let before = good(
        &[
            "output",
            "output as notices right of main",
            "tabs above notices",
            "editor at bottom",
        ],
        "quiet = [\"sent\"]\n[outputs.notices]\nworlds = [\"*\"]\n",
    );
    let changed = before.hide(&name_of("notices")).expect("good");
    assert!(changed.rewritten);
    assert_eq!(changed.layout.tables_text(), before.tables_text());
    let moved = before
        .place(step_of("output as notices below main"))
        .expect("good");
    assert_eq!(moved.layout.tables_text(), before.tables_text());
}

#[test]
fn the_quiet_change() {
    let changed = layout(COMMS)
        .apply(mu_config::layout::Change::Quiet(
            Patterns::read("sent chan-*").expect("good"),
        ))
        .expect("good")
        .layout;
    assert_eq!(changed.tables_text(), ["quiet = [\"sent\", \"chan-*\"]"]);
}

/// One change of the screen for the property of the tables.
#[derive(Clone, Debug)]
enum ScreenChange {
    Hide(usize),
    Resize(usize, Size),
    Fill(usize),
    Move(usize, Move),
    Add(Move),
}

fn screen_change() -> impl Strategy<Value = ScreenChange> {
    prop_oneof![
        (0_usize..64).prop_map(ScreenChange::Hide),
        (0_usize..64, size()).prop_map(|(index, size)| ScreenChange::Resize(index, size)),
        (0_usize..64).prop_map(ScreenChange::Fill),
        (0_usize..64, a_move()).prop_map(|(index, each)| ScreenChange::Move(index, each)),
        a_move().prop_map(ScreenChange::Add),
    ]
}

proptest! {
    #[test]
    fn a_change_of_the_screen_keeps_the_tables_and_the_quiet_streams(
        moves in prop::collection::vec(a_move(), 0..16),
        tables in tables(),
        change in screen_change(),
    ) {
        let before = with_tables(&grown(&moves), tables);
        let steps = before.steps();
        let pick = |index: usize| steps[index % steps.len()].clone();
        let placed = |each: &Move, old: Step| {
            let anchor = pick(each.anchors[0]).name;
            let place = match each.form {
                0 => Place::At(each.edge),
                1 => Place::With(anchor),
                _ => Place::Beside { side: each.side, anchors: vec![anchor] },
            };
            Step { place, size: each.size, max: each.max, ..old }
        };
        let result = match change {
            ScreenChange::Hide(index) => before.hide(&pick(index).name),
            ScreenChange::Resize(index, size) => before.resize(&pick(index).name, size),
            ScreenChange::Fill(index) => before.fill(&pick(index).name),
            ScreenChange::Move(index, each) => before.place(placed(&each, pick(index))),
            ScreenChange::Add(each) => {
                let new = Step::new(each.kind, name_of("added"), Place::First);
                before.place(placed(&each, new))
            }
        };
        let Ok(changed) = result else { return Ok(()); };
        prop_assert_eq!(changed.layout.quiet(), before.quiet());
        prop_assert_eq!(changed.layout.outputs(), before.outputs());
    }
}

// The outputs that a layout must hold.

#[test]
fn no_main_output() {
    let layout = good(
        &["output as side", "editor below side"],
        "[outputs.side]\nshow = [\"pages\", \"chan-*\", \"notices\"]\n",
    );
    assert_eq!(layout.lines(), ["output as side", "editor below side"]);
}

#[test]
fn no_main_output_and_no_output_of_the_notices() {
    let text = bad(
        &["output as side", "editor below side"],
        "[outputs.side]\nshow = [\"pages\"]\n",
    );
    assert!(text.contains("notices"), "{text}");
}

#[test]
fn a_second_main_output() {
    let text = error(&[
        "output",
        "editor below main",
        "output as main right of editor",
    ]);
    assert!(text.contains("line 3") && text.contains("main"), "{text}");
}

#[test]
fn the_main_table_of_all_the_worlds_with_no_main() {
    let text = bad(
        &["output as notices", "editor below notices"],
        "[outputs.main]\nworlds = [\"*\"]\n",
    );
    assert!(text.contains("outputs.main"), "{text}");
}

#[test]
fn no_output_for_the_notices() {
    let text = bad(
        &COMMS[..2],
        "[outputs.main]\nshow = [\"main\", \"chan-*\"]\n",
    );
    assert!(text.contains("notices"), "{text}");
}

#[test]
fn a_layout_with_only_an_editor() {
    let text = error(&["editor"]);
    assert!(text.contains("notices"), "{text}");
}

#[test]
fn hide_refuses_main() {
    let text = layout(&["output", "tabs above main", "editor below main"])
        .hide(&name_of("main"))
        .expect_err("main stays")
        .to_string();
    assert!(text.contains("main"), "{text}");
}

#[test]
fn hide_refuses_the_last_output_of_the_notices() {
    let text = good(sidebar_lines(), "[outputs.main]\nshow = [\"main\"]\n")
        .hide(&name_of("notices"))
        .expect_err("notices stay")
        .to_string();
    assert!(text.contains("notices"), "{text}");
}

#[test]
fn hide_keeps_a_second_output_of_the_notices() {
    assert!(
        layout(&[
            "output",
            "editor below main",
            "output as notices right of main"
        ])
        .hide(&name_of("notices"))
        .is_ok()
    );
}

#[test]
fn an_unknown_group() {
    let text = bad(SIDE, "[outputs.side]\ngroup = \"world\"\n");
    assert!(
        text.contains("outputs.side.group") && text.contains("world"),
        "{text}"
    );
}

#[test]
fn the_two_groups() {
    let layout = good(
        SIDE,
        "[outputs.main]\ngroup = \"stream\"\n[outputs.side]\ngroup = \"player\"\n",
    );
    let text = layout.file_text();
    assert_eq!(
        (
            layout.table(&name_of("main")).group,
            layout.table(&name_of("side")).group,
            text.contains("group = \"stream\"") && text.contains("group = \"player\""),
        ),
        (Some(Group::Stream), Some(Group::Player), true),
        "{text}"
    );
}

#[test]
fn each_field_of_a_table() {
    let text = "[outputs.side]\nshow = [\"pages\"]\nomit = [\"chan-*\"]\nworlds = [\"*\"]\ngroup = \"player\"\n";
    let table = good(SIDE, text).table(&name_of("side"));
    assert_eq!(
        (
            table.show.is_some(),
            table.omit == Patterns::new(&["chan-*"]).expect("good"),
            table.worlds.is_some(),
            table.group
        ),
        (true, true, true, Some(Group::Player))
    );
}

#[test]
fn a_table_with_only_a_group_is_kept() {
    let layout = good(SIDE, "[outputs.side]\ngroup = \"player\"\n");
    assert!(
        layout.outputs().contains_key(&name_of("side")),
        "{:?}",
        layout.outputs()
    );
}

#[test]
fn the_streams_that_a_table_shows() {
    let list = |texts: &[&str]| {
        Patterns::new(
            &texts
                .iter()
                .map(|text| (*text).to_owned())
                .collect::<Vec<_>>(),
        )
        .expect("good")
    };
    let table = OutputTable {
        show: Some(list(&["main", "chan-*"])),
        omit: list(&["chan-ooc"]),
        ..OutputTable::default()
    };
    let names = |texts: &[&str]| -> Vec<StreamName> {
        texts
            .iter()
            .map(|text| StreamName::new(text).expect("a name"))
            .collect()
    };
    let block = name_of("main");
    let shown = names(&["chan-public", "pages", "main"]);
    let omitted = names(&["chan-ooc", "main"]);
    assert_eq!(
        (
            table.shown_streams(&block, &shown),
            table.shown_streams(&block, &omitted)
        ),
        (vec![&shown[0], &shown[2]], Vec::<&StreamName>::new())
    );
}

#[test]
fn a_lone_pane_with_a_group_has_a_title_row() {
    let lines = ["output", "editor below main"];
    let grouped = good(&lines, "[outputs.main]\ngroup = \"stream\"\n");
    let plain = good(&lines, "");
    let title = |layout: &Layout| {
        let solved = solve(layout, Area::new(80, 24), &|_, _| 1);
        solved
            .pane_of(&name_of("main"))
            .expect("the pane of main")
            .title
    };
    assert_eq!((title(&grouped), title(&plain)), (true, false));
}

#[test]
fn a_table_of_an_editor() {
    let layout = good(&COMMS[..2], "[editors.editor]\nto = \"pages\"\n");
    assert_eq!(layout.tables_text(), ["[editors.editor]", "to = \"pages\""]);
}

#[test]
fn a_table_of_an_output() {
    let text = bad(&COMMS[..2], "[editors.main]\nto = \"main\"\n");
    assert!(text.contains("editors.main"), "{text}");
}

#[test]
fn another_field() {
    let text = bad(&["editor"], "[editors.editor]\nfrom = \"main\"\n");
    assert!(text.contains("from"), "{text}");
}

#[test]
fn a_to_that_is_no_block_name() {
    let text = bad(&COMMS[..2], "[editors.editor]\nto = \"a.b\"\n");
    assert!(text.contains("editors.editor.to"), "{text}");
}

#[test]
fn two_keys_for_one_editor() {
    let tables = "[editors.reply]\nto = \"main\"\n[editors.Reply]\nto = \"main\"\n";
    let text = bad(&COMMS[..2], tables);
    assert!(text.contains("reply"), "{text}");
}
