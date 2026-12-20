---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-20T15:14:50+00:00
head: f5454bd89f1882cacb2b34fba48c8a2d6b60cb8c
round: 5
next_id: 25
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
| R-24 | verify | blocker | in-change | the requirement 'The stream main of a layout with no main' is PARTIAL: The code holds: route gives the unshown stream main when no output of the layout shows it. But the only test of the scenario 'A layout with no main and no quiet stream' counts the warnings over all panes, so it passes when the notice is in a pane other than the pane of side (ver-1). | review > requirement — "The stream main of a layout with no main" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-13 | verify | should-fix | in-change | draw_output does not use is_world_pane. It compares the front block with world_block on its own, so view.rs still holds two copies of the test of the pane of a world, which D5 and task 3.2 put in one helper. | crates/mu-tui/src/view.rs:796 — "if id == model.seen.world_block" | In draw_output, test is_world_pane(model, pane) for the hint condition instead of id == model.seen.world_block. | new-evidence |  | drift |
| R-22 | verify | should-fix | in-change | a_layout_with_no_main_and_no_quiet_stream counts the warning lines over every pane of the snapshot, but the scenario names the pane of side. The rig of Rig::with_config also holds the pane of side of beta/bryn and the first pane of no world, so the test still passes if the notice goes to one of those panes and not to the pane of side of alpha/aria. | crates/mu-model/tests/lines.rs:270 — "rig.snapshot()         .panes         .iter()         .flat_map(\|pane\| rig.core.lines(pane.id, None, 1000).lines)" | Read the warning lines of the pane of side of alpha/aria alone, for example with rig.lines(rig.pane("side")) and the kind of each line, and assert one warning there that names main and alpha/aria. Keep the check that no pane shows one or two. |  |  | false-test |
| R-23 | verify | should-fix | in-change | D5 says draw_output draws the hint in the pane for which is_world_pane is true, and task 3.2 asks for no second comparison of world_block. draw_output compares the front block id with model.seen.world_block itself, a second copy of the rule of is_world_pane that can change apart from it. | design.md > D5: The terminal client reads the pane of a world from the snapshot — "`draw_output` draws the hint with no world in the pane for which `is_world_pane` is true." | In draw_output of crates/mu-tui/src/view.rs, replace the comparison id == model.seen.world_block with is_world_pane(model, pane), so the one helper holds the rule. |  |  | drift |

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
| 4 | implementation | retry | e783601f39cb648435f65aea39d6776a9f53894b | f39f8f0ce709bacbe869f6cfc585dc451a118ba50af10bda325ef2783b9aac35 | e47c63200751 | approve | 0 | 0 | 0 | 6 |  |
| 5 | implementation | pass | f5454bd89f1882cacb2b34fba48c8a2d6b60cb8c | f39f8f0ce709bacbe869f6cfc585dc451a118ba50af10bda325ef2783b9aac35 | e47c63200751 | changes-requested | 3 | 0 | 0 | 0 |  |

## Judge

