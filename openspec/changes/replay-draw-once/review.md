---
verdict: changes-requested
phase: plan
reviewed_at: 2026-12-12T19:26:58+00:00
head: 47ceee27d01637e05e83ab1fa042f0370883f438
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
| Client: draw once after the journal replay at start, not each replayed line. | goal | The client draws the replay of the journal once |
| The client reads the replay of the journal with no draw, and draws its layout once at the live point. The live point is the last event that the journal held when the stream started. This time is the catch-up. | what-changes | The client draws the replay of the journal once |
| A catch-up of 100 milliseconds or more shows a box in the middle of an empty screen. The box has the title `loading the journal`, a progress bar and a count such as `1500 of 5658 events`. | what-changes | A box shows the progress of a catch-up |
| During the catch-up, only the entry `quit` acts, with its two presses. The box shows the hint of the first press. Each other key, each paste and each mouse event does nothing. The client still reads all of them, so the input buffer of the terminal does not fill. | what-changes | Only quit acts during a catch-up; The client reads its input during a catch-up |
| A Reset in the middle of a session uses the same catch-up as the start. | what-changes | The client draws the replay of the journal once; A catch-up ends an edit on the screen; A resume with no Reset starts no catch-up |
| A stream that ends during the catch-up does not end it. The box shows `disconnected`, and the catch-up goes on after the resume. | what-changes | A catch-up goes on after a lost stream; The client follows the server |
| The client library gives the oldest and the last sequence number with a Reset, and the last sequence number with a resume. After a change of the journal, it reports the Reset only when the stream from event 1 is open. So the Reset always names the journal that the client then reads. | what-changes | A client resumes without a gap; A box shows the progress of a catch-up; A catch-up goes on after a lost stream |

## Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|
| R-1 | plan-approach,plan-edges | blocker | in-change | pap-1: No decision ends a key sequence that a key of the catch-up started, so its first key still acts after the live point. D4 sends each key through Keymap::next, which keeps the step in Model::waiting for any bound sequence, also one that is not quit. D5 clears the steps only at the start of a catch-up. With the built-in keys, Ctrl+G in the catch-up and `h` after the live point open the help, and `h` does not reach the editor.; ped-1: A key sequence step or an armed quit of the catch-up survives the live point, so the first key after it acts together with input of the catch-up. | specs/terminal-client/spec.md > Requirement: The client reads its input during a catch-up — "No input of the catch-up SHALL act after the live point." | pap-1: In D5, clear Model::waiting at the end of the catch-up, and add a test to task 4.1: Ctrl+G in the catch-up, then `h` after the live point goes into the editor. State there too whether a quit that the catch-up armed stays armed after the live point, because the same sentence covers it.; ped-1: In D2 or D5, clear `Model::waiting` and call `disarm_quit` when the catch-up ends. Add the test `a_key_sequence_does_not_cross_the_live_point` in crates/mu-tui/tests/update.rs to task 4.1: Ctrl+G in the catch-up, the last event, then `hi` gives the editor `hi`. Add the same for Ctrl+C on each side of the live point. If the armed quit must survive, say so in the requirement. |  |  | unmet-requirement |
| R-2 | plan-edges | should-fix | in-change | D4 runs only the entry quit, but the first step Ctrl+G is the single key of the entry `leader`, so `leader q` can never run during a catch-up. | specs/terminal-client/spec.md > Scenario: A key sequence of quit — "**WHEN** the user presses Ctrl+G, Q, Ctrl+G and Q within 2 seconds" | Say in D4 that the entry `leader` also runs during a catch-up and sets the waiting step, and that it does not disarm the quit. Keep `a_key_sequence_quits_during_a_catch_up` of task 4.1 as the proof, with the binding `leader q`. |  | scope? deviates-design 0.74 | unmet-requirement |
| R-3 | plan-edges | should-fix | in-change | The mouse steps of the planned tests pass with no check in `mouse_event`: a Reset drops the pane geometry, and a wheel step on a pane with no geometry does nothing. | tasks.md > 4. The input and the edits during a catch-up — "If `on_paste` has no check, make sure that the property test fails." | In task 4.1, start `no_input_acts_during_a_catch_up` from a model that was drawn with a border and two worlds, and include a press on the border, a click on a title row and Alt+Home. Assert that no drag, focus, input focus or scroll anchor changes. Add a red check: if `mouse_event` has no check, the test fails. |  |  | false-test |
| R-4 | plan-edges | should-fix | in-change | Task 6.2 names no assertion for the player events, and a sent `hi` leaves the editor empty, so the editor check alone does not see it. | specs/terminal-client/spec.md > Scenario: Keys, a paste and the mouse do nothing — "**AND** the server records no player event for `hi` or `hello`" | In task 6.2, make `input_during_a_catch_up_is_lost` type and send a marker line after the live point, and check that the marker is the first player event after the 200 lines. A check with no marker can run before a late `hi` arrives. The end-of-stall then needs a wait for `line-200` first. |  |  | false-test |
| R-5 | plan-edges | should-fix | in-change | The box can show before the first event is read, and the count formula of D6 has no value for that case: 0 less the first number plus 1 underflows. | design.md > D6: The box is a framed view with the line gauge of ratatui — "The count read is the number of the last event read, counted the same way." | Say in D6 that the count is 0 with no event read. Add the test `the_box_before_the_first_event` in crates/mu-tui/tests/app.rs to task 5.1: a Reset with the numbers 901 and 1000 and no event gives `0 of 100 events` and an empty bar. |  |  | wrong-behaviour |
| R-6 | plan-edges | should-fix | in-change | D2 ends the catch-up at a number past the last one, but no task feeds an event past the last number with that number skipped, so a comparison with `==` passes each named test. | design.md > D2: The catch-up is one optional value of the model — "An event ends it if its number is equal to the last number or greater." | In task 3.1, let `a_catch_up_ends_at_the_last_number` generate gaps in the numbers, also over the last number, or add the test `an_event_past_the_last_number_ends_the_catch_up` in crates/mu-tui/tests/update.rs: a Reset to 3, then the events 1 and 4. |  |  | false-test |
| R-7 | plan-edges | should-fix | in-change | The new requirement says that the editor text and the history stay at a Reset, but a Reset with waiting texts replaces the editor text and moves it into the history, as the main spec asks. | specs/terminal-client/spec.md > Requirement: A catch-up ends an edit on the screen — "The text of each editor and the input history SHALL stay." | Limit the sentence: the catch-up itself changes no editor text and no history, and the texts that wait go back as `The client takes back the texts that wait when the stream ends` says. Give one Reset of `the_server_resets_while_lines_wait` in crates/mu-tui/tests/app.rs a last number of 3, so the test also covers a catch-up. |  |  | unmet-requirement |
| R-8 | plan-edges | should-fix | in-change | D1 and task 2.1 state the silent first `Hello` only for another journal. For the same id with a lower last number, a kept journal makes the stream from 1 resume, so no Reset clears the panes. | design.md > D1: The stream reports a Reset only for the journal that it then reads — "A stream from a later number can give the `Hello` of another journal." | Name the case of the same id with a lower last number in D1: `Resume` forgets the journal there too. In task 2.1, make `a_journal_behind_the_client` check that the first `Hello` yields nothing and that the second, with the same id, yields a Reset with the last number 4. |  |  | wrong-behaviour |
| R-9 | plan-edges | suggestion | in-change | A quit that `/quit` armed before the Reset stays armed, so one Ctrl+C in the box quits with no hint, and no other key can cancel it as on a small screen. | specs/terminal-client/spec.md > Requirement: Only quit acts during a catch-up — "Each other key SHALL only cancel a quit that a key armed, and end a key sequence that waits." | Cancel each armed quit, as the branch of a small screen does, or list the case under `## Not covered` of design.md. |  | severity? should-fix 0.70 |  |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 47ceee27d01637e05e83ab1fa042f0370883f438 | f4fe37881e141e174eca4a195d95780f6050feb857b01385876bff88917132d3 | 2035420fcc81 | changes-requested | 9 | 0 | 0 | 0 |  |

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

