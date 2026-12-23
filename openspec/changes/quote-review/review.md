---
verdict: approve
phase: plan
reviewed_at: 2026-12-23T01:44:30+00:00
head: 291c60eebcbd50a95f6942f53f649c3f20290d9f
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 957c4707738843437bbfb699056dbbc9aa928a58 | 2bbba44ed5c68a32363e7ec5c18fa98f9c95d4e04c313c0587b1d5b995f3c3cb | fa9da4d4f945 | approve-with-notes | 5 | 0 | 0 | 0 |  |
| 2 | plan | check | 291c60eebcbd50a95f6942f53f649c3f20290d9f | 45862fbec0b75eb36a9ff7823c4b2bd5b26a98a9a371d3c0ae1505a882410927 | b1b32c85a7a5 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/search-view/spec.md","Scenario: The newest line with a footer"],"the review step shows the lines `one` and `two` with the row of `two` selected"] | fixed | 291c60eebcbd50a95f6942f53f649c3f20290d9f | 1 |  |  | No planned test drops the newest marked line when no footer shows, which is the last row of the list and the default configuration. A drop that keeps the index then selects a place past the end, and SearchView::fit indexes the lines with it and panics. With a footer the kept index lands on the footer row, so the planned tests do not reach this case. |
| R-2 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/search-view/spec.md","Requirement: The review step shows the header and the footer"],"each with its whole text, with its wrap and in the style of `modal-filter`"] | fixed | 291c60eebcbd50a95f6942f53f649c3f20290d9f | 1 |  |  | The spec guarantees that the review step shows a header and a footer whole and with their wrap, and a text can have 256 characters. Each planned scenario uses a text that fits in one row, so a cut text, or a second row without the style, passes every test. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["specs/line-quote/spec.md","Requirement: A header and a footer have limits"],"the core SHALL NOT take the quote, and it SHALL give a warning that names the reason"] | fixed | 291c60eebcbd50a95f6942f53f649c3f20290d9f | 1 |  |  | The limits of the core apply to each of the two texts and ask for a warning that names the reason. The planned scenario tests the length only on the header and the control character only on the footer, and it asserts no warning. A core that takes a footer of 257 characters or a header with a tab, or that names the wrong text, passes. |
| R-4 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D1: Two fields of the table `quote`"],"`check_quote_prefix` becomes `check_quote_text`, which takes the name of the field and the most characters."] | fixed | 291c60eebcbd50a95f6942f53f649c3f20290d9f | 1 |  |  | D1 and D4 write the header and footer rule (256 characters, no control character) in mu-core and again in mu-model, and not once in mu-config, which both use. In mu-model, D4 also names no shared check with the prefix. |
| R-5 | 1 | 1 | suggestion | in-change |  | ["path","crates/mu-model/src/quote.rs",180] | fixed | 7fae2e1b83045b76908def6757c37c8640ce95fb | 1 |  | severity? should-fix 0.66 | A drop can leave only marked lines that hold white space. The core then refuses the quote, so the plan has 0 lines and 0 sends while the review step still shows the header, the empty line and the footer. No scenario and no item of Not covered names this input. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/quote-review/.openspec.yaml | edd8fd4d29a463fbc23a7b606ba089c22aac91cb |  |
| openspec/changes/quote-review/clarify.md | c48fcedeeee9c091907f1e7f32a5b6086d836a25 |  |
| openspec/changes/quote-review/design.md | 0111b20af64956cf9579914cd42f8d4420417e6f |  |
| openspec/changes/quote-review/explore.md | d917743f667e040d377fbfb2826940d3a5974218 |  |
| openspec/changes/quote-review/proposal.md | a2e5824485b294e6e10c33dd40c56c4682538f57 |  |
| openspec/changes/quote-review/specs/line-quote/spec.md | b21662605de429332f76fedfccaf62210d9c7110 |  |
| openspec/changes/quote-review/specs/search-view/spec.md | ff5a948cf465d80f24519e8c16f13cc09d09d418 |  |
| openspec/changes/quote-review/specs/world-config/spec.md | 1e8ec4c6681a3ce9ff111ecf5350abd5499a4596 |  |
| openspec/changes/quote-review/specs/world-sessions/spec.md | e2e5c9e26aa02451f6477dfa6473bce694c75c3b |  |
| openspec/changes/quote-review/tasks.md | sha256:434630d9b962e5e39a708db9504dfea57d57907700937b3c5e4895705e9ef853 |  |
