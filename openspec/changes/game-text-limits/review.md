---
verdict: approve
phase: plan
reviewed_at: 2026-12-24T18:31:50+00:00
head: aa9906e46e0efd58d0cccecc2911bbbd438f1929
round: 2
next_id: 11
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
| A game can make a line look like a player line or a system line | goal | Each output pane has a status column; The source bar marks each line that the game did not send; Lines show their source; The search view has a status column |
| A game can change the order of a row with bidi characters | goal | The core leaves hidden characters out of a line; A line says that hidden characters were left out; A sign marks a line with a hidden character |
| A game can make text blink | goal | The core gives blink only with the setting; The field game-blink sets the blink of game text |
| A game can fill the style table of a pane | goal | A pane has no limit of styles |
| Status column (#124). Each output pane keeps its leftmost column for the client. Text of a game never fills it. The source bar, a purple `▎`, shows there on each row of a system line, of a notice and of an echo. A line of the game has none. The leaders and the `> ` of an echo stay. | what-changes | Each output pane has a status column; The source bar marks each line that the game did not send; A cell of the status column maps to the start of its row; Lines show their source; The client measures character widths at startup; The status column has a style |
| Hidden characters (#123). The client core leaves out of each line the nine characters that turn the order of text around, and each tag character that is not part of the flag of England, Scotland or Wales. A game line `g`, a hidden character, `old` shows as `gold`. The status column then shows `�` on each row of that line. A copy and a quote hold `gold` too. | what-changes | The core leaves hidden characters out of a line; A line says that hidden characters were left out; A picture keeps the URL that the event names; A prompt of only hidden characters changes nothing; A sign marks a line with a hidden character; A cell of the status column maps to the start of its row; The status column has a style |
| Blink (#223). Text of a game does not blink. The new field `game-blink` of a client layer, `true` or `false`, turns blink on. The default is `false`. | what-changes | The core gives blink only with the setting; A line has a kind and no part of the theme; The field game-blink sets the blink of game text; The fields of a client layer |
| Prompt (#122). A prompt stays the last row when a system line, a notice or an anti-idle line comes. It goes when the pane gets a line of the game, a line of a script or the echo of a line that the player sent, when a new prompt comes, and when the world connects or disconnects. | what-changes | What ends an unfinished line; A change with lines says if it ends the unfinished line; The newest page holds the unfinished line; The pane shows one unfinished line; An unfinished line shows once; A prompt of only hidden characters changes nothing |
| Styles (#127). A pane has no limit on the count of its styles. It frees the styles of old lines with the lines. | what-changes | A pane has no limit of styles |
| Search view. Its empty left column becomes a status column with the same bar and the same sign. | what-changes | The search view has a status column; The status column has a style |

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
| 1 | plan | pass | 5f5a2bd6e683a00d581b5ad38e35ca1d4ba7fa88 | b375617ca54444ae8c9a2833af39b73b6807b9a146a573656c912094d50bdbbe | 3efe799d3370 | approve-with-notes | 10 | 0 | 0 | 0 |  |
| 2 | plan | check | aa9906e46e0efd58d0cccecc2911bbbd438f1929 | f9106d5a072e293041042d9e6ba39fece0bd54e308197c55ae7d36f9f265942e | c9877556a324 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Reuse"],"The glyphs of the status column use `draw_text` of `crates/mu-tui/src/pane.rs`."] | fixed | aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  |  | The design draws the glyphs with draw_text and says they always take one cell, as the rules do. The rules use set_char, and draw_text replaces a grapheme wider than its room with U+FFFD. On a terminal whose probe gives an ambiguous character two cells, a one-cell draw of the source bar shows the sign for a hidden character on each notice, system line and echo. |
| R-2 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","Migration Plan"],"An older `mu` refuses a layer with `game-blink`, as it refuses each unknown field. A rollback thus needs the removal of that field."] | fixed | aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  |  | The rollback names only the removal of game-blink. A layer that sets the new table [theme.source-bar] also makes an older mu refuse the whole layer, because an unknown theme part makes a layer bad. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D8: The search view draws the same column in its padding"],"A sent line goes through `clean` before the line breaks go in."] | fixed | aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  |  | D8 sends a sent line of a search through clean and does not say that plain stays. Today plain removes the escape codes of a sent line. clean only maps each control character, so a sent line with a color code would show U+FFFD and the rest of the code, against the present requirement for a page of a search. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","3. The unfinished line"],"Add the test `a_line_that_does_not_end_the_unfinished_line` to `crates/mu-tui/tests/pane.rs`"] | fixed | aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  |  | ped-1: No test of task 3.3 reaches the changed PaneState::append. A test in tests/pane.rs cannot call it, because it is pub(crate). A notice with an alert and a disconnect each change another part first, so the client takes a snapshot and reads the prompt again from the core. The three planned tests pass while append still removes each prompt.; pap-5: Task 3.3 changes only PaneState::append and puts the test of a line that does not end the unfinished line into tests/pane.rs. That file is outside the crate and cannot call append. The public push_line, which it can call, always removes the unfinished line, and no decision changes it. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-model/spec.md","Scenario: More than 65536 styles"],"**WHEN** the game sends 70000 lines, each with another 24-bit color"] | fixed | aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  |  | The test `more_than_65536_styles` does not test the 32-bit id. With 70000 lines of one color each, no chunk of 4096 lines gets more than 4097 styles. So the test also passes with ids of 16 bits in each chunk, and a chunk whose lines hold many styles then loses colors. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D6: Each chunk of lines holds its own styles"],"for the newest chunk only, and clears it when a new chunk starts"] | fixed | aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  |  | No planned test names the first line of a new chunk. Today push gets the ids of the styles before it makes the chunk. If that order stays after D6, the first line of each chunk holds ids of the old chunk and loses or changes its color. `the_styles_of_a_line_stay_after_a_freed_chunk` shows this only if it happens to read that one line. |
| R-7 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D1: One function in the core leaves the hidden characters out"],"The end of each run moves as `clean_styled` moves it today for a replaced character. A run that then holds no character goes."] | fixed | aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  |  | hidden.rs gets its own copy of the run-offset move that clean_styled already holds. D1 names clean_styled as the model to follow, not one shared helper, and clean_styled also applies the new rule. |
| R-8 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D1: One function in the core leaves the hidden characters out"],"Unicode has no property for the three sequences (explore.md, P3)."] | fixed | aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  | severity? should-fix 0.74 | D1 rejects icu_properties partly because Unicode has no property for the three tag sequences. Unicode has one, RGI_Emoji_Tag_Sequence, and the data of the crate names it. The other reason, a set of two short ranges, still holds, so the decision does not change. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["tasks.md","1. Hidden characters in the client core"],"with the property tests `the_rule_runs_two_times` and `the_runs_stay_on_their_characters` beside it"] | fixed | aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  | severity? should-fix 0.65 | The plan does not say what text the property tests of I1 to I3 make. A text of random characters almost never holds one of the nine direction characters, and never a black flag with its tag characters. Such a test passes with no rule at all. |
| R-10 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/client-model/spec.md","Requirement: A line says that hidden characters were left out"],"A line of a picture, a line of the system, a notice and an echo SHALL always say no."] | fixed | aa9906e46e0efd58d0cccecc2911bbbd438f1929 | 1 |  |  | The requirement says that a line of a picture, a line of the system and a notice always say no. A scenario and a test exist only for an echo. A hidden character in a picture URL, in a notice such as `/nosuch` with U+202E, or in a line of the system has neither. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/game-text-limits/.openspec.yaml | a0a6a1f402f89479fb225f707652e008c494b59a |  |
| openspec/changes/game-text-limits/clarify.md | 293a7d7f6697a7f27e0478b8e031d882337e1588 |  |
| openspec/changes/game-text-limits/design.md | d8e94c835f897e9ceec8f6f3ed27d7306b88deb5 |  |
| openspec/changes/game-text-limits/explore.md | cb8d178c87a75c5b18e5dc6d89230b40956cb16f |  |
| openspec/changes/game-text-limits/proposal.md | cfd228633aef0a813415d8f5237624b4565c3dbf |  |
| openspec/changes/game-text-limits/specs/client-config/spec.md | 3a49aa7c2fb3d1b913d8fa8eaf302dd59a0c7dee |  |
| openspec/changes/game-text-limits/specs/client-model/spec.md | 2e6553f742f3c4ebb45b1a485a64a0a9c4e8da4f |  |
| openspec/changes/game-text-limits/specs/client-theme/spec.md | d609cea51325c50541f4c2ef49a9c470f60549c9 |  |
| openspec/changes/game-text-limits/specs/output-pane/spec.md | b846ec02cd8dc9d51a3a141dae290202866e2072 |  |
| openspec/changes/game-text-limits/specs/search-view/spec.md | 8299c744318f6982c47c41799390cd948b757b48 |  |
| openspec/changes/game-text-limits/specs/terminal-client/spec.md | 779941e94e0b9972f2b61a5d4848eed36bc071c1 |  |
| openspec/changes/game-text-limits/tasks.md | sha256:9c54089ebf8ba6bc88d9d3f96ace640f4a94cec940711739966055d1e8df3c77 |  |
