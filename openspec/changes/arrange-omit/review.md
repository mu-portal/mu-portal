---
verdict: approve
phase: plan
reviewed_at: 2026-12-31T00:38:34+00:00
head: 4801b63527cd9fa78fc83125e84ebeaa78df387f
round: 2
next_id: 16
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
| A player sees both what a pane shows and what it leaves out, for the picked pane, without leaving arrange mode. | goal | The picked output shows its stream lists |
| A player edits both what a pane shows and what it leaves out, for the picked pane, without leaving arrange mode. | goal | Arrange mode sets what a pane leaves out; The show line lists the streams that the client saw; The default keys of arrange mode; A placed new block stays picked |
| A status bar line in layout mode that lists unmapped streams, perhaps up to N number. | goal | Arrange mode names the streams that no pane shows; A stream is unshown if no pane shows its line |
| A pop up or modal to show them all with a key/mouse click. | goal | A box lists the unshown streams; The default keys of arrange mode; Arrange mode has its own key context; The modal closes before the alert bar |
| Arrange mode gets the entry `arrange-omit`, which opens a text line for the `omit` of the picked output. | what-changes | Arrange mode sets what a pane leaves out; The show line lists the streams that the client saw; The default keys of arrange mode; A placed new block stays picked |
| The pane of a picked output shows its two lists of streams. | what-changes | The picked output shows its stream lists |
| While some stream shows in no pane, arrange mode has a row that names such streams. | what-changes | Arrange mode names the streams that no pane shows; A stream is unshown if no pane shows its line |
| The entry `arrange-list-unshown`, or a click on that row, opens a box with each such stream and the reason. | what-changes | A box lists the unshown streams; The default keys of arrange mode; Arrange mode has its own key context; The modal closes before the alert bar |
| The last row of a picked output gets `; omits`, and `- hide` comes before `</> size`. | what-changes | The last row of arrange mode names the state and its keys; The last row of arrange mode fits the screen |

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
| 1 | plan | pass | 4c48d0f587c3fb9d3709afa13196e376ac649219 | 13b5ee53fe7cc6ae31c7955911978d4e5b1f45ef5e20bb0134618e2a14ded522 | ee483b8a4ff7 | changes-requested | 15 | 0 | 0 | 0 |  |
| 2 | plan | check | 4801b63527cd9fa78fc83125e84ebeaa78df387f | 7d38346523ddd51575aa03fc5687ab070e5091563d5deb242efeb140dab212ad | 6a620ea43377 | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Scenario: The mode ends under the box"],"**THEN** no box shows, and arrange mode is off"] | fixed | 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | D6 closes the box only in `end_edit`, but a new configuration ends arrange mode through `follow_edit`, which never calls `Model::end_edit`. The box stays open with the mode off, against the scenario. A failed save and a change of the current world end the mode on the same path. |
| R-2 | 1 | 1 | blocker | deviates-design | wrong-behaviour | ["artifact",["specs/layout-editing/spec.md","Requirement: A stream is unshown if no pane shows its line"],"A pattern of an `omit` with no `*` and no `?` SHALL count as a line of that one stream."] | fixed | 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  | severity? should-fix 0.78 | A plain `omit` name of one output is listed as unshown although another output shows each line of that stream. Input: layout `default` plus `side` with `show = ["*"]` and `omit = ["pages"]`, and a page line in the streams `pages` and `main`. `main` shows the page, but the extra set of `pages` alone matches no `show` of `main` and the `omit` of `side`, so the row says `No pane shows: pages`. Page and channel rules of the built-in game types give such lines. |
| R-3 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D6: The box is one more content of a modal"],"`end_edit` closes it."] | fixed | 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | D6 closes the box in `end_edit`, but the end of the mode that the scenario names does not run it. A new configuration, a failed save and a change of the current world end the edit in the core, and the client then runs `follow_edit`, which calls `edits.end()` and clears the edit id. `follow_focus` closes only four named kinds of modal. The box then stays open over a client with the mode off. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Requirement: Arrange mode names the streams that no pane shows"],"Names with no room SHALL be counted as `+N`."] | fixed | 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | No test puts the row of unshown streams at its exact width and one column under it. The one scenario on the fit has 40 columns, where three names miss by 7 columns and two by 2. A fit that is one column off, or that forgets the columns of `+N`, passes it. The last row has both of these edges as scenarios. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Requirement: The picked output shows its stream lists"],"A pane with no room for the rows below the mark SHALL show neither."] | fixed | 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | No test has a pane with room for `shows` but not for `omits` below the mark. The requirement says that such a pane shows neither. The planned small pane has no `omit` and no row at all below the mark, so code that draws the first row and drops the second passes. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: The picked output shows its stream lists"],"These cells SHALL NOT have the style `arrange-content`."] | fixed | 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | No decision and no test holds the rule on the style of the new rows. The draw code adds `arrange-content` to each cell of the pane that `PaneView::covers` does not name, and `covers` knows only the frame, the mark and the touch points. D8 does not name `covers`, so the two rows can be dim with each planned test green. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Scenario: The notices stay"],"**THEN** the line stays open, the last row holds a reason that contains `notices`, and the layout does not change"] | fixed | 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | Task 2.1 names one test for two scenarios of a refused text. `!pages` fails in `Patterns::read`, and `notices` is a good pattern that `layout.apply` refuses later. A test of one of them does not prove the other. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Scenario: A letter under the box picks no block"],"**THEN** no box shows, arrange mode is on, and no block is picked"] | fixed | 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | No test of task 4.2 names the THEN step that no block is picked. `no_key_under_the_box_reaches_the_editor` checks the editor, and `esc_under_the_box_goes_back_to_the_mode` checks the mode. Today arrange mode takes each key before the modal, so a letter that still picks a block is the likely defect. |
| R-9 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D4: The layout computes the list"],"For each set that no output shows, it takes the names of `Layout::unshown`."] | fixed | 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | D4 writes a second copy of the rule of the warning: if no output shows the line, take Layout::unshown. route in mu-model holds that rule. unshown alone does not hold it, so the list and the warning can change apart. |
| R-10 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: The core keeps the sets of streams"],"`SeenStreams` also keeps the last 256 pairs of a world and a set of streams, without internal streams, and the one seen last goes to the back."] | fixed | 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | The seen sets of D3 need the same bounded, move-to-back list that SeenStreams::see already holds for names. The design plans a second block beside it and names no shared helper. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Goals / Non-Goals"],"The list of unshown streams and the warning use the same function, so they agree."] | fixed | 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | The fit of the new row and the agreement of the list with the routing hold over open domains, and the plan has only examples for them. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/layout-editing/spec.md","Requirement: A box lists the unshown streams"],"`<block> omits it` for the first output of the plan whose `omit` matches it"] | fixed | 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  | severity? should-fix 0.66 | The box can name an output that never takes the current world. With `side` of `worlds = ["beta/*"]` and `omit = ["pages"]`, and `alpha/aria` as the current world, an unshown `pages` gets `side omits it`. The warning reads only the outputs that admit the world. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: The layout computes the list"],"It does the same for a set of one name for each pattern of an `omit` with no `*` and no `?`."] | fixed | 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  | severity? should-fix 0.75 | A plain pattern is not always a stream name. `Pattern` takes `_foo`, `-foo` and `__player_names`, and `StreamName::new` refuses each of them. D4 makes a set of one stream from the pattern and does not say what happens then, so an `expect` there ends the client, and `StreamName::stored` would list an internal stream. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D8: The rows of the picked pane"],"The overlay of the pane of a picked output holds the rows `shows \\u2026` and `omits \\u2026`, below the mark and inside the frame."] | fixed | 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | The rows of D8 must end with an ellipsis when too wide, but D8 and Reuse name no cut helper. arrange_view has none for this, while the crate has Profile::cut and the constant ELLIPSIS. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: The omit line is a kind of the text line"],"It reads the text with `Patterns::read`, as `Show` does, and sets `TableChange::omit`."] | fixed | 4801b63527cd9fa78fc83125e84ebeaa78df387f | 1 |  |  | The accept of the Omit line differs from the Show arm only in the field of TableChange that it sets. D2 does not say that the two share one arm. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/arrange-omit/.openspec.yaml | 19a1e4b3c817fa65f2a723277c68857e1f7b0e16 |  |
| openspec/changes/arrange-omit/clarify.md | c3e9d2047ce919e03f85ab2f7483123181d09b9b |  |
| openspec/changes/arrange-omit/design.md | aba19689727064f9314daa1edcc44a5aececed0a |  |
| openspec/changes/arrange-omit/explore.md | 92230f04da57bbfc14c8118d1ad565d58fca648f |  |
| openspec/changes/arrange-omit/proposal.md | 62c989676db457e8c4ad2f87864fe9e953e50657 |  |
| openspec/changes/arrange-omit/specs/client-overlay/spec.md | 518076e22a00e094bb3a68fec303ee4f0a19818c |  |
| openspec/changes/arrange-omit/specs/layout-editing/spec.md | fcc878d2ccb6332020477da8a179c8759e357920 |  |
| openspec/changes/arrange-omit/tasks.md | sha256:c9df96bc4ea00acf43d472ee23d21a4f0f068d95b2335b3ca21c36e35354275a |  |
