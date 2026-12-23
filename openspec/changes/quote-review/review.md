---
verdict: approve-with-notes
phase: plan
reviewed_at: 2026-12-23T01:43:51+00:00
head: 957c4707738843437bbfb699056dbbc9aa928a58
round: 1
next_id: 6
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

- osr-plan-approach: Did the owner accept the recommendations of Q1 to Q4 of clarify.md? Its introduction reads the answer "just go ahead" as acceptance of each one, but Q5 quotes the full answer as "just go ahead, we'll deal with the merge conflicts if they arise", which can be about the merge conflict alone. The names header and footer and the rule of the escape table are marked hard in explore.md, and they change the built behaviour. The artifacts do not hold the message that the owner answered.

## Intent

| item | source | requirements |
|---|---|---|
| In the review step of a quote, a key removes the selected line from the quote. The issue suggests `search-mark` (Ctrl+T). | goal | A key drops a row in the review step; A drop selects a marked line; The review step closes with its last marked line; A key marks a line of the game; Enter in the review step sends the quote; Esc drops an open range and leaves the review step |
| A world can put one text before the lines of a quote and one text after them, as a start and an end marker. The issue suggests two fields in the table `[quote]`. | goal | The fields of the tables names and quote; The table quote sets how a world takes a quote; A later layer replaces a field of quote; The quote values of the built-in types; The header and the footer of a quote; ListWorlds gives the quote values of each world; A reload applies the quote values of a changed world; A quote can have a header and a footer; A header and a footer have limits; A quote says its counts before it goes; Enter in the review step sends the quote; The review step shows the header and the footer |
| In the review step of a quote, `search-mark` (Ctrl+T) drops the selected row from the quote. For a quoted line, its mark goes too. | what-changes | A key drops a row in the review step; A drop selects a marked line; The review step closes with its last marked line; A key marks a line of the game; Enter in the review step sends the quote; Esc drops an open range and leaves the review step |
| The table `[quote]` of a world gets the fields `header` and `footer`: one text that goes before the lines of a quote, and one text that goes after them. | what-changes | The fields of the tables names and quote; The table quote sets how a world takes a quote; A later layer replaces a field of quote; The quote values of the built-in types; The header and the footer of a quote; A quote can have a header and a footer; A header and a footer have limits; Enter in the review step sends the quote |
| The review step shows the header and the footer as rows, and its counts include them. | what-changes | The review step shows the header and the footer; A key opens the review step; The review step names what goes to the game; The review step moves with the selection; A quote says its counts before it goes |
| `ListWorlds` gives both texts to each client. | what-changes | ListWorlds gives the quote values of each world; A reload applies the quote values of a changed world |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-edges | should-fix | in-change | No planned test drops the newest marked line when no footer shows, which is the last row of the list and the default configuration. A drop that keeps the index then selects a place past the end, and SearchView::fit indexes the lines with it and panics. With a footer the kept index lands on the footer row, so the planned tests do not reach this case. | specs/search-view/spec.md > Scenario: The newest line with a footer — "the review step shows the lines `one` and `two` with the row of `two` selected" | Add the scenario `The newest line` under `A drop selects a marked line`: lines `one` and `two`, no header and no footer, `two` selected, Ctrl+T selects `one`. Plan its test in task 3.1 in crates/mu-tui/tests/search_view.rs, with a draw after the drop. In task 3.2, run the test of I3 for the four cases: no text, only a header, only a footer, and both. |  |  | wrong-behaviour |
| R-2 | plan-edges | should-fix | in-change | The spec guarantees that the review step shows a header and a footer whole and with their wrap, and a text can have 256 characters. Each planned scenario uses a text that fits in one row, so a cut text, or a second row without the style, passes every test. | specs/search-view/spec.md > Requirement: The review step shows the header and the footer — "each with its whole text, with its wrap and in the style of `modal-filter`" | Add a scenario with a header of 256 characters on a screen of 80 columns. Its THEN step says that the rows of the header hold the whole text with no `…`, that each of them has the style of `modal-filter`, and that the oldest marked line is selected. Plan its test in task 3.2, next to a_long_line_with_a_color. |  |  | wrong-behaviour |
| R-3 | plan-edges | should-fix | in-change | The limits of the core apply to each of the two texts and ask for a warning that names the reason. The planned scenario tests the length only on the header and the control character only on the footer, and it asserts no warning. A core that takes a footer of 257 characters or a header with a tab, or that names the wrong text, passes. | specs/line-quote/spec.md > Requirement: A header and a footer have limits — "the core SHALL NOT take the quote, and it SHALL give a warning that names the reason" | Extend the scenario to each text with 256 letters, 257 letters and a tab, and add to its THEN step that the warning names `header` or `footer`. Plan it as one table test in task 2.1 in crates/mu-model/tests/quote.rs. |  |  | wrong-behaviour |
| R-4 | plan-fit | should-fix | in-change | D1 and D4 write the header and footer rule (256 characters, no control character) in mu-core and again in mu-model, and not once in mu-config, which both use. In mu-model, D4 also names no shared check with the prefix. | design.md > D1: Two fields of the table `quote` — "`check_quote_prefix` becomes `check_quote_text`, which takes the name of the field and the most characters." | Follow the pattern of `ReplyForm` in mu-config: put the limits and one check of a quote text (length and control character) there. Let `check_quote_text` and `quote` in mu-model call it for the prefix, the header and the footer, with one `Refusal` variant per broken rule that takes the name of the text. Name this in D1, D4 and `## Reuse`. |  |  | drift |
| R-5 | plan-edges | suggestion | in-change | A drop can leave only marked lines that hold white space. The core then refuses the quote, so the plan has 0 lines and 0 sends while the review step still shows the header, the empty line and the footer. No scenario and no item of Not covered names this input. | crates/mu-model/src/quote.rs:180 — "if escaped.iter().all(\|(_, blank)\| *blank) {" | Add an item to `## Not covered` of design.md: after a drop that leaves only empty lines, the review step stays open with `0 lines` and `0 sends`, and Enter gives the warning `no line to send`. Or add that as a scenario. |  | severity? should-fix 0.66 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 957c4707738843437bbfb699056dbbc9aa928a58 | 2bbba44ed5c68a32363e7ec5c18fa98f9c95d4e04c313c0587b1d5b995f3c3cb | fa9da4d4f945 | approve-with-notes | 5 | 0 | 0 | 0 |  |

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