judge: 6 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The blocks of the screen | MET | crates/mu-config/src/layout/block.rs:66 — "min: 1,         max: 8,"; crates/mu-config/src/layout/table.rs:214 — "return Err(LayoutError::whole(             NOTICES,"; crates/mu-cli/tests/layout.rs:345 — "bad_layout(&["editor"], &[FILE, "notices"]).await;"; crates/mu-cli/tests/layout.rs:326 — "bad_layout(&lines, &[FILE, "output"]).await;" |  | 5 |
| At most one output is the main output | MET | crates/mu-config/src/layout/table.rs:179 — "A layout can leave out `main`, and the parser already refuses a second"; crates/mu-config/src/layout/table.rs:199 — ".any(\|(id, table)\| id.as_str() == MAIN && table.all_worlds)"; crates/mu-cli/tests/layout.rs:355 — "assert!(output.status.success(), "{}", stderr(&output));"; crates/mu-cli/tests/layout.rs:384 — "bad_file(&with_tail(&lines, tail), &["outputs.main", "all_worlds"]).await;"; crates/mu-cli/tests/client.rs:5459 — "!shows_greeting(&rows) && warning_rows(&rows) == 0,"; crates/mu-cli/tests/client.rs:5465 — "wait_row(&client, 24, "the editor", \|row\| row.trim() == "x").await;" |  | 5 |
| A bad sentence makes its layout bad | MET | crates/mu-config/src/layout/table.rs:208 — "if !outputs().any(\|step\| {"; crates/mu-cli/tests/layout.rs:216 — "&["editor", "spawns above editor"],"; crates/mu-cli/tests/layout.rs:458 — "bad_file(&with_tail(TWO_LINES, tail), &[FILE, "notices"]).await;" |  | 5 |
| The client draws the layout of the world in focus | MET | crates/mu-model/src/state/layout_set.rs:91 — "fn of(&self, world: Option<&str>) -> (&str, &Layout) {"; crates/mu-cli/tests/client.rs:5486 — "client.wait_rows("the layout bare", shows_greeting).await;"; crates/mu-cli/tests/client.rs:5509 — ""world-layouts.\\"alpha/aria\\" = \\"side\\" # clients/devices/side.toml""; crates/mu-cli/tests/client.rs:2377 — "wait_row(&client, 24, "the statusline", \|row\| {" |  | 5 |
| A layout always keeps an output of the notices | MET | crates/mu-config/src/layout/table.rs:216 — ""a layout holds an `output` that shows the stream `notices`","; crates/mu-model/tests/layout_edit.rs:167 — "assert_eq!(saves(&rig).len(), 1);"; crates/mu-model/tests/layout_edit.rs:184 — "assert!(last.contains("notices"), "{last}");"; crates/mu-model/tests/layout_edit.rs:200 — "assert_eq!(show, Some(Patterns::new(&["main"]).unwrap()));"; crates/mu-tui/tests/arrange.rs:946 — "assert_eq!(effects, []);" |  | 5 |
| The pane of a world | MET | crates/mu-model/src/key.rs:86 — "if outputs.clone().any(\|id\| *id == main) {"; crates/mu-model/src/key.rs:97 — ".find(\|stack\| stack.iter().any(\|block\| block.id == *first))"; crates/mu-model/src/state.rs:268 — "if self.outbox.is_marked(StatePart::Layout) {             self.make_world_pane();"; crates/mu-model/tests/snapshot.rs:219 — "assert_eq!(world_pane(&rig), key(Some(ARIA), "chat"));"; crates/mu-model/tests/snapshot.rs:246 — "assert_eq!(world_pane(&rig), PaneKey::new(Owner::All, block("side")));"; crates/mu-tui/tests/app.rs:8717 — "assert_eq!(screen(&mut app)[0], "side [chat]");" |  | 5 |
| The stream main of a layout with no main | PARTIAL | crates/mu-model/src/state.rs:732 — "let missing = if keys.is_empty() {         layout.unshown(names).into_iter().cloned().collect()"; crates/mu-model/tests/lines.rs:293 — "warnings.len() == 1 && warnings[0].contains("main") && warnings[0].contains(ARIA),"; crates/mu-model/tests/lines.rs:310 — "assert_eq!(warnings(&rig), Vec::<String>::new());" | The code holds: route gives the unshown stream main when no output of the layout shows it. But the only test of the scenario 'A layout with no main and no quiet stream' counts the warnings over all panes, so it passes when the notice is in a pane other than the pane of side (ver-1). | 5 |
| A snapshot names the pane of a world | MET | crates/mu-model/src/key.rs:86 — "if outputs.clone().any(\|id\| *id == main) {"; crates/mu-model/src/key.rs:98 — ".and_then(\|stack\| front_of(stack))"; crates/mu-model/src/state.rs:332 — "world_block: self.world_block(focused),"; crates/mu-model/src/state.rs:184 — "state.make_world_pane();"; crates/mu-model/src/state.rs:268 — "if self.outbox.is_marked(StatePart::Layout) {"; crates/mu-model/src/state.rs:664 — "StatePart::Layout => a.layout != b.layout \|\| a.world_block != b.world_block,"; crates/mu-model/tests/snapshot.rs:122 — ".pane_of(&snapshot.world_block)"; crates/mu-model/tests/snapshot.rs:125 — "pane.expect("the pane of the world is in the list").key"; crates/mu-model/tests/snapshot.rs:163 — "assert_eq!(world_pane(&rig), key(None, "side"));"; crates/mu-model/tests/snapshot.rs:179 — "assert_eq!(world_pane(&rig), key(Some(ARIA), "notices"));"; crates/mu-model/tests/snapshot.rs:193 — "assert_eq!(world_pane(&rig), key(Some(BRYN), "side"));"; crates/mu-model/tests/snapshot.rs:206 — "assert_eq!(world_pane(&rig), key(Some(ARIA), "chat"));"; crates/mu-model/tests/changes.rs:317 — "mine.world_block.clone_from(&now.world_block);" |  | 5 |
| A warning or an error shows in the alert bar | MET | crates/mu-tui/src/view.rs:704 — "let Some(pane) = solved.panes.iter().find(\|pane\| is_world_pane(model, pane)) else {"; crates/mu-tui/src/view.rs:717 — "let style = model.part(part_of(level)).add_modifier(Modifier::REVERSED);"; crates/mu-model/src/key.rs:86 — "if outputs.clone().any(\|id\| *id == main) {"; crates/mu-tui/tests/app.rs:8647 — "top.starts_with(support::WARNING) && top.contains("unknown command") && reversed,"; crates/mu-tui/tests/app.rs:8650 — "assert_eq!(block_rows(&mut app, "side"), side);"; crates/mu-tui/tests/app.rs:8675 — "assert!(top.contains("unknown command") && reversed, "{top}");"; crates/mu-tui/tests/app.rs:4777 — ".all(\|&x\| buffer[(x, y)].modifier.contains(Modifier::REVERSED));" |  | 5 |
| Keys and the mouse scroll the pane | MET | crates/mu-tui/src/model.rs:710 — "self.seen.world_pane()"; crates/mu-tui/src/update.rs:1336 — "Action::ScrollPage(pages) => in_pane(model, \|state\| state.scroll_pages(pages)),"; crates/mu-tui/src/update.rs:1310 — "in_pane(model, PaneState::to_bottom);"; crates/mu-model/src/key.rs:124 — "self.pane_of(&self.world_block)"; crates/mu-tui/tests/app.rs:8604 — "assert_eq!(pane_texts(&mut app, "chat").last().unwrap(), "40");"; crates/mu-tui/tests/app.rs:8617 — "pane_texts(&mut app, "side").last().unwrap(),"; crates/mu-tui/tests/app.rs:854 — "assert_eq!((rows[0].as_str(), rows[17].as_str()), ("20", "37"));" |  | 5 |
| Keys scroll the pane to its ends | MET | crates/mu-tui/src/update.rs:1338 — "Action::ScrollTop => in_pane(model, PaneState::to_top),"; crates/mu-tui/src/update.rs:1339 — "Action::ScrollBottom => in_pane(model, PaneState::to_bottom),"; crates/mu-tui/tests/app.rs:8627 — "assert_eq!(pane_texts(&mut app, "side")[0], "1");"; crates/mu-tui/tests/app.rs:1986 — "("1", "40")" |  | 5 |
| A hint with no world | MET | crates/mu-tui/src/view.rs:796 — "if id == model.seen.world_block"; crates/mu-tui/src/view.rs:797 — "&& model.seen.worlds.is_empty()"; crates/mu-model/src/state.rs:131 — "world_block: world_block(layouts.of(None), \|blocks\| layouts.front_of(blocks)),"; crates/mu-tui/tests/app.rs:8692 — "assert!(has_hint(block_rows(&mut app, "side")));"; crates/mu-tui/tests/app.rs:8693 — "assert!(!has_hint(block_rows(&mut app, "chat")));"; crates/mu-tui/tests/app.rs:4550 — "assert_eq!((before, rows_with(&mut app, "No worlds yet")), (1, 0));"; crates/mu-cli/tests/client.rs:4016 — "let hint = \|look: &Look\| look.fg == rgb(127, 132, 142) && look.italic;" |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| No tabs | crates/mu-cli/tests/client.rs: no_tabs | covered | pass | 5 |
| The editor alone | crates/mu-cli/tests/layout.rs: the_editor_alone | covered | pass | 5 |
| Nine outputs | crates/mu-cli/tests/layout.rs: nine_outputs | covered | pass | 5 |
| The main output is not the first output line | crates/mu-cli/tests/client.rs: the_main_output_is_not_the_first_output_line | covered | pass | 5 |
| No main output | crates/mu-cli/tests/layout.rs: no_main_output | covered | pass | 5 |
| No main output and no output of the notices | crates/mu-cli/tests/layout.rs: no_main_output_and_no_output_of_the_notices | covered | pass | 5 |
| A second main output | crates/mu-cli/tests/layout.rs: a_second_main_output | covered | pass | 5 |
| A second screen with no main | crates/mu-cli/tests/client.rs: a_second_screen_with_no_main | covered | pass | 5 |
| The default layout keeps main | crates/mu-cli/tests/layout.rs: the_default_layout_keeps_main | covered | pass | 5 |
| The table of main with all worlds in a layout with no main | crates/mu-cli/tests/layout.rs: the_table_of_main_with_all_worlds_in_a_layout_with_no_main | covered | pass | 5 |
| An unknown block | crates/mu-cli/tests/layout.rs: an_unknown_block | covered | pass | 5 |
| A block twice | crates/mu-cli/tests/layout.rs: a_block_twice | covered | pass | 5 |
| A block that is not placed yet | crates/mu-cli/tests/layout.rs: a_block_that_is_not_placed_yet | covered | pass | 5 |
| No editor | crates/mu-cli/tests/layout.rs: no_editor | covered | pass | 5 |
| No output for the notices | crates/mu-cli/tests/layout.rs: no_output_for_the_notices | covered | pass | 5 |
| A percent out of range | crates/mu-cli/tests/layout.rs: a_percent_out_of_range | covered | pass | 5 |
| Too many lines | crates/mu-cli/tests/layout.rs: too_many_lines | covered | pass | 5 |
| A world with its own layout | crates/mu-cli/tests/client.rs: a_world_with_its_own_layout | covered | pass | 5 |
| The focus moves to a world with no entry | crates/mu-cli/tests/client.rs: the_focus_moves_to_a_world_with_no_entry | covered | pass | 5 |
| A layout for a game | crates/mu-cli/tests/client.rs: a_layout_for_a_game | covered | pass | 5 |
| The world entry comes before the game entry | crates/mu-cli/tests/client.rs: the_world_entry_comes_before_the_game_entry | covered | pass | 5 |
| No world in focus | crates/mu-cli/tests/client.rs: no_world_in_focus_takes_the_default_layout | covered | pass | 5 |
| A world keeps its text across a change of layout | crates/mu-cli/tests/client.rs: a_world_keeps_its_text_across_a_change_of_layout | covered | pass | 5 |
| A world entry of the global layer beats the layout of a device | crates/mu-cli/tests/client.rs: a_world_entry_of_the_global_layer_beats_the_layout_of_a_device | covered | pass | 5 |
| Hide the main output | crates/mu-cli/tests/client.rs: hide_the_main_output | covered | pass | 5 |
| Hide the only output of the notices | crates/mu-cli/tests/client.rs: hide_the_only_output_of_the_notices | covered | pass | 5 |
| Hide a second output of the notices | crates/mu-cli/tests/client.rs: hide_a_second_output_of_the_notices | covered | pass | 5 |
| Hide main while another output shows the notices | crates/mu-model/tests/layout_edit.rs: hide_main_while_another_output_shows_the_notices; crates/mu-cli/tests/client.rs: hide_main_while_another_output_shows_the_notices | covered | pass | 5 |
| Hide main while no other output shows the notices | crates/mu-model/tests/layout_edit.rs: hide_main_while_no_other_output_shows_the_notices; crates/mu-cli/tests/client.rs: hide_main_while_no_other_output_shows_the_notices | covered | pass | 5 |
| Hide main in arrange mode | crates/mu-tui/tests/arrange.rs: hide_main_in_arrange_mode | covered | pass | 5 |
| Place main again | crates/mu-model/tests/layout_edit.rs: place_main_again | covered | pass | 5 |
| The lowest-numbered output line | crates/mu-model/tests/snapshot.rs: the_lowest_numbered_output_line | covered | pass | 5 |
| The main output beats the order of the lines | crates/mu-model/tests/snapshot.rs: the_main_output_beats_the_order_of_the_lines | covered | pass | 5 |
| The output in front of the stack | crates/mu-tui/tests/app.rs: the_output_in_front_of_the_stack; crates/mu-model/tests/snapshot.rs: the_output_in_front_of_the_stack | covered | pass | 5 |
| The first output shows all worlds | crates/mu-model/tests/snapshot.rs: the_first_output_shows_all_worlds | covered | pass | 5 |
| The pane of no world | crates/mu-model/tests/snapshot.rs: the_pane_of_no_world | covered | pass | 5 |
| A layout with no main and no quiet stream | crates/mu-model/tests/lines.rs: a_layout_with_no_main_and_no_quiet_stream | partial | pass | 5 |
| A second screen that is quiet | crates/mu-model/tests/lines.rs: a_second_screen_that_is_quiet | covered | pass | 5 |
| A layout with main | crates/mu-model/tests/snapshot.rs: a_layout_with_main | covered | pass | 5 |
| A layout with no main | crates/mu-model/tests/snapshot.rs: a_layout_with_no_main | covered | pass | 5 |
| No world and a layout with no main | crates/mu-model/tests/snapshot.rs: no_world_and_a_layout_with_no_main | covered | pass | 5 |
| A hide of main moves the pane of the world | crates/mu-model/tests/snapshot.rs: a_hide_of_main_moves_the_pane_of_the_world | covered | pass | 5 |
| A move of the focus to a world with no main | crates/mu-model/tests/snapshot.rs: a_move_of_the_focus_to_a_world_with_no_main | covered | pass | 5 |
| A new block in front of the stack | crates/mu-model/tests/snapshot.rs: a_new_block_in_front_of_the_stack | covered | pass | 5 |
| A refused hide | crates/mu-tui/tests/app.rs: a_refused_hide | covered | pass | 5 |
| A newer warning replaces the alert bar | crates/mu-tui/tests/app.rs: a_newer_warning_replaces_the_alert | covered | pass | 5 |
| A bad layer at the start | crates/mu-tui/tests/update.rs: a_warning_of_the_first_configuration_shows | covered | pass | 5 |
| The alert bar in a layout with no main | crates/mu-tui/tests/app.rs: the_alert_bar_in_a_layout_with_no_main | covered | pass | 5 |
| The alert bar after main is hidden | crates/mu-tui/tests/app.rs: the_alert_bar_after_main_is_hidden | covered | pass | 5 |
| Back and forward | crates/mu-tui/tests/app.rs: back_and_forward | covered | pass | 5 |
| A new line while scrolled back | crates/mu-tui/tests/app.rs: new_line_while_scrolled_back | covered | pass | 5 |
| Enter returns to the bottom | crates/mu-tui/tests/app.rs: enter_returns_to_the_bottom | covered | pass | 5 |
| The mouse wheel | crates/mu-tui/tests/app.rs: mouse_wheel_scrolls_three_rows | covered | pass | 5 |
| A pane of one row | crates/mu-tui/tests/app.rs: page_up_does_nothing_below_the_minimum | covered | pass | 5 |
| A pane of no rows | crates/mu-tui/tests/app.rs: page_keys_do_nothing_below_the_minimum | covered | pass | 5 |
| PageUp in a layout with no main | crates/mu-tui/tests/app.rs: page_up_in_a_layout_with_no_main | covered | pass | 5 |
| Enter returns the pane of the world to the bottom in a layout with no main | crates/mu-tui/tests/app.rs: enter_returns_the_pane_of_the_world_to_the_bottom_in_a_layout_with_no_main | covered | pass | 5 |
| Top and bottom | crates/mu-tui/tests/app.rs: top_and_bottom | covered | pass | 5 |
| Top in a layout with no main | crates/mu-tui/tests/app.rs: top_in_a_layout_with_no_main | covered | pass | 5 |
| The hint | crates/mu-cli/tests/client.rs: the_hint | covered | pass | 5 |
| The hint goes | crates/mu-tui/tests/app.rs: the_hint_goes | covered | pass | 5 |
| The hint in a layout with no main | crates/mu-tui/tests/app.rs: the_hint_in_a_layout_with_no_main | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-cli --test client --locked` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked` (round 5)
- exit 0: `cargo nextest run -p mu-config --test layout --locked` (round 5)
- exit 0: `cargo nextest run -p mu-model --locked` (round 5)
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked` (round 5)
- exit 0: `cargo nextest run -p mu-model --test lines --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked` (round 5)
- exit 0: `mise run check && mise run lint:specs` (round 5)
- exit 0: `mise run docs:check` (round 5)
- exit 0: `mise run lint:changes` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_tabs)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_editor_alone)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=nine_outputs)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_main_output_is_not_the_first_output_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=no_main_output)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=no_main_output_and_no_output_of_the_notices)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_second_main_output)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_second_screen_with_no_main)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_default_layout_keeps_main)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=the_table_of_main_with_all_worlds_in_a_layout_with_no_main)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=an_unknown_block)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_block_twice)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_block_that_is_not_placed_yet)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=no_editor)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=no_output_for_the_notices)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=a_percent_out_of_range)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test layout --locked -E 'test(=too_many_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_world_with_its_own_layout)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_focus_moves_to_a_world_with_no_entry)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_layout_for_a_game)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_world_entry_comes_before_the_game_entry)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=no_world_in_focus_takes_the_default_layout)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_world_keeps_its_text_across_a_change_of_layout)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_world_entry_of_the_global_layer_beats_the_layout_of_a_device)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_the_main_output)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_the_only_output_of_the_notices)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_a_second_output_of_the_notices)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_main_while_another_output_shows_the_notices)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=hide_main_while_another_output_shows_the_notices)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=hide_main_while_no_other_output_shows_the_notices)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E 'test(=hide_main_in_arrange_mode)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test layout_edit --locked -E 'test(=place_main_again)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=the_lowest_numbered_output_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=the_main_output_beats_the_order_of_the_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_output_in_front_of_the_stack)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=the_output_in_front_of_the_stack)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=the_first_output_shows_all_worlds)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=the_pane_of_no_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_layout_with_no_main_and_no_quiet_stream)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test lines --locked -E 'test(=a_second_screen_that_is_quiet)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_layout_with_main)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_layout_with_no_main)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=no_world_and_a_layout_with_no_main)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_hide_of_main_moves_the_pane_of_the_world)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_move_of_the_focus_to_a_world_with_no_main)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test snapshot --locked -E 'test(=a_new_block_in_front_of_the_stack)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_refused_hide)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=a_newer_warning_replaces_the_alert)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_warning_of_the_first_configuration_shows)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_alert_bar_in_a_layout_with_no_main)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_alert_bar_after_main_is_hidden)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=back_and_forward)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=new_line_while_scrolled_back)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_returns_to_the_bottom)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=mouse_wheel_scrolls_three_rows)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=page_up_does_nothing_below_the_minimum)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=page_keys_do_nothing_below_the_minimum)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=page_up_in_a_layout_with_no_main)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=enter_returns_the_pane_of_the_world_to_the_bottom_in_a_layout_with_no_main)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=top_and_bottom)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=top_in_a_layout_with_no_main)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=the_hint)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_goes)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_hint_in_a_layout_with_no_main)'` (round 5)

