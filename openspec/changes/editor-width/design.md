# Design

## Context

See `proposal.md` for the reason. These facts shape the design:

- A layout is a list of steps, one for each line. `tree::apply` in `crates/mu-config/src/layout/tree.rs` builds the tree from them, and each change of the screen builds it again.
- `Step` holds one `Option<Size>`, and `Size` is a percent, a count of cells or a `max`. So a line cannot hold a width and a `max`. A `Block` of the tree already holds the `max`, and a `Part` holds the size, so the tree can hold both.
- `made` refuses each size of an editor but `max`. The error says that an editor takes "only `max` and a count of rows", which is wrong for a count.
- The solver reads the size of each part of a split of columns, also when it counts the rows of an editor. So it needs no new step for a width.
- `border_owner` in `crates/mu-config/src/layout/solve.rs` gives a border only to a block with `SizeRule::Free`. The drag and the keys of arrange mode both start from the borders, so an editor has neither.
- The writer in `crates/mu-config/src/layout/write.rs` lets only a block with `SizeRule::Free` stand for a part with a size. For a block with a `max` it drops the size.
- The API carries a line and a size as text. `crates/mu-server/src/service.rs` reads both with the functions of `mu-config`.

## Goals / Non-Goals

**Goals:**

- An editor in a split of columns uses the code of the outputs, and not a copy of it.
- A layout with no editor width gives the same screen as before.

**Non-Goals:**

- Another algorithm of the solver.
- A new field in the API or in the layout file.

## Decisions

### D1: A step holds a size and a max

`Step` gets the fields `size: Option<PartSize>` and `max: Option<u16>`. `Size` stays the text of one size, which `/block-size` and `Change::Size` take. The reader takes `, <percent or count>`, then an optional `, max <rows>`, or only `, max <rows>`. After `max`, a second size is an error at that size, and the error says that the width comes before `max`. `Display` writes the size first.

One order gives one text for one meaning. The writer, the version of a layout file and the comparison of two plans all use the text.

Alternative: take both orders and write one. A player gains little, and the text of a file then changes at the next save.

Alternative: a variant of `Size` with both values. Then each reader of a size must take it apart, and a change of one value must keep the other one by hand.

### D2: The place decides which sizes an editor takes

`SizeRule` stays as it is and gets one function, which says whether a block takes the size of a part in a split of a given direction: a `Free` block does in both directions, and an editor does in `Columns`. This is the one place that holds the rule. The writer asks it for a block and a direction.

A new function of `Place` in `crates/mu-config/src/layout/step.rs`, `dir`, gives the direction of the split of a line, or nothing for a place with no split of its own. `Layout::dir_of` calls it and keeps only its error. `Step::takes_size` joins the two functions, and `made`, `resize` and `border_owner` ask it. `made` refuses another size with a reason that names `max` and the places that take a width.

A size on an editor in a split of rows would fight the text, which decides the rows.

### D3: An editor owns a border of columns

`border_owner` takes the blocks for which `takes_size` is true. The order of its four choices stays: a part with a size before one without, and the second part before the first. So `>`, `<`, the drag, the accent of the active rule and the limits of `percent_range` work for an editor with no new code in `mu-tui`.

An editor owns no border in a split of rows, so `takes no size` stays the answer for an editor below its anchor. An output can still own the rule beside such an editor, if its own line places it above or below the editor. That is so today, and it stays.

An output with no size can lose a rule to an editor that a line places after it, as it does to another output. In `output`, `output as side left of main` and `editor left of main`, the editor owns the rules on both of its sides. The owner of the project accepts this. The alternative is that an output wins each rule against an editor with no size. Then an editor to the right of such an output has no rule, and `>` refuses it.

### D4: A width keeps 10 columns

In a split of columns, the smallest size of a part with a size is at least `PANE_COLUMNS_MIN`. A part with a size held an output in each older layout, and an output already keeps that many. So the rule changes only the parts of an editor with a width, and no older screen. An editor with no width keeps its smallest size of 1 column.

Alternative: 10 columns for each editor. In a narrow terminal, an older layout with four editors in a row would then get other widths.

### D5: A change sets one size and keeps the other one

`resize` sets `size` or `max` of the step, by the kind of the given size. `resize_by` and `resize_border` go through it, so they keep the `max`. `fill` clears both fields.

Alternative: `fill` clears only the width. Then `/block-size` cannot remove a `max`, which `fill` does today.

### D6: The writer carries both sizes

`stands` gets the direction of the part with the size, in place of a yes or no. It asks the function of `SizeRule` from D2, so an editor can stand for a part with a size in a split of columns. `step` in the same file writes the size of the part and the `max` of the block.

### D7: The first line refuses fill

`resize` and `fill` share one function for the reason of the first line. `fill` refuses if the first line has no `max` to remove. The reason names the blocks for which `takes_size` is true and whose line has the first block as an anchor. If some of them have a size, it names only those. If there are none, it says that the block has no size. `change_layout` in `mu-model` already shows the error, and the server already sends it.

A `fill` of another block with no size still changes nothing and says nothing, because the block already has what the player asked for.

### D8: The solver of #836 stays