- plan-approach: docs/src/content/docs/architecture/server-and-clients.mdx line 69 lists the quote values that ListWorlds gives (the prefix, the escape table, the size limit and the wait). The list is incomplete after D2, and neither Impact, D10 nor a task names that page. It fits no category of this lens. The smallest fix is to add the page to D10 and to a documentation task.
- plan-approach: docs/src/content/docs/guides/configuration.md line 78 lists the content of the table quote outside the part Quotes of the log, which is the only part that D10 and task 1.3 name. Inside that part, line 554 says that mu world show prints the five values, and line 563 names the fields that no built-in type sets. Task 1.3 should cover all three lines.
- plan-approach: D6 names take_quote as the way of the ends to the plan. The send reads SearchView::quote in crates/mu-tui/src/search_view.rs, so that function needs the ends too. D3 and invariant I4 already require this result.
- plan-edges: I1: The counts of the plan are always those of the texts that go \| enforced at crates/mu-model/src/quote.rs, one function for both \| boundary test the_plan_counts_the_texts_of_the_quote. The strategy of Case must also give an empty header and an empty footer.
- plan-edges: I2: A header and a footer never change the texts between them \| enforced at crates/mu-model/src/quote.rs, after the groups \| boundary test a_header_and_a_footer_change_no_other_text, a property test.
- plan-edges: I3: After a drop a marked line is always selected, or the review step is closed \| enforced at crates/mu-tui/src/search_view.rs, drop_row \| boundary test each_drop_selects_a_marked_line_or_closes_the_review_step, only with both texts. See ped-1.
- plan-edges: I4: The header and the footer that go are always those that show \| enforced at crates/mu-tui/src/search_view.rs, ends \| boundary test the_configuration_changes_during_the_review_step. The scenario `A quote with no header` also fails if a later plan puts the text of the world back.
- plan-edges: I5: quote.header and quote.footer never hold more than 256 characters or a control character in a configuration \| enforced at crates/mu-core/src/world/check.rs \| boundary test of the scenario `The edges of the header and the footer`, with both fields at 256, 257 and a tab.
- plan-edges: I6: The core never takes a header or a footer past the limits \| enforced at crates/mu-model/src/quote.rs \| boundary test partial. See ped-3.
- plan-edges: I7: An empty header or footer never makes a text or a row \| enforced at crates/mu-model/src/quote.rs and crates/mu-tui/src/search_view.rs \| boundary tests `The header of the world and a quote with none` and `Only a footer`, and the existing tests with a prefix.
- plan-edges: I8: The header and the footer never count for the limit of 1000 lines \| enforced at crates/mu-model/src/quote.rs \| boundary test `1000 lines with a header and a footer`.
- plan-edges: I9: A built-in type never sets a header or a footer \| enforced at crates/mu-core/src/world/layer.rs, QuirkQuote \| boundary test planned in task 1.1.
- plan-edges: I10: A change of the header or the footer always counts as a change of the list of the worlds \| enforced at crates/mu-core/src/world/quote.rs, PartialEq \| boundary tests a_change_of_each_quote_field_is_live and the reload scenario.
- plan-edges: I11: A header and a footer always show whole, with their wrap \| enforced at crates/mu-tui/src/search_view.rs, Shown::wrap_to \| boundary test none. See ped-2.
- plan-edges: The scenarios of a drop assert the count of the top row only for a marked line. A test of a dropped header can also assert the count.
- plan-edges: No enforcement script exists for the planned rules, so no script ran. The rules are Rust code that the change adds.
- plan-fit: The other rows of `## Reuse` name the closest pattern for their component. No new dependency is proposed.
- plan-fit: The prefix limit 64 already stands three times: crates/mu-core/src/world/check.rs:49, crates/mu-model/src/quote.rs:15 and crates/mu-tui/src/search_view.rs:31. The check of pfi-1 in mu-config can hold it too.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/search-view/spec.md","Scenario: The newest line with a footer"],"the review step shows the lines `one` and `two` with the row of `two` selected"] | fixed | 7fae2e1b83045b76908def6757c37c8640ce95fb | 1 |  |  | No planned test drops the newest marked line when no footer shows, which is the last row of the list and the default configuration. A drop that keeps the index then selects a place past the end, and SearchView::fit indexes the lines with it and panics. With a footer the kept index lands on the footer row, so the planned tests do not reach this case. |
| R-2 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/search-view/spec.md","Requirement: The review step shows the header and the footer"],"each with its whole text, with its wrap and in the style of `modal-filter`"] | fixed | 7fae2e1b83045b76908def6757c37c8640ce95fb | 1 |  |  | The spec guarantees that the review step shows a header and a footer whole and with their wrap, and a text can have 256 characters. Each planned scenario uses a text that fits in one row, so a cut text, or a second row without the style, passes every test. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/line-quote/spec.md","Requirement: A header and a footer have limits"],"the core SHALL NOT take the quote, and it SHALL give a warning that names the reason"] | fixed | 7fae2e1b83045b76908def6757c37c8640ce95fb | 1 |  |  | The limits of the core apply to each of the two texts and ask for a warning that names the reason. The planned scenario tests the length only on the header and the control character only on the footer, and it asserts no warning. A core that takes a footer of 257 characters or a header with a tab, or that names the wrong text, passes. |
| R-4 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D1: Two fields of the table `quote`"],"`check_quote_prefix` becomes `check_quote_text`, which takes the name of the field and the most characters."] | fixed | 7fae2e1b83045b76908def6757c37c8640ce95fb | 1 |  |  | D1 and D4 write the header and footer rule (256 characters, no control character) in mu-core and again in mu-model, and not once in mu-config, which both use. In mu-model, D4 also names no shared check with the prefix. |
| R-5 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-model/src/quote.rs",180] | fixed | 7fae2e1b83045b76908def6757c37c8640ce95fb | 1 |  | severity? should-fix 0.66 | A drop can leave only marked lines that hold white space. The core then refuses the quote, so the plan has 0 lines and 0 sends while the review step still shows the header, the empty line and the footer. No scenario and no item of Not covered names this input. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/quote-review/.openspec.yaml | edd8fd4d29a463fbc23a7b606ba089c22aac91cb |  |
| openspec/changes/quote-review/clarify.md | 3dbc26679fab4cdeb73a391cdc61ee70996de1a6 |  |
| openspec/changes/quote-review/design.md | 9f04aea0e5bde6a62ab128e0e140c2c5eecd9bed |  |
| openspec/changes/quote-review/explore.md | d917743f667e040d377fbfb2826940d3a5974218 |  |
| openspec/changes/quote-review/proposal.md | a2e5824485b294e6e10c33dd40c56c4682538f57 |  |
| openspec/changes/quote-review/specs/line-quote/spec.md | 7ec785c04bfb7b999bf1af224dd860b301fad89d |  |
| openspec/changes/quote-review/specs/search-view/spec.md | 479f01e1701dc6248177bcacec7787f9a00571a7 |  |
| openspec/changes/quote-review/specs/world-config/spec.md | 1e8ec4c6681a3ce9ff111ecf5350abd5499a4596 |  |
| openspec/changes/quote-review/specs/world-sessions/spec.md | e2e5c9e26aa02451f6477dfa6473bce694c75c3b |  |
| openspec/changes/quote-review/tasks.md | sha256:2fa29c173c70d56589930a00464edee8e70d848f413e5e294f70e7387fa0319b |  |
