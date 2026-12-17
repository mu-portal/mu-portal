---
verdict: approve-with-notes
phase: implementation
reviewed_at: 2026-12-17T16:26:23+00:00
head: df417183c2c46154ed15ca54ee0d384d46b595ca
round: 4
next_id: 14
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
| R-13 | verify | should-fix | in-change | D2 says that one private macro defines the three id types. At head, the macro gives only `NONE` and `next`, and each type with its derives is written by hand outside it. The code has a good reason, the source rule of the interface reads no macro, but design.md records no deviation. | design.md > D2: The alert has an id — "so one small private macro in `edge.rs` defines the three types with `NONE` and `next`" | Keep the code. In D2 of design.md, say that the macro gives each type its `NONE` and its `next`, and that each type stands outside the macro because the source rule reads no macro. Correct the same words about `LayoutId` in D3. |  |  | drift |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 9d52995e25e179902f1e308a87f818849aac8429 | 90fdf82e4eb6b8a61e135f61872902bd5e51a2431f19c128d952628d2b9194dc | 836ad8ba21bc | approve-with-notes | 9 | 0 | 0 | 0 |  |
| 2 | implementation | pass | 1d5875588b15bd9ad89e4d43ff5d19a76ed6e221 | f3a5b2784e43597e8deb965f9c66a8499206e47c295459e4f8b4d833bced34c7 | 3cc8c6dec83d | changes-requested | 3 | 0 | 0 | 9 |  |
| 3 | implementation | retry | 86bf73d9839098658224a6b9db7a22622e9d9a4c | f3a5b2784e43597e8deb965f9c66a8499206e47c295459e4f8b4d833bced34c7 | 3cc8c6dec83d | approve | 0 | 0 | 0 | 3 |  |
| 4 | implementation | pass | df417183c2c46154ed15ca54ee0d384d46b595ca | f3a5b2784e43597e8deb965f9c66a8499206e47c295459e4f8b4d833bced34c7 | 3cc8c6dec83d | approve-with-notes | 1 | 0 | 0 | 0 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| The alert and the layout have an id | MET | crates/mu-model/src/state/notices.rs:156 — "let id = self.last_alert.next();"; crates/mu-model/src/state/layout_set.rs:133 — ".is_some_and(\|(held, kept)\| held == name && kept == layout);"; crates/mu-model/tests/seen.rs:66 — "assert_ne!(first.id, second.id);"; crates/mu-model/tests/seen.rs:106 — "assert_ne!(before.layout_id, after.layout_id);"; crates/mu-model/tests/seen.rs:116 — "assert_eq!(before, ids());" |  | 4 |
| A command says what the client showed | MET | crates/mu-model/src/commands.rs:576 — "match self.world_arg(world.or_else(\|\| seen.focus.clone()), name) {"; crates/mu-tui/src/model.rs:284 — "self.core.run(self.seen.seen(), command);"; crates/mu-tui/src/update.rs:1289 — "let sent = model.core().send(model.seen.seen(), text, mode);"; crates/mu-model/tests/seen.rs:257 — "(vec![], Some(warning("no world is named alpha/aria")))"; crates/mu-tui/tests/update.rs:5266 — "assert_eq!(effects, [connect_aria()]);" |  | 4 |
| A move of the focus counts in the shown list | MET | crates/mu-model/src/commands.rs:540 — "let Some(world) = place.and_then(\|place\| seen.worlds.get(place)) else {"; crates/mu-model/src/commands.rs:527 — "after.iter().chain(before).find_map(shown)"; crates/mu-model/tests/seen.rs:296 — "assert_eq!(focus(&rig).as_deref(), Some(BRYN));"; crates/mu-model/tests/seen.rs:358 — "assert_eq!(focus(&rig).as_deref(), Some(GIL));" |  | 4 |
| A dismiss removes the shown alert | MET | crates/mu-model/src/state/notices.rs:226 — "self.alerts.retain(\|_, alert\| alert.id != id);"; crates/mu-model/src/commands.rs:469 — "if let Some(alert) = seen.alert {"; crates/mu-model/tests/seen.rs:145 — "assert_eq!((rig.changed(), rig.alert()), (vec![], newer));"; crates/mu-model/tests/seen.rs:173 — "assert_eq!(rig.alert(), None);" |  | 4 |
| A change of the layout needs the shown layout | MET | crates/mu-model/src/commands.rs:448 — "\|\| (self.focused() == seen.focus.as_deref() && self.layout_id() == seen.layout)"; crates/mu-model/src/commands.rs:455 — ""the layout on the screen changed first, so this command changed nothing","; crates/mu-model/tests/seen.rs:428 — "(effects, after, rig.alert()) == (vec![], before, Some(warning(STOPPED)))"; crates/mu-model/tests/seen.rs:498 — "assert_eq!(rig.take().0, [use_of("mine", Choice::Default)]);"; crates/mu-model/tests/seen.rs:579 — "assert_eq!(rig.notices(ARIA, Level::Info)[before..], *answer);" |  | 4 |
| A step of a stack needs the shown layout | MET | crates/mu-model/src/commands.rs:295 — "Command::PaneNext \| Command::PaneFront(_) => Self::Layout,"; crates/mu-model/tests/seen.rs:601 — "assert_eq!(rig.changed(), [], "{command:?}");"; crates/mu-model/tests/seen.rs:627 — "assert_eq!(rig.snapshot().layout.fronts, [front]);" |  | 4 |
| The next layout starts at the key press | MET | crates/mu-model/src/commands.rs:501 — "after: self.layouts.name_of(self.focused()).to_owned(),"; crates/mu-model/src/layouts.rs:373 — "choice: next.choice,"; crates/mu-model/tests/seen.rs:668 — "[use_of("mine", entry)]"; crates/mu-model/tests/seen.rs:687 — "[use_of("mine", Choice::Default)]" |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Two alerts with one text | crates/mu-model/tests/seen.rs: two_alerts_with_one_text_have_two_ids | covered | pass | 4 |
| A layout changes | crates/mu-model/tests/seen.rs: another_content_is_another_layout | covered | pass | 4 |
| The same content under another name | crates/mu-model/tests/seen.rs: another_name_is_another_layout | covered | pass | 4 |
| Alerts of two worlds | crates/mu-model/tests/seen.rs: alerts_of_two_worlds_have_two_ids | covered | pass | 4 |
| A line comes | crates/mu-model/tests/seen.rs: a_line_keeps_the_ids | covered | pass | 4 |
| The focus moved before a connect | crates/mu-model/tests/seen.rs: a_world_command_is_for_the_shown_world | covered | pass | 4 |
| The shown world left the list | crates/mu-model/tests/seen.rs: a_world_command_for_a_gone_world_is_refused | covered | pass | 4 |
| The client showed no world | crates/mu-model/tests/seen.rs: a_world_command_with_no_shown_world_is_refused | covered | pass | 4 |
| A command that names its world | crates/mu-model/tests/seen.rs: a_named_world_wins_over_the_shown_one | covered | pass | 4 |
| A new world before the place | crates/mu-model/tests/seen.rs: a_place_counts_in_the_shown_list | covered | pass | 4 |
| A typed place | crates/mu-model/tests/seen.rs: a_typed_place_counts_in_the_shown_list | covered | pass | 4 |
| The world at the place left the list | crates/mu-model/tests/seen.rs: a_place_of_a_gone_world_is_refused | covered | pass | 4 |
| A place past the end of the list | crates/mu-model/tests/seen.rs: a_place_past_the_shown_list_changes_nothing | covered | pass | 4 |
| The focus moved before a step | crates/mu-model/tests/seen.rs: a_step_starts_at_the_shown_world | covered | pass | 4 |
| The next world left the list | crates/mu-model/tests/seen.rs: a_step_skips_a_gone_world | covered | pass | 4 |
| The shown world in focus left the list | crates/mu-model/tests/seen.rs: a_step_starts_at_a_gone_world | covered | pass | 4 |
| A step back over the start | crates/mu-model/tests/seen.rs: a_step_back_goes_over_the_start | covered | pass | 4 |
| No other shown world is left | crates/mu-model/tests/seen.rs: a_step_with_no_other_world_changes_nothing | covered | pass | 4 |
| The client showed the newest alert | crates/mu-model/tests/seen.rs: a_dismiss_removes_the_shown_alert | covered | pass | 4 |
| A newer alert of the same world | crates/mu-model/tests/seen.rs: a_dismiss_leaves_a_newer_alert | covered | pass | 4 |
| A newer alert with the same text | crates/mu-model/tests/seen.rs: a_dismiss_leaves_a_newer_alert_with_the_same_text | covered | pass | 4 |
| A newer alert hides the shown one | crates/mu-model/tests/seen.rs: a_dismiss_reaches_an_alert_behind_a_newer_one | covered | pass | 4 |
| The world of the shown alert lost the focus | crates/mu-model/tests/seen.rs: a_dismiss_reaches_an_alert_of_a_world_without_the_focus | covered | pass | 4 |
| The client showed no alert | crates/mu-model/tests/seen.rs: a_dismiss_with_no_shown_alert_changes_nothing | covered | pass | 4 |
| Each command after a change of the layout | crates/mu-model/tests/seen.rs: each_layout_command_stops_after_a_change_of_the_layout | covered | pass | 4 |
| Each command after a move of the focus | crates/mu-model/tests/seen.rs: each_layout_command_stops_after_a_move_of_the_focus | covered | pass | 4 |
| A typed command after a change of the layout | crates/mu-model/tests/seen.rs: a_typed_layout_command_stays_in_the_editor | covered | pass | 4 |
| A bad argument after a change of the layout | crates/mu-model/tests/seen.rs: each_layout_command_stops_after_a_change_of_the_layout | covered | pass | 4 |
| A layout of the device after a change of the layout | crates/mu-model/tests/seen.rs: a_layout_of_the_device_needs_no_shown_layout | covered | pass | 4 |
| The layout is the shown one | crates/mu-model/tests/seen.rs: a_line_and_an_unseen_mark_stop_no_layout_command | covered | pass | 4 |
| The shown layout came back | crates/mu-model/tests/seen.rs: a_layout_that_came_back_stops_no_command | covered | pass | 4 |
| A command that only prints | crates/mu-model/tests/seen.rs: a_command_that_prints_needs_no_shown_layout | covered | pass | 4 |
| The layout changed before a step | crates/mu-model/tests/seen.rs: a_stack_stays_after_a_change_of_the_layout | covered | pass | 4 |
| The layout is the shown one | crates/mu-model/tests/seen.rs: a_stack_steps_with_the_shown_layout | covered | pass | 4 |
| The focus moves before the names come | crates/mu-model/tests/seen.rs: the_next_layout_keeps_the_world_of_the_key_press | covered | pass | 4 |
| The layout changes before the names come | crates/mu-model/tests/seen.rs: the_next_layout_keeps_the_layout_of_the_key_press | covered | pass | 4 |
| The names come at once | crates/mu-model/tests/seen.rs: the_next_layout_of_the_device | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `cargo nextest run -p mu-model -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-model --test seen --test changes --locked`
- exit 0: `cargo nextest run -p mu-model -p mu-tui -p mu-cli --locked`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(dismiss)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(world)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(/^a_(typed_)?(place|step)/)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(layout) + test(prints)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(stack)'`
- exit 0: `cargo nextest run -p mu-model --test changes --locked`
- exit 0: `cargo nextest run -p mu-tui --test update --locked`
- exit 0: `mise run lint:changes`
- exit 0: `cargo run -p mu-model --release --locked --example copy_cost`
- exit 0: `mise run docs:check`
- exit 0: `mise run check && mise run docs:check`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=two_alerts_with_one_text_have_two_ids)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=alerts_of_two_worlds_have_two_ids)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=another_content_is_another_layout)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=another_name_is_another_layout)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_line_keeps_the_ids)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_dismiss_removes_the_shown_alert)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_dismiss_leaves_a_newer_alert)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_dismiss_leaves_a_newer_alert_with_the_same_text)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_dismiss_reaches_an_alert_behind_a_newer_one)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_dismiss_reaches_an_alert_of_a_world_without_the_focus)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_dismiss_with_no_shown_alert_changes_nothing)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_world_command_is_for_the_shown_world)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_world_command_for_a_gone_world_is_refused)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_world_command_with_no_shown_world_is_refused)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_named_world_wins_over_the_shown_one)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_place_counts_in_the_shown_list)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_typed_place_counts_in_the_shown_list)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_place_of_a_gone_world_is_refused)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_place_past_the_shown_list_changes_nothing)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_step_starts_at_the_shown_world)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_step_skips_a_gone_world)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_step_starts_at_a_gone_world)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_step_back_goes_over_the_start)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_step_with_no_other_world_changes_nothing)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=each_layout_command_stops_after_a_change_of_the_layout)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=each_layout_command_stops_after_a_move_of_the_focus)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=each_layout_command_runs_on_the_shown_layout)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_typed_layout_command_stays_in_the_editor)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_typed_layout_command_with_no_shown_world_stays_in_the_editor)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_layout_of_the_device_needs_no_shown_layout)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_line_and_an_unseen_mark_stop_no_layout_command)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_layout_that_came_back_stops_no_command)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_command_that_prints_needs_no_shown_layout)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_stack_stays_after_a_change_of_the_layout)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_stack_steps_with_the_shown_layout)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_next_layout_keeps_the_world_of_the_key_press)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_next_layout_keeps_the_layout_of_the_key_press)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=the_next_layout_of_the_device)'`
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=a_command_acts_only_on_what_the_client_showed)'`
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=a_snapshot_and_the_later_changes_give_the_state)'`
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=the_numbers_have_no_gap)'`
- exit 0: `cargo nextest run -p mu-model --test changes --locked -E 'test(=each_line_comes_with_its_text)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=esc_keeps_an_alert_that_the_screen_did_not_show)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_key_connects_the_world_on_the_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=a_typed_command_is_for_the_world_on_the_screen)'`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E 'test(=the_next_layout_wraps)'`
- exit 0: `cargo nextest run -p mu-cli --test source_rules --locked -E 'test(=the_interface_of_mu_model_holds_owned_values)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_step_back_takes_the_nearest_world)'`
- exit 0: `cargo nextest run -p mu-model --test seen --locked -E 'test(=a_typed_step_of_a_stack_stays_in_the_editor)'`

## Dropped

None.

## Lens notes

- verify: The scenario `The layout is the shown one` stands under two requirements, so the matrix has two rows with that name: the first is for the change of the layout, the second is for the step of a stack.
- verify: unlisted-edge: a configuration can give the world in focus an entry of its own with the same layout name and the same content. The id of the layout then stays, so `layout-next` and the first save of a built-in layout run for the choice that the core holds now. No scenario covers it, and no stated requirement gives a wrong result.
- verify: In `a_step_starts_at_a_gone_world`, a step back from the present focus `beta/bryn` also gives `gamma/gil`. The test still fails if a gone start gives no step, and `a_step_starts_at_the_shown_world` fails if the step starts at the focus of the core. With `focus-next`, the first test would tell the two starts apart by itself.
- verify: `a_panic_of_a_call_ends_the_drive` in `crates/mu-model/tests/drive.rs` waits with no time limit for a panic that a thread-local tracing subscriber raises at a span. The change touches one line of it. The checks of the project use nextest, with one process for each test. Under plain `cargo test`, the tests share one process and its tracing callsites, so this test is a candidate for a hang there. I did not read the code of tracing and ran nothing, so this is not proven.
- verify: The read checks of tasks 5.2 and 5.3 hold: `client-layers.md` states the three rules with what enforces each one, and `layouts.md` says when a layout command stops and that the user presses Enter again.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | should-fix | in-change | unmet-requirement | ["artifact",["specs/client-model/spec.md","Requirement: A change of the layout needs the shown layout"],"THEN a command that changes, saves or chooses the layout of the screen SHALL change nothing and save nothing."] | resolved | resolved in round 2 from fixed 9ddca3c871b74e16861671d91942f3f04c593d11 | 1 |  |  | pap-1: D6 lets layout-use run after the layout changed, but the requirement and the answer Q2 stop each command that chooses the layout of the screen. Only D6 gives the exception, and neither the requirement nor the proposal states it.; ped-4: No scenario or task tests that `layout-use` still runs after the focus or the layout changed. The requirement stops a command that chooses the layout of the screen, and only D6 exempts `layout-use`. A check that also stops it passes each planned test, and it agrees with the words of the requirement. |
| R-2 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["specs/client-model/spec.md","Requirement: The next layout starts at the key press"],"A later move of the focus or a later change of the layout SHALL NOT change that."] | resolved | resolved in round 2 from fixed 9ddca3c871b74e16861671d91942f3f04c593d11 | 1 |  |  | No scenario or task tests that `layout-next` keeps the name of the layout from the key press. In the one scenario with a move, both worlds have the layout `default`, so code that keeps the choice and reads the name when the answer comes also gives `mine`. A later change of the layout has no test at all. |
| R-3 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["design.md","D2: The alert has an id"],"`Notices::dismiss` takes the id and removes the alert with that id, whatever world has the focus."] | resolved | resolved in round 2 from fixed 9ddca3c871b74e16861671d91942f3f04c593d11 | 1 |  |  | No task dismisses the shown alert of a world that lost the focus before the key. D2 says that the focus does not matter, but a `dismiss` that looks for the id only in the two slots that show now passes all five planned tests and leaves that alert. It comes back when the user returns to the world. |
| R-4 | 1 | 2 | should-fix | in-change | false-test | ["artifact",["specs/client-model/spec.md","Requirement: A move of the focus counts in the shown list"],"`focus-next` and `focus-prev` SHALL start at the world that the client showed in focus"] | resolved | resolved in round 2 from fixed 9ddca3c871b74e16861671d91942f3f04c593d11 | 1 |  | severity? blocker 0.68 | No task tests `focus-next` or `focus-prev` when the world that the client showed in focus is the one that left the list. `alpha/aria` still shows in each step scenario. Code that first drops the gone worlds from the shown list and then looks for the shown focus finds no start, does nothing, and passes each planned test. |
| R-5 | 1 | 2 | should-fix | in-change | drift | ["artifact",["design.md","D2: The alert has an id"],"`AlertId` is a counter in an opaque type in the form of `EditId`."] | resolved | resolved in round 2 from fixed 9ddca3c871b74e16861671d91942f3f04c593d11 | 1 |  | severity? suggestion 0.80 | AlertId and LayoutId each copy the counter newtype of EditId (u64, next, NONE), making three hand-written copies of one counter shape. |
| R-6 | 1 | 2 | suggestion | in-change |  | ["artifact",["proposal.md","What Changes"],"The warning is `no world is named alpha/aria`, the same text as for a typed line."] | resolved | resolved in round 2 from fixed 9ddca3c871b74e16861671d91942f3f04c593d11 | 1 |  | severity? should-fix 0.61 | The proposal says that the warning for a gone world is the same text as for a typed line. At head, the warning for a typed line also ends with `, so the line goes nowhere`. The planned text is the one of a typed command. |
| R-7 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","D6: A layout command needs the shown layout"],"So a command with a bad argument also gets the warning about the layout if the layout changed."] | resolved | resolved in round 2 from fixed 9ddca3c871b74e16861671d91942f3f04c593d11 | 1 |  |  | D6 guarantees that a layout command with a bad argument gets the warning about the layout if the layout changed. Both scenarios run the commands only with a good argument, so a check that runs after the parse of the argument passes them. |
| R-8 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","D6: A layout command needs the shown layout"],"So the client clears its editor, and the text is in the history of the shown world."] | resolved | resolved in round 2 from fixed 9ddca3c871b74e16861671d91942f3f04c593d11 | 1 |  | scope? deviates-design 0.64 | A typed layout command that stops after the first world came has no shown world, so it goes into no history. The core counts it as taken, so the client clears the editor and the text is lost. The design says that Up brings it back. |
| R-9 | 1 | 2 | suggestion | in-change |  | ["artifact",["design.md","Invariants"],"I3: An id of an alert never names a second alert."] | resolved | resolved in round 2 from fixed 9ddca3c871b74e16861671d91942f3f04c593d11 | 1 |  |  | I3 holds for any number of alerts, and its test compares two alerts of one world. Ids that repeat between the slots of two worlds would pass that test. |
| R-10 | 2 | 3 | should-fix | in-change | false-test | ["path","crates/mu-model/tests/seen.rs",548] | resolved | resolved in round 3 from fixed 2cf843cd02260fea6833e756034ef5d40c2dfe00 | 2 |  |  | The test of the commands that only print counts the info lines and reads none of them. The scenario asks for the answer for the layout that the core holds now. If `layout-plan` prints the plan of the shown layout, the test still passes. For `quiet`, both layouts of the test have the same quiet streams, so no answer can tell them apart. |
| R-11 | 2 | 3 | should-fix | in-change | false-test | ["path","crates/mu-model/tests/seen.rs",491] | resolved | resolved in round 3 from fixed 2cf843cd02260fea6833e756034ef5d40c2dfe00 | 2 |  |  | The test of `layout-use` cannot see a warning about the layout on the screen if the command also runs. The world has an entry of its own, so `layout_use` places its own warning, which replaces any earlier alert of that world. The test reads only the newest alert. |
| R-12 | 2 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A change of the layout needs the shown layout"] | resolved | resolved in round 3 from fixed 2cf843cd02260fea6833e756034ef5d40c2dfe00 | 2 |  |  | the requirement 'A change of the layout needs the shown layout' is PARTIAL: The code does all that the requirement states. Two scenarios have a test that is weaker than the THEN. `A command that only prints` checks no text of the answer, so the plan of the old layout also passes (ver-1). `A layout of the device after a change of the layout` cannot see a warning that came before the own warning of layout-use (ver-2). Only the two tests need a change. |
| R-13 | 4 | 4 | should-fix | in-change | drift | ["artifact",["design.md","D2: The alert has an id"],"so one small private macro in `edge.rs` defines the three types with `NONE` and `next`"] | fixed | 33f73d0ff177a68f7c93ef24128d1725cfb47d0b | 4 |  |  | D2 says that one private macro defines the three id types. At head, the macro gives only `NONE` and `next`, and each type with its derives is written by hand outside it. The code has a good reason, the source rule of the interface reads no macro, but design.md records no deviation. |

## Reviewed files

| path | content | patch |
|---|---|---|
| .changes/unreleased/Fixed-20261217-104745.103.yaml | b82fb93518bc6989147b0763be09c387ef5c638b | sha256:a56b1748f772dde52362cf9b50e4560aa52b26fc152584ec2627b3e0baf1bfe7 |
| crates/mu-cli/tests/client_library.rs | 0488fda1ebbbe01404c73bdebbed541a6e5bfd8c | sha256:fe5e17db51969b137265af8af57186ee4fceff7d64a65cbd71ded2e5244a290b |
| crates/mu-model/src/commands.rs | 9b604d6053d4b4a178811d51afc9d35247cc761e | sha256:f3b9493fd2ce5836e40f6a22fa02257779fbae3b1677bbd4909b7253b51b2a7a |
| crates/mu-model/src/core.rs | 7454c019d9ccf4e3323f298c1449ff9c423ba113 | sha256:74332212569a2a5f3ffd061b496ee6594a8f31e612324a9f018833903951ec8c |
| crates/mu-model/src/edge.rs | 28374305362a81b95c2141e66f94c4fb7e07a017 | sha256:1e56b9acf4295008766bc1404a0bd116ddf5498ec52c747260d021552cc5593d |
| crates/mu-model/src/input.rs | efd781bb7282ccfdb8b6c2d9a14dac9361c5a698 | sha256:54f048df07f2741d189515149f52c10bcf46e1e08a9a6f611312d0ecd56822d0 |
| crates/mu-model/src/key.rs | c9d5cde5756d1f9b1a19607ebce8847e30ee3992 | sha256:08707c601ede91daa9791aac40341f77b58272ef7964ec4576399febba41a388 |
| crates/mu-model/src/layouts.rs | 989e6f91494dda39dc84c59b6a751cfbe5a0f6cd | sha256:9a972f3658152eb83b34ba650d6968d6976b3da373482891e6e2f026e2677127 |
| crates/mu-model/src/lib.rs | 6f6d7719efa6b8ff993d1406602919308a45be68 | sha256:6463e6545763fcaa58a8019e1781607be772cc9b6538db5d04e6bfc95c9a527e |
| crates/mu-model/src/server.rs | 171c751546acbef254c8a8103e10240024587f12 | sha256:73f6700c2ed97915a05ab97f7472650aede29e93027af4502a35284ad54c23bb |
| crates/mu-model/src/state.rs | da4c68a8ddd017a52f471bfb86b401943e7183a5 | sha256:9cc65675a1f9ae7fb503f36dd7310cf7df36ed4ba4298b20a8fcf1f530ab2f29 |
| crates/mu-model/src/state/layout_set.rs | c0cdc8ba55da300dc28f980300564d5ca6e83d48 | sha256:70cf3ab7fe1331ba6580b09657a7fd236c20c63e7bf3c8c86b79776d91b87be7 |
| crates/mu-model/src/state/notices.rs | 6ba8e99bf8a325b054ae2c4e1b0910786010a5bb | sha256:7c9b353b7fad82e4fc47349e42eba1837360688f7ca05745681414310b6c17f8 |
| crates/mu-model/src/state/session.rs | d64134738e7f024bdf72ac47cddf1c6774304a6d | sha256:63ea8baea360fd4a1e1dd0fec8c89a58d8b4d5a8fbecd95a98dcbc00a2969e7f |
| crates/mu-model/src/state/tests.rs | 1887f97f4a52fd3953d0904e252a11d1d8c73f14 | sha256:c59c8e08e0610225521b98ff223aa89b0e1fa2652cb43f9d7986938fe79e9a35 |
| crates/mu-model/tests/changes.rs | 28afcb4f03cd2ba34826115085f5ea8d4a101d81 | sha256:25eb5074531775b6c1a147fd53ac2745acaeab84c73c40d96e7c380ae3c62ddf |
| crates/mu-model/tests/commands.rs | 664ff6d7b93fe7607b7dbd050fffa145215c6a4a | sha256:a1a9490096686be2c193084281fe59a51537a1553bc2210f60904fbe10ee4e11 |
| crates/mu-model/tests/drive.rs | 0dd66fbdd9d1401cda288c2db8188420b03eea1c | sha256:d85adced3915249b057f34de4181f0f54a90c2da479546376172d888c6222dd2 |
| crates/mu-model/tests/seen.rs | 51e63c4b4006538d040496bff4b3529071bcf650 | sha256:70b8c415263d6a6484bb73a1528522b5c1081c052b1aee483374e2d8c5eb1a0c |
| crates/mu-model/tests/snapshot.rs | e8bd896feba23ce0c505e0f36ebcabd6630efdcd | sha256:dc297076d48c0f910ec7dce74caf5da38fa8bfec6c18e6d5eb5a81e59c4ea18f |
| crates/mu-model/tests/support/mod.rs | af88763d040e4f7aa41b67eeccaf7be8a8fb4337 | sha256:58e69a94405683725727e7e7b5c3e9892c956c46527beef3a9f0472130b65748 |
| crates/mu-tui/src/model.rs | f7dc1a73f56cd4641d28b70e3d7bbc7df48e9a56 | sha256:a80c3cb108bad25ca28cf69e2001c348ed4595e7e9d9116688d066b2cfd12b93 |
| crates/mu-tui/src/update.rs | 072491b03373d08461f02b590f5b69b07c19b0b4 | sha256:a3057b1997f3b745b951ac792acba55c06dce788da77efd672837703d9f48fa3 |
| crates/mu-tui/tests/app.rs | dd8198cf437c271043f21f6383608b115426607a | sha256:93f4037142250c4fd72309cea839f2003bdd6ca6f8b67e8be86b78852376eac6 |
| crates/mu-tui/tests/support/client.rs | b597c4209d7900de256c10e82decc56c7d4e1d0b | sha256:826439535b683b7274e5f4716415f53b8963db1307d8cdb36b1aa404f8725b27 |
| crates/mu-tui/tests/update.rs | a034c038a6df126324ced0254406097761dcc669 | sha256:81b8f70c03e946421af3bc6a64c295efa1ed0a8c91fc256315cb7728390bdd99 |
| docs/src/content/docs/decisions/client-layers.md | 26dbcf9f8402ec6ba304e6fa668a77763258719c | sha256:7578c4fc3a45d8291d6680c345b1d7ba27ddd640478a6c5a423244cd62893af8 |
| docs/src/content/docs/guides/layouts.md | 15b7b14e0b6b1e50fd5a256e9271c52f6179c6b6 | sha256:e72298f46f705ef5885cee60cc6122a43f2566586607bb91826d009dddd591bd |
| openspec/changes/command-targets/.openspec.yaml | 33842ab51c5b0eb137861c93b2a50b7c9913388c |  |
| openspec/changes/command-targets/clarify.md | 2b9a44a5ffb5e578360a8b9297c7bc42e94cb9bd |  |
| openspec/changes/command-targets/design.md | 32eec77b510f70b78871065b4b30f338955c4202 |  |
| openspec/changes/command-targets/proposal.md | a03a94073f103c78849016f9c1c73c6bb00a2daa |  |
| openspec/changes/command-targets/specs/client-model/spec.md | 429e85d9ed4be2b65e9ff55ef60435854c63be66 |  |
| openspec/changes/command-targets/tasks.md | sha256:8c2a5ae2de245d4fe83ab7fd2f211a998f38a1e6fe545a67ffb776d029cdd9bb |  |
| openspec/review.json | absent |  |

## Plan review (2026-12-17)

Verdict approve-with-notes at head 9d52995e25e179902f1e308a87f818849aac8429.

### Findings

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

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
