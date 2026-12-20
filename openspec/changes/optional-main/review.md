---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-20T13:30:56+00:00
head: 56e5f02c635902eb3683a3220688d41212c5f61c
round: 1
next_id: 16
lenses:
  spec-lint: ok
  plan-approach: ok
  plan-fit: ok
  plan-edges: ok
  verify: not-applicable
  second-opinion: not-applicable
---
# Review

## Questions

None.

## Intent

| item | source | requirements |
|---|---|---|
| Today each layout must hold the output `main`. The change lets a layout leave it out | goal | The blocks of the screen; At most one output is the main output; A bad sentence makes its layout bad; A layout always keeps an output of the notices |
| so that a second client of the same person can be a screen that shows only side streams, such as the pages and the channels | goal | At most one output is the main output; The client draws the layout of the world in focus; The stream main of a layout with no main; The pane of a world; A snapshot names the pane of a world |
| A layout holds at most one `output` with the id `main`. A layout with none is a good layout. | what-changes | At most one output is the main output; A bad sentence makes its layout bad; The blocks of the screen |
| The client accepts a change that leaves the layout with no `main`, from a command, the mouse and arrange mode. | what-changes | A layout always keeps an output of the notices |
| In a layout with no `main`, the alert bar shows over the top row of the first output of the plan. | what-changes | A warning or an error shows in the alert bar; The pane of a world |
| In a layout with no `main`, each other rule that names the pane of a world uses the first output of the plan: the output on the lowest-numbered line. If that output is behind another output in a stack, the rules use the output in front. It stays the pane of the world when it shows no line of that world. The scroll keys, the return to the bottom after a send and the pane of no world are such rules. The client core names that pane, so each client uses the same one. | what-changes | The pane of a world; Keys and the mouse scroll the pane; Keys scroll the pane to its ends; A hint with no world; A snapshot names the pane of a world |
| The notice of a stream with no output does not change. So the stream `main` gets that notice in a layout that leaves it out, unless the stream is quiet. | what-changes | The stream main of a layout with no main |
| The built-in layout `default` keeps its four lines. | what-changes | none |
| The server and `mu layout show` accept a layout file with the lines `output as side` and `editor below side`, and a table `[outputs.side]` with `show = ["pages", "chan-*", "notices"]`. | what-changes | At most one output is the main output |
| `/pane hide main` works while another output shows `notices`. Without such an output, the client refuses it with the reason of the notices. | what-changes | A layout always keeps an output of the notices |
| A second screen sets `quiet`, for example `quiet = ["*"]`, and then it gets no notice for the streams that it leaves out. With no `quiet`, each stream that no output shows gives its one notice for each world. | what-changes | The stream main of a layout with no main; At most one output is the main output |
| `/pane hide main` and the hide key of arrange mode ask for no confirmation. Undo and Esc in arrange mode, and `/place output`, bring `main` back. | what-changes | A layout always keeps an output of the notices |
| A second `mu client --device side` beside the first client is a second screen. Its device layer names its own layout. | what-changes | At most one output is the main output; The client draws the layout of the world in focus |
| An entry of `[world-layouts]` still beats the field `layout`, also an entry of `global.toml` against a device layer. So the second screen draws the layout of such an entry, until `/layout here side` on that screen writes an entry for that world into its device layer. The guide of the layouts shows this setup. | what-changes | The client draws the layout of the world in focus; task 5.1 |
| An entry of `[world-layouts]` can name a layout with no `main`. | what-changes | The client draws the layout of the world in focus; The pane of a world |
| A layout with no `editor` is still bad, and so is a layout with no output that shows `notices`. | what-changes | A bad sentence makes its layout bad; The blocks of the screen; At most one output is the main output |
| A second `main` is still bad, and the table of `main` still cannot set `all_worlds`. | what-changes | At most one output is the main output |
| The words of a sentence do not change. `output` with no `as` still makes the block `main`. | what-changes | At most one output is the main output |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach,plan-edges | blocker | in-change | pap-1: D4 makes the pane of a world only when a world comes and after a change that marks Layout. A core built with a configuration whose layout has no main and with no world yet (the real client passes configuration and no world list) runs neither, so its first snapshot names a pane of no world that does not exist.; ped-3: I4 holds after a move of the focus only if the core makes the pane on that mark, and no planned test moves the focus to a world whose layout has no main. | specs/client-model/spec.md > Requirement: A snapshot names the pane of a world — "The core SHALL make that pane when a world comes and when the layout of a world changes, so the snapshot always names a " | pap-1: Add a third place to D4 and task 2.2: at the end of State::new, after the configuration applies, make the pane of the world in focus or of no world. Add a test that snapshots a fresh core with a no-main layout before its first world list and finds the named pane in the panes (I4).; ped-3: Add to task 2.2 the test a_move_of_the_focus_to_a_world_with_no_main in crates/mu-model/tests/snapshot.rs: a [world-layouts] entry gives beta/bryn a layout of only side, focus-next, and the named pane of side of beta/bryn is in the list of panes. |  |  | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | The What Changes item that default keeps its four lines is carried by no requirement of the delta specs, no decision and no read check. D7 is about the fallback plan FALLBACK_LAYOUT of mu-model, not the built-in layout default of mu-config. Only the unchanged main-spec requirement 'The built-in layouts' states the four lines. | proposal.md > What Changes — "The built-in layout `default` keeps its four lines." | Do one of two things. Carry the item: give a delta requirement, such as 'At most one output is the main output', a scenario that `mu layout show default` prints the four numbered lines, and name the decision that leaves builtin.rs alone. Or drop the line from What Changes, because it asks for no change. |  | severity? should-fix 0.64 | unmet-requirement |
| R-3 | plan-approach | should-fix | in-change | Task 1.1 says every existing test of crates/mu-config/tests/layout.rs passes with no other change, but a_layout_with_only_an_editor asserts that a layout of only an editor fails with a text that names main. After D1 the check of the notices fails first, with a text that names notices only, so this test fails with the behaviour intact. | tasks.md > 1. The check of a layout — "Make sure that the existing tests of the file still pass with no other change, so each layout with `main` stays good (I1" | In task 1.1, change a_layout_with_only_an_editor to expect `notices`, as D1 says for "The editor alone", and limit the no-other-change claim to the tests of layouts that hold main. |  |  | false-test |
| R-4 | plan-approach | should-fix | in-change | D6 and task 5.1 only add a part about a second screen to the layouts guide. But the guide states the rule that this change removes: each layout holds main, and the client refuses a hide of main. After the change, the guide tells the player that a layout with no main is bad. | design.md > D6: No new rule for the notice, the confirmation and the device layer — "The guide of the layouts gets a part about a second screen" | In D6 and task 5.1, also rewrite line 23 of the guide to say that a layout holds at most one main and always an output of the notices. Add to the guide's read check that the guide no longer says that each layout holds main. |  |  | wrong-behaviour |
| R-5 | plan-edges | should-fix | in-change | Task 1.1 keeps the existing tests of mu-config with no other change, but a_layout_with_only_an_editor asserts main, and after D1 the editor alone gives the reason of the notices. | crates/mu-config/tests/layout.rs:2120 — "assert!(text.contains("main"), "{text}");" | In task 1.1, change a_layout_with_only_an_editor in crates/mu-config/tests/layout.rs to assert notices, and limit the no-other-change rule to the tests of layouts that hold main. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | No task names the state part that carries world_pane, so differs in state.rs need not name a change of it, and a client that copies only the named parts keeps a stale pane, for example after a hide of main. | design.md > D4: The snapshot names the pane of a world, and the core makes it — "`Snapshot` in `crates/mu-model/src/edge.rs` gets the field `world_pane`" | In task 2.2, put world_pane in the part Layout: compare it in differs of crates/mu-model/src/state.rs and copy it in Follower::copy of crates/mu-model/tests/changes.rs, and say so in D4. |  |  | wrong-behaviour |
| R-7 | plan-edges | should-fix | in-change | I3 now has a new edge, a table of main with all_worlds in a layout that places no main, and its one test places main. | crates/mu-config/tests/layout.rs:1920 — "let text = bad(&COMMS[..2], "[outputs.main]\\nall_worlds = true\\n");" | Add to task 1.1 the test the_main_table_of_all_worlds_with_no_main in crates/mu-config/tests/layout.rs: lines output as notices and editor below notices, with [outputs.main] all_worlds = true, is bad and names outputs.main. |  |  | wrong-behaviour |
| R-8 | plan-edges | should-fix | in-change | Task 2.4 asserts only the one notice, and the scenario also says that no pane shows the two lines. | specs/client-layout/spec.md > Scenario: A layout with no main and no quiet stream — "**AND** no pane shows `one` or `two`" | In task 2.4, make a_layout_with_no_main_and_no_quiet_stream also assert that no pane of the snapshot holds one or two. |  |  | unmet-requirement |
| R-9 | plan-edges | should-fix | in-change | The scenario The output in front of the stack asserts the title row, which only the terminal client draws, and its one covering task tests the core snapshot. | specs/client-layout/spec.md > Scenario: The output in front of the stack — "**THEN** the title row shows `side [chat]`, and the pane of the world is the pane of `chat`" | Add to task 3.2 a test in crates/mu-tui/tests/app.rs that runs pane-next on that layout and asserts the title row side [chat], and add The pane of a world to its Covers line. |  | severity? suggestion 0.78 | unmet-requirement |
| R-10 | plan-edges | should-fix | in-change | Task 4.1 names the steps of a_world_entry_of_the_global_layer_beats_the_layout_of_a_device but no assertion for either THEN, so the layout bare before the command and the source of the entry go unchecked. | specs/client-layout/spec.md > Scenario: A world entry of the global layer beats the layout of a device — "holds `world-layouts."alpha/aria" = "side"` with the source `clients/devices/side.toml`" | In task 4.1, state the assertions: before the command a row shows Welcome, aria. of bare, after it no row does, and stdout of mu config show --device side holds the entry and clients/devices/side.toml. |  |  | unmet-requirement |
| R-11 | plan-edges | should-fix | in-change | a_second_screen_with_no_main checks that no row shows the line and no warning, and an absence holds before the line comes, so waiting for the state it checks passes at once. | specs/client-layout/spec.md > Scenario: A second screen with no main — "**THEN** no row shows `Welcome, aria.`, and no row shows a warning line" | In task 4.1, have the world send a page after Welcome, aria., wait for that page in the pane of side, then assert no row shows Welcome, aria. or a warning line. |  |  | false-test |
| R-12 | plan-fit | should-fix | in-change | WorldPane carries a pane id beside the block id, but Snapshot::pane_of already maps an output block id to its pane id with key_of. The pane id is a second copy that can drift from the block id. | design.md > D4: The snapshot names the pane of a world, and the core makes it — "a new type `WorldPane` with the block id and the pane id" | Let world_pane carry only the BlockId (or the PaneKey from key_of) and have clients call Snapshot::pane_of or Snapshot::pane. That lookup is already a shared helper, so the rejected alternative's reason does not hold. If the pane id stays, name why in D4. |  | scope? deviates-design 0.74 | drift |
| R-13 | plan-fit | should-fix | in-change | D5 adds the same lookup in two places of view.rs: the placed pane whose front block is the block of world_pane, in draw_alert_bar and in draw_output. Tasks 3.2 name no shared helper. | design.md > D5: The terminal client reads the pane of a world from the snapshot — "`draw_output` draws the hint with no world in the pane whose front block is the block of `world_pane`." | Name one helper in view.rs, such as is_world_pane(model, pane), that both call. Do not keep two comparisons against world_pane. |  | severity? suggestion 0.80 | drift |
| R-14 | plan-edges | suggestion | in-change | The round-trip properties of a screen change never hide main: grown adds outputs b0, b1 that do not show notices, so the hide of the block of line 1 is always refused. | crates/mu-config/tests/layout.rs:180 — "let id = BlockId::new(&format!("b{number}")).expect("an id");" | With proptest, in grown of crates/mu-config/tests/layout.rs start some plans with a third line output as notices right of main, so a_screen_change_gives_the_wanted_screen runs a hide of main and the plan written again. |  |  |  |
| R-15 | plan-edges | suggestion | in-change | The follower property checks that the parts of the changes rebuild the snapshot, but its layout acts hold only layouts with main and never hide main, so it never moves world_pane by a layout change. | crates/mu-model/tests/changes.rs:470 — "&["output", "editor below main"][..]," | With proptest, in layout_act of crates/mu-model/tests/changes.rs add the lines output, editor below main and output as notices right of main, and the command PaneHide(main), so a_snapshot_and_the_later_changes_give_the_state covers world_pane. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 56e5f02c635902eb3683a3220688d41212c5f61c | f19c01a96971440a51fba2cad969e2f1bf2bff3e4a1e820e665a3766752c2a7b | 550d2811a05b | changes-requested | 15 | 0 | 0 | 0 |  |

