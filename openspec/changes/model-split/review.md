---
verdict: approve
phase: plan
reviewed_at: 2026-12-16T16:03:42+00:00
head: d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4
round: 3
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

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-4 | blocker | accepted | The existing specs of the terminal client and their tests hold the behavior, and task 10.2 proves that no test line goes away. A delta requirement for it is a test of the tests, which openspec/config.yaml forbids. The owner accepted this on 2026-12-16. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | check | e67a70b6f0b9d0a2b1d0a76fd1c74e51df4ca5e8 | 8c94af8572396c307d2d8feba2f0320dcad2078a0f508406e3d816e97d543bfc | 25030f27f6fc | approve | 0 | 0 | 0 | 0 |  |
| 2 | plan | pass | e10e9b42f845b8be0e5336cf964c3c53cc2df504 | 8c94af8572396c307d2d8feba2f0320dcad2078a0f508406e3d816e97d543bfc | 25030f27f6fc | changes-requested | 17 | 0 | 0 | 0 |  |
| 3 | plan | check | d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | ed5ba1eeba9b45f8993968658104b16f3113fbd69179b0d9a2159127d10dd7d2 | 871a973509f8 | approve | 0 | 0 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.

## Verification runs

None.

## Dropped

None.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"Sub-models with private fields and methods"] | fixed | d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | No requirement says that the sub-models keep their fields private, and that is the core of the goal. The two requirements only bound what update.rs and three files under model name. So a later pub(crate) field on Session or Editors breaks no scenario. |
| R-2 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"editor, the history and the completion"] | fixed | d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | No requirement carries the input sub-model of the goal (the editor and the completion). D6 builds Editors, but no requirement or scenario names editors.rs or the rule that it owns. |
| R-3 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"probe (the terminal probe and its results)"] | fixed | d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | No requirement carries the probe sub-model of the goal. D8 builds LateReplies, but no requirement or scenario names late_replies.rs or the rule that it owns. |
| R-4 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",[".openspec.yaml","goal"],"No change of behavior."] | accepted | ticket: none; reason: The existing specs of the terminal client and their tests hold the behavior, and task 10.2 proves that no test line goes away. A delta requirement for it is a test of the tests, which openspec/config.yaml forbids. The owner accepted this on 2026-12-16. |  | operator override | severity? should-fix 0.64 | No requirement of the delta carries the goal part 'No change of behavior'. The proof is only that no existing test changes, which task 9.2 checks with a diff. No requirement states it, for example that the public names of mu-tui stay the same, which the proposal claims under Impact. |
| R-5 | 2 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D11: Two source rules hold the boundaries"],"That function gets the root and the listed parts as arguments."] | fixed | d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  | severity? blocker 0.62 | D11 says one form of tui_hits, given a root and the listed parts, serves both rules. But tui_hits reports each name outside its list. The No view rule needs the reverse: only view is a hit. Given the list [view] and nothing more, the function reports every other crate:: path, so 'The source of mu-tui keeps the rule' fails. |
| R-6 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["tasks.md","2. The session"],"The second runs random orders of `ask`, `ask_again` and `listed`, and it counts the calls with no reply."] | fixed | d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | The test of I2 drives the methods of Session alone, so a place in update.rs that sends a list of the worlds with no call of ask passes it. |
| R-7 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["tasks.md","5. The panes and the editors"],"Make the press on an editor and `editor-next` call `focus_on`."] | fixed | d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | Task 5.1 routes editor-next through focus_on, and no test shows that editor-next forgets the matches of the completion. The only test named for I7 moves the focus by a click. |
| R-8 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: `Editors` owns the input focus and the completion"],"The method `focus_on(now, next)` does both. `now` is the editor that has the input focus in the layout on the screen."] | fixed | d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | focus_on(now, next) forgets the completion only when next differs from now, and no test covers the equal side: a click into the editor that has the focus keeps the matches. |
| R-9 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["path","crates/mu-tui/src/update.rs",520] | fixed | d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | Task 6.1 moves the limit of 256 keys of a graphics answer into LateReplies::take. No invariant names that limit, and no existing test passes 255, 256 or 257 keys, so an off-by-one in the move passes every test. |
| R-10 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["design.md","D11: Two source rules hold the boundaries"],"`view` is the one forbidden part, after `crate` and `super`"] | fixed | d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | The rule No view forbids `view` after `crate` and after `super`, and the five planned tests pass only `crate::` forms. No test passes `super::view` or `super::super::view`, the form a file under src/model would write, or a rename such as `crate::view as v`. |
| R-11 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Requirement: The screen rules of the terminal client name no terminal"],"SHALL name neither `termina` nor `ratatui_textarea`"] | fixed | d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | The requirement names ratatui_textarea as a hit, and the planned tests scan only termina. A rule that checks the name termina alone passes all five tests. |
| R-12 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["specs/developer-workflow/spec.md","Requirement: The screen rules of the terminal client name no terminal"],"The one listed part of `ratatui` SHALL be `style`, for `session.rs`."] | fixed | d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | The rule takes ratatui::style for session.rs only. No planned test scans another part of ratatui, such as ratatui::layout in session.rs, or ratatui::style in notices.rs. So a rule that passes every path under ratatui passes the tests. |
| R-13 | 2 | 2 | suggestion | in-change |  | ["artifact",[".openspec.yaml","goal"],"as a field that the event loop sets"] | fixed | d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  | severity? should-fix 0.67 | The goal says the event loop sets the geometry field. D10 keeps view as the writer of the size and says this is what the issue asks. The proposal's list of differences from the issue leaves out who sets the field. |
| R-14 | 2 | 2 | suggestion | in-change |  | ["artifact",["clarify.md","Q1: Does the split land as one pull request, or as one for each sub-model as the issue says?"],"One branch holds one commit group for each sub-model, and the implementation review reads the whole split."] | fixed | d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  | severity? should-fix 0.68 | Clarify Q1 and D12 promise one commit group for each sub-model. Task group 5 puts two sub-models, Panes and Editors, in one group and gives no reason. |
| R-15 | 2 | 2 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I3: After a save that the server refused, the layouts are the ones that the last configuration gave."] | fixed | d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | I3 says a restore gives the layouts of the last configuration. But a configuration with no layout line keeps the layout in use, and serve stores that, so after a show the restore gives the shown layout. The planned property serves once, before any show, so it never passes this input. |
| R-16 | 2 | 2 | suggestion | in-change |  | ["artifact",["design.md","D11: Two source rules hold the boundaries"],"\| No terminal \| `layout_set.rs` \| No part of `crate` and no part of `super` \|"] | fixed | d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  | severity? should-fix 0.71 | The rule No terminal is keyed by three file names. If session.rs, layout_set.rs or notices.rs is renamed or moved, it scans nothing and passes. Neither a scenario nor Not covered names that input. |
| R-17 | 2 | 2 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I7: A change of the input focus forgets the matches of the completion."] | fixed | d136c727c7cafb4ab3ef7a9840a9ed1e5e2b51d4 | 2 |  |  | I7 claims each change of the input focus, but a configuration or layout command whose layout lacks the stored editor moves the input focus to the first editor, and nothing forgets the completion there. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/model-split/.openspec.yaml | 90591c467863493e6b04db92c57d8675448fd95d |  |
| openspec/changes/model-split/clarify.md | c07a6ac0c0cc7fb599822767d585ac2d5bb2721b |  |
| openspec/changes/model-split/design.md | 897546ba57cbe8ff04335c452a5f9aba24bab989 |  |
| openspec/changes/model-split/proposal.md | b03f0fd99652a512fd47c45b3788da660fc8ff6a |  |
| openspec/changes/model-split/specs/developer-workflow/spec.md | fa0cce406f297f74319c87dc54b4e5986d13e734 |  |
| openspec/changes/model-split/tasks.md | sha256:961ac57b883c77f62bed4ff6becfbc86ceaafd6f2685f19ae84b90cba1a96f37 |  |
