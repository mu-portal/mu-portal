---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-30T16:09:03+00:00
head: f4b70ae99df9e6c6b7942f48f0c89a5ecbf94bc2
round: 2
next_id: 7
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
| R-2 | plan-edges | blocker | in-change | The new sentence on the time divider is false when the pane grows until its newest line shows: the pane then goes to the bottom and the divider leaves the top row. With the pane of the new scenario and a new height of 8 rows, the top row is `4`, not the divider. The pane was scrolled back before the resize, so the sentence on a pane at the bottom does not except this case. | specs/output-pane/spec.md > Requirement: A resize keeps the top line — "IF the top row is a time divider, THEN that time divider SHALL stay the top row." | Limit the sentences on the top row to a resize after which the newest line does not show, and say that otherwise the pane goes to the bottom. Name `resize_that_shows_the_bottom_follows_new_lines` in task 1.1 as the test of that side. The new words need the yes of the owner. |  | severity? should-fix 0.61 | unmet-requirement |
| R-3 | plan-approach | should-fix | in-change | D3 rejects a test of the built binary because it cannot hold the answer of the server back, but the test support has a relay that does so, and client.rs already uses it with the built client. The chosen model test has no layout file, so it does not decide the THEN line about laptop.toml. | design.md > D3: One test gets the second warning — "A test of the built binary cannot hold the answer of the server back, so it cannot put the choice before the warning." | Replace the reason in D3 with a true one, and name in task 1.2 what decides the THEN line about the file. Either add a client.rs test that runs both commands while a Relay stalls, or keep the model test and name a server test that shows that a save with no base keeps the file. |  |  | false-test |
| R-4 | plan-approach | should-fix | in-change | The design says that only one scenario lacks a test for all of its THEN lines. The test of "A choice in between" has the same gap: it stops at the second save, with no second refusal and no check that the warning comes again. No task closes it. | design.md > Context — "One scenario has no test that decides all of its THEN lines." | In task 1.2, give `a_choice_in_between_asks_again` the same second `conflict` and check of `warnings` as D3 gives the other test, and correct the count in Context and D3. |  |  | false-test |
| R-5 | plan-edges | should-fix | in-change | The scenario "A choice in between" says that the warning comes again, and its test stops at the second save. It feeds no second refusal and reads no second warning. This is the gap that task 1.2 closes for "A choice before the warning shows" only, so the design is wrong that one scenario alone has it. | specs/layout-editing/spec.md > Scenario: A choice in between — "the layout `laptop` is as before, and the warning comes again" | Extend task 1.2 and D3 to `a_choice_in_between_asks_again`: add `conflict(&rig, "v9")` and `assert_eq!(warnings(&rig), [LAPTOP_EXISTS; 2])` at its end, and correct the Context of the design. |  |  | false-test |
| R-6 | plan-approach,plan-edges | suggestion | in-change | pap-3: The new sentence of the requirement has no lower bound. Read as written, a choice that the user made before the first save also counts as one between the two. In the code only a choice that still waits behind the refused save counts, so after an earlier choice the same change again replaces the layout.; ped-3: The delta says what a choice before the warning does, and is silent on a save before the warning. The code treats them differently: after `/block-hide tabs` and then `/block-hide statusline` before the answer, the refusal drops the second save and keeps the first for a confirmation. `/block-hide tabs` again then replaces the layout, although another save came between the two.; pap-4: Another save that the user makes before the warning shows does not count as one between the two: the refusal drops it, and the first save still waits for its confirmation. So the same change again replaces the layout. The requirement says that another save between the two asks again, and neither a scenario nor Not covered names this case.; ped-4: The new sentence gives only the late limit of the time in which a choice counts. A choice made just before the first save also comes before the warning, and the code does not count it: it goes to the server ahead of the save, so no choice waits at the refusal and the same change again replaces the layout. | specs/layout-editing/spec.md > Requirement: The same save again replaces the layout — "A choice that the user makes before the warning shows SHALL count as one between the two." | pap-3: Write "A choice that the user makes after the first save and before the warning shows SHALL count as one between the two." The owner agrees to spec texts, so show him the new words.; ped-3: Say in the requirement that a save that the client drops with the refused one does not count, or list the case under `## Not covered` of design.md.; pap-4: List the case under Not covered of design.md: a second save before the warning is dropped and does not end the confirmation of the first one.; ped-4: Write both limits: a choice that the user makes after the first save and before its warning shows. |  | severity? should-fix 0.72 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 65a62a17dd024ec9e546203bb7e47f395c5227ed | 95127815dd5774f7229bb797ea0b95a27a8a5a35d98169dea708a892f7d7751b | ef1953b88e08 | changes-requested | 1 | 0 | 0 | 0 |  |
| 2 | plan | pass | f4b70ae99df9e6c6b7942f48f0c89a5ecbf94bc2 | d8282344c010832e210608bb32600619e4eacd701b4f237ed497071a528b8838 | ef1953b88e08 | changes-requested | 5 | 0 | 0 | 1 | the plan agents never ran, because round 1 stopped at the spec check |

