---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-30T16:32:19+00:00
head: 658492d2b0a6e054d536d687c89e31493a047321
round: 6
next_id: 18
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
| R-8 | verify | blocker | in-change | The new sentence on Ctrl+U with a selection is false when the cursor end of the selection is at the start of a line. The user types `one two`, presses Shift+Home (or Shift+Left 7 times), so the whole text is selected and the cursor is at column 0, and presses Ctrl+U. The sentence asks for an empty editor. The guard on the cursor column skips the delete, so the editor still holds `one two`. | specs/input-editor/spec.md > Requirement: The keys that delete and undo follow readline — "With a selection, Ctrl+U SHALL delete the selected text and no other text." | Ask the owner whether the spec or the code is wrong, as the Non-Goals of design.md say. If the code stays, state in the requirement that Ctrl+U does not change the editor when the cursor is at the start of a line, with or without a selection, and limit the selection sentence to a cursor after the start of a line. Then add a scenario and a test with Shift+Home. If the code is wrong, fix the guard in its own change and list the input under Not covered of design.md. | regression | scope? beyond-scope 0.64; severity? should-fix 0.63 | unmet-requirement |
| R-10 | verify | blocker | in-change | the requirement 'The keys that delete and undo follow readline' is PARTIAL: All five scenarios hold, and each has a test that fails without its behavior. The sentence "With a selection, Ctrl+U SHALL delete the selected text and no other text." does not hold when the cursor end of the selection is at column 0: `one two`, Shift+Home and Ctrl+U leaves `one two`, and the sentence asks for an empty editor. See ver-1. | review > requirement — "The keys that delete and undo follow readline" | change the code or the test so that the requirement is met, or change the delta spec | regression |  | unmet-requirement |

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
| 4 | plan | check | e048f7bbf70d8c770c405c455138ffdd62992c84 | 65faafda61fff81dca3d1577b903eb183e7c307ad91863155b94bfec92f962a3 | 9799b075d947 | approve | 0 | 0 | 0 | 1 |  |
| 5 | implementation | pass | cb2e4aa428a103bc5c9c516936297c7fac85eec8 | f79d188344a45760ce4e68ca97cd48f51f2649ae08f61c0935da4889bd14f36b | 9799b075d947 | changes-requested | 4 | 0 | 0 | 5 |  |
| 6 | implementation | pass | 658492d2b0a6e054d536d687c89e31493a047321 | d794d0c8c7d023ad2e723b8dae76fbb7c288cafe6463577af5af244157bb3676 | 3dfc89433aa6 | changes-requested | 0 | 0 | 2 | 2 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The keys that delete and undo follow readline | PARTIAL | crates/mu-tui/src/update.rs:1653 — "Action::DeleteToLineStart if textarea.cursor().1 > 0 => {"; crates/mu-tui/src/update.rs:1608 — "open_history_search(model);"; crates/mu-tui/tests/editor.rs:365 — "assert_eq!(app.input(), "one ");"; crates/mu-tui/tests/editor.rs:391 — "assert_eq!((app.modal().is_none(), app.input()), (true, String::new()));" | All five scenarios hold, and each has a test that fails without its behavior. The sentence "With a selection, Ctrl+U SHALL delete the selected text and no other text." does not hold when the cursor end of the selection is at column 0: `one two`, Shift+Home and Ctrl+U leaves `one two`, and the sentence asks for an empty editor. See ver-1. | 6 |
| The same save again replaces the layout | MET | crates/mu-model/src/state/layout_writes.rs:142 — ".filter(\|last\| last.name == name && last.layout == layout && last.then == then);"; crates/mu-model/src/state/layout_writes.rs:174 — "self.refused = None;"; crates/mu-model/src/layouts.rs:110 — "Start::New { replaces } => replaces.clone(),"; crates/mu-cli/tests/client.rs:2975 — "assert_eq!(place_of(config.path(), "laptop"), NO_TABS);"; crates/mu-cli/tests/client.rs:2996 — "assert_eq!(place_of(config.path(), "laptop"), other);"; crates/mu-model/tests/layout_writes.rs:553 — "assert_eq!(asked(&rig), [save("laptop", NO_STATUSLINE, "")]);"; crates/mu-model/tests/layout_writes.rs:593 — "assert_eq!(warnings(&rig), [LAPTOP_EXISTS; 2]);" |  | 6 |
| Before the warning, a choice counts and a save does not | MET | crates/mu-model/src/state/layout_writes.rs:207 — "if save.start == Start::Shown \|\| self.waiting.iter().any(chosen) {"; crates/mu-model/src/server.rs:691 — "self.writes.drop_saves();"; crates/mu-model/src/server.rs:714 — "self.writes.await_confirmation(save, existing);"; crates/mu-model/tests/layout_writes.rs:606 — "assert_eq!(asked(&rig), [save("laptop", NO_TABS, "v9")]);"; crates/mu-model/tests/layout_writes.rs:621 — "assert_eq!(asked(&rig), [save("laptop", NO_TABS, "")]);"; crates/mu-model/tests/layout_writes.rs:623 — "assert_eq!(warnings(&rig), [LAPTOP_EXISTS; 2]);" |  | 6 |
| A resize keeps the top line | MET | crates/mu-tui/src/pane.rs:792 — "LineRow::Divider => anchor.on_divider,"; crates/mu-tui/src/pane.rs:793 — "LineRow::Text(row) => byte >= row.start && byte < row.end,"; crates/mu-tui/src/pane.rs:1154 — "if bottom \|\| Self::all_fit(state, full) {"; crates/mu-tui/tests/pane.rs:150 — "assert_eq!(rows(&render(&mut pane, 20, 5))[0], "line 50");"; crates/mu-tui/tests/pane.rs:158 — "assert_eq!(shown.last().unwrap(), "dog");"; crates/mu-tui/tests/pane.rs:1327 — "["── Sat 26 Dec", "5", "6", "7"]"; crates/mu-tui/tests/pane.rs:784 — "assert_eq!(rows(&render(&mut pane, 20, 5)), ["6", "7", "8", "9", "10"]);"; crates/mu-tui/tests/pane.rs:787 — "assert_eq!(rows(&render(&mut pane, 20, 5)).last().unwrap(), "12");" |  | 6 |
| Only a safe URL is a link | MET | crates/mu-model/src/links.rs:22 — "if text.contains(is_lost) {"; crates/mu-model/src/links.rs:26 — "let safe = matches!(url.scheme(), "http" \| "https")"; crates/mu-model/src/links.rs:27 — "&& url.as_str().len() <= TARGET_MAX"; crates/mu-config/src/urls.rs:24 — ".take_while(move \|range\| !is_cut \|\| start[range.end..].contains(ends_a_url))"; crates/mu-tui/tests/links.rs:435 — "assert_eq!(shown(80, 1, &[line]).urls(0), []);"; crates/mu-tui/tests/links.rs:442 — "assert_eq!(screen.urls(0), [pair(url, "https://example.com/caf%C3%A9")]);"; crates/mu-tui/tests/links.rs:516 — "assert_eq!(screen.all_urls(), []);"; crates/mu-tui/tests/links.rs:523 — "assert_eq!(screen.all_urls(), [pair(url, url)]);"; crates/mu-tui/tests/links.rs:531 — "assert_eq!((shown, screen.all_urls()), (true, vec![]));"; crates/mu-tui/tests/links.rs:451 — "assert_eq!(screen.urls(1), []);"; crates/mu-tui/tests/links.rs:458 — "assert_eq!(screen.urls(0), []);" |  | 6 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Ctrl+U deletes to the start of the line | [{"file":"crates/mu-tui/tests/editor.rs","test":"ctrl_u_deletes_to_the_start_of_the_line"}] | covered | pass | 6 |
| Ctrl+U at the start of a line | [{"file":"crates/mu-tui/tests/editor.rs","test":"ctrl_u_at_the_start_of_a_line"}] | covered | pass | 6 |
| Ctrl+U with a selection | [{"file":"crates/mu-tui/tests/editor.rs","test":"ctrl_u_with_a_selection"}] | covered | pass | 6 |
| Undo and redo | [{"file":"crates/mu-tui/tests/editor.rs","test":"undo_and_redo"}] | covered | pass | 6 |
| Ctrl+R brings back no undone edit | [{"file":"crates/mu-tui/tests/editor.rs","test":"ctrl_r_brings_back_no_undone_edit"}] | covered | pass | 6 |
| The same change again | [{"file":"crates/mu-cli/tests/client.rs","test":"a_taken_name_is_replaced_by_the_same_change"}] | covered | pass | 6 |
| The same name with another content | [{"file":"crates/mu-model/tests/layout_writes.rs","test":"another_content_asks_again"},{"file":"crates/mu-cli/tests/client.rs","test":"a_taken_name_is_replaced_by_the_same_change"}] | covered | pass | 6 |
| A choice in between | [{"file":"crates/mu-model/tests/layout_writes.rs","test":"a_choice_in_between_asks_again"},{"file":"crates/mu-cli/tests/client.rs","test":"a_taken_name_is_replaced_by_the_same_change"}] | covered | pass | 6 |
| The layout changed after the warning | [{"file":"crates/mu-cli/tests/client.rs","test":"a_layout_that_changed_after_the_warning_stays"}] | covered | pass | 6 |
| A choice before the warning shows | [{"file":"crates/mu-model/tests/layout_writes.rs","test":"a_choice_that_waits_at_the_warning_asks_again"},{"file":"crates/mu-cli/tests/client.rs","test":"a_taken_name_is_replaced_by_the_same_change"}] | covered | pass | 6 |
| A save before the warning shows | [{"file":"crates/mu-model/tests/layout_writes.rs","test":"a_save_that_waits_at_the_warning_does_not_count"},{"file":"crates/mu-cli/tests/client.rs","test":"a_taken_name_is_replaced_by_the_same_change"}] | covered | pass | 6 |
| A narrower pane | [{"file":"crates/mu-tui/tests/pane.rs","test":"narrower_pane_keeps_the_top_line"}] | covered | pass | 6 |
| A resize at the bottom | [{"file":"crates/mu-tui/tests/pane.rs","test":"resize_at_the_bottom"}] | covered | pass | 6 |
| A resize with a time divider as the top row | [{"file":"crates/mu-tui/tests/pane.rs","test":"a_resize_with_a_time_divider_at_the_top"}] | covered | pass | 6 |
| A resize that shows the newest line | [{"file":"crates/mu-tui/tests/pane.rs","test":"resize_that_shows_the_bottom_follows_new_lines"}] | covered | pass | 6 |
| Another scheme | [{"file":"crates/mu-tui/tests/links.rs","test":"another_scheme"}] | covered | pass | 6 |
| A letter outside ASCII | [{"file":"crates/mu-tui/tests/links.rs","test":"a_letter_outside_ascii"}] | covered | pass | 6 |
| A control character in a URL | [{"file":"crates/mu-tui/tests/links.rs","test":"a_control_character_in_a_url"}] | covered | pass | 6 |
| A hidden character in a URL | [{"file":"crates/mu-tui/tests/links.rs","test":"a_hidden_character_in_a_url"}] | covered | pass | 6 |
| A link of the game | [{"file":"crates/mu-tui/tests/links.rs","test":"a_link_of_the_game"}] | covered | pass | 6 |
| The longest link | [{"file":"crates/mu-tui/tests/links.rs","test":"the_longest_link"}] | covered | pass | 6 |
| A URL at the end of the searched text | [{"file":"crates/mu-tui/tests/links.rs","test":"a_url_at_the_end_of_the_searched_text"}] | covered | pass | 6 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-tui --test pane --test links --locked` (round 6)
- exit 0: `cargo nextest run -p mu-model -p mu-cli --test layout_writes --test client --locked -E 'test(/a_choice_that_waits|a_save_that_waits|a_choice_in_between|another_content|a_taken_name_is_replaced|a_layout_that_changed_after/)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor --locked` (round 6)
- exit 0: `openspec validate spec-client-panes --strict` (round 6)
- exit 0: `mise run check` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=ctrl_u_deletes_to_the_start_of_the_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=ctrl_u_at_the_start_of_a_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=undo_and_redo)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=ctrl_r_brings_back_no_undone_edit)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_taken_name_is_replaced_by_the_same_change)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=another_content_asks_again)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_choice_in_between_asks_again)'` (round 6)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_layout_that_changed_after_the_warning_stays)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_choice_that_waits_at_the_warning_asks_again)'` (round 6)
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_save_that_waits_at_the_warning_does_not_count)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=narrower_pane_keeps_the_top_line)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=resize_at_the_bottom)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=a_resize_with_a_time_divider_at_the_top)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=resize_that_shows_the_bottom_follows_new_lines)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=another_scheme)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_letter_outside_ascii)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_control_character_in_a_url)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_hidden_character_in_a_url)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_link_of_the_game)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=the_longest_link)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_url_at_the_end_of_the_searched_text)'` (round 6)
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=ctrl_u_with_a_selection)'` (round 6)

