---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-27T16:56:09+00:00
head: 30b3297b1657a40e81aeba0f31e80ffe248bb7d2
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
| 908 is the main work: an editor beside another block takes a width, with the same controls as each other pane. | goal | An editor beside another block takes a width; The width of an editor has the controls of each other pane |
| 836 is a bug of the same solver: an editor that grows moves the panes of a column that is not above it. | goal | An editor takes rows only from its own split |
| 910 is a bug: `/block-size <block> fill` on the block of the first line shows no notice. | goal | The block of the first line takes no size |
| 911 is a spec sentence that leaves out the field `group`. | goal | The tables of a layout are checked |
| A layout file that loads today must load after the change with the same result. | goal | A small terminal keeps each pane usable; An editor beside another block takes a width; The size of a block |
| An editor left or right of its anchor, or at the left or the right edge, takes a width: a percent or a count of columns. A sentence can give it a width and a `max` together, such as `editor as scratch right of editor, 37%, max 3`. | what-changes | An editor beside another block takes a width; The size of a block; The editor grows with its text; Editors side by side take the same rows |
| A drag of the rule beside such an editor, `>` and `<` in arrange mode, `/block-size` and `mu layout block-size` set that width. | what-changes | The width of an editor has the controls of each other pane; The block commands hide and resize a block |
| An editor whose line gives a width keeps at least 10 columns while the terminal has room. | what-changes | A small terminal keeps each pane usable |
| The spec states which panes give rows to an editor that grows (#836). The solver does not change for this. | what-changes | An editor takes rows only from its own split |
| The guide shows the layout in which a side column keeps its rows. | what-changes | task 4.2 |
| `/block-size <block> fill` for the block of the first line shows a notice (#910). | what-changes | The block of the first line takes no size; The block commands hide and resize a block |
| The requirement on the tables of a layout names the field `group` (#911). | what-changes | The tables of a layout are checked |
| **BREAKING** for contributors, not for a user of `mu`: the requirement about the text of the layout guide goes away. The project writes no requirement about the text of a page, and a review covers the guide. | what-changes | task 4.2 |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-2 | plan-edges | blocker | in-change | The new rule says that an editor takes rows from the other parts and only first from those with no size. The solver never takes a row from a part with a size that stands before the editor. With `output`, `editor below main` and `output as log above main, 60%` at 80 by 24, eight typed lines give `log` 14 rows, `main` 2 and the editor 6, not 8. If `log` stands below the editor, it does give up rows. No scenario and no line of Not covered holds this. | specs/client-layout/spec.md > Requirement: An editor takes rows only from its own split — "WHEN an editor grows, it SHALL take the rows from the other parts of its split of rows, and first from the parts with no" | The solver stays by D8, so state its real order in the requirement: parts with a size take their cells in the order of the split, so one before the editor keeps its size and the editor then stops short of its rows. Add that limit to the requirement `The editor grows with its text`. Plan a scenario in task 2.2, in `crates/mu-tui/tests/app.rs`, with `output as log above main, 60%`: `log` rows 1 to 14, `main` rows 16 to 17, the editor rows 19 to 24. |  |  | unmet-requirement |
| R-3 | plan-edges | blocker | in-change | A drag can still set the rows of an editor if the editor is the anchor. In the layout `editor` and `output above editor`, `main` owns the rule above the editor, because its line has a free size. A drag of that rule 3 rows up at 80 by 24 writes `output above editor, 80%`. Each part then has a size, so the last part, the empty editor, takes the rest: 4 rows. `<` with `main` picked does the same. The planned test uses only the layout `default`, where no block owns the rule. | specs/layout-editing/spec.md > Requirement: The width of an editor has the controls of each other pane — "No drag and no key SHALL set the rows of an editor." | Limit the sentence to what the plan enforces: no drag and no key writes a size of rows on the line of an editor. Correct the sentence of D3, and list in Not covered the output with a size above or below an editor of the first line, where the editor takes the rows that are left. If the sentence stays as it is, plan the guard in `border_owner` and a test in `crates/mu-tui/tests/app.rs` that drags the rule of `editor` and `output above editor`. |  | severity? should-fix 0.68 | unmet-requirement |
| R-4 | plan-approach | should-fix | in-change | Task 1.3 needs a_screen_change_gives_the_wanted_screen to fail before the writer changes, but that test cannot fail on a writer that drops a width: settle returns an error for a plan with another tree, and the test skips each change that returns an error. | tasks.md > 1. The line, the tree and the writer — "Make sure that `any_layout_reads_back` and `a_screen_change_gives_the_wanted_screen` fail before the change of `stands` " | In task 1.3, ask only any_layout_reads_back to fail before the change. For the refused hide, use the scenario "A plan that mu writes again keeps the width" as the test that fails first. |  |  | false-test |
| R-5 | plan-edges | should-fix | in-change | Both tests of the 10 columns put the editor in a split that takes the whole screen. So they pass if the minimum is raised only in `sizes_with` and not in the recursive `least`, which gives a nested split its smallest size. With `output`, `editor below main`, `editor as scratch right of editor, 10%` and `output as chat right of main and editor, 90%` at 40 columns, the left part then gets 10 columns. `scratch` takes all 10 and `editor` disappears, although the terminal has room for both. | specs/client-layout/spec.md > Requirement: A small terminal keeps each pane usable — "An editor whose line gives a width SHALL keep at least 10 columns by the same rule, and each other editor SHALL keep at " | Add to task 2.1 a test of that nested layout at 40 columns in `crates/mu-config/tests/layout.rs`: `editor` 1 column, `scratch` 10, `chat` 27. Let the property test `a_text_pane_keeps_its_smallest_size` in the same file also check 10 columns for each editor whose line gives a width and 1 column for each other editor, and list the rule as I5 in Invariants. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | D3 takes the keys of arrange mode away from an output that has them today. In `output`, `output as side left of main` and `editor left of main`, `side` owns the rule beside the editor now, because the editor takes no size. After D3 the editor is the second part of that rule and the first part of the next one, so it owns both. `>` on `side` then says `takes no size`, while `/block-size side 30%` still works. The risk names only the drag, and no test holds the case. | openspec/specs/layout-editing/spec.md:219 — "With a block picked, the key of `arrange-grow` SHALL make it 5 percent of its split larger." | Decide the case in D3. Either an output with no size keeps a rule that it owns today beside an editor with no size, with a test in `crates/mu-tui/tests/arrange.rs` that presses `>` on `side`. Or list the loss in Not covered and in the choices that the owner notices, as the case of two outputs side by side. |  |  | wrong-behaviour |
| R-7 | plan-fit | should-fix | in-change | The plan states the rule of which block carries a part size twice: in Step::takes_size (D2) and again in the writer's stands (D6), which sees a Block and a direction and so cannot ask takes_size. | design.md > D2: The place decides which sizes an editor takes — "a `Free` block beside an anchor or at an edge, and an editor there if the direction of the split is `Columns`" | In D2 and D6, name one predicate on the block kind and the split direction (in block.rs: Free, or Editor in Columns). Let takes_size and stands both call it. |  |  | drift |
| R-8 | plan-fit | should-fix | in-change | Step::takes_size needs the split direction of a line's place, which Layout::dir_of already derives. The design and its Reuse list do not name it, so the mapping gets a second copy. | design.md > D2: The place decides which sizes an editor takes — "A new function of `Step`, `takes_size`, says whether the line can carry a part size" | Name in D2 and in Reuse a method such as Place::dir() -> Option<Dir> in step.rs. Let takes_size use it, and let dir_of call it and keep only its error. |  |  | drift |
| R-9 | plan-approach | suggestion | in-change | D5 rejects a fill that clears only the width because no command would then remove a max, but /plan-edit replaces the whole line and so removes a max today. | design.md > D5: A change sets one size and keeps the other one — "Then no command removes a `max`, which `fill` does today." | Write the reason as: then /block-size cannot remove a max, which fill does today. The decision stays. |  |  |  |
| R-10 | plan-edges | suggestion | in-change | The notice for the first block finds its neighbors by the anchor of a line, so it misses a block at an edge. With `output`, `editor below main` and `output as notices at right, 30%`, `/block-size main fill` says that `main` has no size and does not name `notices`, which stands beside it and takes a size. No scenario and no line of Not covered says which answer is right. | specs/layout-editing/spec.md > Requirement: The block of the first line takes no size — "The notice SHALL also name the blocks beside it that can take a size, if there are any." | Say in the requirement that the notice names the blocks whose line has the first block as an anchor, or list the block at an edge in Not covered. |  | severity? should-fix 0.70 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 6459ec540b12bd282efcfb2e1a0dce32df03f056 | 8e159206c6b7967ed4ec06fcc67081c04159a73cbb426a34346c1931a506bbe6 | 647c087f7b21 | changes-requested | 1 | 0 | 0 | 0 |  |
| 2 | plan | pass | 30b3297b1657a40e81aeba0f31e80ffe248bb7d2 | 1288a2c78a212ca375f920bedf9c8a06e278903fa4fba48b4936f69c30b06f9d | 647c087f7b21 | changes-requested | 9 | 0 | 0 | 1 | Sean asked for the plan agents, because round 1 stopped at the spec check and no agent read the plan |

## Judge

judge: 18 questions, 0.001 USD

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

- plan-approach: The BREAKING item of What Changes is carried in two places. The section REMOVED Requirements of specs/client-layout/spec.md takes the requirement away, with its reason and its migration. The intent map cannot name that requirement, because the checker takes no name of a removed one. The map names task 4.2 for the last clause of the item only, that a review covers the guide: its read check is the review of the guide in this change. The read check does not state the removal.
- plan-approach: The row "The tables of a layout are checked" of the requirement map names D1, which is about the sizes of a step and does not carry the requirement. The behaviour exists at head: crates/mu-config/src/layout/table.rs reads the field group and denies unknown fields, and task 4.1 tests it with no change of the code. So the built change does not differ.
- plan-approach: The row "Editors side by side take the same rows" names D1 only. The behaviour comes from wanted_rows in crates/mu-config/src/layout/solve.rs, which already reads the size of each part, as the Context of design.md says.
- plan-approach: The goal calls #836 a bug of the solver, and D8 keeps the solver. Q2 of clarify.md records the consent, so this is no undocumented deviation.
- plan-approach: The numbers of the scenarios with a width, a drag, a key or a narrow terminal were worked out by hand against sizes_with, percent_range, resize_by and resize_border, and they agree. No test ran.
- plan-edges: I1: A plan that mu writes builds the same tree with both sizes of each editor \| enforced at crates/mu-config/src/layout/write.rs \| boundary test any_layout_reads_back and a_screen_change_gives_the_wanted_screen, with generators of both sizes
- plan-edges: I2: A line that mu writes reads back to the same step \| enforced at crates/mu-config/src/layout/step.rs and parse.rs \| boundary test a_step_reads_back
- plan-edges: I3: No two panes share a cell and each pane is on the screen \| enforced at crates/mu-config/src/layout/solve.rs \| boundary test solve_stays_inside_the_area, which starts at 0 columns and 0 rows
- plan-edges: I4: An editor in a split of rows owns no border \| enforced at takes_size in crates/mu-config/src/layout/step.rs \| boundary test the_rule_above_an_editor_does_not_move. That test also passes if border_owner alone is wrong, because made refuses the size. The test of `takes no size` in arrange mode of task 3.1 catches that case
- plan-edges: I5: An editor with a width keeps 10 columns and each other editor 1 while the terminal has room \| enforced at crates/mu-config/src/layout/solve.rs by task 2.1 \| boundary test only for a split of the whole screen, see ped-3
- plan-edges: I6: A percent is from 10 to 90, a count from 1, a max from 1 to 100 \| enforced at parse.rs and at made in tree.rs \| boundary test a_percent_out_of_range, a_bad_editor_size, a_resize_out_of_range_is_refused and a_resize_at_each_end_of_the_range_is_good
- plan-edges: I7: A change of one size keeps the other one \| enforced at resize in crates/mu-config/src/layout/change.rs by task 3.2 \| boundary test the two scenarios of task 3.2, one for each direction
- plan-edges: I8: No drag and no key sets the rows of an editor \| enforced at none for an output that owns the rule beside the editor \| boundary test only the layout default, see ped-2
- plan-edges: I9: The block of the first line keeps its plan for a percent, a count or an empty fill \| enforced at change.rs by task 3.3 \| boundary test the four scenarios of task 3.3
- plan-edges: I10: A line that mu writes has at most 256 characters, also with both sizes \| enforced at from_parts in crates/mu-config/src/layout/mod.rs, which checks the written text \| boundary test a_resize_that_makes_a_line_too_long_is_refused
- plan-edges: I11: An editor takes rows from the other parts of its split, first from those with no size \| enforced at sizes_with in solve.rs only for parts after the editor \| boundary test none for a part with no rows left, see ped-1
- plan-edges: The text of an error for `37%, 20` and for `max 3, max 5` is open: D1 gives a reason only for a width after `max`.
- plan-edges: No scenario of a modified requirement was dropped. The one removed requirement has no test in the crates.
- plan-edges: The cell counts of the findings come from a reading of the solver and hand arithmetic. No test or binary was run, because no enforcement point exists as a script.
- plan-fit: The other rows of ## Reuse (size reader, borders and limits, first-line reason, test helpers) name the closest existing code; D3 and D7 extend it with no new copy.
- plan-fit: One count-only search matched review.md of the change. No content of it was read.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"breaking proposal.md - the change removes The guide of the layouts describes the tables and proposal.md marks nothing BREAKING"] | resolved | resolved in round 2 from fixed c5dad7401270882e6d435c90e5208ab7083321e2 | 1 |  |  | spec_check.py: breaking proposal.md - the change removes The guide of the layouts describes the tables and proposal.md marks nothing BREAKING |
| R-2 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/client-layout/spec.md","Requirement: An editor takes rows only from its own split"],"WHEN an editor grows, it SHALL take the rows from the other parts of its split of rows, and first from the parts with no size."] | fixed | aaa3be44d0576ee9c4ce55594761b040694f313c | 2 |  |  | The new rule says that an editor takes rows from the other parts and only first from those with no size. The solver never takes a row from a part with a size that stands before the editor. With `output`, `editor below main` and `output as log above main, 60%` at 80 by 24, eight typed lines give `log` 14 rows, `main` 2 and the editor 6, not 8. If `log` stands below the editor, it does give up rows. No scenario and no line of Not covered holds this. |
| R-3 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: The width of an editor has the controls of each other pane"],"No drag and no key SHALL set the rows of an editor."] | fixed | aaa3be44d0576ee9c4ce55594761b040694f313c | 2 |  | severity? should-fix 0.68 | A drag can still set the rows of an editor if the editor is the anchor. In the layout `editor` and `output above editor`, `main` owns the rule above the editor, because its line has a free size. A drag of that rule 3 rows up at 80 by 24 writes `output above editor, 80%`. Each part then has a size, so the last part, the empty editor, takes the rest: 4 rows. `<` with `main` picked does the same. The planned test uses only the layout `default`, where no block owns the rule. |
| R-4 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["tasks.md","1. The line, the tree and the writer"],"Make sure that `any_layout_reads_back` and `a_screen_change_gives_the_wanted_screen` fail before the change of `stands` and `step`"] | fixed | aaa3be44d0576ee9c4ce55594761b040694f313c | 2 |  |  | Task 1.3 needs a_screen_change_gives_the_wanted_screen to fail before the writer changes, but that test cannot fail on a writer that drops a width: settle returns an error for a plan with another tree, and the test skips each change that returns an error. |
| R-5 | 2 | 2 | should-fix | in-change | false-test | ["artifact",["specs/client-layout/spec.md","Requirement: A small terminal keeps each pane usable"],"An editor whose line gives a width SHALL keep at least 10 columns by the same rule, and each other editor SHALL keep at least 1 column."] | fixed | aaa3be44d0576ee9c4ce55594761b040694f313c | 2 |  |  | Both tests of the 10 columns put the editor in a split that takes the whole screen. So they pass if the minimum is raised only in `sizes_with` and not in the recursive `least`, which gives a nested split its smallest size. With `output`, `editor below main`, `editor as scratch right of editor, 10%` and `output as chat right of main and editor, 90%` at 40 columns, the left part then gets 10 columns. `scratch` takes all 10 and `editor` disappears, although the terminal has room for both. |
| R-6 | 2 | 2 | should-fix | in-change | wrong-behaviour | ["path","openspec/specs/layout-editing/spec.md",219] | fixed | aaa3be44d0576ee9c4ce55594761b040694f313c | 2 |  |  | D3 takes the keys of arrange mode away from an output that has them today. In `output`, `output as side left of main` and `editor left of main`, `side` owns the rule beside the editor now, because the editor takes no size. After D3 the editor is the second part of that rule and the first part of the next one, so it owns both. `>` on `side` then says `takes no size`, while `/block-size side 30%` still works. The risk names only the drag, and no test holds the case. |
| R-7 | 2 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D2: The place decides which sizes an editor takes"],"a `Free` block beside an anchor or at an edge, and an editor there if the direction of the split is `Columns`"] | fixed | aaa3be44d0576ee9c4ce55594761b040694f313c | 2 |  |  | The plan states the rule of which block carries a part size twice: in Step::takes_size (D2) and again in the writer's stands (D6), which sees a Block and a direction and so cannot ask takes_size. |
| R-8 | 2 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D2: The place decides which sizes an editor takes"],"A new function of `Step`, `takes_size`, says whether the line can carry a part size"] | fixed | aaa3be44d0576ee9c4ce55594761b040694f313c | 2 |  |  | Step::takes_size needs the split direction of a line's place, which Layout::dir_of already derives. The design and its Reuse list do not name it, so the mapping gets a second copy. |
| R-9 | 2 | 2 | suggestion | in-change |  | ["artifact",["design.md","D5: A change sets one size and keeps the other one"],"Then no command removes a `max`, which `fill` does today."] | fixed | aaa3be44d0576ee9c4ce55594761b040694f313c | 2 |  |  | D5 rejects a fill that clears only the width because no command would then remove a max, but /plan-edit replaces the whole line and so removes a max today. |
| R-10 | 2 | 2 | suggestion | in-change |  | ["artifact",["specs/layout-editing/spec.md","Requirement: The block of the first line takes no size"],"The notice SHALL also name the blocks beside it that can take a size, if there are any."] | fixed | aaa3be44d0576ee9c4ce55594761b040694f313c | 2 |  | severity? should-fix 0.70 | The notice for the first block finds its neighbors by the anchor of a line, so it misses a block at an edge. With `output`, `editor below main` and `output as notices at right, 30%`, `/block-size main fill` says that `main` has no size and does not name `notices`, which stands beside it and takes a size. No scenario and no line of Not covered says which answer is right. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/editor-width/.openspec.yaml | d99c883c06519eba3f807737198e672115ee06a6 |  |
| openspec/changes/editor-width/clarify.md | 2d66b8adaea9a44f83c9b82223481528e3d655da |  |
| openspec/changes/editor-width/design.md | 4a8703a495fb609b9addd633e93ec8661a6b9440 |  |
| openspec/changes/editor-width/explore.md | b3fc0e445482f448a0358266fcd6ac0b2df886b8 |  |
| openspec/changes/editor-width/proposal.md | c47b71eb58f4452d406bf8a704baf9ae33010985 |  |
| openspec/changes/editor-width/specs/client-layout/spec.md | 3de1b4bf1cd98ad4503f9af29b626475fba48eb1 |  |
| openspec/changes/editor-width/specs/layout-editing/spec.md | 551d346adf51c0ce189c10c87505dffcb3c5bac8 |  |
| openspec/changes/editor-width/tasks.md | sha256:3fa10920f83f060210f5a5bc04a99c9b6d72243332f1a0b329dac11a6f899eaa |  |
