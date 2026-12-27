---
verdict: approve
phase: implementation
reviewed_at: 2026-12-27T18:07:28+00:00
head: 797f506ef0fed19e82a1745fc9c6e271168e84bc
round: 5
next_id: 17
lenses:
  spec-lint: not-applicable
  plan-approach: not-applicable
  plan-fit: not-applicable
  plan-edges: not-applicable
  verify: ok
  second-opinion: not-applicable
---
# Review

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 6459ec540b12bd282efcfb2e1a0dce32df03f056 | 8e159206c6b7967ed4ec06fcc67081c04159a73cbb426a34346c1931a506bbe6 | 647c087f7b21 | changes-requested | 1 | 0 | 0 | 0 |  |
| 2 | plan | pass | 30b3297b1657a40e81aeba0f31e80ffe248bb7d2 | 1288a2c78a212ca375f920bedf9c8a06e278903fa4fba48b4936f69c30b06f9d | 647c087f7b21 | changes-requested | 9 | 0 | 0 | 1 | Sean asked for the plan agents, because round 1 stopped at the spec check and no agent read the plan |
| 3 | plan | check | 3c90ba3e50f0a60229adc7fff38d2c7bd5f1b2c2 | cbded57cd44a90c9380159a254aba4d2782679428fcd1e10994920bc83541d63 | 58b8b99cafd5 | approve | 0 | 0 | 0 | 0 |  |
| 4 | implementation | pass | c059bfa3a84d78a499aa2dddaeb50ccb13aa5bdf | 1697d6c7434df7c7302b5db3305135234f4b5d5a58f49974aaa28b94e10a2e3f | 58b8b99cafd5 | changes-requested | 6 | 0 | 0 | 9 |  |
| 5 | implementation | pass | 797f506ef0fed19e82a1745fc9c6e271168e84bc | 49a659246f8806e44da4dad359c3121d22f21638d5d45a4eae8ef00144aef7e5 | 4e99294e4242 | approve | 0 | 0 | 0 | 6 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| An editor beside another block takes a width | MET | crates/mu-config/src/layout/block.rs:40 — "Self::Editor => matches!(dir, Dir::Columns),"; crates/mu-config/src/layout/parse.rs:186 — "let after = alt((max, no_size(AFTER_PART)));"; crates/mu-config/src/layout/tree.rs:204 — "&& !step.takes_size()"; crates/mu-config/tests/layout.rs:1254 — "assert_eq!(rect(&solved, "scratch"), (52, 80, 24, 24));"; crates/mu-config/tests/layout.rs:703 — "assert_eq!(layout.lines(), scratch_lines(", 37%, max 3"));"; crates/mu-tui/tests/app.rs:3784 — "assert_eq!(rect_of(&app, "scratch"), (52, 80, 22, 24));" |  | 5 |
| An editor takes rows only from its own split | MET | crates/mu-config/src/layout/solve.rs:301 — "let cells = cells.max(*least).min(left.saturating_add(*least));"; crates/mu-config/src/layout/solve.rs:243 — "Node::Split { dir: Dir::Rows, .. } => None,"; crates/mu-tui/tests/app.rs:3810 — "assert_eq!(rect_of(&app, "chat"), (52, 80, 1, 24));"; crates/mu-tui/tests/app.rs:3852 — "assert_eq!(rect_of(&app, "editor"), (1, 80, 19, 24));"; crates/mu-tui/tests/app.rs:3871 — "assert_eq!(rect_of(&app, "scratch"), (1, 80, 22, 24));" |  | 5 |
| The size of a block | MET | crates/mu-config/src/layout/parse.rs:151 — ".filter(\|percent\| (PERCENT_MIN..=PERCENT_MAX).contains(percent))"; crates/mu-config/src/layout/step.rs:225 — "Self::First \| Self::With(_) => None,"; crates/mu-config/src/layout/tree.rs:191 — "&& rule == SizeRule::OneRow"; crates/mu-cli/tests/client.rs:2062 — "assert_eq!(column_of(&client, 2, "│"), Some(60));"; crates/mu-cli/tests/layout.rs:329 — "bad_layout(&["output, 50%", "editor below main"], &["line 1"]).await;" |  | 5 |
| The editor grows with its text | MET | crates/mu-config/src/layout/solve.rs:228 — "Some((self.rows_of)(&block.name, width).clamp(1, limit))"; crates/mu-config/src/layout/solve.rs:312 — "*last = last.saturating_add(rest);"; crates/mu-config/src/layout/tree.rs:207 — "It takes a width left or right of a block, or at the left or right edge"; crates/mu-tui/tests/app.rs:4094 — "assert_eq!(rect_of(&app, "editor"), (1, 80, 15, 22));"; crates/mu-tui/tests/app.rs:3878 — "assert_eq!(rect_of(&app, "editor"), (1, 80, 16, 24));"; crates/mu-config/tests/layout.rs:675 — "for part in ["line 2", "`5`", "max", "right"] {" |  | 5 |
| Editors side by side take the same rows | MET | crates/mu-config/src/layout/solve.rs:241 — ".try_fold(0, \|most, rows\| rows.map(\|rows\| most.max(rows)))"; crates/mu-config/src/layout/solve.rs:236 — "let widths = self.sizes(parts, Dir::Columns, width, 0);"; crates/mu-tui/tests/app.rs:3747 — "assert_eq!(rect_of(&app, "scratch"), (42, 80, 22, 24));"; crates/mu-tui/tests/app.rs:3793 — "assert_eq!(rect_of(&app, "editor"), (1, 50, 22, 24));" |  | 5 |
| A small terminal keeps each pane usable | MET | crates/mu-config/src/layout/solve.rs:203 — "least.max(PANE_COLUMNS_MIN)"; crates/mu-config/src/layout/solve.rs:182 — "let each = parts.iter().map(\|part\| self.least_part(part, dir));"; crates/mu-config/tests/layout.rs:1302 — "assert_eq!(["editor", "scratch", "chat"].map(columns), [1, 10, 27]);"; crates/mu-config/tests/layout.rs:1313 — "assert_eq!((first, last), (1, 3));"; crates/mu-config/tests/layout.rs:1733 — "prop_assert!(columns >= least, "{editor}: {columns} in {:?}", layout.lines());" |  | 5 |
| The tables of a layout are checked | MET | crates/mu-config/src/layout/table.rs:81 — "#[serde(deny_unknown_fields)]"; crates/mu-config/src/layout/table.rs:94 — "pub group: Option<String>,"; crates/mu-config/src/layout/table.rs:231 — "if files.len() > TABLES_MAX {"; crates/mu-config/tests/layout.rs:2577 — "(true, true, true, Some(Group::Player))"; crates/mu-cli/tests/layout.rs:500 — "bad_file(&with_tail(TWO_LINES, tail), &[FILE, "shows"]).await;" |  | 5 |
| The width of an editor has the controls of each other pane | MET | crates/mu-config/src/layout/step.rs:308 — ".is_some_and(\|dir\| self.kind.row().size.takes_part(dir))"; crates/mu-config/src/layout/solve.rs:378 — "let owner = part.owner.as_ref().filter(\|block\| takes_size(block))?;"; crates/mu-config/src/layout/change.rs:466 — "Size::Part(size) => steps[index].size = Some(size),"; crates/mu-config/src/layout/change.rs:467 — "Size::Max(rows) => steps[index].max = Some(rows),"; crates/mu-config/src/layout/write.rs:43 — "max: block.max,"; crates/mu-tui/tests/arrange.rs:499 — ""editor as scratch right of editor, 35%, max 3""; crates/mu-tui/tests/arrange.rs:514 — ""editor as scratch right of editor, 53%""; crates/mu-tui/tests/arrange.rs:525 — "assert!(last_row(&mut app).contains("takes no size"));"; crates/mu-tui/tests/app.rs:3885 — "assert_eq!(rect_of(&app, "scratch"), (52, 80, 24, 24));"; crates/mu-tui/tests/app.rs:3896 — "assert_eq!(rect_of(&app, "scratch"), (71, 80, 24, 24));"; crates/mu-tui/tests/app.rs:3915 — ""editor as scratch right of editor, 37%, max 3""; crates/mu-tui/tests/app.rs:3957 — "lines.iter().any(\|line\| line.ends_with(", 30%, max 3")),"; crates/mu-cli/tests/layout.rs:1611 — ""editor as scratch right of editor, 37%, max 3"" |  | 5 |
| The block of the first line takes no size | MET | crates/mu-config/src/layout/change.rs:439 — "let shown = if sized.is_empty() { others } else { sized };"; crates/mu-config/src/layout/change.rs:461 — "if index == 0 && matches!(size, Size::Part(_)) {"; crates/mu-config/src/layout/change.rs:484 — "if index == 0 && self.steps[index].max.is_none() {"; crates/mu-tui/tests/app.rs:4270 — "assert!(notice_with(&mut app, &["main", "notices"]));"; crates/mu-tui/tests/app.rs:4279 — "assert!(notice_with(&mut app, &["main", "has no size"]));"; crates/mu-tui/tests/app.rs:4304 — "assert!(!notice_with(&mut app, &["notices"]));"; crates/mu-tui/tests/app.rs:4311 — "assert_eq!(app.layout().lines(), ["editor", "output above editor"]);"; crates/mu-cli/tests/layout.rs:1629 — "assert!(text.contains("main") && text.contains("notices"), "{text}");" |  | 5 |
| The block commands hide and resize a block | MET | crates/mu-config/src/layout/change.rs:407 — "if held <= kind.row().min {"; crates/mu-config/src/layout/change.rs:488 — "steps[index].size = None;"; crates/mu-config/src/layout/change.rs:489 — "steps[index].max = None;"; crates/mu-tui/src/model.rs:623 — ".input_in(self.layout().names_of(BlockKind::Editor))"; crates/mu-tui/tests/app.rs:4220 — "assert_eq!(screen(&mut app)[0], "Welcome, aria.");"; crates/mu-tui/tests/app.rs:4227 — "assert!(notice_with(&mut app, &["editor"]));"; crates/mu-tui/tests/app.rs:4239 — "assert_eq!(text_of(&app, "alpha/aria", "editor"), "x");"; crates/mu-tui/tests/app.rs:4247 — "assert_eq!(divider_column(&mut app), Some(40));"; crates/mu-tui/tests/app.rs:4262 — "assert!(notice_with(&mut app, &["notices"]));"; crates/mu-tui/tests/app.rs:3933 — "assert_eq!(app.layout().lines()[2], "editor as scratch right of editor");" |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A width on a second editor | crates/mu-config/tests/layout.rs: a_width_on_a_second_editor | covered | pass | 5 |
| A count of columns on an editor | crates/mu-config/tests/layout.rs: a_count_of_columns_on_an_editor | covered | pass | 5 |
| An editor along the left edge | crates/mu-config/tests/layout.rs: an_editor_along_the_left_edge | covered | pass | 5 |
| A width and a max together | crates/mu-tui/tests/app.rs: a_width_and_a_max_together | covered | pass | 5 |
| Both sizes read back | crates/mu-config/tests/layout.rs: both_sizes_read_back | covered | pass | 5 |
| The max before the width | crates/mu-config/tests/layout.rs: the_max_before_the_width | covered | pass | 5 |
| Two sizes on an output | crates/mu-config/tests/layout.rs: two_sizes_on_an_output | covered | pass | 5 |
| A width out of range | crates/mu-config/tests/layout.rs: a_width_out_of_range | covered | pass | 5 |
| A column beside the editor keeps its rows | crates/mu-tui/tests/app.rs: a_column_beside_the_editor_keeps_its_rows | covered | pass | 5 |
| Two columns above the editor | crates/mu-tui/tests/app.rs: two_columns_above_the_editor | covered | pass | 5 |
| A part with a size above the editor | crates/mu-tui/tests/app.rs: a_part_with_a_size_above_the_editor | covered | pass | 5 |
| A large part with a size above the editor | crates/mu-tui/tests/app.rs: a_large_part_with_a_size_above_the_editor | covered | pass | 5 |
| Editors one above the other | crates/mu-tui/tests/app.rs: editors_one_above_the_other | covered | pass | 5 |
| A percent | crates/mu-cli/tests/client.rs: a_percent | covered | pass | 5 |
| A count of cells | crates/mu-cli/tests/client.rs: a_count_of_cells | covered | pass | 5 |
| A size on the tabs | crates/mu-cli/tests/layout.rs: a_size_on_the_tabs | covered | pass | 5 |
| A size on the first line | crates/mu-cli/tests/layout.rs: a_size_on_the_first_line | covered | pass | 5 |
| The editor stops at its max | crates/mu-cli/tests/client.rs: the_editor_stops_at_its_max | covered | pass | 5 |
| The default max | crates/mu-tui/tests/app.rs: the_default_max | covered | pass | 5 |
| An editor takes the rows left over | crates/mu-tui/tests/app.rs: an_editor_takes_the_rows_left_over | covered | pass | 5 |
| A count of rows on an editor | crates/mu-config/tests/layout.rs: a_count_of_rows_on_an_editor | covered | pass | 5 |
| A percent on an editor at the bottom edge | crates/mu-config/tests/layout.rs: a_percent_on_an_editor_at_the_bottom_edge | covered | pass | 5 |
| Two editors side by side | crates/mu-tui/tests/app.rs: two_editors_side_by_side | covered | pass | 5 |
| The shorter max does not stop the taller editor | crates/mu-tui/tests/app.rs: the_shorter_max_does_not_stop_the_taller_editor | covered | pass | 5 |
| An editor counts its rows at its width | crates/mu-tui/tests/app.rs: an_editor_counts_its_rows_at_its_width | covered | pass | 5 |
| A percent in a narrow terminal | crates/mu-tui/tests/app.rs: a_percent_in_a_narrow_terminal | covered | pass | 5 |
| The width of an editor in a narrow terminal | crates/mu-config/tests/layout.rs: the_width_of_an_editor_in_a_narrow_terminal | covered | pass | 5 |
| The width of an editor inside a narrow column | crates/mu-config/tests/layout.rs: the_width_of_an_editor_inside_a_narrow_column | covered | pass | 5 |
| An editor with no width in a narrow terminal | crates/mu-config/tests/layout.rs: an_editor_with_no_width_in_a_narrow_terminal | covered | pass | 5 |
| A table of the editor | crates/mu-cli/tests/layout.rs: a_table_of_the_editor | covered | pass | 5 |
| An unknown field of a table | crates/mu-cli/tests/layout.rs: an_unknown_field_of_a_table | covered | pass | 5 |
| The old field all_worlds | crates/mu-cli/tests/layout.rs: the_old_field_all_worlds | covered | pass | 5 |
| A table of no line has no part in a check | crates/mu-cli/tests/layout.rs: a_table_of_no_line_has_no_part_in_a_check | covered | pass | 5 |
| A table of no line takes no line | crates/mu-tui/tests/update.rs: a_table_of_no_line_takes_no_line | covered | pass | 5 |
| Thirty-two tables | crates/mu-config/tests/layout.rs: thirty_two_tables_are_not_too_many | covered | pass | 5 |
| Too many tables | crates/mu-config/tests/layout.rs: too_many_tables | covered | pass | 5 |
| Each field of a table | crates/mu-config/tests/layout.rs: each_field_of_a_table | covered | pass | 5 |
| A smaller editor in arrange mode | crates/mu-tui/tests/arrange.rs: a_smaller_editor_in_arrange_mode | covered | pass | 5 |
| A larger editor with no width yet | crates/mu-tui/tests/arrange.rs: a_larger_editor_with_no_width_yet | covered | pass | 5 |
| An editor below its anchor in arrange mode | crates/mu-tui/tests/arrange.rs: an_editor_below_its_anchor_in_arrange_mode | covered | pass | 5 |
| A drag of the rule between two editors | crates/mu-tui/tests/app.rs: a_drag_of_the_rule_between_two_editors | covered | pass | 5 |
| A drag past the smallest editor | crates/mu-tui/tests/app.rs: a_drag_past_the_smallest_editor | covered | pass | 5 |
| The rule above an editor does not move | crates/mu-tui/tests/app.rs: the_rule_above_an_editor_does_not_move | covered | pass | 5 |
| A width by a command keeps the max | crates/mu-tui/tests/app.rs: a_width_by_a_command_keeps_the_max | covered | pass | 5 |
| A max by a command keeps the width | crates/mu-tui/tests/app.rs: a_max_by_a_command_keeps_the_width | covered | pass | 5 |
| A fill clears both sizes | crates/mu-tui/tests/app.rs: a_fill_clears_both_sizes | covered | pass | 5 |
| A width on an editor below its anchor | crates/mu-tui/tests/app.rs: a_width_on_an_editor_below_its_anchor | covered | pass | 5 |
| A width from the shell | crates/mu-cli/tests/layout.rs: a_width_from_the_shell | covered | pass | 5 |
| A plan that mu writes again keeps the width | crates/mu-tui/tests/app.rs: a_plan_that_mu_writes_again_keeps_the_width | covered | pass | 5 |
| A fill of the first block | crates/mu-tui/tests/app.rs: a_fill_of_the_first_block | covered | pass | 5 |
| A first block with no block beside it that takes a size | crates/mu-tui/tests/app.rs: a_first_block_with_no_block_beside_it_that_takes_a_size | covered | pass | 5 |
| A first block beside a block with no size | crates/mu-tui/tests/app.rs: a_first_block_beside_a_block_with_no_size | covered | pass | 5 |
| A first block between a block with a size and one with none | crates/mu-tui/tests/app.rs: a_first_block_between_a_block_with_a_size_and_one_with_none | covered | pass | 5 |
| A fill of a first editor with a max | crates/mu-tui/tests/app.rs: a_fill_of_a_first_editor_with_a_max | covered | pass | 5 |
| A fill of the first block from the shell | crates/mu-cli/tests/layout.rs: a_fill_of_the_first_block_from_the_shell | covered | pass | 5 |
| Hide the tabs | crates/mu-tui/tests/app.rs: hide_the_tabs | covered | pass | 5 |
| The editor stays | crates/mu-tui/tests/app.rs: the_editor_stays | covered | pass | 5 |
| Hide a second editor | crates/mu-tui/tests/app.rs: hide_a_second_editor | covered | pass | 5 |
| Resize the notices | crates/mu-tui/tests/app.rs: resize_the_notices | covered | pass | 5 |
| A size of the first block | crates/mu-tui/tests/app.rs: a_size_of_the_first_block | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `mise run docs:check` (round 5)
- exit 0: `mise run lint:changes` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked` (round 5)
- exit 0: `cargo nextest run -p mu-config -p mu-tui --test layout --test app --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --test arrange --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui -p mu-cli --test app --test layout --locked` (round 5)
- exit 0: `mise run check` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_count_of_cells)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_percent)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_editor_stops_at_its_max)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_fill_of_the_first_block_from_the_shell)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_size_on_the_first_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_size_on_the_tabs)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_table_of_no_line_has_no_part_in_a_check)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_table_of_the_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_width_from_the_shell)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_unknown_field_of_a_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_old_field_all_worlds)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_count_of_columns_on_an_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_count_of_rows_on_an_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_percent_on_an_editor_at_the_bottom_edge)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_width_on_a_second_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_width_out_of_range)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=an_editor_along_the_left_edge)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=an_editor_with_no_width_in_a_narrow_terminal)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=both_sizes_read_back)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=each_field_of_a_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=the_max_before_the_width)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=the_width_of_an_editor_in_a_narrow_terminal)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=the_width_of_an_editor_inside_a_narrow_column)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=thirty_two_tables_are_not_too_many)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=too_many_tables)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=two_sizes_on_an_output)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_column_beside_the_editor_keeps_its_rows)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_drag_of_the_rule_between_two_editors)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_drag_past_the_smallest_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_fill_clears_both_sizes)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_fill_of_a_first_editor_with_a_max)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_fill_of_the_first_block)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_first_block_with_no_block_beside_it_that_takes_a_size)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_large_part_with_a_size_above_the_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_max_by_a_command_keeps_the_width)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_part_with_a_size_above_the_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_percent_in_a_narrow_terminal)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_plan_that_mu_writes_again_keeps_the_width)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_size_of_the_first_block)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_width_and_a_max_together)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_width_by_a_command_keeps_the_max)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_width_on_an_editor_below_its_anchor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_editor_counts_its_rows_at_its_width)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=hide_a_second_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=hide_the_tabs)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=resize_the_notices)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_default_max)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_editor_stays)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_rule_above_an_editor_does_not_move)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_shorter_max_does_not_stop_the_taller_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_columns_above_the_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_editors_side_by_side)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_larger_editor_with_no_width_yet)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_smaller_editor_in_arrange_mode)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_editor_below_its_anchor_in_arrange_mode)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_table_of_no_line_takes_no_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_count_of_cells)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_percent)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_editor_stops_at_its_max)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_fill_of_the_first_block_from_the_shell)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_size_on_the_first_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_size_on_the_tabs)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_table_of_no_line_has_no_part_in_a_check)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_table_of_the_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_width_from_the_shell)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_unknown_field_of_a_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_old_field_all_worlds)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_count_of_columns_on_an_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_count_of_rows_on_an_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_percent_on_an_editor_at_the_bottom_edge)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_width_on_a_second_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=a_width_out_of_range)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=an_editor_along_the_left_edge)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=an_editor_with_no_width_in_a_narrow_terminal)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=both_sizes_read_back)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=each_field_of_a_table)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=the_max_before_the_width)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=the_width_of_an_editor_in_a_narrow_terminal)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=the_width_of_an_editor_inside_a_narrow_column)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=thirty_two_tables_are_not_too_many)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=too_many_tables)'` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked -E 'test(=two_sizes_on_an_output)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_column_beside_the_editor_keeps_its_rows)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_drag_of_the_rule_between_two_editors)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_drag_past_the_smallest_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_fill_clears_both_sizes)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_fill_of_a_first_editor_with_a_max)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_fill_of_the_first_block)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_first_block_beside_a_block_with_no_size)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_first_block_between_a_block_with_a_size_and_one_with_none)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_first_block_with_no_block_beside_it_that_takes_a_size)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_large_part_with_a_size_above_the_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_max_by_a_command_keeps_the_width)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_part_with_a_size_above_the_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_percent_in_a_narrow_terminal)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_plan_that_mu_writes_again_keeps_the_width)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_size_of_the_first_block)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_width_and_a_max_together)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_width_by_a_command_keeps_the_max)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_width_on_an_editor_below_its_anchor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_editor_counts_its_rows_at_its_width)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=an_editor_takes_the_rows_left_over)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=editors_one_above_the_other)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=hide_a_second_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=hide_the_tabs)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=resize_the_notices)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_default_max)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_editor_stays)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_rule_above_an_editor_does_not_move)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_shorter_max_does_not_stop_the_taller_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_columns_above_the_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=two_editors_side_by_side)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_larger_editor_with_no_width_yet)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=a_smaller_editor_in_arrange_mode)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=an_editor_below_its_anchor_in_arrange_mode)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_table_of_no_line_takes_no_line)'` (round 5)

## Dropped

None.

## Lens notes

- verify: unlisted-edge: an editor with no split of rows around it, such as `editor right of main` in `output` and `editor below main`, takes the full height of its row also with an empty text. The scenario "An editor along the left edge" asks for that height (rows 1 to 24), so the sentence on the rows of an editor is read as a rule for a split of rows.
- verify: The two read checks of task 4.2 hold. layouts.md lines 56, 339, 353 and 451 state the width, the width with a max, the order of the lines and what fill removes. layout-model.md line 40 states the width and the rows of an editor.
- verify: The rows R-11, R-12, R-14 and R-15 of prior.json are gone: the spec now states the rule for a part before the editor and for the rows left over, the solver follows both, and the tests editors_one_above_the_other and an_editor_takes_the_rows_left_over hold them.
- verify: Every task of apply.json is done.
- verify: R-13 and R-16 no longer hold. The requirement now says that the notice names only the blocks with a size if some have one, first_line_error does that, and a_first_block_between_a_block_with_a_size_and_one_with_none asserts it.
- verify: Two checks keep the rows of an editor from a drag: border_owner gives the editor no border of rows, and made refuses the size. The test the_rule_above_an_editor_does_not_move sees only the result of both. The test an_editor_below_its_anchor_in_arrange_mode proves border_owner alone, by the text `takes no size`.
- verify: The read checks of tasks.md belong to batch 1, so this batch did not judge the two pages of the docs.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"breaking proposal.md - the change removes The guide of the layouts describes the tables and proposal.md marks nothing BREAKING"] | resolved | resolved in round 2 from fixed c5dad7401270882e6d435c90e5208ab7083321e2 | 1 |  |  | spec_check.py: breaking proposal.md - the change removes The guide of the layouts describes the tables and proposal.md marks nothing BREAKING |
| R-2 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: An editor takes rows only from its own split"],"WHEN an editor grows, it SHALL take the rows from the other parts of its split of rows, and first from the parts with no size."] | resolved | resolved in round 4 from fixed aaa3be44d0576ee9c4ce55594761b040694f313c | 2 |  |  | The new rule says that an editor takes rows from the other parts and only first from those with no size. The solver never takes a row from a part with a size that stands before the editor. With `output`, `editor below main` and `output as log above main, 60%` at 80 by 24, eight typed lines give `log` 14 rows, `main` 2 and the editor 6, not 8. If `log` stands below the editor, it does give up rows. No scenario and no line of Not covered holds this. |
| R-3 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: The width of an editor has the controls of each other pane"],"No drag and no key SHALL set the rows of an editor."] | resolved | resolved in round 4 from fixed aaa3be44d0576ee9c4ce55594761b040694f313c | 2 |  | severity? should-fix 0.68 | A drag can still set the rows of an editor if the editor is the anchor. In the layout `editor` and `output above editor`, `main` owns the rule above the editor, because its line has a free size. A drag of that rule 3 rows up at 80 by 24 writes `output above editor, 80%`. Each part then has a size, so the last part, the empty editor, takes the rest: 4 rows. `<` with `main` picked does the same. The planned test uses only the layout `default`, where no block owns the rule. |
| R-4 | 2 | 4 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The line, the tree and the writer"],"Make sure that `any_layout_reads_back` and `a_screen_change_gives_the_wanted_screen` fail before the change of `stands` and `step`"] | resolved | resolved in round 4 from fixed aaa3be44d0576ee9c4ce55594761b040694f313c | 2 |  |  | Task 1.3 needs a_screen_change_gives_the_wanted_screen to fail before the writer changes, but that test cannot fail on a writer that drops a width: settle returns an error for a plan with another tree, and the test skips each change that returns an error. |
| R-5 | 2 | 4 | should-fix | in-change | false-test | ["artifact",["specs/client-layout/spec.md","Requirement: A small terminal keeps each pane usable"],"An editor whose line gives a width SHALL keep at least 10 columns by the same rule, and each other editor SHALL keep at least 1 column."] | resolved | resolved in round 4 from fixed aaa3be44d0576ee9c4ce55594761b040694f313c | 2 |  |  | Both tests of the 10 columns put the editor in a split that takes the whole screen. So they pass if the minimum is raised only in `sizes_with` and not in the recursive `least`, which gives a nested split its smallest size. With `output`, `editor below main`, `editor as scratch right of editor, 10%` and `output as chat right of main and editor, 90%` at 40 columns, the left part then gets 10 columns. `scratch` takes all 10 and `editor` disappears, although the terminal has room for both. |
| R-6 | 2 | 4 | should-fix | in-change | wrong-behaviour | ["path","openspec/specs/layout-editing/spec.md",219] | resolved | resolved in round 4 from fixed aaa3be44d0576ee9c4ce55594761b040694f313c | 2 |  |  | D3 takes the keys of arrange mode away from an output that has them today. In `output`, `output as side left of main` and `editor left of main`, `side` owns the rule beside the editor now, because the editor takes no size. After D3 the editor is the second part of that rule and the first part of the next one, so it owns both. `>` on `side` then says `takes no size`, while `/block-size side 30%` still works. The risk names only the drag, and no test holds the case. |
| R-7 | 2 | 4 | should-fix | in-change | drift | ["artifact",["design.md","D2: The place decides which sizes an editor takes"],"a `Free` block beside an anchor or at an edge, and an editor there if the direction of the split is `Columns`"] | resolved | resolved in round 4 from fixed aaa3be44d0576ee9c4ce55594761b040694f313c | 2 |  |  | The plan states the rule of which block carries a part size twice: in Step::takes_size (D2) and again in the writer's stands (D6), which sees a Block and a direction and so cannot ask takes_size. |
| R-8 | 2 | 4 | should-fix | in-change | drift | ["artifact",["design.md","D2: The place decides which sizes an editor takes"],"A new function of `Step`, `takes_size`, says whether the line can carry a part size"] | resolved | resolved in round 4 from fixed aaa3be44d0576ee9c4ce55594761b040694f313c | 2 |  |  | Step::takes_size needs the split direction of a line's place, which Layout::dir_of already derives. The design and its Reuse list do not name it, so the mapping gets a second copy. |
| R-9 | 2 | 4 | suggestion | in-change |  | ["artifact",["design.md","D5: A change sets one size and keeps the other one"],"Then no command removes a `max`, which `fill` does today."] | resolved | resolved in round 4 from fixed aaa3be44d0576ee9c4ce55594761b040694f313c | 2 |  |  | D5 rejects a fill that clears only the width because no command would then remove a max, but /plan-edit replaces the whole line and so removes a max today. |
| R-10 | 2 | 4 | suggestion | in-change |  | ["artifact",["specs/layout-editing/spec.md","Requirement: The block of the first line takes no size"],"The notice SHALL also name the blocks beside it that can take a size, if there are any."] | resolved | resolved in round 4 from fixed aaa3be44d0576ee9c4ce55594761b040694f313c | 2 |  | severity? should-fix 0.70 | The notice for the first block finds its neighbors by the anchor of a line, so it misses a block at an edge. With `output`, `editor below main` and `output as notices at right, 30%`, `/block-size main fill` says that `main` has no size and does not name `notices`, which stands beside it and takes a size. No scenario and no line of Not covered says which answer is right. |
| R-11 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: An editor takes rows only from its own split"],"it SHALL take the rows from the parts of its split of rows that have no size, until each one has its smallest size"] | resolved | resolved in round 5 from fixed b1f7b02ce20c42158c44e97fd51fdc85767e325f | 4 |  | severity? should-fix 0.64 | An editor that grows takes no row from an earlier editor in the same split of rows, although that editor has no size and is above its smallest size. With `output`, `editor below main`, `editor as b below editor` and `editor as c below b` at 80 by 24, and eight lines in each editor, `editor` and `b` keep 8 rows, `main` has 2 and `c` stops at 3. The requirement lets only a part with a size before the editor keep its rows. |
| R-12 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: The editor grows with its text"],"That count SHALL be at least 1, at most its `max`, and at most half the rows of its split."] | resolved | resolved in round 5 from fixed b1f7b02ce20c42158c44e97fd51fdc85767e325f | 4 |  | severity? should-fix 0.74 | An editor that is the last part of a split of rows gets more rows than its text and its `max` if no part shares the rest. With `tabs`, `output below tabs, 50%` and `editor below main` at 80 by 24, an empty editor takes 9 rows, not 1, and the default `max` is 8. A drag of the rule above that editor writes such a size. `Not covered` lists this only for an editor of the first line, and here the first line is `tabs`. |
| R-13 | 4 | 5 | blocker | in-change | unmet-requirement | ["path","crates/mu-config/src/layout/change.rs",439] | resolved | resolved in round 5 from fixed b1f7b02ce20c42158c44e97fd51fdc85767e325f | 4 |  | severity? should-fix 0.80 | The notice for the first block leaves out a block that the requirement tells it to name. If one block beside the first block has a size and another has none, the code names only the one with a size. With `output`, `editor below main`, `output as a right of main, 30%` and `output as b left of main`, `/block-size main fill` names `a` and not `b`, although `b` can take a size and its line has `main` as an anchor. D7 asks for this narrower list, so the spec and the design disagree, and no scenario or test holds the case. |
| R-14 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"An editor takes rows only from its own split"] | resolved | resolved in round 5 from fixed b1f7b02ce20c42158c44e97fd51fdc85767e325f | 4 |  |  | the requirement 'An editor takes rows only from its own split' is PARTIAL: The four scenarios hold and have tests. The sentence "it SHALL take the rows from the parts of its split of rows that have no size, until each one has its smallest size" does not hold for an earlier editor. With `output`, `editor below main`, `editor as b below editor` and `editor as c below b` at 80 by 24 and eight lines in each editor, `c` gets 3 rows while `editor` and `b`, which have no size, keep 8. |
| R-15 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The editor grows with its text"] | resolved | resolved in round 5 from fixed b1f7b02ce20c42158c44e97fd51fdc85767e325f | 4 |  |  | the requirement 'The editor grows with its text' is PARTIAL: The four scenarios hold and have tests. The sentence "That count SHALL be at least 1, at most its `max`, and at most half the rows of its split" does not hold in a split where no part shares the rest. With `tabs`, `output below tabs, 50%` and `editor below main` at 80 by 24, an empty editor takes 9 rows, and its default `max` is 8. `Not covered` lists only an editor of the first line. |
| R-16 | 4 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The block of the first line takes no size"] | resolved | resolved in round 5 from fixed b1f7b02ce20c42158c44e97fd51fdc85767e325f | 4 |  |  | the requirement 'The block of the first line takes no size' is PARTIAL: Each of the four scenarios holds and has a good test. The code breaks this sentence: "The notice SHALL also name the blocks that can take a size and whose line has that block as an anchor, if there are any." With `output`, `editor below main`, `output as a right of main, 30%` and `output as b left of main`, `/block-size main fill` names only `a`, because `first_line_error` drops the blocks with no size when one has a size. D7 of design.md asks for that, so the sentence of the spec is the likely thing to fix. See ver-1. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261227-120900.927.yaml | ce34072a11babf22830b3c6b213af68e5bcba186 | sha256:ab4787aa00e5f5d05caf999ce7e0dc399da203e15e119e5db3cdf0d95f5c4593 |
| .changes/unreleased/Fixed-20261227-120900.970.yaml | 0a62d778bdae5e70d2c0176b2a12c6409794207f | sha256:3a8a95038605fa16cd5730878be958e1ad2625a3a51c775c5fd6d5d12d075000 |
| crates/mu-cli/tests/layout.rs | beb6734411c7bad7cac9b6a7d6dc1245ea41957f | sha256:4b765c60f9efc79adb060198abb3a006459434c090ee914f51205007800f56e3 |
| crates/mu-config/src/layout/block.rs | d871c02ebf0684e955e9165776f6440a6f08735e | sha256:0c2ff3e9e34d7f55c6677b36b7a912453a823791b5903ba117dfa232804f69cb |
| crates/mu-config/src/layout/change.rs | f21303d500fc63aa9a986b409d37e29593525000 | sha256:356aa9aee68f0974d52c64084029c7885d1d22f566876bce414b86aec8cbc973 |
| crates/mu-config/src/layout/mod.rs | c664843bd1f3c8e621db8f9a3bbdaaedae00f651 | sha256:a6e802f5c045984134a68515e6f4acaacb3915940a720e94eed25a46b35c4fa9 |
| crates/mu-config/src/layout/parse.rs | a7833736a43d91a46ac3f3f5014478996c1e53f5 | sha256:b11f82c73abe1c59e99ff295c98b8107f1e74024948a2418ed86a6013aae3a72 |
| crates/mu-config/src/layout/solve.rs | 0f8e94d8c2d0487fbf24487b3aef4f099199e87c | sha256:484cc93f38a64fb246058a6f6a5e007f07f77e0c863e840dd0a79ee322141b55 |
| crates/mu-config/src/layout/step.rs | aeab7b6946f3b02f99754b48741c582d60e77a2d | sha256:effa47a854bb4409c4abd86f34f9453e622d0f7301965f1827df3c9af4a5b136 |
| crates/mu-config/src/layout/tree.rs | 2a178e70c2acadf829565f0d8524efffe9ad3c13 | sha256:cf9dc1152dcda3f8c2dadd5875ec33be92a7755bf9945f5a63ff490a0aee2745 |
| crates/mu-config/src/layout/write.rs | 21e50d9845f793b69d901721aa7c50a426c0aa31 | sha256:3270f4b6d6f9e702a299169d3a5c11e1b9bbe31a404580d4057faf28910b0941 |
| crates/mu-config/tests/layout.rs | 038797fd7d048702252e70f437ee5634b59070ee | sha256:a256201727d83575131d8beaf41ea1509fe730e77e953fbcf3faf8c96acedf58 |
| crates/mu-model/src/layouts.rs | c32b32b0146f2c11d84d454a5a4a9192a16f083f | sha256:231a629c995c844a584bb25153b6a8c5a115e3927bde1dbdbd524deb7ea30838 |
| crates/mu-tui/src/arrange.rs | 0e55dd98da0275a10ac5fc9305f3828c228188f8 | sha256:52abd2ee3d618557ac836b5fc2624200de1aeecbd0375c7a751a77eb5cac4dba |
| crates/mu-tui/tests/app.rs | a5bc6a4fb343cf90e5919c60c71fde11c0e36309 | sha256:3a591c8513dfdf531a57d5401caaa8b33feb701f7e965fa18e1d9e32a62f8fd8 |
| crates/mu-tui/tests/arrange.rs | d101c387565855122882c19427516d68f0fef69c | sha256:b7eae4b44a87e01fe11c41937df362daee4db2d903f3f88bd5b95657a171004d |
| docs/src/content/docs/decisions/layout-model.md | 89370a5076681e4fcf5294a0205f7df9f86075bf | sha256:040fa362cd5a7c6f332c9ff54ecd97a7ea28328b2bfe8e30393a73fb2a965a16 |
| docs/src/content/docs/guides/layouts.md | 8e182a7617ecbe5b3d6042f5ca9559a0848633bf | sha256:f6cb967fc58fbc6661627f6abbb89730b55977ec5df921b9571a27949fbf23bc |
| openspec/changes/editor-width/.openspec.yaml | d99c883c06519eba3f807737198e672115ee06a6 |  |
| openspec/changes/editor-width/clarify.md | 2d66b8adaea9a44f83c9b82223481528e3d655da |  |
| openspec/changes/editor-width/design.md | 86b085c0a88aac00df06163e616f6cc25a0a05a3 |  |
| openspec/changes/editor-width/explore.md | b3fc0e445482f448a0358266fcd6ac0b2df886b8 |  |
| openspec/changes/editor-width/proposal.md | d3e7e66be5ea10600ef00ea590f9ce7568b3eaaf |  |
| openspec/changes/editor-width/specs/client-layout/spec.md | d5f6de468fa3e5d86ba946dc3499c0ce0c3d2aef |  |
| openspec/changes/editor-width/specs/layout-editing/spec.md | 5136134b4777af1cb47206b1d55cd55cd10aafb3 |  |
| openspec/changes/editor-width/tasks.md | sha256:a908f4968507ffc84d53326ebf789f1d2d9f7ab84f68e1c8d7dc22405cf12944 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-27)

Verdict approve at head 3c90ba3e50f0a60229adc7fff38d2c7bd5f1b2c2.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