## Dropped

None.

## Lens notes

- verify: The Migration line of the REMOVED block in specs/input-editor/spec.md says that the new requirement holds the same text and the same scenarios. That is no longer exact: the text on Ctrl+U changed, and the scenario "Ctrl+U with a selection" is new. The archive drops the line, so no finding.
- verify: tasks.md holds no read check, and the prompt names no unnamed files. No task is open.
- verify: unlisted-edge: the command layout-next asks for the names first and makes its choice when they come (client-model, 'The next layout starts at the key press'). If the warning and the repeated save both come before the names, that choice does not count yet, and the repeated save replaces the layout.
- verify: The new model tests feed each answer of the server in a fixed order, so they hold no wait that can race.
- verify: unlisted-edge: a URL that ends exactly at byte 8,192 of a longer line gets no link, also when a space follows it. The limit does not cut that URL. No sentence of the requirement states a result for it.
- verify: The defects of R-9 and R-11 are gone: `resize_at_the_bottom` now draws 2 rows, and the line wraps to 3 rows at 20 columns.
- verify: The changed tests of `layout_writes.rs` and `editor.rs`, and the decisions D2 and D3, belong to the requirements of the other batches. This batch did not judge them.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"breaking proposal.md - the change removes The editing keys follow readline and proposal.md marks nothing BREAKING"] | resolved | resolved in round 2 from fixed f4b70ae99df9e6c6b7942f48f0c89a5ecbf94bc2 | 1 |  |  | spec_check.py: breaking proposal.md - the change removes The editing keys follow readline and proposal.md marks nothing BREAKING |
| R-2 | 2 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/output-pane/spec.md","Requirement: A resize keeps the top line"],"IF the top row is a time divider, THEN that time divider SHALL stay the top row."] | resolved | resolved in round 5 from fixed f60786c279a0d1ccf05ce2f319489c81571596fa | 2 |  | severity? should-fix 0.61 | The new sentence on the time divider is false when the pane grows until its newest line shows: the pane then goes to the bottom and the divider leaves the top row. With the pane of the new scenario and a new height of 8 rows, the top row is `4`, not the divider. The pane was scrolled back before the resize, so the sentence on a pane at the bottom does not except this case. |
| R-3 | 2 | 5 | should-fix | in-change | false-test | ["artifact",["design.md","D3: One test gets the second warning"],"A test of the built binary cannot hold the answer of the server back, so it cannot put the choice before the warning."] | resolved | resolved in round 5 from fixed f60786c279a0d1ccf05ce2f319489c81571596fa | 2 |  |  | D3 rejects a test of the built binary because it cannot hold the answer of the server back, but the test support has a relay that does so, and client.rs already uses it with the built client. The chosen model test has no layout file, so it does not decide the THEN line about laptop.toml. |
| R-4 | 2 | 5 | should-fix | in-change | false-test | ["artifact",["design.md","Context"],"One scenario has no test that decides all of its THEN lines."] | resolved | resolved in round 5 from fixed f60786c279a0d1ccf05ce2f319489c81571596fa | 2 |  |  | The design says that only one scenario lacks a test for all of its THEN lines. The test of "A choice in between" has the same gap: it stops at the second save, with no second refusal and no check that the warning comes again. No task closes it. |
| R-5 | 2 | 5 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Scenario: A choice in between"],"the layout `laptop` is as before, and the warning comes again"] | resolved | resolved in round 5 from fixed f60786c279a0d1ccf05ce2f319489c81571596fa | 2 |  |  | The scenario "A choice in between" says that the warning comes again, and its test stops at the second save. It feeds no second refusal and reads no second warning. This is the gap that task 1.2 closes for "A choice before the warning shows" only, so the design is wrong that one scenario alone has it. |
| R-6 | 2 | 5 | suggestion | in-change |  | ["artifact",["specs/layout-editing/spec.md","Requirement: The same save again replaces the layout"],"A choice that the user makes before the warning shows SHALL count as one between the two."] | resolved | resolved in round 5 from fixed f60786c279a0d1ccf05ce2f319489c81571596fa | 2 |  | severity? should-fix 0.72 | pap-3: The new sentence of the requirement has no lower bound. Read as written, a choice that the user made before the first save also counts as one between the two. In the code only a choice that still waits behind the refused save counts, so after an earlier choice the same change again replaces the layout.; ped-3: The delta says what a choice before the warning does, and is silent on a save before the warning. The code treats them differently: after `/block-hide tabs` and then `/block-hide statusline` before the answer, the refusal drops the second save and keeps the first for a confirmation. `/block-hide tabs` again then replaces the layout, although another save came between the two.; pap-4: Another save that the user makes before the warning shows does not count as one between the two: the refusal drops it, and the first save still waits for its confirmation. So the same change again replaces the layout. The requirement says that another save between the two asks again, and neither a scenario nor Not covered names this case.; ped-4: The new sentence gives only the late limit of the time in which a choice counts. A choice made just before the first save also comes before the warning, and the code does not count it: it goes to the server ahead of the save, so no choice waits at the refusal and the same change again replaces the layout. |
| R-7 | 3 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"validate specs/layout-editing/spec.md - WARNING: MODIFIED \\"The same save again replaces the layout\\": Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or sp"] | resolved | resolved in round 4 from fixed e048f7bbf70d8c770c405c455138ffdd62992c84 | 3 |  |  | spec_check.py: validate specs/layout-editing/spec.md - WARNING: MODIFIED "The same save again replaces the layout": Requirement text is very long (>500 characters). Move examples and edge cases into scenarios, or split it into separate requirements that each state one behavior. |
| R-8 | 5 | 6 | blocker | in-change | unmet-requirement | ["artifact",["specs/input-editor/spec.md","Requirement: The keys that delete and undo follow readline"],"Ctrl+U SHALL delete the text from the start of the line to the cursor."] |  | regressed from fixed 658492d2b0a6e054d536d687c89e31493a047321 | 5 |  | scope? beyond-scope 0.64; severity? should-fix 0.63 | The sentence on Ctrl+U is false when text is selected. The user types `one two`, presses Shift+Left 3 times and presses Ctrl+U. The sentence asks for `two`, because the cursor is after `one `. The client deletes the selection instead and leaves `one `. The comment of the action states this behavior, so the spec text is wrong and not the code. The delta copies the sentence from the main spec, and `Not covered` does not list the input. |
| R-9 | 5 | 6 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/pane.rs",157] | resolved | resolved in round 6 from fixed 658492d2b0a6e054d536d687c89e31493a047321 | 5 |  | severity? should-fix 0.66 | The test of "A resize at the bottom" passes also when a pane at the bottom does not stay there. At 20 columns the one line wraps to exactly 3 rows, and the pane is 3 rows high, so all rows fit. A pane that holds its old top row at the resize then shows the same 3 rows with `dog` last, and the check `all_fit` sends it to the bottom anyway. No other test resizes a pane at the bottom whose rows do not fit. |
| R-10 | 5 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The keys that delete and undo follow readline"] |  | regressed from fixed 658492d2b0a6e054d536d687c89e31493a047321 | 5 |  |  | the requirement 'The keys that delete and undo follow readline' is PARTIAL: All four scenarios hold and have a test that fails without the behavior. The sentence "Ctrl+U SHALL delete the text from the start of the line to the cursor." does not hold with a selection: `one two`, Shift+Left 3 times and Ctrl+U leaves `one `, and the sentence asks for `two`. See ver-1. |
| R-11 | 5 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A resize keeps the top line"] | resolved | resolved in round 6 from fixed 658492d2b0a6e054d536d687c89e31493a047321 | 5 |  |  | the requirement 'A resize keeps the top line' is PARTIAL: The code does all that the requirement states. The scenario "A resize at the bottom" has no test that fails without its behavior: in `resize_at_the_bottom` all 3 wrapped rows fit in the 3 rows of the pane, so a pane that holds its old top row also shows `dog` last. A pane height of 2 rows in that test closes the gap. See ver-1. |

