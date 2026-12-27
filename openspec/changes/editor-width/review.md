---
verdict: approve
phase: plan
reviewed_at: 2026-12-27T17:00:55+00:00
head: 3c90ba3e50f0a60229adc7fff38d2c7bd5f1b2c2
round: 3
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 6459ec540b12bd282efcfb2e1a0dce32df03f056 | 8e159206c6b7967ed4ec06fcc67081c04159a73cbb426a34346c1931a506bbe6 | 647c087f7b21 | changes-requested | 1 | 0 | 0 | 0 |  |
| 2 | plan | pass | 30b3297b1657a40e81aeba0f31e80ffe248bb7d2 | 1288a2c78a212ca375f920bedf9c8a06e278903fa4fba48b4936f69c30b06f9d | 647c087f7b21 | changes-requested | 9 | 0 | 0 | 1 | Sean asked for the plan agents, because round 1 stopped at the spec check and no agent read the plan |
| 3 | plan | check | 3c90ba3e50f0a60229adc7fff38d2c7bd5f1b2c2 | cbded57cd44a90c9380159a254aba4d2782679428fcd1e10994920bc83541d63 | 58b8b99cafd5 | approve | 0 | 0 | 0 | 0 |  |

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
| openspec/changes/editor-width/design.md | 0e30151383673e0c06584a8188c4434bfdcaf5a5 |  |
| openspec/changes/editor-width/explore.md | b3fc0e445482f448a0358266fcd6ac0b2df886b8 |  |
| openspec/changes/editor-width/proposal.md | d3e7e66be5ea10600ef00ea590f9ce7568b3eaaf |  |
| openspec/changes/editor-width/specs/client-layout/spec.md | 0e313eea240bf4506cc9f8bf547fd32cf57257d8 |  |
| openspec/changes/editor-width/specs/layout-editing/spec.md | 9218b81594b4b92d1d53dc15fc318f60b754ce74 |  |
| openspec/changes/editor-width/tasks.md | sha256:f77f2ee97c25438ced1af01bcc79c4b88aaab3c76661b52799027833f6032bab |  |