## Judge

judge: 10 questions, 0.000 USD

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

- plan-approach: The issues on GitHub were not read, because this agent has local reads only. The statements of the proposal about which issues close or stay open are not checked.
- plan-approach: Impact of proposal.md says that the change holds spec texts only, while tasks 1.2 and 1.3 also edit two Rust test files. No behavior changes, so this asks for no action.
- plan-edges: I1: After a resize, the top row holds the byte of the scroll position or the same time divider \| enforced at row_index and top_row in crates/mu-tui/src/pane.rs \| boundary test a_resize_with_a_time_divider_at_the_top and narrower_pane_keeps_the_top_line; the side where the newest line shows is ped-1
- plan-edges: I2: A pane at the bottom stays at the bottom \| enforced at the empty anchor in crates/mu-tui/src/pane.rs \| boundary test resize_at_the_bottom
- plan-edges: I3: A link has an encoded form of at most 1,900 bytes \| enforced at crates/mu-model/src/links.rs \| boundary test the_longest_link, with 1,900 and 1,901 bytes
- plan-edges: I4: A URL that the 8 KiB limit cuts has no link \| enforced at crates/mu-model/src/links.rs \| boundary test a_url_at_the_end_of_the_searched_text
- plan-edges: I5: No text of a game starts, changes or ends a link \| enforced at the draw in crates/mu-tui \| boundary test a_link_of_the_game and the property test no_text_starts_a_link in crates/mu-tui/tests/links.rs
- plan-edges: I6: Only the same save directly after the warning replaces a taken layout \| enforced at save, choose and await_confirmation in crates/mu-model/src/state/layout_writes.rs \| boundary test another_content_asks_again, a_choice_in_between_asks_again and a_choice_that_waits_at_the_warning_asks_again; see ped-2, ped-3 and ped-4
- plan-edges: I7: A save with no version or an old version never writes over a layout \| enforced at put_layout in crates/mu-server/src/store.rs \| boundary test a_layout_that_changed_after_the_warning_stays
- plan-edges: I8: Ctrl+R never brings back an edit \| enforced at the key handling of the editor \| boundary test ctrl_r_changes_nothing, which task 1.3 renames; it asserts the open search, the closed search and the empty editor
- plan-edges: The findings rest on a read of the code. No test was run.
- plan-edges: A search of the repository for the old requirement name also printed two rows of review.md of this change, about R-1. The findings do not use them.
- plan-fit: Both rows of ## Reuse name the closest pattern: the second warning extends the existing test with the helpers conflict and warnings, as another_content_asks_again does, and the Ctrl+R test is renamed in place.
- plan-fit: No row of the library-preference table applies: the change adds no dependency, helper or component outside one existing test.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"breaking proposal.md - the change removes The editing keys follow readline and proposal.md marks nothing BREAKING"] | resolved | resolved in round 2 from fixed f4b70ae99df9e6c6b7942f48f0c89a5ecbf94bc2 | 1 |  |  | spec_check.py: breaking proposal.md - the change removes The editing keys follow readline and proposal.md marks nothing BREAKING |
| R-2 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/output-pane/spec.md","Requirement: A resize keeps the top line"],"IF the top row is a time divider, THEN that time divider SHALL stay the top row."] |  |  |  |  | severity? should-fix 0.61 | The new sentence on the time divider is false when the pane grows until its newest line shows: the pane then goes to the bottom and the divider leaves the top row. With the pane of the new scenario and a new height of 8 rows, the top row is `4`, not the divider. The pane was scrolled back before the resize, so the sentence on a pane at the bottom does not except this case. |
| R-3 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["design.md","D3: One test gets the second warning"],"A test of the built binary cannot hold the answer of the server back, so it cannot put the choice before the warning."] |  |  |  |  |  | D3 rejects a test of the built binary because it cannot hold the answer of the server back, but the test support has a relay that does so, and client.rs already uses it with the built client. The chosen model test has no layout file, so it does not decide the THEN line about laptop.toml. |
| R-4 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["design.md","Context"],"One scenario has no test that decides all of its THEN lines."] |  |  |  |  |  | The design says that only one scenario lacks a test for all of its THEN lines. The test of "A choice in between" has the same gap: it stops at the second save, with no second refusal and no check that the warning comes again. No task closes it. |
| R-5 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Scenario: A choice in between"],"the layout `laptop` is as before, and the warning comes again"] |  |  |  |  |  | The scenario "A choice in between" says that the warning comes again, and its test stops at the second save. It feeds no second refusal and reads no second warning. This is the gap that task 1.2 closes for "A choice before the warning shows" only, so the design is wrong that one scenario alone has it. |
| R-6 | 2 | 2 | suggestion | in-change |  | ["artifact",["specs/layout-editing/spec.md","Requirement: The same save again replaces the layout"],"A choice that the user makes before the warning shows SHALL count as one between the two."] |  |  |  |  | severity? should-fix 0.72 | pap-3: The new sentence of the requirement has no lower bound. Read as written, a choice that the user made before the first save also counts as one between the two. In the code only a choice that still waits behind the refused save counts, so after an earlier choice the same change again replaces the layout.; ped-3: The delta says what a choice before the warning does, and is silent on a save before the warning. The code treats them differently: after `/block-hide tabs` and then `/block-hide statusline` before the answer, the refusal drops the second save and keeps the first for a confirmation. `/block-hide tabs` again then replaces the layout, although another save came between the two.; pap-4: Another save that the user makes before the warning shows does not count as one between the two: the refusal drops it, and the first save still waits for its confirmation. So the same change again replaces the layout. The requirement says that another save between the two asks again, and neither a scenario nor Not covered names this case.; ped-4: The new sentence gives only the late limit of the time in which a choice counts. A choice made just before the first save also comes before the warning, and the code does not count it: it goes to the server ahead of the save, so no choice waits at the refusal and the same change again replaces the layout. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/spec-client-panes/.openspec.yaml | 2c17bbcb00a5842c5dab410348bcdf0e23efe841 |  |
| openspec/changes/spec-client-panes/clarify.md | 5a519424dce3c885853c59cc9f7b00599d0861ae |  |
| openspec/changes/spec-client-panes/design.md | 2f7e9e8687522d47fdde347a2a571f404f4b28a6 |  |
| openspec/changes/spec-client-panes/explore.md | b1cb1b6ab05647f6f7d8d577495fc9886e1efb03 |  |
| openspec/changes/spec-client-panes/proposal.md | b80d3e442127b4ea52dacc0ebfa31e529b26018a |  |
| openspec/changes/spec-client-panes/specs/input-editor/spec.md | 7cf51b7bd9f44fd083240b44e6bae1d0f9e0b1fc |  |
| openspec/changes/spec-client-panes/specs/layout-editing/spec.md | f3af39c20898c7d76eea2084a0b6d13594602a00 |  |
| openspec/changes/spec-client-panes/specs/output-pane/spec.md | 9b161fc523602489d39cdca84aa42b56977b82ea |  |
| openspec/changes/spec-client-panes/tasks.md | sha256:ec7f266803b760495bc715a2a4b595351e69953d97a9aa707aeb77de80b7ca27 |  |
