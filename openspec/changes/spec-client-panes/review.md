---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-30T16:26:26+00:00
head: cb2e4aa428a103bc5c9c516936297c7fac85eec8
round: 5
next_id: 12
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
| R-8 | verify | blocker | in-change | The sentence on Ctrl+U is false when text is selected. The user types `one two`, presses Shift+Left 3 times and presses Ctrl+U. The sentence asks for `two`, because the cursor is after `one `. The client deletes the selection instead and leaves `one `. The comment of the action states this behavior, so the spec text is wrong and not the code. The delta copies the sentence from the main spec, and `Not covered` does not list the input. | specs/input-editor/spec.md > Requirement: The keys that delete and undo follow readline — "Ctrl+U SHALL delete the text from the start of the line to the cursor." | With the yes of the owner, limit the sentence to an editor with no selection and state that Ctrl+U with a selection deletes the selection, with a scenario and a small test in crates/mu-tui/tests/editor.rs. Or list Ctrl+U with a selection under `## Not covered` of design.md. Do not change the code. |  | severity? should-fix 0.82 | unmet-requirement |
| R-9 | verify | blocker | in-change | The test of "A resize at the bottom" passes also when a pane at the bottom does not stay there. At 20 columns the one line wraps to exactly 3 rows, and the pane is 3 rows high, so all rows fit. A pane that holds its old top row at the resize then shows the same 3 rows with `dog` last, and the check `all_fit` sends it to the bottom anyway. No other test resizes a pane at the bottom whose rows do not fit. | crates/mu-tui/tests/pane.rs:157 — "let shown = rows(&render(&mut pane, 20, 3));" | In `resize_at_the_bottom`, make both renders 2 rows high. At 40 columns the line then fits in 2 rows. At 20 columns it takes 3 rows, so a pane that holds its top row ends in `jumps over the lazy`, and only a pane at the bottom ends in `dog`. |  | severity? should-fix 0.66 | false-test |
| R-10 | verify | blocker | in-change | the requirement 'The keys that delete and undo follow readline' is PARTIAL: All four scenarios hold and have a test that fails without the behavior. The sentence "Ctrl+U SHALL delete the text from the start of the line to the cursor." does not hold with a selection: `one two`, Shift+Left 3 times and Ctrl+U leaves `one `, and the sentence asks for `two`. See ver-1. | review > requirement — "The keys that delete and undo follow readline" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-11 | verify | blocker | in-change | the requirement 'A resize keeps the top line' is PARTIAL: The code does all that the requirement states. The scenario "A resize at the bottom" has no test that fails without its behavior: in `resize_at_the_bottom` all 3 wrapped rows fit in the 3 rows of the pane, so a pane that holds its old top row also shows `dog` last. A pane height of 2 rows in that test closes the gap. See ver-1. | review > requirement — "A resize keeps the top line" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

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

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The keys that delete and undo follow readline | PARTIAL | crates/mu-config/src/default-keys.toml:22 — ""ctrl+u" = "editor-delete-to-start""; crates/mu-tui/src/update.rs:1653 — "Action::DeleteToLineStart if textarea.cursor().1 > 0 => {"; crates/mu-tui/src/update.rs:981 — "model.pose().textarea().undo();"; crates/mu-tui/src/update.rs:987 — "model.pose().textarea().redo();"; crates/mu-tui/src/update.rs:1608 — "open_history_search(model);"; crates/mu-tui/tests/editor.rs:345 — "assert_eq!(app.input(), "two");"; crates/mu-tui/tests/editor.rs:354 — "assert_eq!(app.input(), "one\\ntwo");"; crates/mu-tui/tests/editor.rs:365 — "assert_eq!(app.input(), "one");"; crates/mu-tui/tests/editor.rs:377 — "Some(mu_tui::modal::ModalKind::History)"; crates/mu-tui/tests/editor.rs:380 — "assert_eq!((app.modal().is_none(), app.input()), (true, String::new()));" | All four scenarios hold and have a test that fails without the behavior. The sentence "Ctrl+U SHALL delete the text from the start of the line to the cursor." does not hold with a selection: `one two`, Shift+Left 3 times and Ctrl+U leaves `one `, and the sentence asks for `two`. See ver-1. | 5 |
| The same save again replaces the layout | MET | crates/mu-model/src/state/layout_writes.rs:142 — ".filter(\|last\| last.name == name && last.layout == layout && last.then == then);"; crates/mu-model/src/state/layout_writes.rs:174 — "self.refused = None;"; crates/mu-server/src/store.rs:1897 — "(Some(base), Some(found)) if *base != found => Some(ConflictKind::Changed(found)),"; crates/mu-cli/tests/client.rs:2975 — "assert_eq!(place_of(config.path(), "laptop"), NO_TABS);"; crates/mu-cli/tests/client.rs:2996 — "assert_eq!(place_of(config.path(), "laptop"), other);"; crates/mu-model/tests/layout_writes.rs:555 — "assert_eq!(warnings(&rig), [LAPTOP_EXISTS; 2]);"; crates/mu-model/tests/layout_writes.rs:593 — "assert_eq!(warnings(&rig), [LAPTOP_EXISTS; 2]);" |  | 5 |
| Before the warning, a choice counts and a save does not | MET | crates/mu-model/src/state/layout_writes.rs:207 — "if save.start == Start::Shown \|\| self.waiting.iter().any(chosen) {"; crates/mu-model/src/server.rs:691 — "self.writes.drop_saves();"; crates/mu-server/src/store.rs:1896 — "(None, Some(found)) => Some(ConflictKind::Exists(found)),"; crates/mu-model/tests/layout_writes.rs:606 — "assert_eq!(asked(&rig), [save("laptop", NO_TABS, "v9")]);"; crates/mu-model/tests/layout_writes.rs:621 — "assert_eq!(asked(&rig), [save("laptop", NO_TABS, "")]);"; crates/mu-model/tests/layout_writes.rs:623 — "assert_eq!(warnings(&rig), [LAPTOP_EXISTS; 2]);" |  | 5 |
| A resize keeps the top line | PARTIAL | crates/mu-tui/src/pane.rs:792 — "LineRow::Divider => anchor.on_divider,"; crates/mu-tui/src/pane.rs:793 — "LineRow::Text(row) => byte >= row.start && byte < row.end,"; crates/mu-tui/src/pane.rs:1154 — "if bottom \|\| Self::all_fit(state, full) {"; crates/mu-tui/tests/pane.rs:150 — "assert_eq!(rows(&render(&mut pane, 20, 5))[0], "line 50");"; crates/mu-tui/tests/pane.rs:158 — "assert_eq!(shown.last().unwrap(), "dog");"; crates/mu-tui/tests/pane.rs:784 — "assert_eq!(rows(&render(&mut pane, 20, 5)), ["6", "7", "8", "9", "10"]);"; crates/mu-tui/tests/pane.rs:1327 — "["── Sat 26 Dec", "5", "6", "7"]" | The code does all that the requirement states. The scenario "A resize at the bottom" has no test that fails without its behavior: in `resize_at_the_bottom` all 3 wrapped rows fit in the 3 rows of the pane, so a pane that holds its old top row also shows `dog` last. A pane height of 2 rows in that test closes the gap. See ver-1. | 5 |
| Only a safe URL is a link | MET | crates/mu-model/src/links.rs:26 — "let safe = matches!(url.scheme(), "http" \| "https")"; crates/mu-model/src/links.rs:27 — "&& url.as_str().len() <= TARGET_MAX"; crates/mu-model/src/links.rs:59 — ".filter(\|range\| !text[range.end..].starts_with(is_lost))"; crates/mu-config/src/urls.rs:24 — ".take_while(move \|range\| !is_cut \|\| start[range.end..].contains(ends_a_url))"; crates/mu-tui/tests/links.rs:435 — "assert_eq!(shown(80, 1, &[line]).urls(0), []);"; crates/mu-tui/tests/links.rs:442 — "assert_eq!(screen.urls(0), [pair(url, "https://example.com/caf%C3%A9")]);"; crates/mu-tui/tests/links.rs:450 — "assert_eq!(screen.urls(0), [pair(&longest, &longest)]);"; crates/mu-tui/tests/links.rs:458 — "assert_eq!(screen.urls(0), []);"; crates/mu-tui/tests/links.rs:516 — "assert_eq!(screen.all_urls(), []);"; crates/mu-tui/tests/links.rs:523 — "assert_eq!(screen.all_urls(), [pair(url, url)]);"; crates/mu-tui/tests/links.rs:531 — "assert_eq!((shown, screen.all_urls()), (true, vec![]));" |  | 5 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Ctrl+U deletes to the start of the line | [{"file":"crates/mu-tui/tests/editor.rs","test":"ctrl_u_deletes_to_the_start_of_the_line"}] | covered | pass | 5 |
| Ctrl+U at the start of a line | [{"file":"crates/mu-tui/tests/editor.rs","test":"ctrl_u_at_the_start_of_a_line"}] | covered | pass | 5 |
| Undo and redo | [{"file":"crates/mu-tui/tests/editor.rs","test":"undo_and_redo"}] | covered | pass | 5 |
| Ctrl+R brings back no undone edit | [{"file":"crates/mu-tui/tests/editor.rs","test":"ctrl_r_brings_back_no_undone_edit"}] | covered | pass | 5 |
| The same change again | [{"file":"crates/mu-cli/tests/client.rs","test":"a_taken_name_is_replaced_by_the_same_change"}] | covered | pass | 5 |
| The same name with another content | [{"file":"crates/mu-model/tests/layout_writes.rs","test":"another_content_asks_again"},{"file":"crates/mu-cli/tests/client.rs","test":"a_taken_name_is_replaced_by_the_same_change"}] | covered | pass | 5 |
| A choice in between | [{"file":"crates/mu-model/tests/layout_writes.rs","test":"a_choice_in_between_asks_again"},{"file":"crates/mu-cli/tests/client.rs","test":"a_taken_name_is_replaced_by_the_same_change"}] | covered | pass | 5 |
| The layout changed after the warning | [{"file":"crates/mu-cli/tests/client.rs","test":"a_layout_that_changed_after_the_warning_stays"}] | covered | pass | 5 |
| A choice before the warning shows | [{"file":"crates/mu-model/tests/layout_writes.rs","test":"a_choice_that_waits_at_the_warning_asks_again"},{"file":"crates/mu-cli/tests/client.rs","test":"a_taken_name_is_replaced_by_the_same_change"}] | covered | pass | 5 |
| A save before the warning shows | [{"file":"crates/mu-model/tests/layout_writes.rs","test":"a_save_that_waits_at_the_warning_does_not_count"},{"file":"crates/mu-cli/tests/client.rs","test":"a_taken_name_is_replaced_by_the_same_change"}] | covered | pass | 5 |
| A narrower pane | [{"file":"crates/mu-tui/tests/pane.rs","test":"narrower_pane_keeps_the_top_line"}] | covered | pass | 5 |
| A resize at the bottom | [{"file":"crates/mu-tui/tests/pane.rs","test":"resize_at_the_bottom"}] | partial | pass | 5 |
| A resize with a time divider as the top row | [{"file":"crates/mu-tui/tests/pane.rs","test":"a_resize_with_a_time_divider_at_the_top"}] | covered | pass | 5 |
| A resize that shows the newest line | [{"file":"crates/mu-tui/tests/pane.rs","test":"resize_that_shows_the_bottom_follows_new_lines"}] | covered | pass | 5 |
| Another scheme | [{"file":"crates/mu-tui/tests/links.rs","test":"another_scheme"}] | covered | pass | 5 |
| A letter outside ASCII | [{"file":"crates/mu-tui/tests/links.rs","test":"a_letter_outside_ascii"}] | covered | pass | 5 |
| A control character in a URL | [{"file":"crates/mu-tui/tests/links.rs","test":"a_control_character_in_a_url"}] | covered | pass | 5 |
| A hidden character in a URL | [{"file":"crates/mu-tui/tests/links.rs","test":"a_hidden_character_in_a_url"}] | covered | pass | 5 |
| A link of the game | [{"file":"crates/mu-tui/tests/links.rs","test":"a_link_of_the_game"}] | covered | pass | 5 |
| The longest link | [{"file":"crates/mu-tui/tests/links.rs","test":"the_longest_link"}] | covered | pass | 5 |
| A URL at the end of the searched text | [{"file":"crates/mu-tui/tests/links.rs","test":"a_url_at_the_end_of_the_searched_text"}] | covered | pass | 5 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-tui --test pane --test links --locked` (round 5)
- exit 0: `cargo nextest run -p mu-model -p mu-cli --test layout_writes --test client --locked -E 'test(/a_choice_that_waits|a_save_that_waits|a_choice_in_between|another_content|a_taken_name_is_replaced|a_layout_that_changed_after/)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test editor --locked` (round 5)
- exit 0: `openspec validate spec-client-panes --strict` (round 5)
- exit 0: `mise run check` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=ctrl_u_deletes_to_the_start_of_the_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=ctrl_u_at_the_start_of_a_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=undo_and_redo)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=ctrl_r_brings_back_no_undone_edit)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_taken_name_is_replaced_by_the_same_change)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=another_content_asks_again)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_choice_in_between_asks_again)'` (round 5)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_layout_that_changed_after_the_warning_stays)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_choice_that_waits_at_the_warning_asks_again)'` (round 5)
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_save_that_waits_at_the_warning_does_not_count)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=narrower_pane_keeps_the_top_line)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=resize_at_the_bottom)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=a_resize_with_a_time_divider_at_the_top)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=resize_that_shows_the_bottom_follows_new_lines)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=another_scheme)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_letter_outside_ascii)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_control_character_in_a_url)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_hidden_character_in_a_url)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_link_of_the_game)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=the_longest_link)'` (round 5)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_url_at_the_end_of_the_searched_text)'` (round 5)

