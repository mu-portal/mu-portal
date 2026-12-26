---
verdict: approve-with-notes
phase: plan
reviewed_at: 2026-12-26T14:21:04+00:00
head: c69e8f26efc13d3cfd32ddf8074210b0a68f7eb5
round: 1
next_id: 8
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
| a light background behind the whole tab row of the worlds, from its first cell to its last | goal | The tab rows have a style; The built-in styles of the tab rows; A row is under each thing that it shows |
| the same for the title row of each pane | goal | The tab rows have a style; The built-in styles of the tab rows; A row is under each thing that it shows |
| a faint line as an outline of the row, if a good form exists | goal | The built-in styles of the tab rows; An underline can have a color of its own |
| Two new theme parts, `world-tab-row` and `pane-tab-row`, style each cell of a row. | what-changes | The tab rows have a style |
| The names, the notices of the statusline and the marks of arrange mode add their fields to the row under them. Today they replace its background. | what-changes | A row is under each thing that it shows; The built-in styles of the arrange parts |
| The built-in theme gives the two rows and the statusline a dark background. It draws a faint line at the lower edge of each pane tab row. | what-changes | The built-in styles of the tab rows; The built-in theme; Each part of the chrome has a style; The built-in styles of the arrange parts |
| A new field `underline-color` gives the underline of a part a color of its own. | what-changes | An underline can have a color of its own; The theme table sets each field of a style |
| The glossary gets the new terms and a small taxonomy of the screen. | what-changes | task 4.3 |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach | should-fix | in-change | D5 says the underline color goes out in a sequence of its own, but the backend writes it in one SGR group with the other changes of the cell, and Termina splits that group only past 10 parameters. So bold, underline and reverse can share its sequence, and with indexed colors the text and background colors can too. A terminal that drops a whole sequence with a colon form loses those as well, which the risk in design.md does not state. | design.md > D5: The client sends the color to each terminal — "with colons and in a sequence of its own" | Correct D5: the color is one parameter, but it can share its sequence with other attributes and colors. Add to the first risk that a terminal which drops the whole sequence also loses those, and that a layer with underline-color = "default" on pane-tab-row avoids the form. |  |  | wrong-behaviour |
| R-2 | plan-edges | should-fix | in-change | D3 picks the base style per pane, but a `tabs` or `statusline` pane beside another pane is taller than one row. Its center mark and its lower touch points then get the band background on cells that are in no band. | design.md > D3: Arrange mode keeps the row under its marks — "If `row` holds a part, a mark or a touch point in `inner` takes the style of that part." | In D3, take the base from the row part only for a cell in the first row of the pane, and the empty style for each other cell. In task 3.1, add a test in `crates/mu-tui/tests/arrange.rs` with the lines `output`, `editor below main` and `tabs right of main`: the mark in the center of the tabs pane has no background color. |  |  | wrong-behaviour |
| R-3 | plan-edges | should-fix | in-change | D3 says that no frame meets a band. A `tabs` or `statusline` pane has no title row, so its `inner` is the whole pane. With 3 rows and 5 columns or more it gets a frame, and the frame clears the band in the first row. | design.md > D3: Arrange mode keeps the row under its marks — "So no frame meets a band." | Correct the statement in D3 and decide the case: draw the top line of the frame on the row part, or list the frame of a tall `tabs` or `statusline` pane under `## Not covered`. If the band stays, assert the background of the first row of that pane in the test of task 3.1 with `tabs right of main`. |  |  | wrong-behaviour |
| R-4 | plan-edges | should-fix | in-change | I2 says that a plain theme draws no underline color, but its test compares only the foreground, the background and the modifiers of a cell. A leaked underline color passes the test, and no task changes the comparison. | design.md > Invariants — "draws a plain chrome, with no underline color." | In task 2.2, let the check of `a_plain_theme_draws_plain_chrome` in `crates/mu-tui/tests/app.rs` compare `cell.underline_color` with `Color::Reset` too. |  |  | false-test |
| R-5 | plan-edges | should-fix | in-change | The scenario "An underline color without 24-bit color" asks for the color of the cells of a drawn pane tab row. Task 1.2 tests only the functions `style` and `patch`, and task 2.1 leaves this scenario out of its list. | specs/client-theme/spec.md > Scenario: An underline color without 24-bit color — "its cells have the underline color of index 208" | Add the scenario to the list of task 2.1: in `crates/mu-tui/tests/app.rs`, draw a pane tab row without 24-bit color and with `pane-tab-row.underline-color` of `#ff8700`, and assert `Color::Indexed(208)` as the underline color of each cell. |  |  | false-test |
| R-6 | plan-fit | should-fix | in-change | D2 adds Model::added as the one helper but leaves out the same inline patch call in entry_styles (modal-match), so two forms of one rule stay. | crates/mu-tui/src/view.rs:271 — "matched: crate::theme::patch(model.theme.style(Part::ModalMatch), truecolor)," | In D2 and task 2.1, have entry_styles use model.added(Part::ModalMatch) too. |  |  | drift |
| R-7 | plan-edges | suggestion | in-change | No scenario and no item of Not covered says what `underline-color = "default"` on a name does over a row that sets a color. `patch` must keep it apart from a field that is not set, and task 1.2 does not name the value. | specs/client-theme/spec.md > Requirement: An underline can have a color of its own — "The field `underline-color` of a part SHALL take the values of a color." | Add `default` to the values of task 1.2: `patch` sets the underline color to `Reset` for it and leaves it out for a field that is not set. A scenario beside "A name with the background of the terminal" can state the result. |  | severity? should-fix 0.68 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | c69e8f26efc13d3cfd32ddf8074210b0a68f7eb5 | 38db91cb6386506ac7fe65cece17c95009d1aa3074d99b70155565c30cab3b37 | dc0046b0d364 | approve-with-notes | 7 | 0 | 0 | 0 |  |

