//! The catalog of blocks, the plan of a layout, its tree, the reader and the writer.

use std::collections::BTreeSet;

use mu_config::layout::{
    BLOCKS, BUILT_IN, BlockId, BlockKind, Dir, Edge, LINE_MAX, Layout, Line, LineRef, Node,
    PartSize, Place, Quiet, Side, Size, SizeRule, Step, WORDS,
};
use mu_config::stream::{Pattern, Scope, Selection, StreamName};
use proptest::prelude::*;
use support::{glob, id_of};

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

fn id() -> impl Strategy<Value = BlockId> {
    "[a-z][a-z0-9_-]{0,63}"
        .prop_filter("a word of the sentences", |text| {
            !WORDS.contains(&text.as_str())
        })
        .prop_map(|text| BlockId::new(&text).expect("the pattern gives an id"))
}

fn place() -> impl Strategy<Value = Place> {
    prop_oneof![
        Just(Place::First),
        (
            prop::sample::select(Side::ALL.to_vec()),
            prop::collection::vec(id(), 1..4)
        )
            .prop_map(|(side, anchors)| Place::Beside { side, anchors }),
        prop::sample::select(Edge::ALL.to_vec()).prop_map(Place::At),
        id().prop_map(Place::With),
    ]
}

fn size() -> impl Strategy<Value = Option<Size>> {
    prop_oneof![
        Just(None),
        (10_u8..=90).prop_map(|percent| Some(Size::Percent(percent))),
        (1_u16..=u16::MAX).prop_map(|cells| Some(Size::Cells(cells))),
        (1_u16..=100).prop_map(|rows| Some(Size::Max(rows))),
    ]
}

fn scope() -> impl Strategy<Value = Scope> {
    prop_oneof![Just(Scope::World), Just(Scope::AllWorlds)]
}

fn patterns() -> impl Strategy<Value = Option<Vec<Pattern>>> {
    prop::option::of(prop::collection::vec(glob(), 1..4).prop_map(|texts| {
        texts
            .iter()
            .map(|text| Pattern::new(text).expect("the pattern gives a pattern"))
            .collect()
    }))
}

/// The step of a block, with a selection of `scope` and `patterns` for an output. Patterns that
/// give no selection give the default selection of the block.
fn step_of_parts(
    kind: BlockKind,
    id: BlockId,
    place: Place,
    size: Option<Size>,
    scope: Scope,
    patterns: Option<Vec<Pattern>>,
) -> Step {
    let selection = (kind == BlockKind::Output).then(|| {
        patterns
            .and_then(|patterns| Selection::new(scope, patterns).ok())
            .unwrap_or_else(|| Selection::default_for(&id, scope))
    });
    Step {
        kind,
        id,
        place,
        size,
        selection,
    }
}

fn step() -> impl Strategy<Value = Step> {
    (
        kind(),
        prop::option::of(id()),
        place(),
        size(),
        scope(),
        patterns(),
    )
        .prop_map(|(kind, id, place, size, scope, patterns)| {
            let id = id.unwrap_or_else(|| BlockId::of(kind));
            step_of_parts(kind, id, place, size, scope, patterns)
        })
}

/// One try to add a line to a plan. Each number picks by its rest after a division.
#[derive(Clone, Debug)]
struct Move {
    kind: BlockKind,
    form: u8,
    side: Side,
    edge: Edge,
    anchors: Vec<usize>,
    size: Option<Size>,
    scope: Scope,
    patterns: Option<Vec<Pattern>>,
}

fn a_move() -> impl Strategy<Value = Move> {
    (
        kind(),
        0_u8..8,
        prop::sample::select(Side::ALL.to_vec()),
        prop::sample::select(Edge::ALL.to_vec()),
        prop::collection::vec(0_usize..64, 1..4),
        size(),
        scope(),
        patterns(),
    )
        .prop_map(
            |(kind, form, side, edge, anchors, size, scope, patterns)| Move {
                kind,
                form,
                side,
                edge,
                anchors,
                size,
                scope,
                patterns,
            },
        )
}

/// A good layout from `moves`: each move that gives a bad plan is left out.
fn grown(moves: &[Move]) -> Layout {
    let main = BlockId::of(BlockKind::Output);
    let mut steps = vec![
        Step::new(BlockKind::Output, main.clone(), Place::First, None),
        Step::new(
            BlockKind::Editor,
            BlockId::of(BlockKind::Editor),
            Place::Beside {
                side: Side::Below,
                anchors: vec![main],
            },
            None,
        ),
    ];
    for (number, each) in moves.iter().enumerate() {
        let pick = |index: usize| steps[index % steps.len()].id.clone();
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
        let id = BlockId::new(&format!("b{number}")).expect("an id");
        next.push(step_of_parts(
            each.kind,
            id,
            place,
            each.size,
            each.scope,
            each.patterns.clone(),
        ));
        if Layout::from_steps(next.clone()).is_ok() {
            steps = next;
        }
    }
    Layout::from_steps(steps).expect("each kept plan is good")
}

