---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-16T15:58:32+00:00
head: e10e9b42f845b8be0e5336cf964c3c53cc2df504
round: 2
next_id: 18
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
| Sub-models with private fields and methods | goal | none |
| session (the worlds, their states and the send queues) | goal | The screen rules of the terminal client name no terminal |
| layouts (the layout, the panes and arrange mode) | goal | The screen rules of the terminal client name no terminal |
| input (the editor, the history and the completion) | goal | none |
| probe (the terminal probe and its results) | goal | none |
| notices (the alert bar and the notices) | goal | The screen rules of the terminal client name no terminal |
| The geometry of the screen comes into `update` as a message or as a field that the event loop sets | goal | The terminal client changes its model without the view |
| `update` does not import `view` | goal | The terminal client changes its model without the view |
| No change of behavior. | goal | none |
| 38 of the 52 fields move into eight sub-models. Each sub-model has private fields, and a function outside it calls its methods | what-changes | The screen rules of the terminal client name no terminal |
| The first three sub-models name no terminal. They are on the side of the cut that #570 moves. | what-changes | The screen rules of the terminal client name no terminal |
| The geometry of the screen moves from `view` into a module of its own. `update` and arrange mode call that module, and they name no function of `view`. | what-changes | The terminal client changes its model without the view |
| Two new source rule tests hold these two boundaries. | what-changes | The terminal client changes its model without the view; The screen rules of the terminal client name no terminal |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | blocker | in-change | No requirement says that the sub-models keep their fields private, and that is the core of the goal. The two requirements only bound what update.rs and three files under model name. So a later pub(crate) field on Session or Editors breaks no scenario. | .openspec.yaml > goal — "Sub-models with private fields and methods" | Add a requirement to specs/developer-workflow/spec.md saying that no struct of the eight sub-model files under crates/mu-tui/src/model has a field marked pub in any form. Hold it with a source rule. Add the scenarios 'the files keep the rule' and 'a pub(crate) field in model/session.rs is reported', and map the requirement to D1 and D11. |  |  | unmet-requirement |
| R-2 | plan-approach | blocker | in-change | No requirement carries the input sub-model of the goal (the editor and the completion). D6 builds Editors, but no requirement or scenario names editors.rs or the rule that it owns. | .openspec.yaml > goal — "editor, the history and the completion" | Name crates/mu-tui/src/model/editors.rs in the requirement on private fields from pap-1. Or add a requirement saying that a change of the input focus forgets the completion matches, held by a_click_into_another_editor_forgets_the_completion. |  |  | unmet-requirement |
| R-3 | plan-approach | blocker | in-change | No requirement carries the probe sub-model of the goal. D8 builds LateReplies, but no requirement or scenario names late_replies.rs or the rule that it owns. | .openspec.yaml > goal — "probe (the terminal probe and its results)" | Name crates/mu-tui/src/model/late_replies.rs in the requirement on private fields from pap-1. Or add a requirement saying that the held bytes of a cut answer stay within PENDING_MAX, held by the_held_bytes_stay_in_their_limit. |  |  | unmet-requirement |
| R-4 | plan-approach | blocker | in-change | No requirement of the delta carries the goal part 'No change of behavior'. The proof is only that no existing test changes, which task 9.2 checks with a diff. No requirement states it, for example that the public names of mu-tui stay the same, which the proposal claims under Impact. | .openspec.yaml > goal — "No change of behavior." | Add a requirement saying that the public names of mu-tui and every scenario of the existing terminal-client specs stay. Or have the controller record that the unchanged existing specs carry this part, since a delta requirement that only says no test changed would be a test of the tests, which openspec/config.yaml rules out. |  | severity? should-fix 0.64 | unmet-requirement |
| R-5 | plan-approach | should-fix | in-change | D11 says one form of tui_hits, given a root and the listed parts, serves both rules. But tui_hits reports each name outside its list. The No view rule needs the reverse: only view is a hit. Given the list [view] and nothing more, the function reports every other crate:: path, so 'The source of mu-tui keeps the rule' fails. | design.md > D11: Two source rules hold the boundaries — "That function gets the root and the listed parts as arguments." | In D11, give the function a third argument that says whether the listed parts are the allowed ones (No terminal, the mu-cli rule) or the forbidden ones (No view). State that a forbidden part is a hit whatever path follows it, as in the group item view::front. |  | severity? blocker 0.62 | unmet-requirement |
| R-6 | plan-edges | should-fix | in-change | The test of I2 drives the methods of Session alone, so a place in update.rs that sends a list of the worlds with no call of ask passes it. | tasks.md > 2. The session — "The second runs random orders of `ask`, `ask_again` and `listed`, and it counts the calls with no reply." | In task 2.2, give one_list_is_with_the_server random messages to update as well: a connected and a disconnected event, ListChanges, a Reset, Alt+R, Listed Ok and Listed Err. Start it from Model::starting() and from Model::new. Count each Effect::ListWorlds less each Msg::Listed, and assert that the count stays at most 1. |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | Task 5.1 routes editor-next through focus_on, and no test shows that editor-next forgets the matches of the completion. The only test named for I7 moves the focus by a click. | tasks.md > 5. The panes and the editors — "Make the press on an editor and `editor-next` call `focus_on`." | In task 5.1, add a test to crates/mu-tui/tests/update.rs next to a_click_into_another_editor_forgets_the_completion. It types `/focus be` in the layout with two editors, presses Alt+E and then Tab, and asserts the same input and rows as with no earlier text. Name it in I7. |  |  | wrong-behaviour |
| R-8 | plan-edges | should-fix | in-change | focus_on(now, next) forgets the completion only when next differs from now, and no test covers the equal side: a click into the editor that has the focus keeps the matches. | design.md > D6: `Editors` owns the input focus and the completion — "The method `focus_on(now, next)` does both. `now` is the editor that has the input focus in the layout on the screen." | In task 5.1, add a test to crates/mu-tui/tests/update.rs. It types `/focus be`, presses Tab, clicks into the editor that has the focus, presses Tab again, and asserts that the second match shows, as with no click. |  |  | wrong-behaviour |
| R-9 | plan-edges | should-fix | in-change | Task 6.1 moves the limit of 256 keys of a graphics answer into LateReplies::take. No invariant names that limit, and no existing test passes 255, 256 or 257 keys, so an off-by-one in the move passes every test. | crates/mu-tui/src/update.rs:520 — "const GRAPHICS_KEYS: usize = 256;" | Add I8 to design.md: a graphics answer takes at most GRAPHICS_KEYS keys after Alt+_. In task 6.1, add a test to crates/mu-tui/src/model/tests.rs that gives take Alt+_, then G and 255 more text keys, and asserts that each key is part of an answer. Then it asserts that one more key comes back as a key of the player. |  |  | wrong-behaviour |
| R-10 | plan-edges | should-fix | in-change | The rule No view forbids `view` after `crate` and after `super`, and the five planned tests pass only `crate::` forms. No test passes `super::view` or `super::super::view`, the form a file under src/model would write, or a rename such as `crate::view as v`. | design.md > D11: Two source rules hold the boundaries — "`view` is the one forbidden part, after `crate` and `super`" | In task 1.2, add the test a_super_path_or_a_rename_of_the_view_is_reported to crates/mu-cli/tests/source_rules.rs. It scans `use super::view::front;` as src/update.rs, `fn f() { super::super::view::front(m); }` as src/model/session.rs and `use crate::{view as v};` as src/update.rs, and asserts one hit for each. |  |  | false-test |
| R-11 | plan-edges | should-fix | in-change | The requirement names ratatui_textarea as a hit, and the planned tests scan only termina. A rule that checks the name termina alone passes all five tests. | specs/developer-workflow/spec.md > Requirement: The screen rules of the terminal client name no terminal — "SHALL name neither `termina` nor `ratatui_textarea`" | In task 2.3, add the case `fn f(e: ratatui_textarea::TextArea) {}` as src/model/notices.rs to a_terminal_crate_is_reported, and assert a hit that names ratatui_textarea. |  |  | false-test |
| R-12 | plan-edges | should-fix | in-change | The rule takes ratatui::style for session.rs only. No planned test scans another part of ratatui, such as ratatui::layout in session.rs, or ratatui::style in notices.rs. So a rule that passes every path under ratatui passes the tests. | specs/developer-workflow/spec.md > Requirement: The screen rules of the terminal client name no terminal — "The one listed part of `ratatui` SHALL be `style`, for `session.rs`." | In task 2.3, add the test a_part_of_ratatui_outside_the_list_is_reported to crates/mu-cli/tests/source_rules.rs. It scans `use ratatui::style::Style;` as src/model/session.rs with no hit, then `use ratatui::layout::Rect;` as src/model/session.rs and `use ratatui::style::Style;` as src/model/notices.rs, and asserts one hit for each. |  |  | false-test |
| R-13 | plan-approach | suggestion | in-change | The goal says the event loop sets the geometry field. D10 keeps view as the writer of the size and says this is what the issue asks. The proposal's list of differences from the issue leaves out who sets the field. | .openspec.yaml > goal — "as a field that the event loop sets" | Add an item under 'Differs from the issue' in proposal.md. It should say that view writes the size inside the draw of the event loop, and why: view reads the old size first for its shrink and grow steps. Or make run.rs call Model::resize and leave view only reading the size. |  | severity? should-fix 0.67 |  |
| R-14 | plan-approach | suggestion | in-change | Clarify Q1 and D12 promise one commit group for each sub-model. Task group 5 puts two sub-models, Panes and Editors, in one group and gives no reason. | clarify.md > Q1: Does the split land as one pull request, or as one for each sub-model as the issue says? — "One branch holds one commit group for each sub-model, and the implementation review reads the whole split." | Split task 5.1 into a group for the move of Panes and a group for Editors. Or state in D12 why the move of Panes, which changes no code, shares a group. |  | severity? should-fix 0.68 |  |
| R-15 | plan-edges | suggestion | in-change | I3 says a restore gives the layouts of the last configuration. But a configuration with no layout line keeps the layout in use, and serve stores that, so after a show the restore gives the shown layout. The planned property serves once, before any show, so it never passes this input. | design.md > Invariants — "I3: After a save that the server refused, the layouts are the ones that the last configuration gave." | Word I3 as: the layouts that were in use when the last configuration came, with that configuration's layouts in place. In task 3.1, let the property serve more than once, between shows, with replies that have no layout line. |  |  |  |
| R-16 | plan-edges | suggestion | in-change | The rule No terminal is keyed by three file names. If session.rs, layout_set.rs or notices.rs is renamed or moved, it scans nothing and passes. Neither a scenario nor Not covered names that input. | design.md > D11: Two source rules hold the boundaries — "\| No terminal \| `layout_set.rs` \| No part of `crate` and no part of `super` \|" | In task 2.3, make screen_rules_of_mu_tui_name_no_terminal assert that each listed file exists, as an_allowed_literal_that_is_gone_fails does for an entry of ALLOWED. Or list the case under Not covered. |  | severity? should-fix 0.71 |  |
| R-17 | plan-edges | suggestion | in-change | I7 claims each change of the input focus, but a configuration or layout command whose layout lacks the stored editor moves the input focus to the first editor, and nothing forgets the completion there. | design.md > Invariants — "I7: A change of the input focus forgets the matches of the completion." | Narrow I7 to a move of the input focus by a click or editor-next, and list the change of the layout under Not covered of design.md. A reset there would change behavior. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | check | e67a70b6f0b9d0a2b1d0a76fd1c74e51df4ca5e8 | 8c94af8572396c307d2d8feba2f0320dcad2078a0f508406e3d816e97d543bfc | 25030f27f6fc | approve | 0 | 0 | 0 | 0 |  |
| 2 | plan | pass | e10e9b42f845b8be0e5336cf964c3c53cc2df504 | 8c94af8572396c307d2d8feba2f0320dcad2078a0f508406e3d816e97d543bfc | 25030f27f6fc | changes-requested | 17 | 0 | 0 | 0 |  |

