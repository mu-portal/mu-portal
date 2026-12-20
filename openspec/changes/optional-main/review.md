---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-20T14:49:18+00:00
head: dd960562a5019fd5cc448666d9f54e47ce1b87d2
round: 3
next_id: 22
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
| R-16 | verify | blocker | in-change | the_alert_bar_in_a_layout_with_no_main passes with no alert bar over chat. The output chat shows the stream notices, so the core also puts the warning line of /nosuch, with its leader, into the pane of chat. pane_texts drops the empty rows, so its first row is that pane line when draw_alert_bar draws nowhere, as the old lookup of main did. The test reads neither the top row of the lines nor the reversed cells. | crates/mu-tui/tests/app.rs:8635 — "let top = pane_texts(&mut app, "chat")[0].clone();" | Read the row at the top of the content of chat by its place, as top_of_main does for main: take rect_of(chat) and the row at its top, and assert that it starts with the warning leader, contains unknown command, and that its first and last cells are reversed. Generalize top_of_main to take the block id. |  |  | false-test |
| R-17 | verify | blocker | in-change | the_alert_bar_after_main_is_hidden passes with no alert bar over notices. A good hide gives no line, so after /nosuch the only line of the pane of notices is the warning line that the core routes to the stream notices, and pane_lines drops empty rows, so its first row contains unknown command whether or not draw_alert_bar draws over notices. | crates/mu-tui/tests/app.rs:8664 — "let top = pane_lines(&mut app, "notices")[0].clone();" | Assert on the row at the top of the content of notices by its place, and that its cells are reversed, as top_of_main does for main, so the test fails when the alert bar does not draw over the pane of the world. |  |  | false-test |
| R-19 | verify | blocker | in-change | the requirement 'At most one output is the main output' is PARTIAL: The code holds: check() no longer requires main, and the parser still refuses a second main. But the AND step of the scenario A second screen with no main, 'row 24 is the editor', is not asserted by a_second_screen_with_no_main or by any other test. | review > requirement — "At most one output is the main output" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-20 | verify | blocker | in-change | the requirement 'A layout always keeps an output of the notices' is PARTIAL: The code holds: check() refuses a plan with no output of the notices and accepts one with no main. But the only test of the scenario Place main again, place_main_again, compares the table with a value that it read back, not with show = ["main"] (ver-1). | review > requirement — "A layout always keeps an output of the notices" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-21 | verify | blocker | in-change | the requirement 'A warning or an error shows in the alert bar' is PARTIAL: The code draws the alert bar over the pane of the world in both new scenarios, but the tests of 'The alert bar in a layout with no main' and 'The alert bar after main is hidden' still pass with no alert bar there, because the warning line of the stream notices in the same pane gives the same first row (ver-1, ver-2). | review > requirement — "A warning or an error shows in the alert bar" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-18 | verify | should-fix | in-change | place_main_again compares the table of main after the place with the value that the code under test read before it, not with show = ["main"]. If the parse or Layout::table dropped the table of the unplaced main, both sides are the default table and the test passes. The line check cannot tell the difference either, because the default show of main is already ["main"]. | crates/mu-model/tests/layout_edit.rs:192 — "let table = rig.layout().table(&block("main"));" | In place_main_again, assert that rig.layout().outputs().get(&block("main")) is a table whose show is exactly ["main"] after the place, using a literal and not a value that the code read back. |  |  | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 56e5f02c635902eb3683a3220688d41212c5f61c | f19c01a96971440a51fba2cad969e2f1bf2bff3e4a1e820e665a3766752c2a7b | 550d2811a05b | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | 3372c98310501a2fdf89a8c0235baa1d2018a9da | ff8ae112595232271c7718717d8307a4b400d448fdd60ffcb468a5a09c248e61 | e47c63200751 | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | dd960562a5019fd5cc448666d9f54e47ce1b87d2 | f39f8f0ce709bacbe869f6cfc585dc451a118ba50af10bda325ef2783b9aac35 | e47c63200751 | changes-requested | 6 | 0 | 0 | 15 |  |

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The blocks of the screen | MET | crates/mu-config/src/layout/table.rs:215 — ""a layout holds an `output` that shows the stream `notices`","; crates/mu-cli/tests/layout.rs:345 — "bad_layout(&["editor"], &[FILE, "notices"]).await;"; crates/mu-cli/tests/layout.rs:326 — "bad_layout(&lines, &[FILE, "output"]).await;" |  | 3 |
| At most one output is the main output | PARTIAL | crates/mu-config/src/layout/table.rs:179 — "/// layout can leave out `main`, and the parser already refuses a second one."; crates/mu-cli/tests/layout.rs:355 — "assert!(output.status.success(), "{}", stderr(&output));"; crates/mu-cli/tests/client.rs:5459 — "!shows_greeting(&rows) && warning_rows(&rows) == 0,"; specs/client-layout/spec.md > Scenario: A second screen with no main — "**AND** row 24 is the editor" | The code holds: check() no longer requires main, and the parser still refuses a second main. But the AND step of the scenario A second screen with no main, 'row 24 is the editor', is not asserted by a_second_screen_with_no_main or by any other test. | 3 |
| A bad sentence makes its layout bad | MET | crates/mu-config/src/layout/table.rs:207 — "if !outputs().any(\|step\| {"; crates/mu-cli/tests/layout.rs:458 — "bad_file(&with_tail(TWO_LINES, tail), &[FILE, "notices"]).await;"; crates/mu-cli/tests/layout.rs:238 — "bad_layout(&["output", "tabs above main"], &[FILE, "editor"]).await;" |  | 3 |
| The client draws the layout of the world in focus | MET | crates/mu-model/src/layouts.rs:371 — "self.choose_layout(name.map(str::to_owned), Choice::Entry(key));"; crates/mu-cli/tests/client.rs:5483 — "client.wait_rows("the layout bare", shows_greeting).await;"; crates/mu-cli/tests/client.rs:5506 — ""world-layouts.\\"alpha/aria\\" = \\"side\\" # clients/devices/side.toml"" |  | 3 |
| A layout always keeps an output of the notices | PARTIAL | crates/mu-config/src/layout/table.rs:207 — "if !outputs().any(\|step\| {"; crates/mu-model/tests/layout_edit.rs:166 — "assert_eq!(saves(&rig).len(), 1);"; crates/mu-tui/tests/arrange.rs:946 — "assert_eq!(effects, []);"; crates/mu-model/tests/layout_edit.rs:195 — "assert_eq!(rig.layout().table(&block("main")), table);" | The code holds: check() refuses a plan with no output of the notices and accepts one with no main. But the only test of the scenario Place main again, place_main_again, compares the table with a value that it read back, not with show = ["main"] (ver-1). | 3 |
| The pane of a world | MET | crates/mu-model/src/key.rs:85 — "if outputs.clone().any(\|id\| *id == main) {"; crates/mu-model/src/key.rs:97 — ".and_then(\|stack\| front_of(stack))"; crates/mu-model/src/state.rs:564 — "key_of(self.layouts.of(world), world, &self.world_block(world))"; crates/mu-model/tests/snapshot.rs:232 — "assert_eq!(world_pane(&rig), PaneKey::main(Some(ARIA)));"; crates/mu-model/tests/snapshot.rs:246 — "assert_eq!(world_pane(&rig), PaneKey::new(Owner::All, block("side")));"; crates/mu-tui/tests/app.rs:8707 — "assert_eq!(screen(&mut app)[0], "side [chat]");" |  | 3 |
| The stream main of a layout with no main | MET | crates/mu-model/src/server.rs:249 — "if self.notices.first_no_output(stream.as_str(), &id) {"; crates/mu-model/tests/lines.rs:293 — "warnings.len() == 1 && warnings[0].contains("main") && warnings[0].contains(ARIA),"; crates/mu-model/tests/lines.rs:310 — "assert_eq!(warnings(&rig), Vec::<String>::new());" |  | 3 |
| A snapshot names the pane of a world | MET | crates/mu-model/src/key.rs:75 — "pub(crate) fn world_block("; crates/mu-model/src/key.rs:85 — "if outputs.clone().any(\|id\| *id == main) {"; crates/mu-model/src/state.rs:184 — "state.make_world_pane();"; crates/mu-model/src/state.rs:268 — "if self.outbox.is_marked(StatePart::Layout) {"; crates/mu-model/src/state.rs:437 — "let key = self.world_key(Some(id));"; crates/mu-model/src/state.rs:332 — "world_block: self.world_block(focused),"; crates/mu-model/src/state.rs:664 — "StatePart::Layout => a.layout != b.layout \|\| a.world_block != b.world_block,"; crates/mu-model/tests/snapshot.rs:122 — ".pane_of(&snapshot.world_block)"; crates/mu-model/tests/snapshot.rs:163 — "assert_eq!(world_pane(&rig), key(None, "side"));"; crates/mu-model/tests/snapshot.rs:179 — "assert_eq!(world_pane(&rig), key(Some(ARIA), "notices"));"; crates/mu-model/tests/snapshot.rs:193 — "assert_eq!(world_pane(&rig), key(Some(BRYN), "side"));"; crates/mu-model/tests/snapshot.rs:206 — "assert_eq!(world_pane(&rig), key(Some(ARIA), "chat"));" |  | 3 |
| A warning or an error shows in the alert bar | PARTIAL | crates/mu-tui/src/view.rs:704 — "let Some(pane) = solved.panes.iter().find(\|pane\| is_world_pane(model, pane)) else {"; crates/mu-tui/src/view.rs:694 — "front(model, pane).is_some_and(\|block\| block.id == model.seen.world_block)"; crates/mu-model/src/key.rs:85 — "if outputs.clone().any(\|id\| *id == main) {"; crates/mu-model/src/state.rs:268 — "if self.outbox.is_marked(StatePart::Layout) {"; crates/mu-tui/tests/app.rs:4786 — "row.starts_with(support::WARNING) && row.contains("main") && reversed,"; crates/mu-tui/tests/app.rs:8637 — "top.starts_with(support::WARNING) && top.contains("unknown command")," | The code draws the alert bar over the pane of the world in both new scenarios, but the tests of 'The alert bar in a layout with no main' and 'The alert bar after main is hidden' still pass with no alert bar there, because the warning line of the stream notices in the same pane gives the same first row (ver-1, ver-2). | 3 |
| Keys and the mouse scroll the pane | MET | crates/mu-tui/src/model.rs:710 — "self.seen.world_pane()"; crates/mu-model/src/key.rs:123 — "self.pane_of(&self.world_block)"; crates/mu-tui/src/update.rs:1336 — "Action::ScrollPage(pages) => in_pane(model, \|state\| state.scroll_pages(pages)),"; crates/mu-tui/src/update.rs:1310 — "in_pane(model, PaneState::to_bottom);"; crates/mu-tui/tests/app.rs:8593 — "assert!(!side.contains(&"40".to_owned()), "{side:?}");"; crates/mu-tui/tests/app.rs:8594 — "assert_eq!(pane_texts(&mut app, "chat").last().unwrap(), "40");"; crates/mu-tui/tests/app.rs:8608 — "pane_texts(&mut app, "side").last().unwrap(),"; crates/mu-tui/tests/app.rs:854 — "assert_eq!((rows[0].as_str(), rows[17].as_str()), ("20", "37"));" |  | 3 |
| Keys scroll the pane to its ends | MET | crates/mu-tui/src/update.rs:1338 — "Action::ScrollTop => in_pane(model, PaneState::to_top),"; crates/mu-tui/src/update.rs:1339 — "Action::ScrollBottom => in_pane(model, PaneState::to_bottom),"; crates/mu-tui/src/model.rs:710 — "self.seen.world_pane()"; crates/mu-tui/tests/app.rs:8617 — "assert_eq!(pane_texts(&mut app, "side")[0], "1");"; crates/mu-tui/tests/app.rs:1986 — "("1", "40")" |  | 3 |
| A hint with no world | MET | crates/mu-tui/src/view.rs:694 — "front(model, pane).is_some_and(\|block\| block.id == model.seen.world_block)"; crates/mu-tui/src/view.rs:796 — "if is_world_pane(model, pane)"; crates/mu-model/src/key.rs:85 — "if outputs.clone().any(\|id\| *id == main) {"; crates/mu-tui/tests/app.rs:8682 — "assert!(has_hint(block_rows(&mut app, "side")));"; crates/mu-tui/tests/app.rs:8683 — "assert!(!has_hint(block_rows(&mut app, "chat")));"; crates/mu-tui/tests/app.rs:4550 — "assert_eq!((before, rows_with(&mut app, "No worlds yet")), (1, 0));"; crates/mu-cli/tests/client.rs:4017 — "wait_cells(&client, "No worlds yet", hint).await;" |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| No tabs | crates/mu-cli/tests/client.rs: no_tabs | covered | pass | 3 |
| The editor alone | crates/mu-cli/tests/layout.rs: the_editor_alone | covered | pass | 3 |
| Nine outputs | crates/mu-cli/tests/layout.rs: nine_outputs | covered | pass | 3 |
| The main output is not the first output line | crates/mu-cli/tests/client.rs: the_main_output_is_not_the_first_output_line | covered | pass | 3 |
| No main output | crates/mu-cli/tests/layout.rs: no_main_output | covered | pass | 3 |
| No main output and no output of the notices | crates/mu-cli/tests/layout.rs: no_main_output_and_no_output_of_the_notices | covered | pass | 3 |
| A second main output | crates/mu-cli/tests/layout.rs: a_second_main_output | covered | pass | 3 |
| A second screen with no main | crates/mu-cli/tests/client.rs: a_second_screen_with_no_main | partial | pass | 3 |
| The default layout keeps main | crates/mu-cli/tests/layout.rs: the_default_layout_keeps_main | covered | pass | 3 |
| The table of main with all worlds in a layout with no main | crates/mu-cli/tests/layout.rs: the_table_of_main_with_all_worlds_in_a_layout_with_no_main | covered | pass | 3 |
| An unknown block | crates/mu-cli/tests/layout.rs: an_unknown_block | covered | pass | 3 |
| A block twice | crates/mu-cli/tests/layout.rs: a_block_twice | covered | pass | 3 |
| A block that is not placed yet | crates/mu-cli/tests/layout.rs: a_block_that_is_not_placed_yet | covered | pass | 3 |
| No editor | crates/mu-cli/tests/layout.rs: no_editor | covered | pass | 3 |
| No output for the notices | crates/mu-cli/tests/layout.rs: no_output_for_the_notices | covered | pass | 3 |
| A percent out of range | crates/mu-cli/tests/layout.rs: a_percent_out_of_range | covered | pass | 3 |
| Too many lines | crates/mu-cli/tests/layout.rs: too_many_lines | covered | pass | 3 |
| A world with its own layout | crates/mu-cli/tests/client.rs: a_world_with_its_own_layout | covered | pass | 3 |
| The focus moves to a world with no entry | crates/mu-cli/tests/client.rs: the_focus_moves_to_a_world_with_no_entry | covered | pass | 3 |
| A layout for a game | crates/mu-cli/tests/client.rs: a_layout_for_a_game | covered | pass | 3 |
| The world entry comes before the game entry | crates/mu-cli/tests/client.rs: the_world_entry_comes_before_the_game_entry | covered | pass | 3 |
| No world in focus | crates/mu-cli/tests/client.rs: no_world_in_focus_takes_the_default_layout | covered | pass | 3 |
| A world keeps its text across a change of layout | crates/mu-cli/tests/client.rs: a_world_keeps_its_text_across_a_change_of_layout | covered | pass | 3 |
| A world entry of the global layer beats the layout of a device | crates/mu-cli/tests/client.rs: a_world_entry_of_the_global_layer_beats_the_layout_of_a_device | covered | pass | 3 |
| Hide the main output | crates/mu-cli/tests/client.rs: hide_the_main_output | covered | pass | 3 |
| Hide the only output of the notices | crates/mu-cli/tests/client.rs: hide_the_only_output_of_the_notices | covered | pass | 3 |
| Hide a second output of the notices | crates/mu-cli/tests/client.rs: hide_a_second_output_of_the_notices | covered | pass | 3 |
| Hide main while another output shows the notices | crates/mu-cli/tests/client.rs: hide_main_while_another_output_shows_the_notices; crates/mu-model/tests/layout_edit.rs: hide_main_while_another_output_shows_the_notices | covered | pass | 3 |
| Hide main while no other output shows the notices | crates/mu-cli/tests/client.rs: hide_main_while_no_other_output_shows_the_notices | covered | pass | 3 |
| Hide main in arrange mode | crates/mu-tui/tests/arrange.rs: hide_main_in_arrange_mode | covered | pass | 3 |
| Place main again | crates/mu-model/tests/layout_edit.rs: place_main_again | partial | pass | 3 |
| The lowest-numbered output line | crates/mu-model/tests/snapshot.rs: the_lowest_numbered_output_line | covered | pass | 3 |
| The main output beats the order of the lines | crates/mu-model/tests/snapshot.rs: the_main_output_beats_the_order_of_the_lines | covered | pass | 3 |
| The output in front of the stack | crates/mu-tui/tests/app.rs: the_output_in_front_of_the_stack; crates/mu-model/tests/snapshot.rs: the_output_in_front_of_the_stack | covered | pass | 3 |
| The first output shows all worlds | crates/mu-model/tests/snapshot.rs: the_first_output_shows_all_worlds | covered | pass | 3 |
| The pane of no world | crates/mu-model/tests/snapshot.rs: the_pane_of_no_world | covered | pass | 3 |
| A layout with no main and no quiet stream | crates/mu-model/tests/lines.rs: a_layout_with_no_main_and_no_quiet_stream | covered | pass | 3 |
| A second screen that is quiet | crates/mu-model/tests/lines.rs: a_second_screen_that_is_quiet | covered | pass | 3 |
| A layout with main | crates/mu-model/tests/snapshot.rs: a_layout_with_main | covered | pass | 3 |
| A layout with no main | crates/mu-model/tests/snapshot.rs: a_layout_with_no_main | covered | pass | 3 |
| No world and a layout with no main | crates/mu-model/tests/snapshot.rs: no_world_and_a_layout_with_no_main | covered | pass | 3 |
| A hide of main moves the pane of the world | crates/mu-model/tests/snapshot.rs: a_hide_of_main_moves_the_pane_of_the_world | covered | pass | 3 |
| A move of the focus to a world with no main | crates/mu-model/tests/snapshot.rs: a_move_of_the_focus_to_a_world_with_no_main | covered | pass | 3 |
| A new block in front of the stack | crates/mu-model/tests/snapshot.rs: a_new_block_in_front_of_the_stack | covered | pass | 3 |
| A refused hide | crates/mu-tui/tests/app.rs: a_refused_hide | covered | pass | 3 |
| A newer warning replaces the alert bar | crates/mu-tui/tests/app.rs: a_newer_warning_replaces_the_alert | covered | pass | 3 |
| A bad layer at the start | crates/mu-tui/tests/update.rs: a_warning_of_the_first_configuration_shows | covered | pass | 3 |
| The alert bar in a layout with no main | crates/mu-tui/tests/app.rs: the_alert_bar_in_a_layout_with_no_main | partial | pass | 3 |
| The alert bar after main is hidden | crates/mu-tui/tests/app.rs: the_alert_bar_after_main_is_hidden | partial | pass | 3 |
| Back and forward | crates/mu-tui/tests/app.rs: back_and_forward | covered | pass | 3 |
| A new line while scrolled back | crates/mu-tui/tests/app.rs: new_line_while_scrolled_back | covered | pass | 3 |
| Enter returns to the bottom | crates/mu-tui/tests/app.rs: enter_returns_to_the_bottom | covered | pass | 3 |
| The mouse wheel | crates/mu-tui/tests/app.rs: mouse_wheel_scrolls_three_rows | covered | pass | 3 |
| A pane of one row | crates/mu-tui/tests/app.rs: page_up_does_nothing_below_the_minimum | covered | pass | 3 |
| A pane of no rows | crates/mu-tui/tests/app.rs: page_keys_do_nothing_below_the_minimum | covered | pass | 3 |
| PageUp in a layout with no main | crates/mu-tui/tests/app.rs: page_up_in_a_layout_with_no_main | covered | pass | 3 |
| Enter returns the pane of the world to the bottom in a layout with no main | crates/mu-tui/tests/app.rs: enter_returns_the_pane_of_the_world_to_the_bottom_in_a_layout_with_no_main | covered | pass | 3 |
| Top and bottom | crates/mu-tui/tests/app.rs: top_and_bottom | covered | pass | 3 |
| Top in a layout with no main | crates/mu-tui/tests/app.rs: top_in_a_layout_with_no_main | covered | pass | 3 |
| The hint | crates/mu-cli/tests/client.rs: the_hint | covered | pass | 3 |
| The hint goes | crates/mu-tui/tests/app.rs: the_hint_goes | covered | pass | 3 |
| The hint in a layout with no main | crates/mu-tui/tests/app.rs: the_hint_in_a_layout_with_no_main | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test client --locked` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked` (round 3)
- exit 0: `cargo nextest run -p mu-config --test layout --locked` (round 3)
- exit 0: `cargo nextest run -p mu-model --locked` (round 3)
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked` (round 3)
- exit 0: `cargo nextest run -p mu-model --test lines --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked` (round 3)
- exit 0: `mise run check && mise run lint:specs` (round 3)
- exit 0: `mise run docs:check` (round 3)
- exit 0: `mise run lint:changes` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_tabs)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_editor_alone)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=nine_outputs)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_main_output_is_not_the_first_output_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=no_main_output)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=no_main_output_and_no_output_of_the_notices)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_second_main_output)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_second_screen_with_no_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_default_layout_keeps_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_table_of_main_with_all_worlds_in_a_layout_with_no_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_unknown_block)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_block_twice)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_block_that_is_not_placed_yet)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=no_editor)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=no_output_for_the_notices)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_percent_out_of_range)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=too_many_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_world_with_its_own_layout)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_focus_moves_to_a_world_with_no_entry)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_layout_for_a_game)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_world_entry_comes_before_the_game_entry)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_world_in_focus_takes_the_default_layout)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_world_keeps_its_text_across_a_change_of_layout)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_world_entry_of_the_global_layer_beats_the_layout_of_a_device)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_the_main_output)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_the_only_output_of_the_notices)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_a_second_output_of_the_notices)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_main_while_another_output_shows_the_notices)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=hide_main_while_another_output_shows_the_notices)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_main_while_no_other_output_shows_the_notices)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=hide_main_in_arrange_mode)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=place_main_again)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=the_lowest_numbered_output_line)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=the_main_output_beats_the_order_of_the_lines)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_output_in_front_of_the_stack)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=the_output_in_front_of_the_stack)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=the_first_output_shows_all_worlds)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=the_pane_of_no_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_layout_with_no_main_and_no_quiet_stream)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_second_screen_that_is_quiet)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_layout_with_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_layout_with_no_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=no_world_and_a_layout_with_no_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_hide_of_main_moves_the_pane_of_the_world)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_move_of_the_focus_to_a_world_with_no_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_new_block_in_front_of_the_stack)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_hide)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_newer_warning_replaces_the_alert)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_warning_of_the_first_configuration_shows)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_alert_bar_in_a_layout_with_no_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_alert_bar_after_main_is_hidden)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=back_and_forward)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=new_line_while_scrolled_back)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_returns_to_the_bottom)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=mouse_wheel_scrolls_three_rows)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=page_up_does_nothing_below_the_minimum)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=page_keys_do_nothing_below_the_minimum)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=page_up_in_a_layout_with_no_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_returns_the_pane_of_the_world_to_the_bottom_in_a_layout_with_no_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=top_and_bottom)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=top_in_a_layout_with_no_main)'` (round 3)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_hint)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_goes)'` (round 3)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_in_a_layout_with_no_main)'` (round 3)

## Dropped

None.

## Lens notes

- verify: All 13 tasks are done in apply.json, and tasks.md has no Post-merge group, so there is no open-task finding.
- verify: The two read checks of task 5.1 hold: the part A second screen of docs/src/content/docs/guides/layouts.md (lines 302-326) and line 34 of docs/src/content/docs/decisions/layout-model.md make the statements.
- verify: Invariants I1 to I5 have their enforcing code and tests at head: check() of crates/mu-config/src/layout/table.rs, world_block() of crates/mu-model/src/key.rs, make_world_pane() and flush() of crates/mu-model/src/state.rs, the_main_output_of_all_worlds in crates/mu-config/tests/layout.rs, and the snapshot tests.
- verify: The waits of a_second_screen_with_no_main and a_world_entry_of_the_global_layer_beats_the_layout_of_a_device hold: the greeting is in the journal before the page, so a shown page proves that the client routed the greeting. /layout here goes through a server write (choose_layout then send_write in crates/mu-model/src/layouts.rs), so the screen changes only after the device layer is written.
- verify: The four entries of prior.json that this batch touches (R-3, R-5, R-7, R-11) are fixed at head: a_layout_with_only_an_editor expects notices, the_main_table_of_all_worlds_with_no_main exists, and a_second_screen_with_no_main waits for the page.
- verify: Prior rows R-1, R-6, R-12 and R-15 (fixed) were read at head and their defects are gone: State::new calls make_world_pane (crates/mu-model/src/state.rs:184), differs compares world_block for the part Layout (state.rs:664), the snapshot carries only the BlockId world_block (crates/mu-model/src/edge.rs:215), and the follower copies world_block while layout_act hides main (crates/mu-model/tests/changes.rs:317, 476, 503).
- verify: The helper world_pane of crates/mu-model/tests/snapshot.rs:119 takes the block from snapshot.world_block, finds its pane with Snapshot::pane_of and requires that pane in snapshot.panes, so each test checks both THEN parts (I4). The key it returns carries the block id, so the equality with key(..., id) proves the named block.
- verify: In a_move_of_the_focus_to_a_world_with_no_main the pane of side of beta/bryn is already made when the world comes (State::world, state.rs:437), so the test does not isolate the make on a change of the focus. Both paths are required by the SHALL sentence, and the change of the focus runs the same flush hook (state.rs:268) that the hide and pane-next tests prove, so no finding.
- verify: Journal events during a load end in Outbox::gather with no flush, so make_world_pane does not run for them. No event marks the part Layout: only mark_all (non-event steps and calls), mark_focus and drop_edit do, and State::world makes the pane of a new world directly. So no snapshot names a pane that does not exist on that path.
- verify: The code holds the requirement: draw_alert_bar draws over the placed pane for which is_world_pane is true, and the core fills world_block by world_block of key.rs, which gives chat for the first scenario and notices after main is hidden.
- verify: Prior row R-13 (one helper in view.rs) is gone at head: is_world_pane is the one comparison of world_block, used by draw_alert_bar and draw_output.
- verify: view.rs and model.rs of mu-tui name no BlockId::of(BlockKind::Output), as D5 states.
- verify: The mouse wheel in a layout with no main has no test of its own, but the wheel runs the entry scroll-up, whose action ScrollRows goes through in_pane and focused_pane (crates/mu-tui/src/update.rs:1058 and 1337), the same path that page_up_in_a_layout_with_no_main proves for PageUp.
- verify: The new tests of this batch are unit tests of the model with no wait, so no unproven-wait applies.
- verify: crates/mu-tui/src/view.rs and crates/mu-tui/src/model.rs name no BlockId::of(BlockKind::Output), as D5 says.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: A snapshot names the pane of a world"],"The core SHALL make that pane when a world comes and when the layout of a world changes, so the snapshot always names a pane that exists."] | resolved | resolved in round 3 from fixed 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | pap-1: D4 makes the pane of a world only when a world comes and after a change that marks Layout. A core built with a configuration whose layout has no main and with no world yet (the real client passes configuration and no world list) runs neither, so its first snapshot names a pane of no world that does not exist.; ped-3: I4 holds after a move of the focus only if the core makes the pane on that mark, and no planned test moves the focus to a world whose layout has no main. |
| R-2 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The built-in layout `default` keeps its four lines."] | resolved | resolved in round 3 from fixed 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  | severity? should-fix 0.64 | The What Changes item that default keeps its four lines is carried by no requirement of the delta specs, no decision and no read check. D7 is about the fallback plan FALLBACK_LAYOUT of mu-model, not the built-in layout default of mu-config. Only the unchanged main-spec requirement 'The built-in layouts' states the four lines. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The check of a layout"],"Make sure that the existing tests of the file still pass with no other change, so each layout with `main` stays good (I1)."] | resolved | resolved in round 3 from fixed 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | Task 1.1 says every existing test of crates/mu-config/tests/layout.rs passes with no other change, but a_layout_with_only_an_editor asserts that a layout of only an editor fails with a text that names main. After D1 the check of the notices fails first, with a text that names notices only, so this test fails with the behaviour intact. |
| R-4 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: No new rule for the notice, the confirmation and the device layer"],"The guide of the layouts gets a part about a second screen"] | resolved | resolved in round 3 from fixed 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | D6 and task 5.1 only add a part about a second screen to the layouts guide. But the guide states the rule that this change removes: each layout holds main, and the client refuses a hide of main. After the change, the guide tells the player that a layout with no main is bad. |
| R-5 | 1 | 3 | should-fix | in-change | false-test | ["path","crates/mu-config/tests/layout.rs",2120] | resolved | resolved in round 3 from fixed 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | Task 1.1 keeps the existing tests of mu-config with no other change, but a_layout_with_only_an_editor asserts main, and after D1 the editor alone gives the reason of the notices. |
| R-6 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The snapshot names the pane of a world, and the core makes it"],"`Snapshot` in `crates/mu-model/src/edge.rs` gets the field `world_pane`"] | resolved | resolved in round 3 from fixed 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | No task names the state part that carries world_pane, so differs in state.rs need not name a change of it, and a client that copies only the named parts keeps a stale pane, for example after a hide of main. |
| R-7 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-config/tests/layout.rs",1920] | resolved | resolved in round 3 from fixed 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | I3 now has a new edge, a table of main with all_worlds in a layout that places no main, and its one test places main. |
| R-8 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: A layout with no main and no quiet stream"],"**AND** no pane shows `one` or `two`"] | resolved | resolved in round 3 from fixed 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | Task 2.4 asserts only the one notice, and the scenario also says that no pane shows the two lines. |
| R-9 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: The output in front of the stack"],"**THEN** the title row shows `side [chat]`, and the pane of the world is the pane of `chat`"] | resolved | resolved in round 3 from fixed 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  | severity? suggestion 0.78 | The scenario The output in front of the stack asserts the title row, which only the terminal client draws, and its one covering task tests the core snapshot. |
| R-10 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: A world entry of the global layer beats the layout of a device"],"holds `world-layouts.\\"alpha/aria\\" = \\"side\\"` with the source `clients/devices/side.toml`"] | resolved | resolved in round 3 from fixed 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | Task 4.1 names the steps of a_world_entry_of_the_global_layer_beats_the_layout_of_a_device but no assertion for either THEN, so the layout bare before the command and the source of the entry go unchecked. |
| R-11 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/client-layout/spec.md","Scenario: A second screen with no main"],"**THEN** no row shows `Welcome, aria.`, and no row shows a warning line"] | resolved | resolved in round 3 from fixed 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | a_second_screen_with_no_main checks that no row shows the line and no warning, and an absence holds before the line comes, so waiting for the state it checks passes at once. |
| R-12 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D4: The snapshot names the pane of a world, and the core makes it"],"a new type `WorldPane` with the block id and the pane id"] | resolved | resolved in round 3 from fixed 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  | scope? deviates-design 0.74 | WorldPane carries a pane id beside the block id, but Snapshot::pane_of already maps an output block id to its pane id with key_of. The pane id is a second copy that can drift from the block id. |
| R-13 | 1 | 3 | should-fix | in-change | drift | ["artifact",["design.md","D5: The terminal client reads the pane of a world from the snapshot"],"`draw_output` draws the hint with no world in the pane whose front block is the block of `world_pane`."] | resolved | resolved in round 3 from fixed 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  | severity? suggestion 0.80 | D5 adds the same lookup in two places of view.rs: the placed pane whose front block is the block of world_pane, in draw_alert_bar and in draw_output. Tasks 3.2 name no shared helper. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-config/tests/layout.rs",180] | resolved | resolved in round 3 from fixed 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | The round-trip properties of a screen change never hide main: grown adds outputs b0, b1 that do not show notices, so the hide of the block of line 1 is always refused. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-model/tests/changes.rs",470] | resolved | resolved in round 3 from fixed 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | The follower property checks that the parts of the changes rebuild the snapshot, but its layout acts hold only layouts with main and never hide main, so it never moves world_pane by a layout change. |
| R-16 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",8635] | fixed | b7c2840ed57f002d68b5a46ef78b30d3d337b771 | 3 |  |  | the_alert_bar_in_a_layout_with_no_main passes with no alert bar over chat. The output chat shows the stream notices, so the core also puts the warning line of /nosuch, with its leader, into the pane of chat. pane_texts drops the empty rows, so its first row is that pane line when draw_alert_bar draws nowhere, as the old lookup of main did. The test reads neither the top row of the lines nor the reversed cells. |
| R-17 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",8664] | fixed | b7c2840ed57f002d68b5a46ef78b30d3d337b771 | 3 |  |  | the_alert_bar_after_main_is_hidden passes with no alert bar over notices. A good hide gives no line, so after /nosuch the only line of the pane of notices is the warning line that the core routes to the stream notices, and pane_lines drops empty rows, so its first row contains unknown command whether or not draw_alert_bar draws over notices. |
| R-18 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-model/tests/layout_edit.rs",192] | fixed | b7c2840ed57f002d68b5a46ef78b30d3d337b771 | 3 |  |  | place_main_again compares the table of main after the place with the value that the code under test read before it, not with show = ["main"]. If the parse or Layout::table dropped the table of the unplaced main, both sides are the default table and the test passes. The line check cannot tell the difference either, because the default show of main is already ["main"]. |
| R-19 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"At most one output is the main output"] | fixed | b7c2840ed57f002d68b5a46ef78b30d3d337b771 | 3 |  |  | the requirement 'At most one output is the main output' is PARTIAL: The code holds: check() no longer requires main, and the parser still refuses a second main. But the AND step of the scenario A second screen with no main, 'row 24 is the editor', is not asserted by a_second_screen_with_no_main or by any other test. |
| R-20 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A layout always keeps an output of the notices"] | fixed | b7c2840ed57f002d68b5a46ef78b30d3d337b771 | 3 |  |  | the requirement 'A layout always keeps an output of the notices' is PARTIAL: The code holds: check() refuses a plan with no output of the notices and accepts one with no main. But the only test of the scenario Place main again, place_main_again, compares the table with a value that it read back, not with show = ["main"] (ver-1). |
| R-21 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A warning or an error shows in the alert bar"] | fixed | b7c2840ed57f002d68b5a46ef78b30d3d337b771 | 3 |  |  | the requirement 'A warning or an error shows in the alert bar' is PARTIAL: The code draws the alert bar over the pane of the world in both new scenarios, but the tests of 'The alert bar in a layout with no main' and 'The alert bar after main is hidden' still pass with no alert bar there, because the warning line of the stream notices in the same pane gives the same first row (ver-1, ver-2). |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261220-094000.136.yaml | 81de34a78fcc2210bee3e8e1e96ef10bcc6fe7df | sha256:52a1313fa37c6ba4f7aaaa45d1c0290d0d94c8e1319e8a655a7f36ef928b8c1d |
| crates/mu-cli/tests/client.rs | 08dc53d2feecd1f19dc7728a9c456523d1353ecb | sha256:0ab83ca83cbfd1112c931477c6067f91149ca873d1161b4de9289019a662b0a2 |
| crates/mu-cli/tests/layout.rs | 1aa45edf8103462e8ace2c3afee5a1acfdf71d4f | sha256:50f0c5c5eaf2124db72c065bf0dafc7a80c94d4c1081ca49465fad1bce8c54e6 |
| crates/mu-config/src/layout/table.rs | fc9be5ef1691b65961ae06f7ddb4ec007c359181 | sha256:28b5db5a5bf9a46ef192b8440879906e0a5a9fef8656104276d4ea8bf2633826 |
| crates/mu-config/tests/layout.rs | 961dd1e1421c2d8fd5d8b9a637fd00e242f90ae5 | sha256:f9e9c0a18bb9af9cd2170f46cb66075091af4afe38bff3f648c77f185b218823 |
| crates/mu-model/src/edge.rs | d3acbb08cf6d98cf0e84c18d7f2384f0bd79cec6 | sha256:b43990909f601e5081800c8845da063b4560a2a1cee7b1fb3d870d9ffad12424 |
| crates/mu-model/src/key.rs | 2010a164948cb349227bdf8e91913e90c20c7c8c | sha256:2a838f98e79310c43d5e289e137be4290dd8b1925e7f6389c6f399f2617f6974 |
| crates/mu-model/src/layouts.rs | 6e1cad59c52f8ce264546e24e389a4a3f38e4f1a | sha256:af913c86a87265f6686042d2eb5a1e5c981cedd21220ae31f6ea8f9759272cc3 |
| crates/mu-model/src/outbox.rs | a34a8feb8e54210047570e16c829c49553ea57cc | sha256:08b6fe1046da4d04ab640b03688c6ca91e7367868825c2c61c452d52fd073ada |
| crates/mu-model/src/state.rs | 8cbc0aa3cb7a7ce5e1dcb2a04cbf32566e9e14ae | sha256:f3fb53e27c90aab8a7ca01a16587d96f2a36d73d85768d8c7f577de7c5998dfc |
| crates/mu-model/tests/changes.proptest-regressions | 3fc281e4325181b00e74cbc054ac80929daf565a | sha256:bd29d6aff11ff9d3db2f5764f9db6e867f2709469a21d97d5213eebe5c8810c8 |
| crates/mu-model/tests/changes.rs | 52b97e32c3c070e582e73ece313fd577c989617e | sha256:50ba9f093a76a30f6da0da706c6c7a1dfa972b1086bf67ba05e7a6d53773733f |
| crates/mu-model/tests/layout_edit.rs | 2500bc05cba8c4970c49d13157ba5d5c0cfd9bc1 | sha256:5f77cad980fb2c5789e02a4bd77a6887048c996c31652413f732c530f1ade21e |
| crates/mu-model/tests/lines.rs | 770c8c663a3220cc86bd41b97d636e20c22da6e1 | sha256:23a0e1064390c5e176e6dce79404b15bfd5dc2746991aec4a8d8eec776814c4b |
| crates/mu-model/tests/snapshot.rs | b8651853070a4e180709a56c32d697473f283f41 | sha256:e4ac106d743b553b2be9971e9d63ad6929092d1e79ce6a41e18db9bd42cdfa32 |
| crates/mu-model/tests/support/mod.rs | 1598113f840a3dbdefd284e4457b3f5dd61652a0 | sha256:ce5332bd655594e2cd980a0d58bb024508e89f77ef856329ecdd69772447d5f3 |
| crates/mu-tui/src/model.rs | 1cb1ad7700221f074a745183b6e7b47886534513 | sha256:acde13e15e89de436c33996473ec843b8b2e13c23c99e79d81cac7ab3a8a14a9 |
| crates/mu-tui/src/view.rs | b9d16a1b454e24a2c7f508184c096d4924cbc35e | sha256:239026658a301e703bd878df05464f9483c6908330521c2141c731df6722269c |
| crates/mu-tui/tests/app.rs | 8d56974b790706e3869bde1794a6daddee36b81f | sha256:3f070a5a5f449e7465658afb35b4fd8325d5c61f94a24f517bd18b8dfa4c55ff |
| crates/mu-tui/tests/arrange.rs | ec4cf8f583236a4c8dc9f068d6cb7561ca12be8f | sha256:616d1f1cec4e2671360eaee412eabd2a0ec6a1af1cde6abf4fb28e9c0b26cfce |
| docs/src/content/docs/contributing/tui-style.md | d3ed762d6107396427b62e55f2dda93d39001700 | sha256:a5a460ed5f129c94e1c711fcfa076c2742a197a9ccaeb2726fcd493d64d6c6e2 |
| docs/src/content/docs/decisions/layout-model.md | 822cca31f80d0401d6a551d010ddc48b00659261 | sha256:6aa1ad922f37bfac524b8bef0401e819cb37fe15f0a0e0d473684ddafc2f7062 |
| docs/src/content/docs/guides/client.md | a701702d2518cc119563cb909e4ddae3dabbab48 | sha256:27ad0bb96c19ece4602ce258787aa222cedc2a63424634e8b52093c6ca9e03fe |
| docs/src/content/docs/guides/layouts.md | 14cac43fe8880b0e610843d7e0e721ed879f1d3a | sha256:4911ae556639688b62abbf6e3954e58ad0c38a10059bdeb9081350b42221d52a |
| openspec/changes/optional-main/.openspec.yaml | 5ccd3d87984193acb137c385d10d686c17ff9ce7 |  |
| openspec/changes/optional-main/clarify.md | 2935de50a22375519a97ea6b527cc54df4a9dab0 |  |
| openspec/changes/optional-main/design.md | e0cbc176460400ae423e07fdb539858954f8ecc8 |  |
| openspec/changes/optional-main/explore.md | 973cf78a77302d1117514f5d6684ff08fecb8ffd |  |
| openspec/changes/optional-main/proposal.md | 2e22ed30ad515b2dc84f10a51acc039c9de03be8 |  |
| openspec/changes/optional-main/specs/client-layout/spec.md | 670a6cee429a95071fe2a7e05e7a487ae4b40ee7 |  |
| openspec/changes/optional-main/specs/client-model/spec.md | cdb02b97d169cf89d9a0e286d089f5cd76c9111c |  |
| openspec/changes/optional-main/specs/client-notices/spec.md | b27b913d768597896bc25ffd455089ea8cae471a |  |
| openspec/changes/optional-main/specs/terminal-client/spec.md | c86e0534727ea6757e84eb961464e74a89c7e8a3 |  |
| openspec/changes/optional-main/tasks.md | sha256:3d2c2b450cb980c65139316967910e1ba3773f367e4a4f34a97674046b170cb8 |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-20)

Verdict approve at head 3372c98310501a2fdf89a8c0235baa1d2018a9da.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
