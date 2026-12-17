---
verdict: approve-with-notes
phase: plan
reviewed_at: 2026-12-17T15:06:46+00:00
head: 9d52995e25e179902f1e308a87f818849aac8429
round: 1
next_id: 10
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
| Each command names the target that the user saw. | goal | A command says what the client showed |
| Let each of these commands name its target. The design of the fix decides the form, also for a target that is gone. | goal | The alert and the layout have an id; A command says what the client showed; A move of the focus counts in the shown list; A dismiss removes the shown alert |
| Look at the other commands that act on the layout on the screen, such as `pane-next`, and decide which ones need a name. | goal | A change of the layout needs the shown layout; A step of a stack needs the shown layout; The next layout starts at the key press |
| Write the rule into the decision page `client-layers`: one numbered sequence of changes, the cause of a change where it happens, and the target that the user saw. | goal | task 5.2 |
| **BREAKING** for a caller of `mu-model`: each command and each typed text carries one value, `Seen`. It says what the client showed: the world in focus, the worlds in their order, the id of the alert and the id of the layout. The snapshot gives this value. | what-changes | A command says what the client showed; The alert and the layout have an id |
| The snapshot gives an id to the alert and an id to the layout. Two alerts with the same text have two ids. | what-changes | The alert and the layout have an id |
| `alert-dismiss` removes the alert that the client showed, and no other one. | what-changes | A dismiss removes the shown alert |
| `connect`, `disconnect` and `refresh-player-names` with no world act on the world that the client showed in focus. | what-changes | A command says what the client showed |
| `focus-1` to `focus-9`, `focus-next` and `focus-prev` count in the list of the worlds that the client showed. | what-changes | A move of the focus counts in the shown list |
| A command that changes, saves or chooses the layout of the screen runs only if the client showed the layout that the core holds now. | what-changes | A change of the layout needs the shown layout |
| `layout-next` keeps the world and the layout of the key press until the server answers with the names of the layouts. | what-changes | The next layout starts at the key press |
| The page "Client layers" gets the three rules of the issue. | what-changes | task 5.2 |
| A command for a world that just left the list does nothing. The warning is `no world is named alpha/aria`, the same text as for a typed line. This also holds for `focus-3`. | what-changes | A command says what the client showed; A move of the focus counts in the shown list |
| A layout command does nothing after the focus or the layout changed. The warning is `the layout on the screen changed first, so this command changed nothing`. The text is in the history, so Up brings it back. | what-changes | A change of the layout needs the shown layout |
| `pane-next` and a click on a title do nothing in that case, with no warning. You press the key again. | what-changes | A step of a stack needs the shown layout |
| A dismiss of an alert that is gone does nothing, with no notice. A newer alert stays until you dismiss it too. | what-changes | A dismiss removes the shown alert |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach,plan-edges | should-fix | in-change | pap-1: D6 lets layout-use run after the layout changed, but the requirement and the answer Q2 stop each command that chooses the layout of the screen. Only D6 gives the exception, and neither the requirement nor the proposal states it.; ped-4: No scenario or task tests that `layout-use` still runs after the focus or the layout changed. The requirement stops a command that chooses the layout of the screen, and only D6 exempts `layout-use`. A check that also stops it passes each planned test, and it agrees with the words of the requirement. | specs/client-model/spec.md > Requirement: A change of the layout needs the shown layout — "THEN a command that changes, saves or chooses the layout of the screen SHALL change nothing and save nothing." | pap-1: Say in the requirement that layout-use needs no shown layout, with a scenario that it still runs after a change, and name the exception in What Changes of the proposal.; ped-4: Say in the requirement that `layout-use` sets the layout of the device and needs no shown layout. Add a scenario and the test `a_layout_of_the_device_needs_no_shown_layout` to task 3.1: after a change of the layout, `layout-use` with `mine` makes its call to the server, and the warning of D6 does not come. |  |  | unmet-requirement |
| R-2 | plan-edges | should-fix | in-change | No scenario or task tests that `layout-next` keeps the name of the layout from the key press. In the one scenario with a move, both worlds have the layout `default`, so code that keeps the choice and reads the name when the answer comes also gives `mine`. A later change of the layout has no test at all. | specs/client-model/spec.md > Requirement: The next layout starts at the key press — "A later move of the focus or a later change of the layout SHALL NOT change that." | Add a scenario and the test `the_next_layout_keeps_the_layout_of_the_key_press` to task 3.3: the screen has `default` at `layout-next`, then a configuration puts `mine` on the screen, and then the names `default`, `mine` and `wide` come. The core asks for `mine`, and not for `wide`. |  |  | false-test |
| R-3 | plan-edges | should-fix | in-change | No task dismisses the shown alert of a world that lost the focus before the key. D2 says that the focus does not matter, but a `dismiss` that looks for the id only in the two slots that show now passes all five planned tests and leaves that alert. It comes back when the user returns to the world. | design.md > D2: The alert has an id — "`Notices::dismiss` takes the id and removes the alert with that id, whatever world has the focus." | Add a scenario and the test `a_dismiss_reaches_an_alert_of_a_world_without_the_focus` to task 2.1: the client showed an error of `alpha/aria`, the focus moved to `beta/bryn`, the client dismisses, and then the focus goes back to `alpha/aria`. A snapshot holds no alert. |  |  | false-test |
| R-4 | plan-edges | should-fix | in-change | No task tests `focus-next` or `focus-prev` when the world that the client showed in focus is the one that left the list. `alpha/aria` still shows in each step scenario. Code that first drops the gone worlds from the shown list and then looks for the shown focus finds no start, does nothing, and passes each planned test. | specs/client-model/spec.md > Requirement: A move of the focus counts in the shown list — "`focus-next` and `focus-prev` SHALL start at the world that the client showed in focus" | Add a scenario and the test `a_step_starts_at_a_gone_world` to task 2.3: the client showed `alpha/aria`, `beta/bryn` and `gamma/gil` with `alpha/aria` in focus, and a new list does not hold `alpha/aria`, so `beta/bryn` has the focus. `focus-prev` gives the focus to `gamma/gil`. |  | severity? blocker 0.68 | false-test |
| R-5 | plan-fit | should-fix | in-change | AlertId and LayoutId each copy the counter newtype of EditId (u64, next, NONE), making three hand-written copies of one counter shape. | design.md > D2: The alert has an id — "`AlertId` is a counter in an opaque type in the form of `EditId`." | Name one shared counter in edge.rs (a small macro or a generic Counter<Tag>) that defines EditId, AlertId and LayoutId with next and NONE, or state in D2 why three copies are kept. |  | severity? suggestion 0.80 | drift |
| R-6 | plan-approach | suggestion | in-change | The proposal says that the warning for a gone world is the same text as for a typed line. At head, the warning for a typed line also ends with `, so the line goes nowhere`. The planned text is the one of a typed command. | proposal.md > What Changes — "The warning is `no world is named alpha/aria`, the same text as for a typed line." | Write in the proposal that it is the same text as for a typed command that names such a world. |  | severity? should-fix 0.61 |  |
| R-7 | plan-edges | suggestion | in-change | D6 guarantees that a layout command with a bad argument gets the warning about the layout if the layout changed. Both scenarios run the commands only with a good argument, so a check that runs after the parse of the argument passes them. | design.md > D6: A layout command needs the shown layout — "So a command with a bad argument also gets the warning about the layout if the layout changed." | Add one case with a bad argument, such as `layout-delete` with `0`, to `each_layout_command_stops_after_a_change_of_the_layout` in task 3.1, or list the case under `Not covered`. |  |  |  |
| R-8 | plan-edges | suggestion | in-change | A typed layout command that stops after the first world came has no shown world, so it goes into no history. The core counts it as taken, so the client clears the editor and the text is lost. The design says that Up brings it back. | design.md > D6: A layout command needs the shown layout — "So the client clears its editor, and the text is in the history of the shown world." | List the case with no shown world under `Not covered`, or give `Sent::Refused` for it so that the editor keeps the text, with a test in task 3.1. |  | scope? deviates-design 0.64 |  |
| R-9 | plan-edges | suggestion | in-change | I3 holds for any number of alerts, and its test compares two alerts of one world. Ids that repeat between the slots of two worlds would pass that test. | design.md > Invariants — "I3: An id of an alert never names a second alert." | Add a property with the library `proptest` to `crates/mu-model/tests/changes.rs`: over random inputs, each id of an alert in the snapshots always goes with one notice, also for the alerts of two worlds and of no world. Add a case with two worlds to `two_alerts_with_one_text_have_two_ids` if a property is too much. |  |  |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 9d52995e25e179902f1e308a87f818849aac8429 | 90fdf82e4eb6b8a61e135f61872902bd5e51a2431f19c128d952628d2b9194dc | 836ad8ba21bc | approve-with-notes | 9 | 0 | 0 | 0 |  |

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