In the layout of #836, the row of editors is as wide as the screen and stands below both columns. Each pane is a rectangle, so a row that grows takes rows from each column above it. The scenario "The editor before the notices" asks for that row. With `output as chat right of main and editor, 37%`, the editor stands in the column of `main` only, and `chat` keeps its rows. A run of the solver at 120 columns and 40 rows gave both results. The solver gives rows in the order of the split to each part with a size and to each part that sets its own rows: an editor, `tabs` and `statusline`. So such a part before the editor never gives rows. If no part shares the rest, the last part takes the rows left over, and an editor there can pass its `max`. The requirements state both rules, six tests hold them, and the guide shows the second form.

Alternative: treat two rows of panes as columns if their borders line up. A drag by one column would then change which panes move, and an older layout with halves in both rows would get another screen.

### Stored data

The change adds a form of a line that each older build refuses, and changes no form that exists. The four items of the page contributing/stored-data:

1. No migration, because each line that an older build wrote has the same meaning. No value needs to move.
2. No library, for that reason.
3. The change does not touch the journal, so there is no copy.
4. The tests of the lines that exist today stay as they are, and they load such lines with the new build. The scenario "An editor with no width in a narrow terminal" holds the case that D4 could break.

An older build that gets a line with a width on an editor refuses the layout. An older server gives its notice of a bad layout file. An older client keeps its layout and shows an error. The project supports no downgrade.

### What enforces each rule

The tests of the scenarios enforce each requirement. The property tests of the layout enforce the invariants. Review alone covers the text of the guide and of the decision page.

### Telemetry, seams and diagrams

The change adds no entry point, no exit point and no seam, and it builds no planned part of the architecture. So it needs no span, no contract test and no diagram.

## Risks / Trade-offs

- [A press on the rule beside an editor now starts a drag] → A press with no move changes nothing, as for each other rule.
- [Between an editor and an output with no size, the drag can now set the size of the editor and not of the output] → Both move the same rule, and the choice follows the order that two outputs have. D3 says what the output loses.

## Requirement map

| Requirement | Decision |
|---|---|
| An editor beside another block takes a width | D1, D2, D6 |
| An editor takes rows only from its own split | D8 |
| The size of a block | D1, D2 |
| The editor grows with its text | D2 |
| Editors side by side take the same rows | D1 |
| A small terminal keeps each pane usable | D4 |
| The tables of a layout are checked | D1 |
| The width of an editor has the controls of each other pane | D2, D3, D5, D6 |
| The block of the first line takes no size | D7 |
| The block commands hide and resize a block | D5, D7 |

## Reuse

- The reader of a size: `size_tail`, `max_rows` and `part_size` in `crates/mu-config/src/layout/parse.rs`.
- The borders and the limits: `border_owner` in `crates/mu-config/src/layout/solve.rs`, and `percent_range` in `crates/mu-config/src/layout/change.rs`.
- The direction of the split of a line: `dir_of` in `crates/mu-config/src/layout/change.rs`, which gives its match to `Place::dir`.
- The reason of the first line: `resize` in `crates/mu-config/src/layout/change.rs`.
- The tests of the solver, with `solved`, `rect`, `error` and the generators `a_move` and `grown`: `crates/mu-config/tests/layout.rs`.
- The tests of the commands and the drags, with `laptop_with`, `drag_from_to` and `rect_of`: `crates/mu-tui/tests/app.rs`.
- The tests of arrange mode, with `arrange`, `keys` and `last_row`: `crates/mu-tui/tests/arrange.rs`.
- The test of the verb, with `mine`, `start` and `place_of`: `crates/mu-cli/tests/layout.rs`.

## Invariants

- I1: A plan that mu writes from a tree builds the same tree, with the width and the `max` of each editor. Enforced: `crates/mu-config/src/layout/write.rs`. Test: `any_layout_reads_back`.
- I2: A line that mu writes reads back to the same step. Enforced: `crates/mu-config/src/layout/step.rs`. Test: `a_step_reads_back`.
- I3: No two panes share a cell, and each pane is inside the screen. Enforced: `crates/mu-config/src/layout/solve.rs`. Test: `solve_stays_inside_the_area`.
- I4: An editor in a split of rows owns no border. Enforced: `crates/mu-config/src/layout/step.rs`. Test: `an_editor_below_its_anchor_in_arrange_mode`.
- I5: While the terminal has room, an editor whose line gives a width has at least 10 columns, and each other editor has at least 1. Enforced: `crates/mu-config/src/layout/solve.rs`. Test: `a_text_pane_keeps_its_smallest_size`.

## Not covered

- An output in place of the last part for the rows left over. If each part of a split has a size or sets its own rows, the last part takes them, also after a drag of the rule above it, as today.
- A first block with a block at an edge beside it, such as `output as notices at right, 30%`. The notice names only blocks whose line has the first block as an anchor, as today.
- Two sizes in one `/block-size`, such as `37%, max 3`. The notice says what a size is, and two commands do it.
- An editor with a width that later shares its part with another column inside a row of that part. The width then belongs to the whole part, as for an output, so the editor alone can be narrower than 10 columns.
- A hide of an output with a percent or a count of rows, if only an editor or the tabs are left in its part. No line can carry that size, so mu refuses the hide, as today.
- A drag of the rule left of an editor whose line gives no size, beside an anchor of the same kind. The block that a line placed owns the rule, as for two outputs, and the anchor has no size.
