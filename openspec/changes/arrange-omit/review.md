---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-31T00:19:38+00:00
head: 4c48d0f587c3fb9d3709afa13196e376ac649219
round: 1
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
| R-1 | plan-approach | blocker | in-change | D6 closes the box only in `end_edit`, but a new configuration ends arrange mode through `follow_edit`, which never calls `Model::end_edit`. The box stays open with the mode off, against the scenario. A failed save and a change of the current world end the mode on the same path. | specs/layout-editing/spec.md > Scenario: The mode ends under the box — "**THEN** no box shows, and arrange mode is off" | In D6 and task 4.2, close the box on each path that ends the mode: in `follow_edit` of `crates/mu-tui/src/model.rs`, where the core ended the edit, and in `end_edit`. |  |  | unmet-requirement |
| R-2 | plan-edges | blocker | deviates-design | A plain `omit` name of one output is listed as unshown although another output shows each line of that stream. Input: layout `default` plus `side` with `show = ["*"]` and `omit = ["pages"]`, and a page line in the streams `pages` and `main`. `main` shows the page, but the extra set of `pages` alone matches no `show` of `main` and the `omit` of `side`, so the row says `No pane shows: pages`. Page and channel rules of the built-in game types give such lines. | specs/layout-editing/spec.md > Requirement: A stream is unshown if no pane shows its line — "A pattern of an `omit` with no `*` and no `?` SHALL count as a line of that one stream."; scope basis: design.md > D4: The layout computes the list — "It does the same for a set of one name for each pattern of an `omit` with no `*` and no `?`." | Let a plain `omit` name count as a line only if no seen set of the current world holds that name, in the requirement and in D4. Add a scenario with the `side` output above and a seen page, with no row as its THEN, and a test `a_page_that_main_shows_is_not_named_for_another_omit` in task 1.1. |  | severity? should-fix 0.78 | wrong-behaviour |
| R-3 | plan-edges | should-fix | in-change | D6 closes the box in `end_edit`, but the end of the mode that the scenario names does not run it. A new configuration, a failed save and a change of the current world end the edit in the core, and the client then runs `follow_edit`, which calls `edits.end()` and clears the edit id. `follow_focus` closes only four named kinds of modal. The box then stays open over a client with the mode off. | design.md > D6: The box is one more content of a modal — "`end_edit` closes it." | Name in D6 and task 4.2 one place that each end of the mode passes, such as a check in `sync` after `follow_edit` and `follow_focus` that closes the box if arrange mode is off. Make `the_end_of_the_mode_closes_the_box` cover a new configuration, a failed save and a change of the current world. |  |  | unmet-requirement |
| R-4 | plan-edges | should-fix | in-change | No test puts the row of unshown streams at its exact width and one column under it. The one scenario on the fit has 40 columns, where three names miss by 7 columns and two by 2. A fit that is one column off, or that forgets the columns of `+N`, passes it. The last row has both of these edges as scenarios. | specs/layout-editing/spec.md > Requirement: Arrange mode names the streams that no pane shows — "Names with no room SHALL be counted as `+N`." | Add to task 4.1 a test in `crates/mu-tui/tests/arrange.rs` with `chan-a`, `chan-b` and `chan-c` at 47 columns, where all three show, and at 46 columns, where the row is ` No pane shows: chan-a, chan-b +1 · ' list`. |  |  | false-test |
| R-5 | plan-edges | should-fix | in-change | No test has a pane with room for `shows` but not for `omits` below the mark. The requirement says that such a pane shows neither. The planned small pane has no `omit` and no row at all below the mark, so code that draws the first row and drops the second passes. | specs/layout-editing/spec.md > Requirement: The picked output shows its stream lists — "A pane with no room for the rows below the mark SHALL show neither." | Add to task 3.1 a test of one picked output with an `omit`, at the height where both rows just fit and at one row less, where neither shows. |  |  | false-test |
| R-6 | plan-edges | should-fix | in-change | No decision and no test holds the rule on the style of the new rows. The draw code adds `arrange-content` to each cell of the pane that `PaneView::covers` does not name, and `covers` knows only the frame, the mark and the touch points. D8 does not name `covers`, so the two rows can be dim with each planned test green. | specs/layout-editing/spec.md > Requirement: The picked output shows its stream lists — "These cells SHALL NOT have the style `arrange-content`." | Say in D8 that `covers` holds the cells of the two rows. In `the_picked_pane_shows_both_lists` of task 3.1, make sure that no cell of the two rows is dim, with the helpers `cells_of` and `dim`. |  |  | unmet-requirement |
| R-7 | plan-edges | should-fix | in-change | Task 2.1 names one test for two scenarios of a refused text. `!pages` fails in `Patterns::read`, and `notices` is a good pattern that `layout.apply` refuses later. A test of one of them does not prove the other. | specs/layout-editing/spec.md > Scenario: The notices stay — "**THEN** the line stays open, the last row holds a reason that contains `notices`, and the layout does not change" | Add the test `an_omit_of_the_notices_keeps_the_line` to task 2.1. It types `notices` on `main` of the layout `default`, and checks the open line, the reason and the same layout. |  |  | false-test |
| R-8 | plan-edges | should-fix | in-change | No test of task 4.2 names the THEN step that no block is picked. `no_key_under_the_box_reaches_the_editor` checks the editor, and `esc_under_the_box_goes_back_to_the_mode` checks the mode. Today arrange mode takes each key before the modal, so a letter that still picks a block is the likely defect. | specs/layout-editing/spec.md > Scenario: A letter under the box picks no block — "**THEN** no box shows, arrange mode is on, and no block is picked" | Add the test `a_letter_under_the_box_picks_no_block` to task 4.2. It presses `a` and Esc, and checks that the last row starts with ` ARRANGE`. |  |  | false-test |
| R-9 | plan-fit | should-fix | in-change | D4 writes a second copy of the rule of the warning: if no output shows the line, take Layout::unshown. route in mu-model holds that rule. unshown alone does not hold it, so the list and the warning can change apart. | design.md > D4: The layout computes the list — "For each set that no output shows, it takes the names of `Layout::unshown`." | In D4 and task 1.1, add one method of Layout that gives the missing streams of a line (empty if `showing` finds an output, else `unshown`). Call it from `route` in crates/mu-model/src/state.rs and from the function of D4. |  |  | drift |
| R-10 | plan-fit | should-fix | in-change | The seen sets of D3 need the same bounded, move-to-back list that SeenStreams::see already holds for names. The design plans a second block beside it and names no shared helper. | design.md > D3: The core keeps the sets of streams — "`SeenStreams` also keeps the last 256 pairs of a world and a set of streams, without internal streams, and the one seen " | In D3, name one function of streams.rs that puts an item at the back of a VecDeque with a limit (move it if present, else drop the oldest at the limit), and use it for the names with 64 and the sets with 256. |  |  | drift |
| R-11 | plan-edges | suggestion | in-change | The fit of the new row and the agreement of the list with the routing hold over open domains, and the plan has only examples for them. | design.md > Goals / Non-Goals — "The list of unshown streams and the warning use the same function, so they agree." | Use proptest, as `the_last_row_fits_each_width` in `crates/mu-tui/tests/arrange.rs` does: for each width and list of names, the row fits and the names plus N equal the list. In `crates/mu-config/tests/layout.rs`, make sure that a seen set that an output shows adds no name. |  |  |  |
| R-12 | plan-edges | suggestion | in-change | The box can name an output that never takes the current world. With `side` of `worlds = ["beta/*"]` and `omit = ["pages"]`, and `alpha/aria` as the current world, an unshown `pages` gets `side omits it`. The warning reads only the outputs that admit the world. | specs/layout-editing/spec.md > Requirement: A box lists the unshown streams — "`<block> omits it` for the first output of the plan whose `omit` matches it" | Limit the reason and the plain `omit` names to outputs of the plan that admit the current world, and test it in task 1.1. |  | severity? should-fix 0.66 |  |
| R-13 | plan-edges | suggestion | in-change | A plain pattern is not always a stream name. `Pattern` takes `_foo`, `-foo` and `__player_names`, and `StreamName::new` refuses each of them. D4 makes a set of one stream from the pattern and does not say what happens then, so an `expect` there ends the client, and `StreamName::stored` would list an internal stream. | design.md > D4: The layout computes the list — "It does the same for a set of one name for each pattern of an `omit` with no `*` and no `?`." | Say in D4 that a pattern that `StreamName::new` refuses gives no name, and test `__player_names` and `-foo` in task 1.1. |  | severity? should-fix 0.75 |  |
| R-14 | plan-fit | suggestion | in-change | The rows of D8 must end with an ellipsis when too wide, but D8 and Reuse name no cut helper. arrange_view has none for this, while the crate has Profile::cut and the constant ELLIPSIS. | design.md > D8: The rows of the picked pane — "The overlay of the pane of a picked output holds the rows `shows …` and `omits …`, below the mark and inside the frame." | Name in D8 and in Reuse that the rows are cut with `Profile::cut` of width.rs and `text_row::ELLIPSIS`, and write no new cut in arrange_view.rs. |  |  |  |
| R-15 | plan-fit | suggestion | in-change | The accept of the Omit line differs from the Show arm only in the field of TableChange that it sets. D2 does not say that the two share one arm. | design.md > D2: The omit line is a kind of the text line — "It reads the text with `Patterns::read`, as `Show` does, and sets `TableChange::omit`." | Say in D2 that Show and Omit share one helper of accept, with the TableChange (show or omit) as its parameter. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 4c48d0f587c3fb9d3709afa13196e376ac649219 | 13b5ee53fe7cc6ae31c7955911978d4e5b1f45ef5e20bb0134618e2a14ded522 | ee483b8a4ff7 | changes-requested | 15 | 0 | 0 | 0 |  |