- plan-approach: The intent map leaves out the item `Nothing else changes: no key, command, default or limit` and the list `Not in this change` of What Changes, because they state what the change does not do.
- plan-approach: The two tests and the two property tests that the design and the invariants name as existing are in crates/mu-tui/tests/update.rs, crates/mu-cli/tests/source_rules.rs and crates/mu-model/tests/changes.rs at head.
- plan-edges: I1: A call for a world with no name in the command always goes to the world that the client showed in focus \| enforced at State::world_arg in crates/mu-model/src/commands.rs \| boundary test a_world_command_for_a_gone_world_is_refused, a_world_command_with_no_shown_world_is_refused, and the property a_command_acts_only_on_what_the_client_showed
- plan-edges: I2: A layout command never makes a call unless the client showed the focus and the layout of the core \| enforced at the check of D6 in crates/mu-model/src/commands.rs \| boundary test the two tests each_layout_command_stops_*, and the property of task 3.4
- plan-edges: I3: An id of an alert never names a second alert \| enforced at Notices::place \| boundary test two_alerts_with_one_text_have_two_ids (one world only, see ped-7)
- plan-edges: I4: A new id of the layout always comes with a change that names the layout \| enforced at LayoutSet::stamp with the marks of the layout part \| boundary test the property a_snapshot_and_the_later_changes_give_the_state, if the follower copies layout_id as task 1.2 says
- plan-edges: I5: The numbers of two changes in a row always differ by one \| enforced at crates/mu-model/src/outbox.rs \| boundary test the existing property the_numbers_have_no_gap
- plan-edges: I6: The interface always holds only owned values \| enforced at crates/mu-cli/tests/source_rules.rs \| boundary test the existing test the_interface_of_mu_model_holds_owned_values
- plan-edges: I7: A dismiss never removes an alert that the client did not show \| enforced at Notices::dismiss \| boundary test a_dismiss_leaves_a_newer_alert and a_dismiss_with_no_shown_alert_changes_nothing. The converse after a move of the focus has none (ped-2)
- plan-edges: I8: A place past the shown list never moves the focus \| enforced at Command::FocusIndex \| boundary test a_place_past_the_shown_list_changes_nothing, with a place one past the end
- plan-edges: I9: A step of the focus always starts at the shown focus \| enforced at the new step in commands.rs \| boundary test none for a shown focus that left the list (ped-3)
- plan-edges: I10: layout-next always uses the name and the choice of the key press \| enforced at NextLayout \| boundary test for the choice only (ped-1)
- plan-edges: No enforcement script exists for these invariants, so no probe ran. The findings come from a read of the plan and of the code at head.
- plan-fit: Other Reuse rows checked: hint, no_world/unknown_world, name_after, next_shown and Snapshot impl exist and fit.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: A change of the layout needs the shown layout"],"THEN a command that changes, saves or chooses the layout of the screen SHALL change nothing and save nothing."] | fixed | 9ddca3c871b74e16861671d91942f3f04c593d11 | 1 |  |  | pap-1: D6 lets layout-use run after the layout changed, but the requirement and the answer Q2 stop each command that chooses the layout of the screen. Only D6 gives the exception, and neither the requirement nor the proposal states it.; ped-4: No scenario or task tests that `layout-use` still runs after the focus or the layout changed. The requirement stops a command that chooses the layout of the screen, and only D6 exempts `layout-use`. A check that also stops it passes each planned test, and it agrees with the words of the requirement. |
| R-2 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-model/spec.md","Requirement: The next layout starts at the key press"],"A later move of the focus or a later change of the layout SHALL NOT change that."] | fixed | 9ddca3c871b74e16861671d91942f3f04c593d11 | 1 |  |  | No scenario or task tests that `layout-next` keeps the name of the layout from the key press. In the one scenario with a move, both worlds have the layout `default`, so code that keeps the choice and reads the name when the answer comes also gives `mine`. A later change of the layout has no test at all. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D2: The alert has an id"],"`Notices::dismiss` takes the id and removes the alert with that id, whatever world has the focus."] | fixed | 9ddca3c871b74e16861671d91942f3f04c593d11 | 1 |  |  | No task dismisses the shown alert of a world that lost the focus before the key. D2 says that the focus does not matter, but a `dismiss` that looks for the id only in the two slots that show now passes all five planned tests and leaves that alert. It comes back when the user returns to the world. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/client-model/spec.md","Requirement: A move of the focus counts in the shown list"],"`focus-next` and `focus-prev` SHALL start at the world that the client showed in focus"] | fixed | 9ddca3c871b74e16861671d91942f3f04c593d11 | 1 |  | severity? blocker 0.68 | No task tests `focus-next` or `focus-prev` when the world that the client showed in focus is the one that left the list. `alpha/aria` still shows in each step scenario. Code that first drops the gone worlds from the shown list and then looks for the shown focus finds no start, does nothing, and passes each planned test. |
| R-5 | 1 | 1 | should-fix | in-change | drift | ["artifact",["design.md","D2: The alert has an id"],"`AlertId` is a counter in an opaque type in the form of `EditId`."] | fixed | 9ddca3c871b74e16861671d91942f3f04c593d11 | 1 |  | severity? suggestion 0.80 | AlertId and LayoutId each copy the counter newtype of EditId (u64, next, NONE), making three hand-written copies of one counter shape. |
| R-6 | 1 | 1 | suggestion | in-change |  | ["artifact",["proposal.md","What Changes"],"The warning is `no world is named alpha/aria`, the same text as for a typed line."] | fixed | 9ddca3c871b74e16861671d91942f3f04c593d11 | 1 |  | severity? should-fix 0.61 | The proposal says that the warning for a gone world is the same text as for a typed line. At head, the warning for a typed line also ends with `, so the line goes nowhere`. The planned text is the one of a typed command. |
| R-7 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D6: A layout command needs the shown layout"],"So a command with a bad argument also gets the warning about the layout if the layout changed."] | fixed | 9ddca3c871b74e16861671d91942f3f04c593d11 | 1 |  |  | D6 guarantees that a layout command with a bad argument gets the warning about the layout if the layout changed. Both scenarios run the commands only with a good argument, so a check that runs after the parse of the argument passes them. |
| R-8 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","D6: A layout command needs the shown layout"],"So the client clears its editor, and the text is in the history of the shown world."] | fixed | 9ddca3c871b74e16861671d91942f3f04c593d11 | 1 |  | scope? deviates-design 0.64 | A typed layout command that stops after the first world came has no shown world, so it goes into no history. The core counts it as taken, so the client clears the editor and the text is lost. The design says that Up brings it back. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I3: An id of an alert never names a second alert."] | fixed | 9ddca3c871b74e16861671d91942f3f04c593d11 | 1 |  |  | I3 holds for any number of alerts, and its test compares two alerts of one world. Ids that repeat between the slots of two worlds would pass that test. |

## Reviewed files

| path | content | patch |
|---|---|---|
| openspec/changes/command-targets/.openspec.yaml | 33842ab51c5b0eb137861c93b2a50b7c9913388c |  |
| openspec/changes/command-targets/clarify.md | f22cdec50ddebe76d8fd884cec73c78c9cc59a7a |  |
| openspec/changes/command-targets/design.md | 8f9cefa038ec5badcf376f12a1aeea1f6b1c8b31 |  |
| openspec/changes/command-targets/proposal.md | 4a0b979deb7df720d9c085fe7b32be5c5a193461 |  |
| openspec/changes/command-targets/specs/client-model/spec.md | deae2d8faa4172d33ecf00feb39a4b344eb964ba |  |
| openspec/changes/command-targets/tasks.md | sha256:c50bb0899c27c0191075a48ee62d7996c6e11153d975f57b0b32fc4fcbc88eb1 |  |