proptest! {
    #[test]
    fn a_line_reads_back(line in line()) {
        let text = line.to_string();
        prop_assume!(text.chars().count() <= LINE_MAX);
        prop_assert_eq!(Line::parse(&text), Ok(line), "{}", text);
    }

    #[test]
    fn any_layout_reads_back(
        moves in prop::collection::vec(a_move(), 0..24),
        quiet in prop::option::of(quiet()),
    ) {
        let grown = grown(&moves);
        let layout = match quiet {
            Some(quiet) => with_quiet(&grown, quiet),
            None => grown,
        };
        let written = layout.written();
        prop_assert!(written.is_ok(), "{:?}: {:?}", layout.lines(), written);
        let written = written.expect("checked");
        prop_assert_eq!(written.tree(), layout.tree(), "{:?} -> {:?}", layout.lines(), written.lines());
        prop_assert_eq!(written.quiet(), layout.quiet());
        let again = Layout::parse(&written.lines());
        prop_assert_eq!(again.as_ref().map(Layout::quiet), Ok(layout.quiet()));
    }
}

/// The tree as text, such as `rows[tabs, cols[main, notices:30%], editor]`.
fn shape(node: &Node) -> String {
    match node {
        Node::Pane(blocks) => blocks
            .iter()
            .map(|block| match block.max {
                Some(rows) => format!("{}:max{rows}", block.id),
                None => block.id.to_string(),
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

fn line_of(text: &str) -> Line {
    Line::parse(text).unwrap_or_else(|error| panic!("{text}: {error}"))
}

/// The layout of the blocks of `layout`, with `quiet` as its last line.
fn with_quiet(layout: &Layout, quiet: Quiet) -> Layout {
    let lines = layout
        .steps()
        .iter()
        .cloned()
        .map(Line::Block)
        .chain([Line::Quiet(quiet)])
        .collect();
    Layout::from_lines(lines).expect("a quiet line after good blocks")
}

fn quiet() -> impl Strategy<Value = Quiet> {
    prop::collection::vec(glob(), 1..4).prop_filter_map("only exclusions", |texts| {
        let patterns = texts
            .iter()
            .map(|text| Pattern::new(text).expect("the pattern gives a pattern"))
            .collect();
        Quiet::new(patterns).ok()
    })
}

fn line() -> impl Strategy<Value = Line> {
    prop_oneof![step().prop_map(Line::Block), quiet().prop_map(Line::Quiet)]
}

fn ids(layout: &Layout) -> BTreeSet<String> {
    layout
        .tree()
        .blocks()
        .map(|block| block.id.to_string())
        .collect()
}

/// The lines of the layout file `sidebar` of the scenarios.
fn sidebar_lines() -> &'static [&'static str] {
    &[
        "output as main showing main",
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
        .map(|row| row.name)
        .collect();
    assert_eq!(stacking, ["output"]);
}

#[test]
fn tabs_and_statusline_are_one_row() {
    let one_row: Vec<&str> = BLOCKS
        .iter()
        .filter(|row| row.size == SizeRule::OneRow)
        .map(|row| row.name)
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
fn an_id_of_64_characters() {
    let line = format!("output as {} above editor", "a".repeat(64));
    assert!(Layout::parse(&["output", "editor below main", line.as_str()]).is_ok());
}

#[test]
fn an_id_of_65_characters() {
    let line = format!("output as {} above editor", "a".repeat(65));
    let text = error(&["editor", line.as_str()]);
    // The error shows the first 64 characters of a word, so it does not hold the whole id.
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
    let text = Layout::parse(&lines).expect_err("an id twice").to_string();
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
    for size in ["max 0", "max 101", "30%", "4"] {
        let line = format!("editor below main, {size}");
        let text = error(&["output", line.as_str()]);
        assert!(text.contains("line 2"), "{size}: {text}");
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
fn a_written_plan_keeps_each_id() {
    for each in BUILT_IN {
        let layout = each.layout().expect("valid");
        let written = layout.written().expect("the writer gives a good plan");
        assert_eq!(ids(&written), ids(&layout), "{}", each.name);
        assert_eq!(written.tree(), layout.tree(), "{}", each.name);
    }
}

// The line edits.

#[test]
fn an_insert_in_the_middle() {
    let plan = layout(&["output", "editor below main"]);
    let next = plan
        .insert(2, line_of("output as notices right of main"))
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
        .insert(0, line_of("tabs above main"))
        .expect_err("0")
        .to_string();
    assert!(text.contains('0') && text.contains("1 to 3"), "{text}");
}

#[test]
fn an_insert_at_the_end() {
    let plan = layout(&["output", "editor below main"]);
    let next = plan.insert(3, line_of("tabs above main")).expect("good");
    assert_eq!(next.lines().len(), 3);
}

#[test]
fn an_insert_past_the_end() {
    let plan = layout(&["output", "editor below main"]);
    let text = plan
        .insert(4, line_of("tabs above main"))
        .expect_err("4")
        .to_string();
    assert!(text.contains('4'), "{text}");
}

#[test]
fn a_line_by_its_number_or_its_id() {
    let plan = layout(sidebar_lines());
    let by_number = plan
        .replace(
            &LineRef::Number(5),
            line_of("output as notices right of main, 40%"),
        )
        .expect("good");
    let by_id = plan
        .replace(
            &LineRef::Id(id_of("notices")),
            line_of("output as notices right of main, 40%"),
        )
        .expect("good");
    assert_eq!(by_number, by_id);
    assert_eq!(LineRef::parse("5"), Ok(LineRef::Number(5)));
    assert_eq!(LineRef::parse("notices"), Ok(LineRef::Id(id_of("notices"))));
}

#[test]
fn a_replace_of_line_zero() {
    let text = layout(sidebar_lines())
        .replace(&LineRef::Number(0), line_of("output"))
        .expect_err("0")
        .to_string();
    assert!(text.contains('0') && text.contains("1 to 5"), "{text}");
}

#[test]
fn a_replace_of_a_line_past_the_end() {
    let text = layout(sidebar_lines())
        .replace(&LineRef::Number(6), line_of("output"))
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
        .delete(&LineRef::Id(id_of("editor")))
        .expect_err("an anchor")
        .to_string();
    assert!(text.contains("editor") && text.contains("line 4"), "{text}");
}

// The screen changes.

#[test]
fn hide_refuses_the_editor() {
    let text = layout(sidebar_lines())
        .hide(&id_of("editor"))
        .expect_err("the editor")
        .to_string();
    assert!(text.contains("editor"), "{text}");
}

#[test]
fn a_resize_changes_one_line() {
    let changed = layout(sidebar_lines())
        .resize(&id_of("notices"), Size::Percent(40))
        .expect("good");
    assert!(!changed.rewritten);
    let mut wanted: Vec<String> = sidebar_lines().iter().map(ToString::to_string).collect();
    wanted[4] = "output as notices right of main, 40%".to_owned();
    assert_eq!(changed.layout.lines(), wanted);
}

#[test]
fn a_resize_out_of_range_is_refused() {
    let text = layout(sidebar_lines())
        .resize(&id_of("notices"), Size::Percent(95))
        .expect_err("95%")
        .to_string();
    assert!(text.contains("95%"), "{text}");
    // The reader of a sentence refuses these sizes too, but a caller can make any size.
    for size in [Size::Percent(9), Size::Percent(91), Size::Cells(0)] {
        assert!(
            layout(sidebar_lines())
                .resize(&id_of("notices"), size)
                .is_err(),
            "{size:?}"
        );
    }
    for size in [Size::Max(0), Size::Max(101)] {
        assert!(
            layout(sidebar_lines())
                .resize(&id_of("editor"), size)
                .is_err(),
            "{size:?}"
        );
    }
}

#[test]
fn a_resize_at_each_end_of_the_range_is_good() {
    for size in [Size::Percent(10), Size::Percent(90), Size::Cells(1)] {
        assert!(
            layout(sidebar_lines())
                .resize(&id_of("notices"), size)
                .is_ok(),
            "{size:?}"
        );
    }
    for size in [Size::Max(1), Size::Max(100)] {
        assert!(
            layout(sidebar_lines())
                .resize(&id_of("editor"), size)
                .is_ok(),
            "{size:?}"
        );
    }
}

#[test]
fn a_size_of_the_first_block_is_refused() {
    assert!(
        layout(sidebar_lines())
            .resize(&id_of("main"), Size::Percent(60))
            .is_err()
    );
}

#[test]
fn a_size_of_the_first_block_names_the_sized_blocks() {
    let text = layout(sidebar_lines())
        .resize(&id_of("main"), Size::Percent(60))
        .expect_err("the first block")
        .to_string();
    assert!(text.contains("notices") && !text.contains("tabs"), "{text}");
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
            "output as main showing main",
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
    let changed = plan.hide(&id_of("notices")).expect("good");
    assert!(changed.rewritten);
    assert_eq!(
        ids(&changed.layout),
        BTreeSet::from(["main".to_owned(), "editor".to_owned(), "side".to_owned()])
    );
}

#[test]
fn a_border_gives_a_whole_percent() {
    let changed = layout(sidebar_lines())
        .resize_border(&id_of("notices"), 40, 80)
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
    let changed = plan.resize_border(&id_of("notices"), 8, 24).expect("good");
    assert_eq!(
        changed.layout.lines()[2],
        "output as notices below main, 34%"
    );
}

#[test]
fn a_border_stops_at_the_smallest_pane() {
    let changed = layout(sidebar_lines())
        .resize_border(&id_of("notices"), 2, 80)
        .expect("good");
    assert_eq!(
        changed.layout.lines()[4],
        "output as notices right of main, 13%"
    );
}

#[test]
fn a_border_stops_at_ten_percent() {
    let changed = layout(sidebar_lines())
        .resize_border(&id_of("notices"), 5, 300)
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
        .resize_border(&id_of("notices"), 12, 20)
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
        .resize_border(&id_of("notices"), 1, 3)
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
    Resize(usize, Option<Size>),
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
    ) {
        let before = grown(&moves);
        let steps = before.steps();
        let pick = |index: usize| steps[index % steps.len()].clone();
        let (result, gone, moved) = match change {
            Change::Hide(index) => {
                let id = pick(index).id;
                (before.hide(&id), Some(id), None)
            }
            Change::Resize(index, size) => {
                let id = pick(index).id;
                (before.resize(&id, size.unwrap_or(Size::Percent(50))), None, None)
            }
            Change::Move(index, each) => {
                let old = pick(index);
                let anchor = pick(each.anchors[0]).id;
                let place = match each.form {
                    0 => Place::At(each.edge),
                    1 => Place::With(anchor),
                    _ => Place::Beside { side: each.side, anchors: vec![anchor] },
                };
                let step = Step { place, size: each.size, ..old };
                (before.place(step.clone()), None, Some(step))
            }
        };
        let Ok(changed) = result else { return Ok(()); };
        let after = &changed.layout;
        // The plan is good, and it builds the tree of the result.
        let again = Layout::parse(&after.lines());
        prop_assert_eq!(again.as_ref().map(Layout::tree), Ok(after.tree()));
        // Each id stays, but for a hidden block.
        let mut wanted = ids(&before);
        if let Some(id) = &gone {
            wanted.remove(id.as_str());
        }
        prop_assert_eq!(ids(after), wanted);
        // A change that mu did not write again keeps each other line.
        if !changed.rewritten {
            let touched = gone.as_ref().or(moved.as_ref().map(|step| &step.id));
            let other = |layout: &Layout| -> BTreeSet<String> {
                layout
                    .steps()
                    .iter()
                    .filter(|step| Some(&step.id) != touched)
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

/// The rectangle of the pane of `id` as `(first column, last column, first row, last row)`,
/// each from 1.
fn rect(solved: &mu_config::layout::Solved, id: &str) -> (u16, u16, u16, u16) {
    let area = solved
        .pane_of(&id_of(id))
        .unwrap_or_else(|| panic!("no pane of {id}"))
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
        .pane_of(&BlockId::new("editor").unwrap())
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

use mu_config::{Choice, DeviceName, LayoutName, SaveTarget, WorldKey};

/// The name that a save of a change of the built-in layout `default` writes.
fn save_target(choice: &Choice, device: &DeviceName) -> Result<LayoutName, mu_config::NameError> {
    mu_config::save_target(choice, "default", Some(device.as_str()))
        .map(|target| target.name().clone())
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
    let target = mu_config::save_target(&entry("alpha/aria"), "mine", None);
    assert_eq!(
        target,
        Ok(SaveTarget::Same(LayoutName::new("mine").expect("a name")))
    );
}

#[test]
fn a_save_from_a_built_in_layout_gives_a_new_layout() {
    let target = mu_config::save_target(&Choice::Default, "default", Some("laptop"));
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
    let low = plan.resize_border(&id_of("notices"), 2, 21).expect("good");
    assert_eq!(
        low.layout.lines()[4],
        "output as notices right of main, 48%"
    );
    let high = plan.resize_border(&id_of("notices"), 20, 21).expect("good");
    assert_eq!(
        high.layout.lines()[4],
        "output as notices right of main, 52%"
    );
}

#[test]
fn a_larger_block_in_80_columns_stops_at_87_percent() {
    let plan = layout(sidebar_lines());
    let changed = plan.resize_by(&id_of("notices"), 20, 24, 80).expect("good");
    assert_eq!(
        changed.layout.lines()[4],
        "output as notices right of main, 87%"
    );
    // 87 percent of 80 columns is 69 columns, which leaves 10 columns and the divider.
    let solved = solve(&changed.layout, Area::new(80, 24), &|_, _| 1);
    assert_eq!(
        solved.pane_of(&id_of("main")).expect("a pane").area.width,
        10
    );
}

#[test]
fn a_size_text_of_fill_removes_the_size() {
    use mu_config::layout::Change;
    assert_eq!(
        Change::sized(id_of("notices"), "fill"),
        Ok(Change::Fill(id_of("notices")))
    );
    assert_eq!(
        Change::sized(id_of("notices"), " 40% "),
        Ok(Change::Size(id_of("notices"), Size::Percent(40)))
    );
    assert!(Change::sized(id_of("notices"), "wide").is_err());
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
        .resize(&id_of("notices"), Size::Percent(percent))
        .expect("a percent from 10 to 90");
    let solved = solve(&sized.layout, area, &|_, _| 1);
    let cells = |id: &str| {
        solved.pane_of(&id_of(id)).map(|pane| match dir {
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
        let Some(border) = solved.borders.iter().find(|border| border.owner == id_of("notices"))
        else {
            return Ok(());
        };
        let total = border.total;
        let good: Vec<u8> = (10..=90)
            .filter(|percent| a_good_percent(&plan, *percent, area, dir, total))
            .collect();
        let changed = plan.resize_border(&id_of("notices"), cells, total);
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
fn an_output_line_with_no_as_has_the_id_main() {
    let plan = layout(&["output", "editor below main"]);
    assert_eq!(
        plan.ids_of(BlockKind::Output).collect::<Vec<_>>(),
        [&id_of("main")]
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
        id: BlockId::of(BlockKind::Editor),
        place: Place::Beside {
            side: Side::Below,
            anchors: Vec::new(),
        },
        size: None,
        selection: None,
    };
    let text = Layout::from_steps(vec![step_of("output"), bad])
        .expect_err("no anchor")
        .to_string();
    assert!(text.contains("line 2") && text.contains("anchor"), "{text}");
}

#[test]
fn a_save_from_a_built_in_layout_with_no_device_is_an_error() {
    assert!(mu_config::save_target(&Choice::Default, "default", None).is_err());
}

/// A plan of `main`, the editor, six outputs with ids of 32 characters above the editor, and
/// then the line `last` with a seventh output above all six. `size` is the text of its size, with its comma.
fn seven_outputs(size: &str) -> Vec<String> {
    let ids: Vec<String> = "abcdef"
        .chars()
        .map(|first| format!("{first}{}", "x".repeat(31)))
        .collect();
    let mut lines = vec!["output".to_owned(), "editor below main".to_owned()];
    lines.extend(ids.iter().map(|id| format!("output as {id} above editor")));
    let last = format!("g{}", "x".repeat(17));
    lines.push(format!(
        "output as {last} above {}{size}",
        ids.join(" and ")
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
    let last = id_of(&format!("g{}", "x".repeat(17)));
    assert!(layout.resize(&last, Size::Cells(30)).is_ok());
    let text = layout
        .resize(&last, Size::Cells(300))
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

// The streams of an output.

fn shown_by(step: &Step) -> (Scope, Vec<String>) {
    let selection = step.selection.as_ref().expect("an output has a selection");
    (
        selection.scope,
        selection
            .patterns()
            .iter()
            .map(ToString::to_string)
            .collect(),
    )
}

#[test]
fn an_output_of_all_worlds() {
    let step = step_of("output as chat of all worlds right of main");
    assert_eq!(shown_by(&step), (Scope::AllWorlds, vec!["chat".to_owned()]));
}

#[test]
fn patterns_after_showing() {
    let step = step_of("output as comms showing chan-*, !chan-ooc, pages");
    assert_eq!(
        shown_by(&step).1,
        ["chan-*", "!chan-ooc", "pages"].map(str::to_owned)
    );
}

#[test]
fn patterns_end_at_the_place() {
    let step = step_of("output as comms showing chan-*, pages right of main, 30%");
    assert_eq!(
        (shown_by(&step).1, step.place, step.size),
        (
            vec!["chan-*".to_owned(), "pages".to_owned()],
            Place::Beside {
                side: Side::Right,
                anchors: vec![id_of("main")]
            },
            Some(Size::Percent(30))
        )
    );
}

#[test]
fn a_place_word_ends_the_patterns() {
    let step = step_of("output as comms showing chan-*, pages below main");
    assert_eq!(
        (shown_by(&step).1.len(), step.place),
        (
            2,
            Place::Beside {
                side: Side::Below,
                anchors: vec![id_of("main")]
            }
        )
    );
}

#[test]
fn showing_with_no_pattern_before_a_place() {
    let text = error(&[
        "output",
        "editor below main",
        "output as side showing right of main",
    ]);
    assert!(
        text.contains("line 3") && text.contains("showing"),
        "{text}"
    );
}

#[test]
fn showing_at_the_end_of_the_line() {
    let text = error(&["output", "editor below main", "output as side showing"]);
    assert!(
        text.contains("line 3") && text.contains("showing"),
        "{text}"
    );
}

#[test]
fn showing_a_lone_exclusion() {
    let text = error(&[
        "output",
        "editor below main",
        "output as side showing ! right of main",
    ]);
    assert!(text.contains("line 3") && text.contains('!'), "{text}");
}

#[test]
fn the_main_output_of_all_worlds() {
    let text = error(&["output as main of all worlds", "editor below main"]);
    assert!(text.contains("line 1") && text.contains("main"), "{text}");
}

#[test]
fn the_id_all() {
    let text = error(&["output", "editor below main", "output as all right of main"]);
    assert!(text.contains("line 3") && text.contains("all"), "{text}");
}

#[test]
fn the_id_showing() {
    let text = error(&[
        "output",
        "editor below main",
        "output as showing right of main",
    ]);
    assert!(
        text.contains("line 3") && text.contains("showing"),
        "{text}"
    );
}

#[test]
fn the_scope_after_the_place() {
    let text = error(&[
        "output",
        "editor below main",
        "output as chat right of main of all worlds",
    ]);
    assert!(text.contains("line 3"), "{text}");
}

#[test]
fn a_rewrite_keeps_the_selection() {
    let plan = layout(&[
        "output",
        "editor below main",
        "output as comms of all worlds showing chan-*, pages right of main, 30%",
    ]);
    let moved = plan
        .resize(&id_of("comms"), Size::Percent(40))
        .expect("a good size");
    assert!(
        moved.layout.lines().contains(
            &"output as comms of all worlds showing chan-*, pages right of main, 40%".to_owned()
        ),
        "{:?}",
        moved.layout.lines()
    );
}

// The outputs that a layout must hold.

#[test]
fn no_main_output() {
    let text = error(&["editor", "output as side above editor"]);
    assert!(text.contains("main"), "{text}");
}

#[test]
fn no_output_for_the_notices() {
    let text = error(&["output as main showing main, chan-*", "editor below main"]);
    assert!(text.contains("notices"), "{text}");
}

#[test]
fn a_layout_with_only_an_editor() {
    let text = error(&["editor"]);
    assert!(text.contains("main"), "{text}");
}

#[test]
fn hide_refuses_main() {
    let text = layout(&["output", "tabs above main", "editor below main"])
        .hide(&id_of("main"))
        .expect_err("main stays")
        .to_string();
    assert!(text.contains("main"), "{text}");
}

#[test]
fn hide_refuses_the_last_output_of_the_notices() {
    let text = layout(sidebar_lines())
        .hide(&id_of("notices"))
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
        .hide(&id_of("notices"))
        .is_ok()
    );
}

const COMMS: &[&str] = &[
    "output",
    "editor below main",
    "output as comms of all worlds showing chan-* below main",
];

fn placed(text: &str) -> Vec<String> {
    let change = mu_config::layout::Change::place(text).expect("a good line");
    layout(COMMS)
        .apply(change)
        .expect("a good change")
        .layout
        .lines()
}

#[test]
fn a_place_keeps_the_streams_of_an_output_on_the_screen() {
    assert_eq!(
        placed("output as comms right of main")[2],
        "output as comms of all worlds showing chan-* right of main"
    );
}

#[test]
fn a_place_with_showing_sets_the_streams() {
    assert_eq!(
        placed("output as comms showing pages right of main")[2],
        "output as comms showing pages right of main"
    );
}

// The quiet line.

#[test]
fn a_plan_keeps_the_quiet_line() {
    let plan = layout(&["output", "editor below main", "quiet sent,chan-*"]);
    assert_eq!(plan.numbered()[2], "3. quiet sent, chan-*");
}

#[test]
fn a_quiet_line_that_is_not_the_last_line() {
    let text = error(&["output", "quiet sent", "editor below main"]);
    assert!(text.contains("line 2") && text.contains("quiet"), "{text}");
}

#[test]
fn two_quiet_lines() {
    let text = error(&["output", "editor below main", "quiet sent", "quiet chan-*"]);
    assert!(text.contains("line 3") && text.contains("quiet"), "{text}");
}

#[test]
fn a_quiet_line_alone() {
    let text = error(&["quiet sent"]);
    assert!(text.contains("line 1") && text.contains("quiet"), "{text}");
}

#[test]
fn a_quiet_line_of_only_exclusions() {
    let text = error(&["output", "editor below main", "quiet !sent"]);
    assert!(text.contains("line 3") && text.contains("quiet"), "{text}");
}

#[test]
fn a_quiet_line_with_no_pattern() {
    let text = error(&["output", "editor below main", "quiet"]);
    assert!(text.contains("line 3") && text.contains("quiet"), "{text}");
}

#[test]
fn a_quiet_line_with_a_bad_pattern() {
    let text = error(&["output", "editor below main", "quiet sent, re:chan"]);
    assert!(
        text.contains("line 3") && text.contains("re:chan"),
        "{text}"
    );
}

#[test]
fn a_quiet_line_counts_in_the_limit_of_lines() {
    let mut lines = vec!["editor"; 32];
    lines.push("quiet sent");
    let text = Layout::parse(&lines).expect_err("33 lines").to_string();
    assert!(text.contains("32") && !text.contains("line 2"), "{text}");
}

#[test]
fn a_quiet_line_of_256_characters_is_read() {
    let line = format!("quiet sent{}", " ".repeat(246));
    assert_eq!(line.chars().count(), 256);
    let plan = Layout::parse(&["output".to_owned(), "editor below main".to_owned(), line]);
    assert!(plan.is_ok(), "{plan:?}");
}

#[test]
fn a_quiet_line_of_257_characters_is_refused() {
    let line = format!("quiet sent{}", " ".repeat(247));
    let text = Layout::parse(&["output".to_owned(), "editor below main".to_owned(), line])
        .expect_err("a long line")
        .to_string();
    assert!(text.contains("line 3") && text.contains("256"), "{text}");
}

#[test]
fn a_quiet_line_that_mu_writes_with_more_than_256_characters() {
    // 62 patterns of 3 characters with bare commas make 6 + 186 + 61 = 253 characters. mu
    // writes `, ` between them, which makes 314.
    let patterns: Vec<String> = (0..62).map(|number| format!("c{number:02}")).collect();
    let line = format!("quiet {}", patterns.join(","));
    assert!(line.chars().count() <= 256, "{}", line.chars().count());
    let text = Layout::parse(&["output".to_owned(), "editor below main".to_owned(), line])
        .expect_err("the written line is too long")
        .to_string();
    assert!(text.contains("line 3") && text.contains("256"), "{text}");
}

#[test]
fn the_default_layout_ends_with_quiet_sent() {
    let default = BUILT_IN[0].layout().expect("valid");
    assert_eq!(
        default.lines().last().map(String::as_str),
        Some("quiet sent")
    );
    let sent = StreamName::new("sent").expect("a name");
    assert!(default.is_quiet(&sent));
}

const DEFAULT_LINES: &[&str] = &[
    "output",
    "tabs above main",
    "editor below main",
    "statusline below editor",
    "quiet sent",
];

#[test]
fn insert_a_quiet_line_at_the_end() {
    let plan = layout(&["output", "editor below main", "statusline below editor"]);
    let next = plan.insert(4, line_of("quiet sent")).expect("good");
    assert_eq!(next.lines()[3], "quiet sent");
}

#[test]
fn insert_a_quiet_line_in_the_middle() {
    let plan = layout(&["output", "editor below main", "statusline below editor"]);
    let text = plan
        .insert(2, line_of("quiet sent"))
        .expect_err("not last")
        .to_string();
    assert!(text.contains("line 2") && text.contains("quiet"), "{text}");
}

#[test]
fn insert_a_block_after_the_quiet_line() {
    let text = layout(DEFAULT_LINES)
        .insert(6, line_of("output as notices right of main"))
        .expect_err("not last")
        .to_string();
    assert!(text.contains("line 5") && text.contains("quiet"), "{text}");
}

#[test]
fn edit_a_block_line_into_a_quiet_line() {
    let text = layout(DEFAULT_LINES)
        .replace(&LineRef::Number(4), line_of("quiet chan-*"))
        .expect_err("not last")
        .to_string();
    assert!(text.contains("line 4") && text.contains("quiet"), "{text}");
}

#[test]
fn edit_the_quiet_line() {
    let next = layout(DEFAULT_LINES)
        .replace(&LineRef::Number(5), line_of("quiet sent, chan-*"))
        .expect("good");
    let mut wanted: Vec<String> = DEFAULT_LINES[..4].iter().map(ToString::to_string).collect();
    wanted.push("quiet sent, chan-*".to_owned());
    assert_eq!(next.lines(), wanted);
}

#[test]
fn delete_the_quiet_line_by_its_number() {
    let next = layout(DEFAULT_LINES)
        .delete(&LineRef::Number(5))
        .expect("good");
    assert_eq!(next.lines(), DEFAULT_LINES[..4]);
}

#[test]
fn a_rewrite_keeps_the_quiet_line() {
    let plan = layout(&[
        "output",
        "output as notices right of main",
        "tabs above notices",
        "editor at bottom",
        "quiet sent",
    ]);
    let changed = plan.hide(&id_of("notices")).expect("good");
    assert!(changed.rewritten);
    assert_eq!(
        changed.layout.lines().last().map(String::as_str),
        Some("quiet sent")
    );
}

#[test]
fn a_moved_block_goes_before_the_quiet_line() {
    let plan = layout(&[
        "output",
        "editor below main",
        "output as notices right of main",
        "quiet sent",
    ]);
    let changed = plan.place(step_of("editor below notices")).expect("good");
    assert_eq!(
        changed.layout.lines()[2..],
        ["editor below notices", "quiet sent"]
    );
}

#[test]
fn place_adds_a_block_before_the_quiet_line() {
    let changed = layout(DEFAULT_LINES)
        .place(step_of("output as notices right of main, 30%"))
        .expect("good");
    assert_eq!(
        changed.layout.lines()[4..],
        ["output as notices right of main, 30%", "quiet sent"]
    );
}

/// One change of the screen for the property of the quiet line.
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
        (0_usize..64, size()).prop_map(|(index, size)| {
            ScreenChange::Resize(index, size.unwrap_or(Size::Percent(50)))
        }),
        (0_usize..64).prop_map(ScreenChange::Fill),
        (0_usize..64, a_move()).prop_map(|(index, each)| ScreenChange::Move(index, each)),
        a_move().prop_map(ScreenChange::Add),
    ]
}

proptest! {
    #[test]
    fn a_change_of_the_screen_keeps_the_quiet_line(
        moves in prop::collection::vec(a_move(), 0..16),
        quiet in quiet(),
        change in screen_change(),
    ) {
        let before = with_quiet(&grown(&moves), quiet);
        let steps = before.steps();
        let pick = |index: usize| steps[index % steps.len()].clone();
        let placed = |each: &Move, old: Step| {
            let anchor = pick(each.anchors[0]).id;
            let place = match each.form {
                0 => Place::At(each.edge),
                1 => Place::With(anchor),
                _ => Place::Beside { side: each.side, anchors: vec![anchor] },
            };
            Step { place, size: each.size, ..old }
        };
        let apply = |layout: &Layout| match change.clone() {
            ScreenChange::Hide(index) => layout.hide(&pick(index).id),
            ScreenChange::Resize(index, size) => layout.resize(&pick(index).id, size),
            ScreenChange::Fill(index) => layout.fill(&pick(index).id),
            ScreenChange::Move(index, each) => layout.place(placed(&each, pick(index))),
            ScreenChange::Add(each) => {
                let new = step_of_parts(
                    each.kind,
                    id_of("added"),
                    Place::First,
                    None,
                    each.scope,
                    each.patterns.clone(),
                );
                layout.place(placed(&each, new))
            }
        };
        // The same change of the layout with no `quiet` line gives the same blocks, or the same
        // refusal: the `quiet` line never decides a change of the screen.
        let bare = Layout::from_steps(steps.to_vec()).expect("the blocks of a good layout");
        let (result, without) = (apply(&before), apply(&bare));
        prop_assert_eq!(result.is_ok(), without.is_ok(), "{:?} {:?}", result, without);
        let (Ok(changed), Ok(without)) = (result, without) else { return Ok(()); };
        prop_assert_eq!(changed.layout.steps(), without.layout.steps());
        let after = &changed.layout;
        prop_assert_eq!(after.quiet(), before.quiet());
        let (after_lines, before_lines) = (after.lines(), before.lines());
        prop_assert_eq!(after_lines.last(), before_lines.last());
    }
}