- plan-approach: The Impact section of proposal.md names a relay that stops after a count of bytes. The Reuse section of design.md and task 6.2 name a relay that stops at a text. The tasks decide, so this changes no behaviour.
- plan-approach: The intent map puts 'A resume with no Reset starts no catch-up' under the item about a Reset in the middle of a session, because it sets the limit of that item. The section 'Not in this change' of proposal.md states the same limit.
- plan-approach: A Reset does not clear the panes of no world (clear_where in on_client), so a scrolled pane of no world keeps its scroll position after a catch-up. It shows only with no world in focus.
- plan-approach: Checked against the source of the locked versions: LineGauge of ratatui-widgets 0.3.2 starts its bar one column after the label and asserts the range of the ratio, and tokio 1.54.2 documents that select! with no biased picks a random first branch.
- plan-edges: I1: Only a Reset starts a catch-up, and it ends at the last number or at a Reset with 0 \| enforced at crates/mu-tui/src/catch_up.rs (new) \| boundary test a_catch_up_ends_at_the_last_number, an_empty_journal_starts_no_catch_up, a_reset_to_an_empty_journal_ends_the_catch_up; one past the last number has none (ped-6)
- plan-edges: I2: No input of a catch-up other than a quit acts \| enforced at crates/mu-tui/src/update.rs \| boundary test no_input_acts_during_a_catch_up; its mouse part proves nothing (ped-3)
- plan-edges: I3: While a catch-up runs, only the end of the wait needs a frame \| enforced at crates/mu-tui/src/run.rs \| boundary test frames_during_a_catch_up
- plan-edges: I4: At most one wait of the box is open \| enforced at crates/mu-tui/src/update.rs \| boundary test one_wait_of_the_box_at_a_time
- plan-edges: I5: The numbers of a Reset come from the stream that gives the next event \| enforced at crates/mu-client/src/lib.rs \| boundary test the_journal_changes_again_before_the_new_subscribe; the same id with a lower number is not named (ped-8)
- plan-edges: I6: No input of the catch-up acts after the live point \| enforced at none for a waiting step and an armed quit (ped-1) \| boundary test none
- plan-edges: I7: The count read is between 0 and the count of all \| enforced at the clamp of the ratio in crates/mu-tui/src/catch_up.rs (new) \| boundary test none for 0 (ped-5)
- plan-edges: The sentence 'This SHALL hold also before the first list of the worlds ends' has no scenario and no named test. The planned check sits before any read of the first list, so this is a note: a start from Model::starting in the property test of I2 would cover it.
- plan-edges: LineGauge of ratatui-widgets 0.3.2 keeps one column free for an empty label and panics on a ratio outside 0 to 1, as D6 says.
- plan-edges: A memory journal refuses a limit of 0, so a Hello with a last number of 1 or more always names an event that the journal holds, and the count of all events is at least 1.
- plan-edges: No enforcement script exists for an invariant of this change, so no probe ran.
- plan-fit: Each Reuse row holds: shrink in config.rs, list_frame in view.rs, dispatch_key small-screen branch, TickWait/Timer::Tick, Relay::stall in tests/support/process.rs (the plan extends it with a text trigger) all exist as named.
- plan-fit: The box centering is not named in D6; the only existing centering is inline in Modal::area (modal.rs:283). A one-site copy there is not a duplication finding, but the implementer could use ratatui Rect centering instead of a new inline formula.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: The client reads its input during a catch-up"],"No input of the catch-up SHALL act after the live point."] |  |  |  |  |  | pap-1: No decision ends a key sequence that a key of the catch-up started, so its first key still acts after the live point. D4 sends each key through Keymap::next, which keeps the step in Model::waiting for any bound sequence, also one that is not quit. D5 clears the steps only at the start of a catch-up. With the built-in keys, Ctrl+G in the catch-up and `h` after the live point open the help, and `h` does not reach the editor.; ped-1: A key sequence step or an armed quit of the catch-up survives the live point, so the first key after it acts together with input of the catch-up. |
| R-2 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Scenario: A key sequence of quit"],"**WHEN** the user presses Ctrl+G, Q, Ctrl+G and Q within 2 seconds"] |  |  |  |  | scope? deviates-design 0.74 | D4 runs only the entry quit, but the first step Ctrl+G is the single key of the entry `leader`, so `leader q` can never run during a catch-up. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","4. The input and the edits during a catch-up"],"If `on_paste` has no check, make sure that the property test fails."] |  |  |  |  |  | The mouse steps of the planned tests pass with no check in `mouse_event`: a Reset drops the pane geometry, and a wheel step on a pane with no geometry does nothing. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: Keys, a paste and the mouse do nothing"],"**AND** the server records no player event for `hi` or `hello`"] |  |  |  |  |  | Task 6.2 names no assertion for the player events, and a sent `hi` leaves the editor empty, so the editor check alone does not see it. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The box is a framed view with the line gauge of ratatui"],"The count read is the number of the last event read, counted the same way."] |  |  |  |  |  | The box can show before the first event is read, and the count formula of D6 has no value for that case: 0 less the first number plus 1 underflows. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D2: The catch-up is one optional value of the model"],"An event ends it if its number is equal to the last number or greater."] |  |  |  |  |  | D2 ends the catch-up at a number past the last one, but no task feeds an event past the last number with that number skipped, so a comparison with `==` passes each named test. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: A catch-up ends an edit on the screen"],"The text of each editor and the input history SHALL stay."] |  |  |  |  |  | The new requirement says that the editor text and the history stay at a Reset, but a Reset with waiting texts replaces the editor text and moves it into the history, as the main spec asks. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D1: The stream reports a Reset only for the journal that it then reads"],"A stream from a later number can give the `Hello` of another journal."] |  |  |  |  |  | D1 and task 2.1 state the silent first `Hello` only for another journal. For the same id with a lower last number, a kept journal makes the stream from 1 resume, so no Reset clears the panes. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/terminal-client/spec.md","Requirement: Only quit acts during a catch-up"],"Each other key SHALL only cancel a quit that a key armed, and end a key sequence that waits."] |  |  |  |  | severity? should-fix 0.70 | A quit that `/quit` armed before the Reset stays armed, so one Ctrl+C in the box quits with no hint, and no other key can cancel it as on a small screen. |
