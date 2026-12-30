---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-30T16:12:49+00:00
head: f60786c279a0d1ccf05ce2f319489c81571596fa
round: 3
next_id: 8
lenses:
  spec-lint: blocked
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
| One OpenSpec change brings those requirements and scenarios in line with what `mu` does. The code decides what is true. Change no behavior. | goal | A resize keeps the top line; Only a safe URL is a link; The same save again replaces the layout; The keys that delete and undo follow readline |
| The WHEN and the THEN of a scenario must be clear to the reader, and must not rely on facts that the reader has to hold in memory. | goal | A resize keeps the top line; Only a safe URL is a link; The same save again replaces the layout; The keys that delete and undo follow readline |
| `output-pane`: the requirement about a resize names the time divider at the top of a pane as its exception (#898). | what-changes | A resize keeps the top line |
| `output-pane`: the scenario of a link that the game sends uses a host under `example.org`, as the rule for stored data asks (#958). | what-changes | Only a safe URL is a link |
| `layout-editing`: the requirement about the second save of a taken layout name says what a choice of a layout does while it waits behind the first save (#647). | what-changes | The same save again replaces the layout |
| `input-editor`: the scenario title that says Ctrl+R changes nothing says what the scenario shows (#472). | what-changes | The keys that delete and undo follow readline |
| **BREAKING** for the name of a requirement only: "The editing keys follow readline" becomes "The keys that delete and undo follow readline", because OpenSpec cannot rename one scenario. No behavior breaks. | what-changes | The keys that delete and undo follow readline |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-7 | spec-lint | blocker | in-change | spec_check.py: validate specs/layout-editing/spec.md - WARNING: MODIFIED "The same save again replaces the layout": Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or split it into separate requirements that each state one behavior. | review > spec-check — "validate specs/layout-editing/spec.md - WARNING: MODIFIED "The same save again replaces the layout": Requirement text is" | fix the artifact so that the rule validate passes |  |  | unmet-requirement |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 65a62a17dd024ec9e546203bb7e47f395c5227ed | 95127815dd5774f7229bb797ea0b95a27a8a5a35d98169dea708a892f7d7751b | ef1953b88e08 | changes-requested | 1 | 0 | 0 | 0 |  |
| 2 | plan | pass | f4b70ae99df9e6c6b7942f48f0c89a5ecbf94bc2 | d8282344c010832e210608bb32600619e4eacd701b4f237ed497071a528b8838 | ef1953b88e08 | changes-requested | 5 | 0 | 0 | 1 | the plan agents never ran, because round 1 stopped at the spec check |
| 3 | plan | check | f60786c279a0d1ccf05ce2f319489c81571596fa | 51f9d5b69055ca6d42d403fb259d75cb89f64fa6090d1113cf7ff88a61e136d4 | 32b64792dfd4 | changes-requested | 1 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"breaking proposal.md - the change removes The editing keys follow readline and proposal.md marks nothing BREAKING"] | resolved | resolved in round 2 from fixed f4b70ae99df9e6c6b7942f48f0c89a5ecbf94bc2 | 1 |  |  | spec_check.py: breaking proposal.md - the change removes The editing keys follow readline and proposal.md marks nothing BREAKING |
| R-2 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/output-pane/spec.md","Requirement: A resize keeps the top line"],"IF the top row is a time divider, THEN that time divider SHALL stay the top row."] | fixed | f60786c279a0d1ccf05ce2f319489c81571596fa | 2 |  | severity? should-fix 0.61 | The new sentence on the time divider is false when the pane grows until its newest line shows: the pane then goes to the bottom and the divider leaves the top row. With the pane of the new scenario and a new height of 8 rows, the top row is `4`, not the divider. The pane was scrolled back before the resize, so the sentence on a pane at the bottom does not except this case. |
| R-3 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["design.md","D3: One test gets the second warning"],"A test of the built binary cannot hold the answer of the server back, so it cannot put the choice before the warning."] | fixed | f60786c279a0d1ccf05ce2f319489c81571596fa | 2 |  |  | D3 rejects a test of the built binary because it cannot hold the answer of the server back, but the test support has a relay that does so, and client.rs already uses it with the built client. The chosen model test has no layout file, so it does not decide the THEN line about laptop.toml. |
| R-4 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["design.md","Context"],"One scenario has no test that decides all of its THEN lines."] | fixed | f60786c279a0d1ccf05ce2f319489c81571596fa | 2 |  |  | The design says that only one scenario lacks a test for all of its THEN lines. The test of "A choice in between" has the same gap: it stops at the second save, with no second refusal and no check that the warning comes again. No task closes it. |
| R-5 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Scenario: A choice in between"],"the layout `laptop` is as before, and the warning comes again"] | fixed | f60786c279a0d1ccf05ce2f319489c81571596fa | 2 |  |  | The scenario "A choice in between" says that the warning comes again, and its test stops at the second save. It feeds no second refusal and reads no second warning. This is the gap that task 1.2 closes for "A choice before the warning shows" only, so the design is wrong that one scenario alone has it. |
| R-6 | 2 | 2 | suggestion | in-change |  | ["artifact",["specs/layout-editing/spec.md","Requirement: The same save again replaces the layout"],"A choice that the user makes before the warning shows SHALL count as one between the two."] | fixed | f60786c279a0d1ccf05ce2f319489c81571596fa | 2 |  | severity? should-fix 0.72 | pap-3: The new sentence of the requirement has no lower bound. Read as written, a choice that the user made before the first save also counts as one between the two. In the code only a choice that still waits behind the refused save counts, so after an earlier choice the same change again replaces the layout.; ped-3: The delta says what a choice before the warning does, and is silent on a save before the warning. The code treats them differently: after `/block-hide tabs` and then `/block-hide statusline` before the answer, the refusal drops the second save and keeps the first for a confirmation. `/block-hide tabs` again then replaces the layout, although another save came between the two.; pap-4: Another save that the user makes before the warning shows does not count as one between the two: the refusal drops it, and the first save still waits for its confirmation. So the same change again replaces the layout. The requirement says that another save between the two asks again, and neither a scenario nor Not covered names this case.; ped-4: The new sentence gives only the late limit of the time in which a choice counts. A choice made just before the first save also comes before the warning, and the code does not count it: it goes to the server ahead of the save, so no choice waits at the refusal and the same change again replaces the layout. |
| R-7 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"validate specs/layout-editing/spec.md - WARNING: MODIFIED \\"The same save again replaces the layout\\": Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or sp"] |  |  |  |  |  | spec_check.py: validate specs/layout-editing/spec.md - WARNING: MODIFIED "The same save again replaces the layout": Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or split it into separate requirements that each state one behavior. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/spec-client-panes/.openspec.yaml | 2c17bbcb00a5842c5dab410348bcdf0e23efe841 |  |
| openspec/changes/spec-client-panes/clarify.md | 5a519424dce3c885853c59cc9f7b00599d0861ae |  |
| openspec/changes/spec-client-panes/design.md | 00d9dbfb204543832832da13b751d5df890486b4 |  |
| openspec/changes/spec-client-panes/explore.md | b1cb1b6ab05647f6f7d8d577495fc9886e1efb03 |  |
| openspec/changes/spec-client-panes/proposal.md | b80d3e442127b4ea52dacc0ebfa31e529b26018a |  |
| openspec/changes/spec-client-panes/specs/input-editor/spec.md | 7cf51b7bd9f44fd083240b44e6bae1d0f9e0b1fc |  |
| openspec/changes/spec-client-panes/specs/layout-editing/spec.md | 3359dd946e46ce59ceb95d900a2e5a280759a339 |  |
| openspec/changes/spec-client-panes/specs/output-pane/spec.md | 0b5750f657deaf24ea29f25f4614f3eef4cdf0df |  |
| openspec/changes/spec-client-panes/tasks.md | sha256:c458e83ad308a9256f75e9c5086dbc62dc0de26ce6356d26a6d0cab1f0941326 |  |
