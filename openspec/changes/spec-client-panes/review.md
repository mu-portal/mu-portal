---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-30T17:02:07+00:00
head: 60026430c3241d52e541d1949c3c413808d0b165
round: 8
next_id: 20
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
| R-18 | verify | blocker | in-change | The sentence on a setting that removes the top time divider is false when the rows below it then fit in the pane: the pane goes to the bottom instead. Example: a pane 3 rows high holds the lines `1` to `9`, and `8` and `9` each have a time divider with only a date. After a scroll back by one row, the rows are the divider of `8`, `8` and the divider of `9`. With `date = false`, `8` and `9` fit, so the pane shows `7`, `8` and `9`. The top row is `7`, and the sentence asks for `8`. The delta excepts this case for a resize only. | specs/output-pane/spec.md > Requirement: A time divider scrolls as a row and counts as no line — "IF a setting then removes it, THEN the first row of its line SHALL be the top row." | Change the sentence in the delta, because the code decides what is true: IF a setting then removes it, THEN the first row of its line SHALL be the top row, unless all rows from that row to the newest line then fit in the pane. The pane then goes to the bottom. Add a scenario with the example of the claim and a test for it. Change no code. |  | severity? should-fix 0.68 | unmet-requirement |
| R-19 | verify | blocker | in-change | the requirement 'A time divider scrolls as a row and counts as no line' is PARTIAL: All seven scenarios hold and have a test that fails without the behavior. One sentence does not hold: "IF a setting then removes it, THEN the first row of its line SHALL be the top row." Input: a pane 3 rows high with the lines `1` to `9`, where `8` and `9` each have a time divider with only a date, scrolled back by one row, so the divider of `8` is at the top. With `date = false`, the pane goes to the bottom and the top row is `7`, not `8`. The text is wrong and not the code. See ver-1. | review > requirement — "A time divider scrolls as a row and counts as no line" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |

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
| 7 | implementation | pass | 5d9c459b795ba6add728f924869a2eb3b1d4e962 | 0fd83e04d193e9ff6a84593cc9e9a59677937fed363d68061d4c6ef847a749c8 | 85f86c074079 | approve | 0 | 0 | 0 | 2 |  |
| 8 | implementation | pass | 60026430c3241d52e541d1949c3c413808d0b165 | a06a87f7d4ff45158cad0e5109b7f291479091a5d28958298f223636cbb82b00 | 8e2eeb0b025e | changes-requested | 2 | 0 | 0 | 0 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The keys that delete and undo follow readline | MET | crates/mu-tui/src/update.rs:1653 — "Action::DeleteToLineStart if textarea.cursor().1 > 0 => {"; crates/mu-tui/src/update.rs:1654 — "textarea.delete_line_by_head();"; crates/mu-tui/src/update.rs:981 — "model.pose().textarea().undo();"; crates/mu-tui/src/update.rs:987 — "model.pose().textarea().redo();"; crates/mu-tui/src/update.rs:1608 — "open_history_search(model);"; crates/mu-config/src/default-keys.toml:32 — ""ctrl+r" = "history-search""; crates/mu-tui/tests/editor.rs:345 — "assert_eq!(app.input(), "two");"; crates/mu-tui/tests/editor.rs:354 — "assert_eq!(app.input(), "one\\ntwo");"; crates/mu-tui/tests/editor.rs:365 — "assert_eq!(app.input(), "one ");"; crates/mu-tui/tests/editor.rs:374 — "assert_eq!(app.input(), "one two");"; crates/mu-tui/tests/editor.rs:385 — "assert_eq!(app.input(), "one");"; crates/mu-tui/tests/editor.rs:400 — "assert_eq!((app.modal().is_none(), app.input()), (true, String::new()));" |  | 8 |
| The same save again replaces the layout | MET | crates/mu-model/src/state/layout_writes.rs:142 — ".filter(\|last\| last.name == name && last.layout == layout && last.then == then);"; crates/mu-model/src/state/layout_writes.rs:174 — "self.refused = None;"; crates/mu-server/src/store.rs:1897 — "(Some(base), Some(found)) if *base != found => Some(ConflictKind::Changed(found)),"; crates/mu-cli/tests/client.rs:2975 — "assert_eq!(place_of(config.path(), "laptop"), NO_TABS);"; crates/mu-cli/tests/client.rs:2996 — "assert_eq!(place_of(config.path(), "laptop"), other);"; crates/mu-model/tests/layout_writes.rs:553 — "assert_eq!(asked(&rig), [save("laptop", NO_STATUSLINE, "")]);"; crates/mu-model/tests/layout_writes.rs:593 — "assert_eq!(warnings(&rig), [LAPTOP_EXISTS; 2]);" |  | 8 |
| Before the warning, a choice counts and a save does not | MET | crates/mu-model/src/state/layout_writes.rs:207 — "if save.start == Start::Shown \|\| self.waiting.iter().any(chosen) {"; crates/mu-model/src/server.rs:691 — "self.writes.drop_saves();"; crates/mu-model/src/server.rs:714 — "self.writes.await_confirmation(save, existing);"; crates/mu-model/tests/layout_writes.rs:606 — "assert_eq!(asked(&rig), [save("laptop", NO_TABS, "v9")]);"; crates/mu-model/tests/layout_writes.rs:621 — "assert_eq!(asked(&rig), [save("laptop", NO_TABS, "")]);"; crates/mu-model/tests/layout_writes.rs:623 — "assert_eq!(warnings(&rig), [LAPTOP_EXISTS; 2]);" |  | 8 |
| A resize keeps the top line | MET | crates/mu-tui/src/pane.rs:793 — "LineRow::Text(row) => byte >= row.start && byte < row.end,"; crates/mu-tui/src/pane.rs:792 — "LineRow::Divider => anchor.on_divider,"; crates/mu-tui/src/pane.rs:1154 — "if bottom \|\| Self::all_fit(state, full) {"; crates/mu-tui/tests/pane.rs:150 — "assert_eq!(rows(&render(&mut pane, 20, 5))[0], "line 50");"; crates/mu-tui/tests/pane.rs:158 — "assert_eq!(shown.last().unwrap(), "dog");"; crates/mu-tui/tests/pane.rs:784 — "assert_eq!(rows(&render(&mut pane, 20, 5)), ["6", "7", "8", "9", "10"]);"; crates/mu-tui/tests/pane.rs:1327 — "["── Sat 26 Dec", "5", "6", "7"]" |  | 8 |
| Only a safe URL is a link | MET | crates/mu-model/src/links.rs:26 — "let safe = matches!(url.scheme(), "http" \| "https")"; crates/mu-model/src/links.rs:27 — "&& url.as_str().len() <= TARGET_MAX"; crates/mu-config/src/urls.rs:24 — ".take_while(move \|range\| !is_cut \|\| start[range.end..].contains(ends_a_url))"; crates/mu-tui/tests/links.rs:435 — "assert_eq!(shown(80, 1, &[line]).urls(0), []);"; crates/mu-tui/tests/links.rs:442 — "assert_eq!(screen.urls(0), [pair(url, "https://example.com/caf%C3%A9")]);"; crates/mu-tui/tests/links.rs:451 — "assert_eq!(screen.urls(1), []);"; crates/mu-tui/tests/links.rs:458 — "assert_eq!(screen.urls(0), []);"; crates/mu-tui/tests/links.rs:516 — "assert_eq!(screen.all_urls(), []);"; crates/mu-tui/tests/links.rs:523 — "assert_eq!(screen.all_urls(), [pair(url, url)]);"; crates/mu-tui/tests/links.rs:531 — "assert_eq!((shown, screen.all_urls()), (true, vec![]));" |  | 8 |
| A time divider scrolls as a row and counts as no line | PARTIAL | crates/mu-tui/src/pane.rs:611 — "divider.into_iter().chain(rows).collect()"; crates/mu-tui/src/pane.rs:1154 — "if bottom \|\| Self::all_fit(state, full) {"; crates/mu-tui/tests/pane.rs:1336 — "assert_eq!(rows(&render(&mut pane, 20, 3)), [DATE_ROW, "5", "6"]);"; crates/mu-tui/tests/app.rs:11124 — "assert_eq!(top_row(&mut app), "22");" | All seven scenarios hold and have a test that fails without the behavior. One sentence does not hold: "IF a setting then removes it, THEN the first row of its line SHALL be the top row." Input: a pane 3 rows high with the lines `1` to `9`, where `8` and `9` each have a time divider with only a date, scrolled back by one row, so the divider of `8` is at the top. With `date = false`, the pane goes to the bottom and the top row is `7`, not `8`. The text is wrong and not the code. See ver-1. | 8 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Ctrl+U deletes to the start of the line | [{"file":"crates/mu-tui/tests/editor.rs","test":"ctrl_u_deletes_to_the_start_of_the_line"}] | covered | pass | 8 |
| Ctrl+U at the start of a line | [{"file":"crates/mu-tui/tests/editor.rs","test":"ctrl_u_at_the_start_of_a_line"}] | covered | pass | 8 |
| Ctrl+U with a selection | [{"file":"crates/mu-tui/tests/editor.rs","test":"ctrl_u_with_a_selection"}] | covered | pass | 8 |
| Ctrl+U with a selection that ends at the start of the line | [{"file":"crates/mu-tui/tests/editor.rs","test":"ctrl_u_with_a_selection_to_the_start_of_the_line"}] | covered | pass | 8 |
| Undo and redo | [{"file":"crates/mu-tui/tests/editor.rs","test":"undo_and_redo"}] | covered | pass | 8 |
| Ctrl+R brings back no undone edit | [{"file":"crates/mu-tui/tests/editor.rs","test":"ctrl_r_brings_back_no_undone_edit"}] | covered | pass | 8 |
| The same change again | [{"file":"crates/mu-cli/tests/client.rs","test":"a_taken_name_is_replaced_by_the_same_change"}] | covered | pass | 8 |
| The same name with another content | [{"file":"crates/mu-model/tests/layout_writes.rs","test":"another_content_asks_again"},{"file":"crates/mu-cli/tests/client.rs","test":"a_taken_name_is_replaced_by_the_same_change"}] | covered | pass | 8 |
| A choice in between | [{"file":"crates/mu-model/tests/layout_writes.rs","test":"a_choice_in_between_asks_again"},{"file":"crates/mu-cli/tests/client.rs","test":"a_taken_name_is_replaced_by_the_same_change"}] | covered | pass | 8 |
| The layout changed after the warning | [{"file":"crates/mu-cli/tests/client.rs","test":"a_layout_that_changed_after_the_warning_stays"}] | covered | pass | 8 |
| A choice before the warning shows | [{"file":"crates/mu-model/tests/layout_writes.rs","test":"a_choice_that_waits_at_the_warning_asks_again"},{"file":"crates/mu-cli/tests/client.rs","test":"a_taken_name_is_replaced_by_the_same_change"}] | covered | pass | 8 |
| A save before the warning shows | [{"file":"crates/mu-model/tests/layout_writes.rs","test":"a_save_that_waits_at_the_warning_does_not_count"},{"file":"crates/mu-cli/tests/client.rs","test":"a_taken_name_is_replaced_by_the_same_change"}] | covered | pass | 8 |
| A narrower pane | [{"file":"crates/mu-tui/tests/pane.rs","test":"narrower_pane_keeps_the_top_line"}] | covered | pass | 8 |
| A resize at the bottom | [{"file":"crates/mu-tui/tests/pane.rs","test":"resize_at_the_bottom"}] | covered | pass | 8 |
| A resize with a time divider as the top row | [{"file":"crates/mu-tui/tests/pane.rs","test":"a_resize_with_a_time_divider_at_the_top"}] | covered | pass | 8 |
| A resize that shows the newest line | [{"file":"crates/mu-tui/tests/pane.rs","test":"resize_that_shows_the_bottom_follows_new_lines"}] | covered | pass | 8 |
| Another scheme | [{"file":"crates/mu-tui/tests/links.rs","test":"another_scheme"}] | covered | pass | 8 |
| A letter outside ASCII | [{"file":"crates/mu-tui/tests/links.rs","test":"a_letter_outside_ascii"}] | covered | pass | 8 |
| A control character in a URL | [{"file":"crates/mu-tui/tests/links.rs","test":"a_control_character_in_a_url"}] | covered | pass | 8 |
| A hidden character in a URL | [{"file":"crates/mu-tui/tests/links.rs","test":"a_hidden_character_in_a_url"}] | covered | pass | 8 |
| A link of the game | [{"file":"crates/mu-tui/tests/links.rs","test":"a_link_of_the_game"}] | covered | pass | 8 |
| The longest link | [{"file":"crates/mu-tui/tests/links.rs","test":"the_longest_link"}] | covered | pass | 8 |
| A URL at the end of the searched text | [{"file":"crates/mu-tui/tests/links.rs","test":"a_url_at_the_end_of_the_searched_text"}] | covered | pass | 8 |
| Scroll by one row onto a time divider | [{"file":"crates/mu-tui/tests/pane.rs","test":"scroll_by_one_row_onto_a_time_divider"}] | covered | pass | 8 |
| A resize with a time divider at the top | [{"file":"crates/mu-tui/tests/pane.rs","test":"a_resize_with_a_time_divider_at_the_top"}] | covered | pass | 8 |
| New lines with a time divider at the top | [{"file":"crates/mu-tui/tests/pane.rs","test":"new_lines_with_a_time_divider_at_the_top"}] | covered | pass | 8 |
| The oldest line has a time divider | [{"file":"crates/mu-tui/tests/pane.rs","test":"the_oldest_line_has_a_time_divider"}] | covered | pass | 8 |
| A time divider that takes the last free row | [{"file":"crates/mu-tui/tests/pane.rs","test":"a_time_divider_that_takes_the_last_free_row"}] | covered | pass | 8 |
| The scroll bar counts lines | [{"file":"crates/mu-tui/tests/pane.rs","test":"the_scroll_bar_counts_lines"}] | covered | pass | 8 |
| The setting goes off with a time divider at the top | [{"file":"crates/mu-tui/tests/app.rs","test":"the_setting_goes_off_with_a_time_divider_at_the_top"}] | covered | pass | 8 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-tui --test pane --test links --locked` (round 8)
- exit 0: `cargo nextest run -p mu-model -p mu-cli --test layout_writes --test client --locked -E 'test(/a_choice_that_waits|a_save_that_waits|a_choice_in_between|another_content|a_taken_name_is_replaced|a_layout_that_changed_after/)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test editor --locked` (round 8)
- exit 0: `openspec validate spec-client-panes --strict` (round 8)
- exit 0: `mise run check` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=ctrl_u_deletes_to_the_start_of_the_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=ctrl_u_at_the_start_of_a_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=undo_and_redo)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=ctrl_r_brings_back_no_undone_edit)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_taken_name_is_replaced_by_the_same_change)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=another_content_asks_again)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_choice_in_between_asks_again)'` (round 8)
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_layout_that_changed_after_the_warning_stays)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_choice_that_waits_at_the_warning_asks_again)'` (round 8)
- exit 0: `cargo nextest run -p mu-model --test layout_writes --locked -E 'test(=a_save_that_waits_at_the_warning_does_not_count)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=narrower_pane_keeps_the_top_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=resize_at_the_bottom)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=a_resize_with_a_time_divider_at_the_top)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=resize_that_shows_the_bottom_follows_new_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=another_scheme)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_letter_outside_ascii)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_control_character_in_a_url)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_hidden_character_in_a_url)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_link_of_the_game)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=the_longest_link)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test links --locked -E 'test(=a_url_at_the_end_of_the_searched_text)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=ctrl_u_with_a_selection)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test editor --locked -E 'test(=ctrl_u_with_a_selection_to_the_start_of_the_line)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E 'test(=the_setting_goes_off_with_a_time_divider_at_the_top)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=scroll_by_one_row_onto_a_time_divider)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=new_lines_with_a_time_divider_at_the_top)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=the_oldest_line_has_a_time_divider)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=a_time_divider_that_takes_the_last_free_row)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=the_scroll_bar_counts_lines)'` (round 8)
- exit 0: `cargo nextest run -p mu-tui --test pane --locked -E 'test(=the_line_under_the_top_time_divider_goes)'` (round 8)

