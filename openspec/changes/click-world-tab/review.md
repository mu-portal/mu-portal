---
verdict: changes-requested
phase: implementation
plan: skipped
reviewed_at: 2026-12-27T17:46:54+00:00
head: 4d16dc5ad4705df6b27b137b6721293c5a381fde
round: 2
next_id: 4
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
| R-1 | verify | blocker | in-change | A change of the current world between the press and the release forgets the pressed tab, so a press and a release on the tab of the same world do not make that world current. | crates/mu-tui/src/model/edits.rs:138 — "self.pressed_tab = None;" | Clear pressed_tab in Model::leave_edits, which the small screen and the load use, and not in Edits::end, which follow_focus also calls. Add a test with Alt+Right between the press and the release. If the loss is intended, as D1 suggests, state the exception in the requirement or list the input in Not covered of design.md. |  | severity? should-fix 0.80 | wrong-behaviour |
| R-3 | verify | blocker | in-change | the requirement 'A click on a world tab switches to its world' is PARTIAL: The code breaks "presses the left button on the tab of a world in the top row and releases it on the tab of the same world, the client SHALL make that world the current world". Input: with alpha/aria current, press on gamma/cy, press Alt+Right, release on gamma/cy. follow_focus calls Edits::end, which clears the press, so beta/bryn stays current (ver-1). Not covered of design.md does not list this input. Also, the wide label test does not click the cell that its scenario names (ver-2). | review > requirement — "A click on a world tab switches to its world" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-2 | verify | should-fix | in-change | The test of the wide label never clicks the first cell of the tab of beta/bryn, which its scenario names. It clicks the space before the tab and two cells of the name after the wide character. With a width counted in bytes, the computed tab starts at column 16 and the drawn one at 15, and this test still passes. Only the voicing mark test fails then. | crates/mu-tui/tests/update.rs:6510 — "assert_eq!(worlds_with_a_label("日"), worlds_of_the_drawn_tab());" | Add the column bracket + 2, the first cell of the tab, to the clicks of worlds_with_a_label, and expect beta/bryn for it. |  |  | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | check | 9c7be20f408a843c403054d76aca015e56292372 | da0355883c73d79d81a8072f0b1b99b25a363a21e4a2dfb785afd12b37c9d9a4 | 422d83d9ad8f | approve | 0 | 0 | 0 | 0 |  |
| 2 | implementation | pass | 4d16dc5ad4705df6b27b137b6721293c5a381fde | c75d1a3790ebcc6a628df7a4914521b7e8adbef3896d33be870c0ea73e46ede9 | d17c1d0bd20c | changes-requested | 3 | 0 | 0 | 0 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A click on a world tab switches to its world | PARTIAL | crates/mu-tui/src/update.rs:1095 — "if world_tab_at(model, column, row).as_ref() == Some(&world) {"; crates/mu-tui/src/geometry.rs:263 — ".map(\|grapheme\| grapheme.symbol.cell_width())"; crates/mu-tui/src/model/edits.rs:138 — "self.pressed_tab = None;"; crates/mu-tui/tests/update.rs:6460 — ""alpha/aria [beta/bryn]""; crates/mu-tui/tests/update.rs:6500 — "[bracket + 1, name, name + 8].map(\|column\| world_after_a_click(labeled().0, column))" | The code breaks "presses the left button on the tab of a world in the top row and releases it on the tab of the same world, the client SHALL make that world the current world". Input: with alpha/aria current, press on gamma/cy, press Alt+Right, release on gamma/cy. follow_focus calls Edits::end, which clears the press, so beta/bryn stays current (ver-1). Not covered of design.md does not list this input. Also, the wide label test does not click the cell that its scenario names (ver-2). | 2 |
| Any other click in the top row switches no world | MET | crates/mu-tui/src/update.rs:1095 — "if world_tab_at(model, column, row).as_ref() == Some(&world) {"; crates/mu-tui/src/update.rs:1058 — "if pane.area.y != row \|\| geometry::front(model, pane)?.kind != BlockKind::Tabs {"; crates/mu-tui/src/update.rs:952 — "model.edits.take_pressed_tab();"; crates/mu-tui/tests/update.rs:6549 — "assert_eq!(model.focused(), Some("alpha/aria"));"; crates/mu-tui/tests/update.rs:6583 — "assert_eq!(model.focused(), Some("alpha/aria"));"; crates/mu-tui/tests/update.rs:6614 — "assert_eq!(model.focused(), Some("alpha/aria"));" |  | 2 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A click on a world tab | crates/mu-tui/tests/update.rs: a_click_on_a_world_tab | covered | pass | 2 |
| A click on the mark of a tab | crates/mu-tui/tests/update.rs: a_click_on_the_mark_of_a_tab | covered | pass | 2 |
| A click on a tab after a tab with a count | crates/mu-tui/tests/update.rs: a_click_on_a_tab_after_a_tab_with_a_count | covered | pass | 2 |
| A click on a tab after a label of wide characters | crates/mu-tui/tests/update.rs: a_click_on_a_tab_after_a_label_of_wide_characters | partial | pass | 2 |
| A click on a tab after a label with a voicing mark | crates/mu-tui/tests/update.rs: a_click_on_a_tab_after_a_label_with_a_voicing_mark | covered | pass | 2 |
| A click on the tab of the current world | crates/mu-tui/tests/update.rs: a_click_on_the_tab_of_the_current_world | covered | pass | 2 |
| A tabs block to the right of another block | crates/mu-tui/tests/update.rs: a_tabs_block_to_the_right_of_another_block | covered | pass | 2 |
| A release on another tab | crates/mu-tui/tests/update.rs: a_release_on_another_tab | covered | pass | 2 |
| A release below the row | crates/mu-tui/tests/update.rs: a_release_below_the_row | covered | pass | 2 |
| A press outside the row | crates/mu-tui/tests/update.rs: a_press_outside_the_row | covered | pass | 2 |
| A click beside the tabs | crates/mu-tui/tests/update.rs: a_click_beside_the_tabs | covered | pass | 2 |
| A tab that moves under the mouse | crates/mu-tui/tests/update.rs: a_tab_that_moves_under_the_mouse | covered | pass | 2 |
| A click below the row of a tall block | crates/mu-tui/tests/update.rs: a_click_below_the_row_of_a_tall_block | covered | pass | 2 |
| A click with a modal open | crates/mu-tui/tests/update.rs: a_click_with_a_modal_open | covered | pass | 2 |
| A second press with a modal open | crates/mu-tui/tests/update.rs: a_second_press_with_a_modal_open | covered | pass | 2 |
| A small screen between the press and the release | crates/mu-tui/tests/update.rs: a_small_screen_between_the_press_and_the_release | covered | pass | 2 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-tui --locked` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked` (round 2)
- exit 0: `mise run lint:changes` (round 2)
- exit 0: `mise run check` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_click_on_a_world_tab)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_click_on_the_mark_of_a_tab)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_click_on_a_tab_after_a_tab_with_a_count)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_click_on_a_tab_after_a_label_of_wide_characters)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_click_on_a_tab_after_a_label_with_a_voicing_mark)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_click_on_the_tab_of_the_current_world)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_tabs_block_to_the_right_of_another_block)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_release_on_another_tab)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_release_below_the_row)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_press_outside_the_row)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_click_beside_the_tabs)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_tab_that_moves_under_the_mouse)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_click_below_the_row_of_a_tall_block)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_click_with_a_modal_open)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_second_press_with_a_modal_open)'` (round 2)
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_small_screen_between_the_press_and_the_release)'` (round 2)

