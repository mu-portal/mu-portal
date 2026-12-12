---
verdict: approve
phase: plan
reviewed_at: 2026-12-12T21:32:17+00:00
head: 5913f43d219e6ebb06244bf7e22aa1e4c65b141f
round: 2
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

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 47ceee27d01637e05e83ab1fa042f0370883f438 | f4fe37881e141e174eca4a195d95780f6050feb857b01385876bff88917132d3 | 2035420fcc81 | changes-requested | 9 | 0 | 0 | 0 |  |
| 2 | plan | check | 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | ffeb272b77f64bae9210220f2edabe4772ecb2fe9d561233b03fbfa1b30bf2aa | bcc729c8f26b | approve | 0 | 0 | 0 | 0 |  |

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
| R-1 | 1 | 1 | blocker | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: The client reads its input during a catch-up"],"No input of the catch-up SHALL act after the live point."] | fixed | 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | 1 |  |  | pap-1: No decision ends a key sequence that a key of the catch-up started, so its first key still acts after the live point. D4 sends each key through Keymap::next, which keeps the step in Model::waiting for any bound sequence, also one that is not quit. D5 clears the steps only at the start of a catch-up. With the built-in keys, Ctrl+G in the catch-up and `h` after the live point open the help, and `h` does not reach the editor.; ped-1: A key sequence step or an armed quit of the catch-up survives the live point, so the first key after it acts together with input of the catch-up. |
| R-2 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Scenario: A key sequence of quit"],"**WHEN** the user presses Ctrl+G, Q, Ctrl+G and Q within 2 seconds"] | fixed | 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | 1 |  | scope? deviates-design 0.74 | D4 runs only the entry quit, but the first step Ctrl+G is the single key of the entry `leader`, so `leader q` can never run during a catch-up. |
| R-3 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["tasks.md","4. The input and the edits during a catch-up"],"If `on_paste` has no check, make sure that the property test fails."] | fixed | 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | 1 |  |  | The mouse steps of the planned tests pass with no check in `mouse_event`: a Reset drops the pane geometry, and a wheel step on a pane with no geometry does nothing. |
| R-4 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: Keys, a paste and the mouse do nothing"],"**AND** the server records no player event for `hi` or `hello`"] | fixed | 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | 1 |  |  | Task 6.2 names no assertion for the player events, and a sent `hi` leaves the editor empty, so the editor check alone does not see it. |
| R-5 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The box is a framed view with the line gauge of ratatui"],"The count read is the number of the last event read, counted the same way."] | fixed | 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | 1 |  |  | The box can show before the first event is read, and the count formula of D6 has no value for that case: 0 less the first number plus 1 underflows. |
| R-6 | 1 | 1 | should-fix | in-change | false-test | ["artifact",["design.md","D2: The catch-up is one optional value of the model"],"An event ends it if its number is equal to the last number or greater."] | fixed | 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | 1 |  |  | D2 ends the catch-up at a number past the last one, but no task feeds an event past the last number with that number skipped, so a comparison with `==` passes each named test. |
| R-7 | 1 | 1 | should-fix | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: A catch-up ends an edit on the screen"],"The text of each editor and the input history SHALL stay."] | fixed | 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | 1 |  |  | The new requirement says that the editor text and the history stay at a Reset, but a Reset with waiting texts replaces the editor text and moves it into the history, as the main spec asks. |
| R-8 | 1 | 1 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D1: The stream reports a Reset only for the journal that it then reads"],"A stream from a later number can give the `Hello` of another journal."] | fixed | 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | 1 |  |  | D1 and task 2.1 state the silent first `Hello` only for another journal. For the same id with a lower last number, a kept journal makes the stream from 1 resume, so no Reset clears the panes. |
| R-9 | 1 | 1 | suggestion | in-change |  | ["artifact",["specs/terminal-client/spec.md","Requirement: Only quit acts during a catch-up"],"Each other key SHALL only cancel a quit that a key armed, and end a key sequence that waits."] | fixed | 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | 1 |  | severity? should-fix 0.70 | A quit that `/quit` armed before the Reset stays armed, so one Ctrl+C in the box quits with no hint, and no other key can cancel it as on a small screen. |