## Dropped

None.

## Lens notes

- verify: ver-1 comes from a reading of the code of the client and of the pinned library. No test presses Ctrl+U with a selection.
- verify: With no current world, Ctrl+R opens nothing. The requirement "Ctrl+R opens the history search" of the spec history-search states this exception, so it lowers no grade.
- verify: tasks.md holds no read check, and the prompt names no unnamed file. Each task of apply.json is done.
- verify: unlisted-edge: the user runs `layout-next` before the warning shows, and the server gives the names of the layouts only after the user repeated the save. The core makes the choice when the names come (client-model, "The next layout starts at the key press"), so the repeated save replaces the layout. No requirement of the batch gives a wrong result, because the choice comes after the second save.
- verify: The code holds for the whole requirement "A resize keeps the top line". Only the test of one scenario keeps it below MET.
- verify: Each scenario of a resize has a top row at the start of a line or on a time divider. No scenario and no test resizes a pane whose top row starts inside a wrapped line. The code of `row_index` handles it.
- verify: tasks.md has no read check, and the prompt has no `unnamed files:` line.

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
| R-8 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["specs/input-editor/spec.md","Requirement: The keys that delete and undo follow readline"],"Ctrl+U SHALL delete the text from the start of the line to the cursor."] |  |  |  |  | severity? should-fix 0.82 | The sentence on Ctrl+U is false when text is selected. The user types `one two`, presses Shift+Left 3 times and presses Ctrl+U. The sentence asks for `two`, because the cursor is after `one `. The client deletes the selection instead and leaves `one `. The comment of the action states this behavior, so the spec text is wrong and not the code. The delta copies the sentence from the main spec, and `Not covered` does not list the input. |
| R-9 | 5 | 5 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/pane.rs",157] |  |  |  |  | severity? should-fix 0.66 | The test of "A resize at the bottom" passes also when a pane at the bottom does not stay there. At 20 columns the one line wraps to exactly 3 rows, and the pane is 3 rows high, so all rows fit. A pane that holds its old top row at the resize then shows the same 3 rows with `dog` last, and the check `all_fit` sends it to the bottom anyway. No other test resizes a pane at the bottom whose rows do not fit. |
| R-10 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The keys that delete and undo follow readline"] |  |  |  |  |  | the requirement 'The keys that delete and undo follow readline' is PARTIAL: All four scenarios hold and have a test that fails without the behavior. The sentence "Ctrl+U SHALL delete the text from the start of the line to the cursor." does not hold with a selection: `one two`, Shift+Left 3 times and Ctrl+U leaves `one `, and the sentence asks for `two`. See ver-1. |
| R-11 | 5 | 5 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A resize keeps the top line"] |  |  |  |  |  | the requirement 'A resize keeps the top line' is PARTIAL: The code does all that the requirement states. The scenario "A resize at the bottom" has no test that fails without its behavior: in `resize_at_the_bottom` all 3 wrapped rows fit in the 3 rows of the pane, so a pane that holds its old top row also shows `dog` last. A pane height of 2 rows in that test closes the gap. See ver-1. |