## Dropped

None.

## Lens notes

- verify: The read check of task 1.4 holds: line 242 of docs/src/content/docs/guides/client.md states the click, the switch and the release.
- verify: The code gives the right world for the first cell of a tab with a wide label. ver-2 is about the test alone.
- verify: No new test relies on a wait: each one drives the model in the same thread.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 2 | 2 | blocker | in-change | wrong-behaviour | ["path","crates/mu-tui/src/model/edits.rs",138] | fixed | 24d05db7a60c7a86f3b1a4d198289bce5e80b69e | 2 |  | severity? should-fix 0.80 | A change of the current world between the press and the release forgets the pressed tab, so a press and a release on the tab of the same world do not make that world current. |
| R-2 | 2 | 2 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/update.rs",6510] | fixed | 24d05db7a60c7a86f3b1a4d198289bce5e80b69e | 2 |  |  | The test of the wide label never clicks the first cell of the tab of beta/bryn, which its scenario names. It clicks the space before the tab and two cells of the name after the wide character. With a width counted in bytes, the computed tab starts at column 16 and the drawn one at 15, and this test still passes. Only the voicing mark test fails then. |
| R-3 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A click on a world tab switches to its world"] | fixed | 24d05db7a60c7a86f3b1a4d198289bce5e80b69e | 2 |  |  | the requirement 'A click on a world tab switches to its world' is PARTIAL: The code breaks "presses the left button on the tab of a world in the top row and releases it on the tab of the same world, the client SHALL make that world the current world". Input: with alpha/aria current, press on gamma/cy, press Alt+Right, release on gamma/cy. follow_focus calls Edits::end, which clears the press, so beta/bryn stays current (ver-1). Not covered of design.md does not list this input. Also, the wide label test does not click the cell that its scenario names (ver-2). |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Added-20261227-114908.030.yaml | 3b0299b67a8eb60c02b2351a6708d8bb824abc63 | sha256:2a4feba89a40ea4d03c0d27ea679c8bf8f4fc66f7edd25d1b79f887f74e1f09f |
| crates/mu-tui/src/geometry.rs | c844669069f275981f9f29c2385111c12579c4ad | sha256:fee736fe7b653ceab8054a82d2c63035a58583cec2a6e09067f0895d6414075c |
| crates/mu-tui/src/model/edits.rs | 736708bbd1455321e8c92fcee736cc6cbe51662d | sha256:d987be604e73dc999be247385c2450b5d563919721ad62210f50198b432d0be4 |
| crates/mu-tui/src/update.rs | c46e6fa2f4eb0197b818b290e9c564934a65d61d | sha256:b8a0e6eb3fed9799b1a818976cf390d8ff35fb7fa7fe29ab22e2820afee4d246 |
| crates/mu-tui/src/view.rs | 69fc644ef799fb8b2e43638619851b1b4a0560ad | sha256:e410626148de9a9d196423ba1a0f626ced6d7738498f795ef62341a13e70379c |
| crates/mu-tui/tests/update.rs | 5fc0a140580f9a5691e202bd95359d4131474c78 | sha256:0402e4464bfa07ab7982f0fb69f7b4227c8fa817df4304de16b4c6ffe6aeded4 |
| docs/src/content/docs/guides/client.md | af21a403b58612726536a55d1b441f082914372d | sha256:b52e0e41e08b839fd0f6d67dcb2f585a1bc821b077d2eb47e32dac5d8e18cfb7 |
| openspec/changes/click-world-tab/.openspec.yaml | dd7a990b7f8aedf0cdd232f0f131c199a5e0eabe |  |
| openspec/changes/click-world-tab/clarify.md | 7aea02b2b2f2d7f6310d8afeafbc2c23eff6bc20 |  |
| openspec/changes/click-world-tab/design.md | 6d0903ac9f9f87778173e54325a4b5d31b1685e1 |  |
| openspec/changes/click-world-tab/explore.md | 28a1e455d6abaf58ea5f92335c658609fce996e8 |  |
| openspec/changes/click-world-tab/proposal.md | 53c64f2d774ea87dbd86a41694d7510d7897a1be |  |
| openspec/changes/click-world-tab/specs/terminal-client/spec.md | 9e87e1f65923d73908ac7c02569542403896a02f |  |
| openspec/changes/click-world-tab/tasks.md | sha256:64f73ea484999a0fd0da3bc021eaf1cd19bd41833fe2f553a06b604ce0dd148c |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-27)

Verdict approve at head 9c7be20f408a843c403054d76aca015e56292372.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