## Judge

judge: 30 questions, 0.001 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Lens notes

- plan-approach: The read check of the layouts guide in task 5.1 says 'why a world entry of global.toml can show another layout on that screen'. It does not state the fix of clarify.md Q4, `/layout here side` for each game or world with an entry. The task body names it. Stating it in the read check would make the check carry the proposal item in full.
- plan-approach: D4 says 'after each change that marks the part Layout'. At head, State::call and each non-event Input run mark_all, so that place in practice means after every call and every non-event input. pane-next and PaneFront mark nothing themselves.
- plan-approach: D3 cites collect_stacks of crates/mu-model/src/layouts.rs. It is a private fn at head, so task 2.1 must make it pub(crate) to use it from key.rs.
- plan-edges: I1: Each layout with main that the check took before, it takes after \| enforced at crates/mu-config/src/layout/table.rs check \| boundary test the existing tests of crates/mu-config/tests/layout.rs, of which a_layout_with_only_an_editor breaks (ped-1)
- plan-edges: I2: A good layout holds an output that shows notices, and a change that leaves none is refused \| enforced at crates/mu-config/src/layout/table.rs check, reached by hide through settle in change.rs \| boundary test hide_main_while_no_other_output_shows_the_notices (tasks 2.3 and 4.1), no_main_output_and_no_output_of_the_notices (1.1), existing hide_refuses_the_last_output_of_the_notices
- plan-edges: I3: The table of main cannot set all_worlds \| enforced at crates/mu-config/src/layout/table.rs check, over every table and not only placed ones \| boundary test the_main_output_of_all_worlds with main placed only; the unplaced main has none (ped-4)
- plan-edges: I4: The snapshot always names the pane of a world, and that pane is in its list \| enforced at crates/mu-model/src/state.rs (planned) \| boundary test the tests of task 2.2; a focus move has none (ped-3), and a parts follower has none (ped-2, ped-9)
- plan-edges: I5: In a layout with main, the pane of a world is the pane of main \| enforced at crates/mu-model/src/key.rs (planned) \| boundary test a_layout_with_main and the_main_output_beats_the_order_of_the_lines (2.2)
- plan-edges: I6: A second main is bad \| enforced at the parser, which refuses an id that an earlier line placed \| boundary test a_second_main_output (1.1, 1.2)
- plan-edges: I7: A hide refuses the last block of a kind, so the default layout keeps main \| enforced at crates/mu-config/src/layout/change.rs hide \| boundary test existing hide_refuses_main, hide_the_main_output and a_refused_hide
- plan-edges: I8: The notice of a stream with no output comes one time for each world \| enforced at the existing route of crates/mu-model/src/state.rs \| boundary test a_layout_with_no_main_and_no_quiet_stream with two lines and one notice (2.4)
- plan-edges: I9: In a layout with no main, the pane of a world is the front of the stack of the lowest-numbered output \| enforced at crates/mu-model/src/key.rs (planned) \| boundary test the_output_in_front_of_the_stack and a_new_block_in_front_of_the_stack (2.2)
- plan-edges: No enforcement point is a script: the checks are Rust code in mu-config and mu-model, so no probe ran.
- plan-edges: Every non-event step of the core marks the part Layout (mark_all in state.rs), so the D4 rule of making the pane after each Layout mark runs on nearly every step.
- plan-edges: crates/mu-model/tests/snapshot.rs does not exist at head; task 2.2 creates it, though design Reuse lists it among the files with existing helpers.
- plan-edges: Dropped past 10: unlisted-edge suggestion. A layout that places main behind another output of its stack keeps main as the pane of a world, so the alert bar does not draw; Not covered of design.md does not list it.
- plan-fit: collect_stacks in crates/mu-model/src/layouts.rs is private to that module, so D3 in key.rs needs it made pub(crate) or moved. Task 2.1 already says to reuse it and write no second copy.
- plan-fit: front_of exists twice already, in key.rs (LayoutInfo) and layout_set.rs. The change did not add either copy.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: A snapshot names the pane of a world"],"The core SHALL make that pane when a world comes and when the layout of a world changes, so the snapshot always names a pane that exists."] | fixed | 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | pap-1: D4 makes the pane of a world only when a world comes and after a change that marks Layout. A core built with a configuration whose layout has no main and with no world yet (the real client passes configuration and no world list) runs neither, so its first snapshot names a pane of no world that does not exist.; ped-3: I4 holds after a move of the focus only if the core makes the pane on that mark, and no planned test moves the focus to a world whose layout has no main. |
| R-2 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["proposal.md","What Changes"],"The built-in layout `default` keeps its four lines."] | fixed | 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  | severity? should-fix 0.64 | The What Changes item that default keeps its four lines is carried by no requirement of the delta specs, no decision and no read check. D7 is about the fallback plan FALLBACK_LAYOUT of mu-model, not the built-in layout default of mu-config. Only the unchanged main-spec requirement 'The built-in layouts' states the four lines. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The check of a layout"],"Make sure that the existing tests of the file still pass with no other change, so each layout with `main` stays good (I1)."] | fixed | 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | Task 1.1 says every existing test of crates/mu-config/tests/layout.rs passes with no other change, but a_layout_with_only_an_editor asserts that a layout of only an editor fails with a text that names main. After D1 the check of the notices fails first, with a text that names notices only, so this test fails with the behaviour intact. |
| R-4 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: No new rule for the notice, the confirmation and the device layer"],"The guide of the layouts gets a part about a second screen"] | fixed | 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | D6 and task 5.1 only add a part about a second screen to the layouts guide. But the guide states the rule that this change removes: each layout holds main, and the client refuses a hide of main. After the change, the guide tells the player that a layout with no main is bad. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["path","crates/mu-config/tests/layout.rs",2120] | fixed | 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | Task 1.1 keeps the existing tests of mu-config with no other change, but a_layout_with_only_an_editor asserts main, and after D1 the editor alone gives the reason of the notices. |
| R-6 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D4: The snapshot names the pane of a world, and the core makes it"],"`Snapshot` in `crates/mu-model/src/edge.rs` gets the field `world_pane`"] | fixed | 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | No task names the state part that carries world_pane, so differs in state.rs need not name a change of it, and a client that copies only the named parts keeps a stale pane, for example after a hide of main. |
| R-7 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-config/tests/layout.rs",1920] | fixed | 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | I3 now has a new edge, a table of main with all_worlds in a layout that places no main, and its one test places main. |
| R-8 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: A layout with no main and no quiet stream"],"**AND** no pane shows `one` or `two`"] | fixed | 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | Task 2.4 asserts only the one notice, and the scenario also says that no pane shows the two lines. |
| R-9 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: The output in front of the stack"],"**THEN** the title row shows `side [chat]`, and the pane of the world is the pane of `chat`"] | fixed | 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  | severity? suggestion 0.78 | The scenario The output in front of the stack asserts the title row, which only the terminal client draws, and its one covering task tests the core snapshot. |
| R-10 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Scenario: A world entry of the global layer beats the layout of a device"],"holds `world-layouts.\\"alpha/aria\\" = \\"side\\"` with the source `clients/devices/side.toml`"] | fixed | 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | Task 4.1 names the steps of a_world_entry_of_the_global_layer_beats_the_layout_of_a_device but no assertion for either THEN, so the layout bare before the command and the source of the entry go unchecked. |
| R-11 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-layout/spec.md","Scenario: A second screen with no main"],"**THEN** no row shows `Welcome, aria.`, and no row shows a warning line"] | fixed | 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | a_second_screen_with_no_main checks that no row shows the line and no warning, and an absence holds before the line comes, so waiting for the state it checks passes at once. |
| R-12 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D4: The snapshot names the pane of a world, and the core makes it"],"a new type `WorldPane` with the block id and the pane id"] | fixed | 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  | scope? deviates-design 0.74 | WorldPane carries a pane id beside the block id, but Snapshot::pane_of already maps an output block id to its pane id with key_of. The pane id is a second copy that can drift from the block id. |
| R-13 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D5: The terminal client reads the pane of a world from the snapshot"],"`draw_output` draws the hint with no world in the pane whose front block is the block of `world_pane`."] | fixed | 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  | severity? suggestion 0.80 | D5 adds the same lookup in two places of view.rs: the placed pane whose front block is the block of world_pane, in draw_alert_bar and in draw_output. Tasks 3.2 name no shared helper. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-config/tests/layout.rs",180] | fixed | 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | The round-trip properties of a screen change never hide main: grown adds outputs b0, b1 that do not show notices, so the hide of the block of line 1 is always refused. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-model/tests/changes.rs",470] | fixed | 90a0f603d04e7d76ce07bec93db558ef68f6eb25 | 1 |  |  | The follower property checks that the parts of the changes rebuild the snapshot, but its layout acts hold only layouts with main and never hide main, so it never moves world_pane by a layout change. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/optional-main/.openspec.yaml | 5ccd3d87984193acb137c385d10d686c17ff9ce7 |  |
| openspec/changes/optional-main/clarify.md | 2935de50a22375519a97ea6b527cc54df4a9dab0 |  |
| openspec/changes/optional-main/design.md | 4eff0c90f4eeb54ba9516129cc089e7eb2eb4163 |  |
| openspec/changes/optional-main/explore.md | 973cf78a77302d1117514f5d6684ff08fecb8ffd |  |
| openspec/changes/optional-main/proposal.md | 2e22ed30ad515b2dc84f10a51acc039c9de03be8 |  |
| openspec/changes/optional-main/specs/client-layout/spec.md | 60aa46f198c0137b2ec76bc4cb0a46b98f91c2e4 |  |
| openspec/changes/optional-main/specs/client-model/spec.md | b2c234e9218fe14e6a9e1876330ed3805c904658 |  |
| openspec/changes/optional-main/specs/client-notices/spec.md | b27b913d768597896bc25ffd455089ea8cae471a |  |
| openspec/changes/optional-main/specs/terminal-client/spec.md | c86e0534727ea6757e84eb961464e74a89c7e8a3 |  |
| openspec/changes/optional-main/tasks.md | sha256:d8a929d8b35787fba7121c731bebf7169f534732c15b5daa001a5beed91a7532 |  |