## Dropped

None.

## Lens notes

- verify: Task 1.1 names the test `a_scroll_by_one_row_onto_a_time_divider`, but the test in crates/mu-tui/tests/pane.rs line 1296 is `scroll_by_one_row_onto_a_time_divider`. The run of line 30 uses the right name, so no proof is lost.
- verify: tasks.md holds no read check, and the prompt names no unnamed files.
- verify: With no current world, Ctrl+R opens nothing. The spec history-search states that exception, and the sentence on Ctrl+R is unchanged from the main spec, so it lowers no grade.
- verify: The changed tests of layout_writes.rs feed the core in one thread with no wait, so no wait needs a check there.
- verify: The code follows D1 and D3 for the two requirements of this batch. The diff changes no file under a src directory.
- verify: Task 1.1 names the test `a_scroll_by_one_row_onto_a_time_divider`. The test at head is `scroll_by_one_row_onto_a_time_divider`, and run 30 ran it under that name.
- verify: New lines can drop the line under a top time divider at the capacity of the pane. The divider then goes too, and the main spec requirement `The pane drops its oldest lines` states the new scroll position. This lowers no grade.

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
| R-8 | 5 | 7 | blocker | in-change | unmet-requirement | ["artifact",["specs/input-editor/spec.md","Requirement: The keys that delete and undo follow readline"],"Ctrl+U SHALL delete the text from the start of the line to the cursor."] | resolved | resolved in round 7 from fixed 5d9c459b795ba6add728f924869a2eb3b1d4e962 | 6 |  | scope? beyond-scope 0.64; severity? should-fix 0.63 | The sentence on Ctrl+U is false when text is selected. The user types `one two`, presses Shift+Left 3 times and presses Ctrl+U. The sentence asks for `two`, because the cursor is after `one `. The client deletes the selection instead and leaves `one `. The comment of the action states this behavior, so the spec text is wrong and not the code. The delta copies the sentence from the main spec, and `Not covered` does not list the input. |
| R-9 | 5 | 6 | blocker | in-change | false-test | ["path","crates/mu-tui/tests/pane.rs",157] | resolved | resolved in round 6 from fixed 658492d2b0a6e054d536d687c89e31493a047321 | 5 |  | severity? should-fix 0.66 | The test of "A resize at the bottom" passes also when a pane at the bottom does not stay there. At 20 columns the one line wraps to exactly 3 rows, and the pane is 3 rows high, so all rows fit. A pane that holds its old top row at the resize then shows the same 3 rows with `dog` last, and the check `all_fit` sends it to the bottom anyway. No other test resizes a pane at the bottom whose rows do not fit. |
| R-10 | 5 | 7 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"The keys that delete and undo follow readline"] | resolved | resolved in round 7 from fixed 5d9c459b795ba6add728f924869a2eb3b1d4e962 | 6 |  |  | the requirement 'The keys that delete and undo follow readline' is PARTIAL: All four scenarios hold and have a test that fails without the behavior. The sentence "Ctrl+U SHALL delete the text from the start of the line to the cursor." does not hold with a selection: `one two`, Shift+Left 3 times and Ctrl+U leaves `one `, and the sentence asks for `two`. See ver-1. |
| R-11 | 5 | 6 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A resize keeps the top line"] | resolved | resolved in round 6 from fixed 658492d2b0a6e054d536d687c89e31493a047321 | 5 |  |  | the requirement 'A resize keeps the top line' is PARTIAL: The code does all that the requirement states. The scenario "A resize at the bottom" has no test that fails without its behavior: in `resize_at_the_bottom` all 3 wrapped rows fit in the 3 rows of the pane, so a pane that holds its old top row also shows `dog` last. A pane height of 2 rows in that test closes the gap. See ver-1. |
| R-18 | 8 | 8 | blocker | in-change | unmet-requirement | ["artifact",["specs/output-pane/spec.md","Requirement: A time divider scrolls as a row and counts as no line"],"IF a setting then removes it, THEN the first row of its line SHALL be the top row."] | fixed | 445a040b5321ef3769b7464e11320a83d23444fa | 8 |  | severity? should-fix 0.68 | The sentence on a setting that removes the top time divider is false when the rows below it then fit in the pane: the pane goes to the bottom instead. Example: a pane 3 rows high holds the lines `1` to `9`, and `8` and `9` each have a time divider with only a date. After a scroll back by one row, the rows are the divider of `8`, `8` and the divider of `9`. With `date = false`, `8` and `9` fit, so the pane shows `7`, `8` and `9`. The top row is `7`, and the sentence asks for `8`. The delta excepts this case for a resize only. |
| R-19 | 8 | 8 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A time divider scrolls as a row and counts as no line"] | fixed | 445a040b5321ef3769b7464e11320a83d23444fa | 8 |  |  | the requirement 'A time divider scrolls as a row and counts as no line' is PARTIAL: All seven scenarios hold and have a test that fails without the behavior. One sentence does not hold: "IF a setting then removes it, THEN the first row of its line SHALL be the top row." Input: a pane 3 rows high with the lines `1` to `9`, where `8` and `9` each have a time divider with only a date, scrolled back by one row, so the divider of `8` is at the top. With `date = false`, the pane goes to the bottom and the top row is `7`, not `8`. The text is wrong and not the code. See ver-1. |