## Judge

judge: 34 questions, 0.001 USD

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

- plan-approach: The goal part 'one pull request each' is left out of intent on purpose. clarify.md Q1 records the owner's choice of one pull request, and proposal.md gives the reason under 'Differs from the issue'. So the ask as clarified replaces it, and it is no defect. The controller may add it back if it judges otherwise.
- plan-approach: D10 moves title_cells, which reads the private const TITLE_GAP. title_row stays in view.rs and reads TITLE_GAP too. So TITLE_GAP must move into geometry.rs, or geometry.rs would name view. The compiler forces this, so it is no finding.
- plan-approach: Read against head and found to hold: all 52 fields of Model and the 38/14 split of D2; the calls to view in update.rs and arrange.rs, which name only the seven functions of D10; history.rs and names.rs naming no terminal crate; the two hand resets of the completion that D6 cites; the four keymaps set by key context; take_edits; the proptest dev-dependency and the_latest_hash_wins.
- plan-edges: I1: after the first list ends, the focus names a world that is not gone, or none \| enforced at crates/mu-tui/src/model/session.rs (planned) \| boundary test the_focus_names_a_shown_world (planned property, task 2.2); the generator should include the empty list for the null case.
- plan-edges: I2: at most one list of the worlds is with the server \| enforced at crates/mu-tui/src/model/session.rs (planned) \| boundary test one_list_is_with_the_server (planned, Session methods only; see ped-1).
- plan-edges: I3: after a refused save the layouts are those of the last configuration \| enforced at crates/mu-tui/src/model/layout_set.rs (planned) \| boundary test a_restore_gives_the_served_layouts (planned); the null case is held by a_failed_save_with_no_configuration_gives_the_default_layout and a second serve by the_last_good_layout_comes_back (tests/update.rs:1564).
- plan-edges: I4: outside one input no pressed key name stays \| enforced at crates/mu-tui/src/model/keys.rs (planned); today on_input_key in update.rs clears it after each key \| boundary test no_press_stays_after_a_message (planned property).
- plan-edges: I5: the memory of the streams with no output holds at most 256 pairs \| enforced at crates/mu-tui/src/model/notices.rs (planned) \| boundary test the_notice_comes_back_after_256_newer_pairs (tests/update.rs:2622), which asserts both 255 and 256.
- plan-edges: I6: the held bytes of a cut answer are at most PENDING_MAX \| enforced at crates/mu-tui/src/model/late_replies.rs (planned) \| boundary test the_held_bytes_stay_in_their_limit (planned) plus the existing cut_reply_past_the_cap_is_dropped (tests/update.rs:252) at PENDING_MAX. The random length of the property should reach PENDING_MAX - 1 and PENDING_MAX.
- plan-edges: I7: a change of the input focus forgets the completion \| enforced at crates/mu-tui/src/model/editors.rs (planned) \| boundary test a_click_into_another_editor_forgets_the_completion (tests/update.rs:3911), click path only; see ped-2, ped-3 and ped-9.
- plan-edges: I8 (unlisted): a graphics answer takes at most GRAPHICS_KEYS = 256 keys \| enforced at crates/mu-tui/src/update.rs:555 today, moving to late_replies.rs \| boundary test none; see ped-4.
- plan-edges: The enforcement points of both requirements are tests in crates/mu-cli/tests/source_rules.rs. Probing them would mean running a test, which this agent may not do, so they were read and not run.
- plan-edges: Each of the five scenarios of each requirement has a named test in tasks 1.2, 2.3, 3.2 and 4.2 whose input matches the GIVEN step; no uncovered or weakly covered scenario was found.
- plan-fit: Reuse rows checked: proptest is a dev-dependency of mu-tui and the_latest_hash_wins exists in crates/mu-tui/tests/update.rs; tui_hits in source_rules.rs is the scanner D11 extends, so no second scanner is planned.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"Sub-models with private fields and methods"] |  |  |  |  |  | No requirement says that the sub-models keep their fields private, and that is the core of the goal. The two requirements only bound what update.rs and three files under model name. So a later pub(crate) field on Session or Editors breaks no scenario. |
| R-2 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"editor, the history and the completion"] |  |  |  |  |  | No requirement carries the input sub-model of the goal (the editor and the completion). D6 builds Editors, but no requirement or scenario names editors.rs or the rule that it owns. |
| R-3 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"probe (the terminal probe and its results)"] |  |  |  |  |  | No requirement carries the probe sub-model of the goal. D8 builds LateReplies, but no requirement or scenario names late_replies.rs or the rule that it owns. |
| R-4 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"No change of behavior."] |  |  |  |  | severity? should-fix 0.64 | No requirement of the delta carries the goal part 'No change of behavior'. The proof is only that no existing test changes, which task 9.2 checks with a diff. No requirement states it, for example that the public names of mu-tui stay the same, which the proposal claims under Impact. |
| R-5 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D11: Two source rules hold the boundaries"],"That function gets the root and the listed parts as arguments."] |  |  |  |  | severity? blocker 0.62 | D11 says one form of tui_hits, given a root and the listed parts, serves both rules. But tui_hits reports each name outside its list. The No view rule needs the reverse: only view is a hit. Given the list [view] and nothing more, the function reports every other crate:: path, so 'The source of mu-tui keeps the rule' fails. |
| R-6 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The session"],"The second runs random orders of `ask`, `ask_again` and `listed`, and it counts the calls with no reply."] |  |  |  |  |  | The test of I2 drives the methods of Session alone, so a place in update.rs that sends a list of the worlds with no call of ask passes it. |
| R-7 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["tasks.md","5. The panes and the editors"],"Make the press on an editor and `editor-next` call `focus_on`."] |  |  |  |  |  | Task 5.1 routes editor-next through focus_on, and no test shows that editor-next forgets the matches of the completion. The only test named for I7 moves the focus by a click. |
| R-8 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: `Editors` owns the input focus and the completion"],"The method `focus_on(now, next)` does both. `now` is the editor that has the input focus in the layout on the screen."] |  |  |  |  |  | focus_on(now, next) forgets the completion only when next differs from now, and no test covers the equal side: a click into the editor that has the focus keeps the matches. |
| R-9 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/update.rs",520] |  |  |  |  |  | Task 6.1 moves the limit of 256 keys of a graphics answer into LateReplies::take. No invariant names that limit, and no existing test passes 255, 256 or 257 keys, so an off-by-one in the move passes every test. |
| R-10 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["design.md","D11: Two source rules hold the boundaries"],"`view` is the one forbidden part, after `crate` and `super`"] |  |  |  |  |  | The rule No view forbids `view` after `crate` and after `super`, and the five planned tests pass only `crate::` forms. No test passes `super::view` or `super::super::view`, the form a file under src/model would write, or a rename such as `crate::view as v`. |
| R-11 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Requirement: The screen rules of the terminal client name no terminal"],"SHALL name neither `termina` nor `ratatui_textarea`"] |  |  |  |  |  | The requirement names ratatui_textarea as a hit, and the planned tests scan only termina. A rule that checks the name termina alone passes all five tests. |
| R-12 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Requirement: The screen rules of the terminal client name no terminal"],"The one listed part of `ratatui` SHALL be `style`, for `session.rs`."] |  |  |  |  |  | The rule takes ratatui::style for session.rs only. No planned test scans another part of ratatui, such as ratatui::layout in session.rs, or ratatui::style in notices.rs. So a rule that passes every path under ratatui passes the tests. |
| R-13 | 2 | 2 | suggestion | in-change |  | ["artifact",[".openspec.yaml","goal"],"as a field that the event loop sets"] |  |  |  |  | severity? should-fix 0.67 | The goal says the event loop sets the geometry field. D10 keeps view as the writer of the size and says this is what the issue asks. The proposal's list of differences from the issue leaves out who sets the field. |
| R-14 | 2 | 2 | suggestion | in-change |  | ["artifact",["clarify.md","Q1: Does the split land as one pull request, or as one for each sub-model as the issue says?"],"One branch holds one commit group for each sub-model, and the implementation review reads the whole split."] |  |  |  |  | severity? should-fix 0.68 | Clarify Q1 and D12 promise one commit group for each sub-model. Task group 5 puts two sub-models, Panes and Editors, in one group and gives no reason. |
| R-15 | 2 | 2 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I3: After a save that the server refused, the layouts are the ones that the last configuration gave."] |  |  |  |  |  | I3 says a restore gives the layouts of the last configuration. But a configuration with no layout line keeps the layout in use, and serve stores that, so after a show the restore gives the shown layout. The planned property serves once, before any show, so it never passes this input. |
| R-16 | 2 | 2 | suggestion | in-change |  | ["artifact",["design.md","D11: Two source rules hold the boundaries"],"\| No terminal \| `layout_set.rs` \| No part of `crate` and no part of `super` \|"] |  |  |  |  | severity? should-fix 0.71 | The rule No terminal is keyed by three file names. If session.rs, layout_set.rs or notices.rs is renamed or moved, it scans nothing and passes. Neither a scenario nor Not covered names that input. |
| R-17 | 2 | 2 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I7: A change of the input focus forgets the matches of the completion."] |  |  |  |  |  | I7 claims each change of the input focus, but a configuration or layout command whose layout lacks the stored editor moves the input focus to the first editor, and nothing forgets the completion there. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/model-split/.openspec.yaml | 90591c467863493e6b04db92c57d8675448fd95d |  |
| openspec/changes/model-split/clarify.md | c07a6ac0c0cc7fb599822767d585ac2d5bb2721b |  |
| openspec/changes/model-split/design.md | 8e75e72baf0c25d421a608e970fb9ca3414314a4 |  |
| openspec/changes/model-split/proposal.md | d7a4161e63994e0a65b6b1c6ed17d230da616d6b |  |
| openspec/changes/model-split/specs/developer-workflow/spec.md | 72d747e039c67a84dc416eaf39510a17ec70f1de |  |
| openspec/changes/model-split/tasks.md | sha256:04b55329647eaaf9199f352dc93f7a865b40a94b3370e1d55dfb770f490c249f |  |