## Dropped

None.

## Lens notes

- verify: Every task of apply.json is done, and tasks.md has no Post-merge group.
- verify: The read checks of task 5.1 hold: the layouts guide has the part A second screen with the setup, quiet, the pane of a world and /layout here side; layout-model.md says main is optional, an output of the notices is not, and names the pane of a world.
- verify: Invariants I1 to I5 have their Enforced paths and their tests at head: table.rs check, state.rs flush and make_world_pane, key.rs world_block, snapshot.rs and changes.rs (layout_act with /pane hide main, Follower::copy of world_block).
- verify: No decision drift found in D1, D3, D4 and D7 for the code of this batch.
- verify: The comparison of world_block in differs for the part Layout (crates/mu-model/src/state.rs:664) cannot change a result: world_block is computed from the layout of the world in focus and the fronts, which LayoutInfo already holds, so no test fails when that comparison is removed. It is harmless and asks for no fix.
- verify: The rule in world_block (crates/mu-model/src/key.rs:76) follows D3: main when placed, else the first output of Layout::steps, else the front of its stack through LayoutSet::front_of. The test the_lowest_numbered_output_line places side before chat in the tree but after it in the lines, so it tells the line order from the tree order.
- verify: The pane is made at the end of State::new (state.rs:184), in State::world (state.rs:437) and in flush whenever the part Layout is marked (state.rs:268), which mark_all and mark_focus do for every call, every non-event input and every move of the focus. no_world_and_a_layout_with_no_main fails without the call in State::new, because Panes::new makes only the pane of main of no world.
- verify: R-16 and R-17 (prior): top_of now reads the first row of the lines below the title row and asserts that its first and last cells are REVERSED, so a pane line of the notice no longer gives the same result; both tests fail when draw_alert_bar draws over another pane or nowhere.
- verify: R-21 (prior): the grade of 'A warning or an error shows in the alert bar' is MET at this head.
- verify: The tests of this requirement are synchronous unit tests of the model and the view, with no wait.
- verify: The finding ver-1 also bears on the requirement 'A hint with no world' of another batch; the behaviour of draw_output is the same as with is_world_pane, so no grade is lowered.
- verify: PageUp, PageDown, the wheel (scroll-up and scroll-down map to Action::ScrollRows), Enter after a send, Alt+Home and Alt+End all reach in_pane in crates/mu-tui/src/update.rs, which uses Model::focused_pane, which returns Snapshot::world_pane of world_block. So the sentence of each scroll requirement holds in a layout with no main also for the steps that only the default-layout tests exercise.
- verify: The mu-tui tests of this batch are synchronous model tests with no wait, and the_hint of crates/mu-cli/tests/client.rs is unchanged, so no unproven-wait applies.
- verify: Each of the three new scroll tests fails with the old rule of main: no main is placed, so the scroll would act on a pane that is not on the screen and the pane of side would keep its newest line. the_hint_in_a_layout_with_no_main fails with the old rule because no pane would show the hint.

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
| R-13 | 1 | 5 | should-fix | in-change | drift | ["artifact",["design.md","D5: The terminal client reads the pane of a world from the snapshot"],"`draw_output` draws the hint with no world in the pane whose front block is the block of `world_pane`."] | fixed | 607903361d0b7b0392199160deeff0cb055759c4 | 5 |  | severity? suggestion 0.80 | D5 adds the same lookup in two places of view.rs: the placed pane whose front block is the block of world_pane, in draw_alert_bar and in draw_output. Tasks 3.2 name no shared helper. |
| R-14 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-config/tests/layout.rs",180] | resolved | resolved in round 3 from fixed 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | The round-trip properties of a screen change never hide main: grown adds outputs b0, b1 that do not show notices, so the hide of the block of line 1 is always refused. |
| R-15 | 1 | 3 | suggestion | in-change |  | ["path","crates/mu-model/tests/changes.rs",470] | resolved | resolved in round 3 from fixed 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | The follower property checks that the parts of the changes rebuild the snapshot, but its layout acts hold only layouts with main and never hide main, so it never moves world_pane by a layout change. |
| R-16 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",8635] | resolved | resolved in round 4 from fixed b7c2840ed57f002d68b5a46ef78b30d3d337b771 | 3 |  |  | the_alert_bar_in_a_layout_with_no_main passes with no alert bar over chat. The output chat shows the stream notices, so the core also puts the warning line of /nosuch, with its leader, into the pane of chat. pane_texts drops the empty rows, so its first row is that pane line when draw_alert_bar draws nowhere, as the old lookup of main did. The test reads neither the top row of the lines nor the reversed cells. |
| R-17 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/app.rs",8664] | resolved | resolved in round 4 from fixed b7c2840ed57f002d68b5a46ef78b30d3d337b771 | 3 |  |  | the_alert_bar_after_main_is_hidden passes with no alert bar over notices. A good hide gives no line, so after /nosuch the only line of the pane of notices is the warning line that the core routes to the stream notices, and pane_lines drops empty rows, so its first row contains unknown command whether or not draw_alert_bar draws over notices. |
| R-18 | 3 | 4 | should-fix | in-change | false-test | ["path","crates/mu-model/tests/layout_edit.rs",192] | resolved | resolved in round 4 from fixed b7c2840ed57f002d68b5a46ef78b30d3d337b771 | 3 |  |  | place_main_again compares the table of main after the place with the value that the code under test read before it, not with show = ["main"]. If the parse or Layout::table dropped the table of the unplaced main, both sides are the default table and the test passes. The line check cannot tell the difference either, because the default show of main is already ["main"]. |
| R-19 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"At most one output is the main output"] | resolved | resolved in round 4 from fixed b7c2840ed57f002d68b5a46ef78b30d3d337b771 | 3 |  |  | the requirement 'At most one output is the main output' is PARTIAL: The code holds: check() no longer requires main, and the parser still refuses a second main. But the AND step of the scenario A second screen with no main, 'row 24 is the editor', is not asserted by a_second_screen_with_no_main or by any other test. |
| R-20 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A layout always keeps an output of the notices"] | resolved | resolved in round 4 from fixed b7c2840ed57f002d68b5a46ef78b30d3d337b771 | 3 |  |  | the requirement 'A layout always keeps an output of the notices' is PARTIAL: The code holds: check() refuses a plan with no output of the notices and accepts one with no main. But the only test of the scenario Place main again, place_main_again, compares the table with a value that it read back, not with show = ["main"] (ver-1). |
| R-21 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A warning or an error shows in the alert bar"] | resolved | resolved in round 4 from fixed b7c2840ed57f002d68b5a46ef78b30d3d337b771 | 3 |  |  | the requirement 'A warning or an error shows in the alert bar' is PARTIAL: The code draws the alert bar over the pane of the world in both new scenarios, but the tests of 'The alert bar in a layout with no main' and 'The alert bar after main is hidden' still pass with no alert bar there, because the warning line of the stream notices in the same pane gives the same first row (ver-1, ver-2). |
| R-22 | 5 | 5 | should-fix | in-change | false-test | ["path","crates/mu-model/tests/lines.rs",270] | fixed | 607903361d0b7b0392199160deeff0cb055759c4 | 5 |  |  | a_layout_with_no_main_and_no_quiet_stream counts the warning lines over every pane of the snapshot, but the scenario names the pane of side. The rig of Rig::with_config also holds the pane of side of beta/bryn and the first pane of no world, so the test still passes if the notice goes to one of those panes and not to the pane of side of alpha/aria. |
| R-23 | 5 | 5 | should-fix | in-change | drift | ["artifact",["design.md","D5: The terminal client reads the pane of a world from the snapshot"],"`draw_output` draws the hint with no world in the pane for which `is_world_pane` is true."] | fixed | 607903361d0b7b0392199160deeff0cb055759c4 | 5 |  |  | D5 says draw_output draws the hint in the pane for which is_world_pane is true, and task 3.2 asks for no second comparison of world_block. draw_output compares the front block id with model.seen.world_block itself, a second copy of the rule of is_world_pane that can change apart from it. |
| R-24 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The stream main of a layout with no main"] | fixed | 607903361d0b7b0392199160deeff0cb055759c4 | 5 |  |  | the requirement 'The stream main of a layout with no main' is PARTIAL: The code holds: route gives the unshown stream main when no output of the layout shows it. But the only test of the scenario 'A layout with no main and no quiet stream' counts the warnings over all panes, so it passes when the notice is in a pane other than the pane of side (ver-1). |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261220-094000.136.yaml | 81de34a78fcc2210bee3e8e1e96ef10bcc6fe7df | sha256:52a1313fa37c6ba4f7aaaa45d1c0290d0d94c8e1319e8a655a7f36ef928b8c1d |
| crates/mu-cli/tests/client.rs | a8cb0a64d122212abf209e1d4f874035e77311d6 | sha256:dac0c3f9d495de2dcb6a69779d0207064b5e626880b84ca90ea7612ee115f8a8 |
| crates/mu-cli/tests/layout.rs | 1aa45edf8103462e8ace2c3afee5a1acfdf71d4f | sha256:50f0c5c5eaf2124db72c065bf0dafc7a80c94d4c1081ca49465fad1bce8c54e6 |
| crates/mu-config/src/layout/table.rs | 2c0aff567ea83fb325b593a28f377d8d30dcac12 | sha256:e2fca45fa699739dba08c86c6219d7ead3a54a159d4a59d323e350bc328bd9f9 |
| crates/mu-config/tests/layout.rs | 58c8c4ab0f7a7f2bdfa400fa762d32d5c6a26a77 | sha256:e5369d9ab01cad9f3db41830e491c9a9656d830c2062f126307712dce71b8a16 |
| crates/mu-model/src/edge.rs | d28cec0d136e6184d84afc0f75d17d0871bd50e9 | sha256:06aebd0e44508e7d59b01d31c91072612a005b4e78ce0582d5d325fd971ca705 |
| crates/mu-model/src/key.rs | 85a22bfe59efc4b444bf53a2d5bdc5588d223b18 | sha256:fc01ecd959d93e1dc3aef225105f8275809a3f3bc111e336251affc32cf9e047 |
| crates/mu-model/src/layouts.rs | 6e1cad59c52f8ce264546e24e389a4a3f38e4f1a | sha256:af913c86a87265f6686042d2eb5a1e5c981cedd21220ae31f6ea8f9759272cc3 |
| crates/mu-model/src/outbox.rs | a34a8feb8e54210047570e16c829c49553ea57cc | sha256:08b6fe1046da4d04ab640b03688c6ca91e7367868825c2c61c452d52fd073ada |
| crates/mu-model/src/state.rs | b046736ed50fafaba8fb559d1b3dcaeb4b3e4ba3 | sha256:ea8ff4d81de46e9062c750c0ce44fe18f72235d31758afeafb2362a165f06d4e |
| crates/mu-model/tests/changes.proptest-regressions | 3fc281e4325181b00e74cbc054ac80929daf565a | sha256:bd29d6aff11ff9d3db2f5764f9db6e867f2709469a21d97d5213eebe5c8810c8 |
| crates/mu-model/tests/changes.rs | 52b97e32c3c070e582e73ece313fd577c989617e | sha256:50ba9f093a76a30f6da0da706c6c7a1dfa972b1086bf67ba05e7a6d53773733f |
| crates/mu-model/tests/layout_edit.rs | 35d95a7c96a270627433ca1f17d99b333a71d0e9 | sha256:c2738ad12aa678a79a4bcda16159a6942d9386292601ebdb64ddc8872b1f78bc |
| crates/mu-model/tests/lines.rs | 770c8c663a3220cc86bd41b97d636e20c22da6e1 | sha256:23a0e1064390c5e176e6dce79404b15bfd5dc2746991aec4a8d8eec776814c4b |
| crates/mu-model/tests/snapshot.rs | 537d5a26c47b1169551ca2cd50aab078687e0b49 | sha256:dfaa52d33ee94564a06028643799a870d9f9b74a202e3ff07084e3cf2c2eb470 |
| crates/mu-model/tests/support/mod.rs | 1598113f840a3dbdefd284e4457b3f5dd61652a0 | sha256:ce5332bd655594e2cd980a0d58bb024508e89f77ef856329ecdd69772447d5f3 |
| crates/mu-tui/src/model.rs | 1cb1ad7700221f074a745183b6e7b47886534513 | sha256:acde13e15e89de436c33996473ec843b8b2e13c23c99e79d81cac7ab3a8a14a9 |
| crates/mu-tui/src/view.rs | ec792c93d4af28af1e77638fe616689305fa1d75 | sha256:c9f82199d67eaf2e7f84b041be9ca070116205e4f6d0bc883164c24defa3a562 |
| crates/mu-tui/tests/app.rs | 78c1f7823af81e9f07ea4ad81d5fe2a1948122a0 | sha256:2ec9412bfc60a369752c44fec7df09998dc0bbefd5ac5aef6ef6e045038aa4c5 |
| crates/mu-tui/tests/arrange.rs | ec4cf8f583236a4c8dc9f068d6cb7561ca12be8f | sha256:616d1f1cec4e2671360eaee412eabd2a0ec6a1af1cde6abf4fb28e9c0b26cfce |
| crates/mu-tui/tests/support/client.rs | 68aba46eceb30dcbf656f562054f622fae8f8a4c | sha256:4262133225c0ecd0b3626c378570950a8ba4da264ca3c8da9159f4293aa57d79 |
| docs/src/content/docs/contributing/tui-style.md | d3ed762d6107396427b62e55f2dda93d39001700 | sha256:a5a460ed5f129c94e1c711fcfa076c2742a197a9ccaeb2726fcd493d64d6c6e2 |
| docs/src/content/docs/decisions/client-notices.md | 9b0f27693c49d6777b57957fd2998b48f9cf7586 | sha256:4fa5203227b4b99c8469c7b6cbadd937d751f167ab5b3db81e8e2cf67b075e8f |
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