## Reviewed files

| path | content | patch |
|---|---|---|
| crates/mu-model/tests/layout_writes.rs | 343f7ffbae9b08fe506c0a9f37f28d3e025da651 | sha256:372b054780698203a459629fb2065eaf201127dc37c0d8c6ee4f744ed5453359 |
| crates/mu-tui/tests/editor.rs | f9deb7a02f05003f14985ed2ac1f5918c4ae617e | sha256:d0d79da8d09b1a353b6c7d1db1110bfc29db98e68dcc15f24d94efe6e059f75a |
| crates/mu-tui/tests/pane.rs | 1cf42fb8de2fc8e98301cbd3c42466d632736467 | sha256:68f4f4884b529375f55ae875b9b11e3761521118457b2441d3e5bc913f3939a4 |
| openspec/changes/spec-client-panes/.openspec.yaml | 2c17bbcb00a5842c5dab410348bcdf0e23efe841 |  |
| openspec/changes/spec-client-panes/clarify.md | 5a519424dce3c885853c59cc9f7b00599d0861ae |  |
| openspec/changes/spec-client-panes/design.md | 6b0bfd92e4f1ec55a38eb80528be337908b5aee3 |  |
| openspec/changes/spec-client-panes/explore.md | b1cb1b6ab05647f6f7d8d577495fc9886e1efb03 |  |
| openspec/changes/spec-client-panes/proposal.md | 5d5877a12a8f84b8a86caab32fc6284e66f40767 |  |
| openspec/changes/spec-client-panes/specs/input-editor/spec.md | 7cf51b7bd9f44fd083240b44e6bae1d0f9e0b1fc |  |
| openspec/changes/spec-client-panes/specs/layout-editing/spec.md | aa13ad2525a7e7c800d68e146000e66bd721130c |  |
| openspec/changes/spec-client-panes/specs/output-pane/spec.md | 0b5750f657deaf24ea29f25f4614f3eef4cdf0df |  |
| openspec/changes/spec-client-panes/tasks.md | sha256:5e6f568be89b84630e999ba208b52c3248e354912e08e09f4089f1d5b0455b2b |  |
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