## Reviewed files

| path | content | patch |
|---|---|---|
| crates/mu-model/tests/layout_writes.rs | 343f7ffbae9b08fe506c0a9f37f28d3e025da651 | sha256:372b054780698203a459629fb2065eaf201127dc37c0d8c6ee4f744ed5453359 |
| crates/mu-tui/tests/editor.rs | 23bc6f19fffddac265e35c9098c5dc9e3dfb312c | sha256:26f672418a73db0d2b23eda74337f5f6521283ca60b32419ba2e9af9525b8928 |
| crates/mu-tui/tests/pane.rs | 279138c56cc44bf9e16b4f0fc2ebc574b9216d98 | sha256:8180befc3b34a292e77d18e3e5b067bdb78ae8ee101a4bac74d49f85d91073ae |
| openspec/changes/spec-client-panes/.openspec.yaml | 2c17bbcb00a5842c5dab410348bcdf0e23efe841 |  |
| openspec/changes/spec-client-panes/clarify.md | 5a519424dce3c885853c59cc9f7b00599d0861ae |  |
| openspec/changes/spec-client-panes/design.md | 8c762e55f759fee0be066738938d7fb331b6159e |  |
| openspec/changes/spec-client-panes/explore.md | 2a0df2f629cde0561464a8a48575a51ab9524aa5 |  |
| openspec/changes/spec-client-panes/proposal.md | 2fdfeae66d611b833aa0dd01956054f96c468a3a |  |
| openspec/changes/spec-client-panes/specs/input-editor/spec.md | 079976e35e3bfbce96073260e8adf9aa3d649e4e |  |
| openspec/changes/spec-client-panes/specs/layout-editing/spec.md | aa13ad2525a7e7c800d68e146000e66bd721130c |  |
| openspec/changes/spec-client-panes/specs/output-pane/spec.md | b02da9e1c1ace8f4daee0faa17f73ef02bd7bbb1 |  |
| openspec/changes/spec-client-panes/tasks.md | sha256:b68eac582c763dd88b470d0668a403f8b8282e7f3020f55193247b19512dab27 |  |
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