## Judge

judge: 14 questions, 0.000 USD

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

- plan-approach: The pinned termina and ratatui-termina are the forks that [patch.crates-io] of Cargo.toml names. The evidence lines come from those checkouts, revisions 5f6baa8 and 3c5b9c1.
- plan-approach: No real terminal was tried for pap-1. The finding rests on the bytes that the two sources write. Assumption A4 of explore.md holds the same statement.
- plan-edges: I1: Each cell of a row has the fields that the part of its name sets, and the fields of the row part for the rest \| enforced at crates/mu-tui/src/view.rs (planned, tasks 2.1 and 3.1) \| boundary test each_cell_of_a_row_starts_from_its_row_part (planned, task 2.2)
- plan-edges: I2: A theme of terminal colors and no attribute draws a plain chrome with no underline color \| enforced at crates/mu-tui/src/theme.rs \| boundary test a_plain_theme_draws_plain_chrome, which does not read the underline color (ped-3)
- plan-edges: I3: Each theme reads back from the reply that carries it \| enforced at crates/mu-config/src/theme.rs \| boundary test a_checked_theme_reads_back_from_its_text, extended by task 1.1
- plan-edges: I4: A mark or a touch point of arrange mode takes the row style only in such a row \| enforced at none for a pane of more than one row (ped-1, ped-2) \| boundary test none
- plan-edges: I5: underline-color turns on no underline \| enforced at crates/mu-tui/src/theme.rs (planned, task 1.2) \| boundary test for "A color with no underline" (planned, task 2.1)
- plan-edges: I6: A bad underline-color makes its layer bad \| enforced at Style::set in crates/mu-config/src/theme.rs (planned, task 1.1) \| boundary test for "A bad underline color" (planned, task 1.1)
- plan-edges: I7: Part::ALL holds each part \| enforced at crates/mu-config/src/theme.rs \| boundary test the_built_in_values compares the count (updated by task 1.3)
- plan-edges: I8: A screen under the minimum has no band \| enforced at the early return of view in crates/mu-tui/src/view.rs \| boundary test at 39 columns and 7 rows, each one under the minimum of 40 and 8 (planned, task 2.1)
- plan-edges: Task 2.2 does not say which values the generator of the I1 test takes. It proves the order only if a field can be not set, `false` and `default`, and if the screen shows a notice, a mark of unseen lines and the name with the scroll keys.
- plan-edges: No enforcement script exists for these invariants, so none was run. The claims come from reading the code. The sources of Termina and of the ratatui backend were not found in the local cargo registry, so the byte form in D5 was not checked. Task 2.3 tests those bytes on the built client.
- plan-fit: The other rows of the Reuse section name the closest pattern: draw_row for a base style with added fields, fg and bg of Style for underline-color, and the field part of PaneView for the field row. No library row of openspec/config.yaml applies.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D5: The client sends the color to each terminal"],"with colons and in a sequence of its own"] | fixed | 6cf11fce319720c6eb1dc3b44e89726451feb9dd | 1 |  |  | D5 says the underline color goes out in a sequence of its own, but the backend writes it in one SGR group with the other changes of the cell, and Termina splits that group only past 10 parameters. So bold, underline and reverse can share its sequence, and with indexed colors the text and background colors can too. A terminal that drops a whole sequence with a colon form loses those as well, which the risk in design.md does not state. |
| R-2 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: Arrange mode keeps the row under its marks"],"If `row` holds a part, a mark or a touch point in `inner` takes the style of that part."] | fixed | 6cf11fce319720c6eb1dc3b44e89726451feb9dd | 1 |  |  | D3 picks the base style per pane, but a `tabs` or `statusline` pane beside another pane is taller than one row. Its center mark and its lower touch points then get the band background on cells that are in no band. |
| R-3 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D3: Arrange mode keeps the row under its marks"],"So no frame meets a band."] | fixed | 6cf11fce319720c6eb1dc3b44e89726451feb9dd | 1 |  |  | D3 says that no frame meets a band. A `tabs` or `statusline` pane has no title row, so its `inner` is the whole pane. With 3 rows and 5 columns or more it gets a frame, and the frame clears the band in the first row. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","Invariants"],"draws a plain chrome, with no underline color."] | fixed | 6cf11fce319720c6eb1dc3b44e89726451feb9dd | 1 |  |  | I2 says that a plain theme draws no underline color, but its test compares only the foreground, the background and the modifiers of a cell. A leaked underline color passes the test, and no task changes the comparison. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-theme/spec.md","Scenario: An underline color without 24-bit color"],"its cells have the underline color of index 208"] | fixed | 6cf11fce319720c6eb1dc3b44e89726451feb9dd | 1 |  |  | The scenario "An underline color without 24-bit color" asks for the color of the cells of a drawn pane tab row. Task 1.2 tests only the functions `style` and `patch`, and task 2.1 leaves this scenario out of its list. |
| R-6 | 1 | 1 | should-fix | in-change | drift | ["path","crates/mu-tui/src/view.rs",271] | fixed | 6cf11fce319720c6eb1dc3b44e89726451feb9dd | 1 |  |  | D2 adds Model::added as the one helper but leaves out the same inline patch call in entry_styles (modal-match), so two forms of one rule stay. |
| R-7 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/client-theme/spec.md","Requirement: An underline can have a color of its own"],"The field `underline-color` of a part SHALL take the values of a color."] | fixed | 6cf11fce319720c6eb1dc3b44e89726451feb9dd | 1 |  | severity? should-fix 0.68 | No scenario and no item of Not covered says what `underline-color = "default"` on a name does over a row that sets a color. `patch` must keep it apart from a field that is not set, and task 1.2 does not name the value. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/tab-row-bands/.openspec.yaml | aa93732a9e81751ccfb1d1f77d68bdcda373a308 |  |
| openspec/changes/tab-row-bands/clarify.md | 2066851c2cb45c4570792af8c28dda4daf014f57 |  |
| openspec/changes/tab-row-bands/design.md | 77ab5c2b5a42e59e4ff237a5b96d4cae76315027 |  |
| openspec/changes/tab-row-bands/explore.md | 9a862e7fd33152e4369476c1002736ec1e4a35c6 |  |
| openspec/changes/tab-row-bands/proposal.md | a59853b4b8800aa7f78391e03a759a7a3be5d540 |  |
| openspec/changes/tab-row-bands/specs/client-theme/spec.md | 936bd2d44e9c048a418aeb9cbcab583cc8c31b88 |  |
| openspec/changes/tab-row-bands/tasks.md | sha256:723c3dd57fb65178a00db1f3ef87901d6454f84ff174ca1ab5c31983bb2a5857 |  |