## Judge

judge: 30 questions, 0.001 USD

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

- plan-approach: The widths of the last row in the delta spec agree with `fit` in `arrange_view.rs`: with the order of D7, `size` is the part that drops at 80 columns for `main` and for `notices`.
- plan-edges: I1: A quiet stream is never listed \| enforced at Layout::unshown, which D4 uses \| boundary test a_quiet_stream_is_not_unshown
- plan-edges: I2: A set that an output shows gives no name \| enforced at the new function of D4 \| boundary test a_shown_line_gives_no_unshown_stream. The plain omit names break the claim for a stream, see ped-1
- plan-edges: I3: The core holds at most 256 seen sets \| enforced at SeenStreams \| boundary test the_oldest_set_of_streams_goes. It should hold the set at 255 newer sets and drop it at 256, and see one old set again
- plan-edges: I4: The box never changes the layout \| enforced at the modal content \| boundary test the_box_of_unshown_streams_changes_nothing
- plan-edges: I5: No key reaches an editor in arrange mode, also with the box open \| enforced at dispatch_key, where arrange mode comes before the modal today \| boundary test no_key_under_the_box_reaches_the_editor
- plan-edges: I6: The box never stays open with the mode off \| enforced at end_edit in D6, which does not run for each end, see ped-2 \| boundary test the_end_of_the_mode_closes_the_box
- plan-edges: I7: The new row always fits the screen \| enforced at the fit of D5 \| boundary test none, see ped-3
- plan-edges: I8: A pane shows both rows or neither \| enforced at the overlay of D8 \| boundary test none, see ped-4
- plan-edges: I9: The new rows never have the style arrange-content \| enforced at none \| boundary test none, see ped-5
- plan-edges: I10: An internal stream is never listed \| enforced at SeenStreams for seen sets, and at none for a plain omit name \| boundary test an_internal_stream_is_in_no_set, see ped-9
- plan-edges: More inputs that no scenario and no line of Not covered names: no current world; a world that gets a new id, whose seen sets hold the old id; and the key of the box during a drag of a block, where the modal takes the release, so the landing mark stays until the next press.
- plan-edges: The modified requirements keep each scenario of the current specs, so no check is weakened. No planned test is of a kind that is out of scope.
- plan-edges: No enforcement script exists for this change, so no probe ran. Each finding comes from a read of the code.
- plan-fit: The function of D8 for the shown patterns can also serve Layout::rename in crates/mu-config/src/layout/change.rs:318-324, which turns default_streams into Patterns itself.
- plan-fit: The other rows of Reuse (LineKind::Show, SeenStreams, Layout::unshown, the contents of modal.rs) name the closest patterns. No library row of the OpenSpec context applies to them.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Scenario: The mode ends under the box"],"**THEN** no box shows, and arrange mode is off"] |  |  |  |  |  | D6 closes the box only in `end_edit`, but a new configuration ends arrange mode through `follow_edit`, which never calls `Model::end_edit`. The box stays open with the mode off, against the scenario. A failed save and a change of the current world end the mode on the same path. |
| R-2 | 1 | 1 | blocker | deviates-design | wrong-behaviour | ["artifact",["specs/layout-editing/spec.md","Requirement: A stream is unshown if no pane shows its line"],"A pattern of an `omit` with no `*` and no `?` SHALL count as a line of that one stream."] |  |  |  |  | severity? should-fix 0.78 | A plain `omit` name of one output is listed as unshown although another output shows each line of that stream. Input: layout `default` plus `side` with `show = ["*"]` and `omit = ["pages"]`, and a page line in the streams `pages` and `main`. `main` shows the page, but the extra set of `pages` alone matches no `show` of `main` and the `omit` of `side`, so the row says `No pane shows: pages`. Page and channel rules of the built-in game types give such lines. |
| R-3 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["design.md","D6: The box is one more content of a modal"],"`end_edit` closes it."] |  |  |  |  |  | D6 closes the box in `end_edit`, but the end of the mode that the scenario names does not run it. A new configuration, a failed save and a change of the current world end the edit in the core, and the client then runs `follow_edit`, which calls `edits.end()` and clears the edit id. `follow_focus` closes only four named kinds of modal. The box then stays open over a client with the mode off. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Requirement: Arrange mode names the streams that no pane shows"],"Names with no room SHALL be counted as `+N`."] |  |  |  |  |  | No test puts the row of unshown streams at its exact width and one column under it. The one scenario on the fit has 40 columns, where three names miss by 7 columns and two by 2. A fit that is one column off, or that forgets the columns of `+N`, passes it. The last row has both of these edges as scenarios. |
| R-5 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Requirement: The picked output shows its stream lists"],"A pane with no room for the rows below the mark SHALL show neither."] |  |  |  |  |  | No test has a pane with room for `shows` but not for `omits` below the mark. The requirement says that such a pane shows neither. The planned small pane has no `omit` and no row at all below the mark, so code that draws the first row and drops the second passes. |
| R-6 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/layout-editing/spec.md","Requirement: The picked output shows its stream lists"],"These cells SHALL NOT have the style `arrange-content`."] |  |  |  |  |  | No decision and no test holds the rule on the style of the new rows. The draw code adds `arrange-content` to each cell of the pane that `PaneView::covers` does not name, and `covers` knows only the frame, the mark and the touch points. D8 does not name `covers`, so the two rows can be dim with each planned test green. |
| R-7 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Scenario: The notices stay"],"**THEN** the line stays open, the last row holds a reason that contains `notices`, and the layout does not change"] |  |  |  |  |  | Task 2.1 names one test for two scenarios of a refused text. `!pages` fails in `Patterns::read`, and `notices` is a good pattern that `layout.apply` refuses later. A test of one of them does not prove the other. |
| R-8 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/layout-editing/spec.md","Scenario: A letter under the box picks no block"],"**THEN** no box shows, arrange mode is on, and no block is picked"] |  |  |  |  |  | No test of task 4.2 names the THEN step that no block is picked. `no_key_under_the_box_reaches_the_editor` checks the editor, and `esc_under_the_box_goes_back_to_the_mode` checks the mode. Today arrange mode takes each key before the modal, so a letter that still picks a block is the likely defect. |
| R-9 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D4: The layout computes the list"],"For each set that no output shows, it takes the names of `Layout::unshown`."] |  |  |  |  |  | D4 writes a second copy of the rule of the warning: if no output shows the line, take Layout::unshown. route in mu-model holds that rule. unshown alone does not hold it, so the list and the warning can change apart. |
| R-10 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D3: The core keeps the sets of streams"],"`SeenStreams` also keeps the last 256 pairs of a world and a set of streams, without internal streams, and the one seen last goes to the back."] |  |  |  |  |  | The seen sets of D3 need the same bounded, move-to-back list that SeenStreams::see already holds for names. The design plans a second block beside it and names no shared helper. |
| R-11 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Goals / Non-Goals"],"The list of unshown streams and the warning use the same function, so they agree."] |  |  |  |  |  | The fit of the new row and the agreement of the list with the routing hold over open domains, and the plan has only examples for them. |
| R-12 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/layout-editing/spec.md","Requirement: A box lists the unshown streams"],"`<block> omits it` for the first output of the plan whose `omit` matches it"] |  |  |  |  | severity? should-fix 0.66 | The box can name an output that never takes the current world. With `side` of `worlds = ["beta/*"]` and `omit = ["pages"]`, and `alpha/aria` as the current world, an unshown `pages` gets `side omits it`. The warning reads only the outputs that admit the world. |
| R-13 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D4: The layout computes the list"],"It does the same for a set of one name for each pattern of an `omit` with no `*` and no `?`."] |  |  |  |  | severity? should-fix 0.75 | A plain pattern is not always a stream name. `Pattern` takes `_foo`, `-foo` and `__player_names`, and `StreamName::new` refuses each of them. D4 makes a set of one stream from the pattern and does not say what happens then, so an `expect` there ends the client, and `StreamName::stored` would list an internal stream. |
| R-14 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D8: The rows of the picked pane"],"The overlay of the pane of a picked output holds the rows `shows \\u2026` and `omits \\u2026`, below the mark and inside the frame."] |  |  |  |  |  | The rows of D8 must end with an ellipsis when too wide, but D8 and Reuse name no cut helper. arrange_view has none for this, while the crate has Profile::cut and the constant ELLIPSIS. |
| R-15 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D2: The omit line is a kind of the text line"],"It reads the text with `Patterns::read`, as `Show` does, and sets `TableChange::omit`."] |  |  |  |  |  | The accept of the Omit line differs from the Show arm only in the field of TableChange that it sets. D2 does not say that the two share one arm. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/arrange-omit/.openspec.yaml | 19a1e4b3c817fa65f2a723277c68857e1f7b0e16 |  |
| openspec/changes/arrange-omit/clarify.md | 8a4085e3178bf79da6e8e7dc66fefa09eed8ff51 |  |
| openspec/changes/arrange-omit/design.md | dc60a33496d9f582000eed4526756681a15a175a |  |
| openspec/changes/arrange-omit/explore.md | 92230f04da57bbfc14c8118d1ad565d58fca648f |  |
| openspec/changes/arrange-omit/proposal.md | 62c989676db457e8c4ad2f87864fe9e953e50657 |  |
| openspec/changes/arrange-omit/specs/client-overlay/spec.md | 518076e22a00e094bb3a68fec303ee4f0a19818c |  |
| openspec/changes/arrange-omit/specs/layout-editing/spec.md | 192c16a487e446d332aebdb5f4a6b0fa0f98bd07 |  |
| openspec/changes/arrange-omit/tasks.md | sha256:c26852a99f19ad16ff406467391366da6bff437c5aff076ccb79dce2cf954d30 |  |