## Reviewed files

| path | content | patch |
|---|---|---|
| crates/mu-model/tests/layout_writes.rs | 343f7ffbae9b08fe506c0a9f37f28d3e025da651 | sha256:372b054780698203a459629fb2065eaf201127dc37c0d8c6ee4f744ed5453359 |
| crates/mu-tui/tests/editor.rs | 78beb04dd80b3597d7782e7f70f93e9cb68da86b | sha256:edaa48339f4a2afcaf36896ccb24ca9e28a692c439476c7689978b65143ceaa5 |
| crates/mu-tui/tests/pane.rs | 279138c56cc44bf9e16b4f0fc2ebc574b9216d98 | sha256:8180befc3b34a292e77d18e3e5b067bdb78ae8ee101a4bac74d49f85d91073ae |
| openspec/changes/spec-client-panes/.openspec.yaml | 2c17bbcb00a5842c5dab410348bcdf0e23efe841 |  |
| openspec/changes/spec-client-panes/clarify.md | 5a519424dce3c885853c59cc9f7b00599d0861ae |  |
| openspec/changes/spec-client-panes/design.md | bf39d8bc9c3d83e98ca3f880c2f8b306872a3ee0 |  |
| openspec/changes/spec-client-panes/explore.md | b1cb1b6ab05647f6f7d8d577495fc9886e1efb03 |  |
| openspec/changes/spec-client-panes/proposal.md | 32f612fa867bd5cc159f6d7b7bc103c094953a79 |  |
| openspec/changes/spec-client-panes/specs/input-editor/spec.md | e9ba593b0644ca4018f0cb1ff1b1644b2ce25a35 |  |
| openspec/changes/spec-client-panes/specs/layout-editing/spec.md | aa13ad2525a7e7c800d68e146000e66bd721130c |  |
| openspec/changes/spec-client-panes/specs/output-pane/spec.md | 0b5750f657deaf24ea29f25f4614f3eef4cdf0df |  |
| openspec/changes/spec-client-panes/tasks.md | sha256:c28d93f032c83ed4336af83e8fe979ee505e83c2502275da5c04fd32f3fe2e6f |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-30)

Verdict approve at head e048f7bbf70d8c770c405c455138ffdd62992c84.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
