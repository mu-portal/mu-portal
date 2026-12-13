---
verdict: changes-requested
phase: implementation
reviewed_at: 2026-12-13T00:13:00+00:00
head: 681073c3023769a76f38c8806e33eca52e8a6698
round: 3
next_id: 13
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
| R-10 | verify | blocker | in-change | ver-1.1: Task 8.2, the suite review of the branch, is not done. It is not this review and not the archive, so the change must not archive before it is done.; ver-2.2: Task 8.2 is not done: "8.2 Run `/sb-agent-skills:suite-review` on the branch, and fix or triage each blocker and major finding." It is neither this review nor the archive. The operation guidance of the project orders it after this review passes, so its open state can be a matter of order and not of missing work. | tasks.md > 8. Reviews and the whole check — "- [ ] 8.2 Run `/sb-agent-skills:suite-review` on the branch, and fix or triage each blocker and major finding." | ver-1.1: Run the suite review of task 8.2 on the branch, fix or triage its findings, run `mise run check`, and tick the box.; ver-2.2: Run the suite review on the branch, fix or triage its blocker and major findings, and tick 8.2 before the archive. |  |  | unmet-requirement |
| R-12 | verify | blocker | in-change | the requirement 'A catch-up goes on after a lost stream' is PARTIAL: The code meets each scenario by reading. But no test checks the text `5 of 9 events` of the scenario "The journal dropped events before the resume": `a_resume_after_dropped_events` checks only which events draw a frame. The test is at fault, not the code or the spec. | review > requirement — "A catch-up goes on after a lost stream" | change the code or the test so that the requirement is met, or change the delta spec |  |  | unmet-requirement |
| R-11 | verify | should-fix | in-change | The scenario "The journal dropped events before the resume" says that the box shows `5 of 9 events`, but its only test checks which events draw a frame and never reads the box. A count of the events read, which gives `3 of 9 events` here, passes each test: the other box tests read events with no gap in their numbers. | crates/mu-tui/tests/update.rs:4221 — "replay(&mut model, 5..=9)," | Add a test that gives a Reset to 1..6, the events 1 and 2, Lost, a Resumed with the last number 9 and the event 5, then draws the screen and checks `5 of 9 events`. crates/mu-tui/tests/app.rs has the helpers for it. |  |  | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | pass | 47ceee27d01637e05e83ab1fa042f0370883f438 | f4fe37881e141e174eca4a195d95780f6050feb857b01385876bff88917132d3 | 2035420fcc81 | changes-requested | 9 | 0 | 0 | 0 |  |
| 2 | plan | check | 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | ffeb272b77f64bae9210220f2edabe4772ecb2fe9d561233b03fbfa1b30bf2aa | bcc729c8f26b | approve | 0 | 0 | 0 | 0 |  |
| 3 | implementation | pass | 681073c3023769a76f38c8806e33eca52e8a6698 | 3544c5fdf668c60cb5102f85f6c1b260fc40a63bcc325ac22a58fe6a4b6ff286 | bcc729c8f26b | changes-requested | 3 | 0 | 0 | 9 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A client resumes without a gap | MET | crates/mu-client/src/lib.rs:697 — "let from = self.last + 1;"; crates/mu-client/src/lib.rs:685 — "Some(Message::Event(event)) if event.seq > self.last => {"; crates/mu-client/src/lib.rs:723 — "return Some(ClientEvent::Resumed { last_seq });"; crates/mu-client/src/lib.rs:726 — "if self.opened_from > 1 {"; crates/mu-client/src/lib.rs:850 — "assert_eq!(hello(&mut resume, J3, 2), Some(reset(J3, 2)));"; crates/mu-client/src/lib.rs:821 — "Some(ClientEvent::Resumed { last_seq: 9 })"; crates/mu-cli/tests/resume.rs:157 — "assert_eq!(seqs, want, "each number once, in order, with no gap");"; crates/mu-cli/tests/resume.rs:191 — "assert_eq!(Rig::seqs(after).first(), Some(&1));"; crates/mu-cli/tests/resume.rs:238 — "assert_eq!(resets, 1, "{:?}", rig.seen);"; crates/mu-server/src/service.rs:1291 — "assert_eq!(bounds(&stream.next().await.unwrap()), (4, 7));" |  | 3 |
| The client draws the replay of the journal once | MET | crates/mu-tui/src/run.rs:310 — "loading \|\| model.catch_up.is_none()"; crates/mu-tui/src/update.rs:2046 — "start_catch_up(model, first_seq, last_seq);"; crates/mu-cli/tests/client.rs:249 — "assert_eq!(count(b"line-001"), 0, "the client drew the replay");"; crates/mu-tui/tests/update.rs:4237 — "assert_eq!(replay(&mut model, 1..=3), [false, false, true]);"; crates/mu-tui/tests/update.rs:4189 — "assert!(stream(&mut model, reset_to(1, 0)));" |  | 3 |
| A box shows the progress of a catch-up | MET | crates/mu-tui/src/view.rs:228 — "let text = Paragraph::new(format!("{read} of {all} events")).style(model.part(Part::Modal));"; crates/mu-tui/src/update.rs:385 — "if model.loading == TickWait::Idle && model.catch_up.is_some() {"; crates/mu-tui/tests/app.rs:8010 — "assert_eq!(rows[10..15], frame, "{rows:#?}");"; crates/mu-tui/tests/app.rs:8035 — "assert!(holds(&rows, "25 of 100 events"), "{rows:#?}");"; crates/mu-tui/tests/update.rs:4314 — "[true, false, false, true, false]" |  | 3 |
| Only quit acts during a catch-up | MET | crates/mu-tui/src/update.rs:773 — "Some(entry) if [EntryId::of("quit"), EntryId::of("leader")].contains(&entry) => {"; crates/mu-tui/src/update.rs:631 — "if model.too_small() \|\| model.catch_up.is_some() {"; crates/mu-tui/src/update.rs:1076 — "if model.too_small() \|\| model.catch_up.is_some() {"; crates/mu-cli/tests/client.rs:302 — "assert_eq!(text, "marker");"; crates/mu-tui/tests/update.rs:4554 — "proptest::prop_assert_eq!(update(&mut model, input), []);"; crates/mu-tui/tests/app.rs:8076 — "assert!(holds(&rows, "│ 1 unsent; ctrl+c again quits"), "{rows:#?}");" |  | 3 |
| The client reads its input during a catch-up | MET | crates/mu-tui/src/run.rs:145 — "event = terminal_events.next() => {"; crates/mu-tui/src/update.rs:804 — "model.waiting.clear();"; crates/mu-tui/src/update.rs:796 — "model.quit_arm = None;"; crates/mu-tui/tests/update.rs:4343 — "assert_eq!(model.input(), "hi");"; crates/mu-cli/tests/client.rs:310 — "assert_eq!(text, "marker");" |  | 3 |
| A catch-up ends an edit on the screen | MET | crates/mu-tui/src/update.rs:792 — "let ended = match model.leave_edits() {"; crates/mu-tui/src/update.rs:806 — "model.say_ended("the journal loaded again", run.ended);"; crates/mu-tui/tests/arrange.rs:881 — "assert!(says(&app, text), "{:?}", app.notices());"; crates/mu-tui/tests/arrange.rs:906 — "assert_eq!(app.layout().lines(), sidebar_lines());"; crates/mu-tui/tests/app.rs:7992 — "assert_eq!(app.input(), "two");"; crates/mu-tui/tests/app.rs:7983 — "assert!(app.modal().is_none());" |  | 3 |
| A catch-up goes on after a lost stream | PARTIAL | crates/mu-tui/src/update.rs:2081 — "move_catch_up(model, \|run\| run.resume(last_seq));"; crates/mu-tui/src/catch_up.rs:59 — "(count(self.read).min(all), all)"; crates/mu-tui/tests/app.rs:8093 — "holds(&rows, "2 of 8 events") && !holds(&rows, "disconnected"),"; crates/mu-tui/tests/update.rs:4211 — "assert!(stream(&mut model, ClientEvent::Resumed { last_seq: 4 }));"; crates/mu-tui/tests/update.rs:4221 — "replay(&mut model, 5..=9)," | The code meets each scenario by reading. But no test checks the text `5 of 9 events` of the scenario "The journal dropped events before the resume": `a_resume_after_dropped_events` checks only which events draw a frame. The test is at fault, not the code or the spec. | 3 |
| A resume with no Reset starts no catch-up | MET | crates/mu-tui/src/update.rs:812 — "if let Some(run) = model.catch_up.as_mut() {"; crates/mu-tui/tests/update.rs:4285 — "assert_eq!(replay(&mut model, [7]), [true]);"; crates/mu-tui/tests/update.rs:4287 — "assert_eq!(model.input(), "x");" |  | 3 |
| The client follows the server | MET | crates/mu-tui/src/update.rs:2080 — "model.lost = false;"; crates/mu-tui/src/view.rs:232 — ".or_else(\|\| model.lost.then(\|\| "disconnected".to_owned()));"; crates/mu-cli/tests/client.rs:201 — "rows.iter().any(\|row\| row.trim() == line) && !rows[0].contains("disconnected")"; crates/mu-tui/tests/app.rs:510 — "assert!(!top(&mut app).contains("disconnected"));"; crates/mu-tui/tests/app.rs:8087 — "holds(&rows, "2 of 6 events") && holds(&rows, "│ disconnected")," |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| Resume after a cut connection | crates/mu-cli/tests/resume.rs: resume_after_cut_connection | covered | pass | 3 |
| Resume after a restart of the server | crates/mu-cli/tests/resume.rs: resume_after_server_restart | covered | pass | 3 |
| Resume after a restart of a server with a journal file | crates/mu-cli/tests/resume.rs: resume_after_restart_with_a_journal_file | covered | pass | 3 |
| Resume after the journal dropped the next number | crates/mu-server/src/service.rs: a_resume_after_the_journal_dropped_the_next_number | covered | pass | 3 |
| The journal changes again before the new subscribe | crates/mu-client/src/lib.rs: the_journal_changes_again_before_the_new_subscribe | covered | pass | 3 |
| A resume names the last number | crates/mu-client/src/lib.rs: a_resume_names_the_last_number | covered | pass | 3 |
| The replay at the start | crates/mu-cli/tests/client.rs: the_replay_is_drawn_once | covered | pass | 3 |
| The scrollback is whole | crates/mu-cli/tests/client.rs: the_replay_is_drawn_once | covered | pass | 3 |
| A Reset in the middle of a session | crates/mu-tui/tests/update.rs: a_reset_in_the_middle_of_a_session | covered | pass | 3 |
| A world sends a line during the catch-up | crates/mu-tui/tests/update.rs: a_live_event_after_the_live_point_draws | covered | pass | 3 |
| A journal with no event | crates/mu-cli/tests/client.rs: a_client_with_no_server_starts_one; crates/mu-tui/tests/update.rs: an_empty_journal_starts_no_catch_up | covered | pass | 3 |
| A Reset to an empty journal during a catch-up | crates/mu-tui/tests/update.rs: a_reset_to_an_empty_journal_ends_the_catch_up | covered | pass | 3 |
| The box | crates/mu-tui/tests/app.rs: the_box_of_a_catch_up | covered | pass | 3 |
| The box before the first event | crates/mu-tui/tests/app.rs: the_box_before_the_first_event | covered | pass | 3 |
| A short catch-up shows no box | crates/mu-tui/tests/update.rs: a_short_catch_up_shows_no_box | covered | pass | 3 |
| A journal that dropped its oldest events | crates/mu-tui/tests/app.rs: the_box_counts_from_the_oldest_event | covered | pass | 3 |
| A reply does not draw the layout | crates/mu-tui/tests/update.rs: a_reply_during_a_catch_up_draws_nothing | covered | pass | 3 |
| The first list ends during a catch-up | crates/mu-tui/tests/update.rs: the_first_list_ends_during_a_catch_up | covered | pass | 3 |
| The smallest screen | crates/mu-tui/tests/app.rs: the_box_on_the_smallest_screen | covered | pass | 3 |
| A screen under the minimum | crates/mu-tui/tests/app.rs: a_catch_up_on_a_screen_under_the_minimum | covered | pass | 3 |
| Quit during a catch-up | crates/mu-cli/tests/client.rs: quit_during_a_catch_up; crates/mu-tui/tests/app.rs: the_box_shows_the_hint_of_a_quit | covered | pass | 3 |
| Keys, a paste and the mouse do nothing | crates/mu-cli/tests/client.rs: input_during_a_catch_up_is_lost; crates/mu-tui/tests/update.rs: no_input_acts_during_a_catch_up | covered | pass | 3 |
| A key sequence of quit | crates/mu-tui/tests/update.rs: a_key_sequence_quits_during_a_catch_up | covered | pass | 3 |
| Another key cancels the quit | crates/mu-tui/tests/update.rs: another_key_cancels_the_quit_of_a_catch_up | covered | pass | 3 |
| The hint with a text that waits | crates/mu-tui/tests/app.rs: the_box_counts_the_texts_that_wait | covered | pass | 3 |
| Keys act after the live point | crates/mu-tui/tests/update.rs: keys_act_after_the_live_point | covered | pass | 3 |
| A key sequence does not cross the live point | crates/mu-tui/tests/update.rs: no_key_crosses_the_live_point | covered | pass | 3 |
| A quit does not cross the live point | crates/mu-tui/tests/update.rs: no_key_crosses_the_live_point | covered | pass | 3 |
| A quit armed before the Reset | crates/mu-tui/tests/update.rs: a_quit_armed_before_the_reset | covered | pass | 3 |
| More mouse reports than the terminal holds | crates/mu-cli/tests/client.rs: a_thousand_mouse_reports_during_a_catch_up | covered | pass | 3 |
| A Reset in arrange mode | crates/mu-tui/tests/arrange.rs: a_reset_in_arrange_mode | covered | pass | 3 |
| A Reset during a drag | crates/mu-tui/tests/arrange.rs: a_reset_during_a_drag | covered | pass | 3 |
| A Reset with texts that wait | crates/mu-tui/tests/app.rs: a_catch_up_gives_the_waiting_texts_back | covered | pass | 3 |
| A Reset with the list of commands open | crates/mu-tui/tests/app.rs: a_reset_closes_the_list_of_commands | covered | pass | 3 |
| The stream ends in the middle | crates/mu-tui/tests/app.rs: the_box_shows_disconnected; crates/mu-tui/tests/update.rs: a_resume_moves_the_end_of_the_catch_up | covered | pass | 3 |
| The resume has nothing to read | crates/mu-tui/tests/update.rs: a_resume_with_nothing_to_read_ends_the_catch_up | covered | pass | 3 |
| The journal dropped events before the resume | crates/mu-tui/tests/update.rs: a_resume_after_dropped_events | partial | pass | 3 |
| A gap after a lost stream | crates/mu-tui/tests/update.rs: a_gap_after_a_lost_stream_draws_each_event | covered | pass | 3 |
| A lost stream | crates/mu-cli/tests/client.rs: lost_stream_resumes_through_relay | covered | pass | 3 |
| The client resumes before a new event | crates/mu-tui/tests/app.rs: resumed_clears_disconnected | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `openspec validate replay-draw-once`
- exit 0: `cargo nextest run -p mu-client -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked`
- exit 0: `cargo nextest run -p mu-tui --test update --locked`
- exit 0: `cargo nextest run -p mu-tui --locked`
- exit 0: `cargo nextest run -p mu-tui --test app --locked`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E test(=the_replay_is_drawn_once)`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E test(catch_up)`
- exit 0: `cargo nextest run -p mu-cli --locked`
- exit 0: `mise run docs:check`
- exit 0: `cargo build -p mu-cli --locked`
- exit 0: `mise run check`
- exit 0: `rg -n '^verdict:' openspec/changes/replay-draw-once/review.md`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E test(=a_client_with_no_server_starts_one)`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E test(=a_thousand_mouse_reports_during_a_catch_up)`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E test(=input_during_a_catch_up_is_lost)`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E test(=lost_stream_resumes_through_relay)`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E test(=quit_during_a_catch_up)`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E test(=the_replay_is_drawn_once)`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E test(=resume_after_cut_connection)`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E test(=resume_after_restart_with_a_journal_file)`
- exit 0: `cargo nextest run -p mu-cli --test resume --locked -E test(=resume_after_server_restart)`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E test(/(^|::)a_resume_names_the_last_number$/)`
- exit 0: `cargo nextest run -p mu-client --lib --locked -E test(/(^|::)the_journal_changes_again_before_the_new_subscribe$/)`
- exit 0: `cargo nextest run -p mu-server --lib --locked -E test(/(^|::)a_resume_after_the_journal_dropped_the_next_number$/)`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E test(=a_catch_up_gives_the_waiting_texts_back)`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E test(=a_catch_up_on_a_screen_under_the_minimum)`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E test(=a_reset_closes_the_list_of_commands)`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E test(=resumed_clears_disconnected)`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E test(=the_box_before_the_first_event)`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E test(=the_box_counts_from_the_oldest_event)`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E test(=the_box_counts_the_texts_that_wait)`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E test(=the_box_of_a_catch_up)`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E test(=the_box_on_the_smallest_screen)`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E test(=the_box_shows_disconnected)`
- exit 0: `cargo nextest run -p mu-tui --test app --locked -E test(=the_box_shows_the_hint_of_a_quit)`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E test(=a_reset_during_a_drag)`
- exit 0: `cargo nextest run -p mu-tui --test arrange --locked -E test(=a_reset_in_arrange_mode)`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E test(=a_gap_after_a_lost_stream_draws_each_event)`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E test(=a_key_sequence_quits_during_a_catch_up)`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E test(=a_live_event_after_the_live_point_draws)`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E test(=a_quit_armed_before_the_reset)`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E test(=a_reply_during_a_catch_up_draws_nothing)`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E test(=a_reset_in_the_middle_of_a_session)`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E test(=a_reset_to_an_empty_journal_ends_the_catch_up)`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E test(=a_resume_after_dropped_events)`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E test(=a_resume_moves_the_end_of_the_catch_up)`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E test(=a_resume_with_nothing_to_read_ends_the_catch_up)`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E test(=a_short_catch_up_shows_no_box)`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E test(=an_empty_journal_starts_no_catch_up)`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E test(=another_key_cancels_the_quit_of_a_catch_up)`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E test(=keys_act_after_the_live_point)`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E test(=no_input_acts_during_a_catch_up)`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E test(=no_key_crosses_the_live_point)`
- exit 0: `cargo nextest run -p mu-tui --test update --locked -E test(=the_first_list_ends_during_a_catch_up)`

## Dropped

None.

## Lens notes

- verify: Task 8.1 is open, and it is this review, so it gets no finding.
- verify: The operation guidance of apply.json puts the suite review of task 8.2 after this review passes. So ver-1 names work that is still to come in the planned order, and not a fault of the code.
- verify: Task 7.2 keeps its two measured times in the pull request, so no file at head shows them. This batch did not check the numbers.
- verify: This batch grades only the requirement of event-journal. It read D1 and I5 in full against the code and the tests. The requirements of terminal-client and their tests belong to the other batches.
- verify: unlisted-edge: a wait of the box that is still open at the live point also serves the next catch-up. If a second Reset starts a catch-up within 100 ms of the first Reset, the box can show before that catch-up ran for 100 ms (crates/mu-tui/src/update.rs, the check of `model.loading` in `update`).
- verify: unlisted-edge: a Reset does not clear the panes of no world (`Owner::Client`), so such a pane keeps its scroll position. It shows only while no world has the focus, so a catch-up with such a pane on the screen needs a journal with events and no world in the list.
- verify: The gap in ver-1 is in the test alone. By reading, `CatchUp::counts` gives 5 of 9 for that scenario.
- verify: Task 8.1 is open too. Its step is this review, so it gets no finding.
- verify: No test was run by this agent. verification-runs.txt shows exit code 0 for each run.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 3 | blocker | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: The client reads its input during a catch-up"],"No input of the catch-up SHALL act after the live point."] | resolved | resolved in round 3 from fixed 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | 1 |  |  | pap-1: No decision ends a key sequence that a key of the catch-up started, so its first key still acts after the live point. D4 sends each key through Keymap::next, which keeps the step in Model::waiting for any bound sequence, also one that is not quit. D5 clears the steps only at the start of a catch-up. With the built-in keys, Ctrl+G in the catch-up and `h` after the live point open the help, and `h` does not reach the editor.; ped-1: A key sequence step or an armed quit of the catch-up survives the live point, so the first key after it acts together with input of the catch-up. |
| R-2 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Scenario: A key sequence of quit"],"**WHEN** the user presses Ctrl+G, Q, Ctrl+G and Q within 2 seconds"] | resolved | resolved in round 3 from fixed 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | 1 |  | scope? deviates-design 0.74 | D4 runs only the entry quit, but the first step Ctrl+G is the single key of the entry `leader`, so `leader q` can never run during a catch-up. |
| R-3 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["tasks.md","4. The input and the edits during a catch-up"],"If `on_paste` has no check, make sure that the property test fails."] | resolved | resolved in round 3 from fixed 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | 1 |  |  | The mouse steps of the planned tests pass with no check in `mouse_event`: a Reset drops the pane geometry, and a wheel step on a pane with no geometry does nothing. |
| R-4 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["specs/terminal-client/spec.md","Scenario: Keys, a paste and the mouse do nothing"],"**AND** the server records no player event for `hi` or `hello`"] | resolved | resolved in round 3 from fixed 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | 1 |  |  | Task 6.2 names no assertion for the player events, and a sent `hi` leaves the editor empty, so the editor check alone does not see it. |
| R-5 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D6: The box is a framed view with the line gauge of ratatui"],"The count read is the number of the last event read, counted the same way."] | resolved | resolved in round 3 from fixed 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | 1 |  |  | The box can show before the first event is read, and the count formula of D6 has no value for that case: 0 less the first number plus 1 underflows. |
| R-6 | 1 | 3 | should-fix | in-change | false-test | ["artifact",["design.md","D2: The catch-up is one optional value of the model"],"An event ends it if its number is equal to the last number or greater."] | resolved | resolved in round 3 from fixed 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | 1 |  |  | D2 ends the catch-up at a number past the last one, but no task feeds an event past the last number with that number skipped, so a comparison with `==` passes each named test. |
| R-7 | 1 | 3 | should-fix | in-change | unmet-requirement | ["artifact",["specs/terminal-client/spec.md","Requirement: A catch-up ends an edit on the screen"],"The text of each editor and the input history SHALL stay."] | resolved | resolved in round 3 from fixed 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | 1 |  |  | The new requirement says that the editor text and the history stay at a Reset, but a Reset with waiting texts replaces the editor text and moves it into the history, as the main spec asks. |
| R-8 | 1 | 3 | should-fix | in-change | wrong-behaviour | ["artifact",["design.md","D1: The stream reports a Reset only for the journal that it then reads"],"A stream from a later number can give the `Hello` of another journal."] | resolved | resolved in round 3 from fixed 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | 1 |  |  | D1 and task 2.1 state the silent first `Hello` only for another journal. For the same id with a lower last number, a kept journal makes the stream from 1 resume, so no Reset clears the panes. |
| R-9 | 1 | 3 | suggestion | in-change |  | ["artifact",["specs/terminal-client/spec.md","Requirement: Only quit acts during a catch-up"],"Each other key SHALL only cancel a quit that a key armed, and end a key sequence that waits."] | resolved | resolved in round 3 from fixed 5913f43d219e6ebb06244bf7e22aa1e4c65b141f | 1 |  | severity? should-fix 0.70 | A quit that `/quit` armed before the Reset stays armed, so one Ctrl+C in the box quits with no hint, and no other key can cancel it as on a small screen. |
| R-10 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","8. Reviews and the whole check"],"- [ ] 8.2 Run `/sb-agent-skills:suite-review` on the branch, and fix or triage each blocker and major finding."] | fixed | 75722bfacb3a7bba52d88be66a75e8e2043ecebc | 3 |  |  | ver-1.1: Task 8.2, the suite review of the branch, is not done. It is not this review and not the archive, so the change must not archive before it is done.; ver-2.2: Task 8.2 is not done: "8.2 Run `/sb-agent-skills:suite-review` on the branch, and fix or triage each blocker and major finding." It is neither this review nor the archive. The operation guidance of the project orders it after this review passes, so its open state can be a matter of order and not of missing work. |
| R-11 | 3 | 3 | should-fix | in-change | false-test | ["path","crates/mu-tui/tests/update.rs",4221] | fixed | 161fb0a7d584a9ca7ba7474ede05588c42c4ba43 | 3 |  |  | The scenario "The journal dropped events before the resume" says that the box shows `5 of 9 events`, but its only test checks which events draw a frame and never reads the box. A count of the events read, which gives `3 of 9 events` here, passes each test: the other box tests read events with no gap in their numbers. |
| R-12 | 3 | 3 | blocker | in-change | unmet-requirement | ["artifact",["review","requirement"],"A catch-up goes on after a lost stream"] | fixed | 161fb0a7d584a9ca7ba7474ede05588c42c4ba43 | 3 |  |  | the requirement 'A catch-up goes on after a lost stream' is PARTIAL: The code meets each scenario by reading. But no test checks the text `5 of 9 events` of the scenario "The journal dropped events before the resume": `a_resume_after_dropped_events` checks only which events draw a frame. The test is at fault, not the code or the spec. |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/client.rs | 44e4460734604acfe2a490c1ba88695784cb6da7 |
| crates/mu-cli/tests/resume.rs | fa0833fb562c81c2f2a716c9233a1e738fc4e442 |
| crates/mu-cli/tests/support/process.rs | 574f77aea9fdd31f9d5b8a0dd4e4ce99dcb061f9 |
| crates/mu-client/src/lib.rs | 4c124feefae0b36a63df9bda325756db9981eda4 |
| crates/mu-tui/src/catch_up.rs | 39701e19a943f7a48478873e1f8ab1857f6db27b |
| crates/mu-tui/src/config.rs | a63b6c3efe5e160bc9816ef9a3f64677d857cdd7 |
| crates/mu-tui/src/lib.rs | 46cae2a47b21efa822d1bdf89266f1006dac295c |
| crates/mu-tui/src/model.rs | f14dc66f1b2744284cc9c337431c5362a513bd48 |
| crates/mu-tui/src/run.rs | 003bd1f4ab74a98e2744754038793e006b6861af |
| crates/mu-tui/src/update.rs | c945a8f135150e3cc5ebc07c043c85f3c938de43 |
| crates/mu-tui/src/view.rs | a69ea56ccf37a62174d5c701e0e8506bdc06c954 |
| crates/mu-tui/tests/app.rs | 453d70f019dbfb91d2d9893e93079194b4496919 |
| crates/mu-tui/tests/arrange.rs | efa4635e55c4bcb305e1c16db26553678a75e203 |
| crates/mu-tui/tests/support/mod.rs | 98778c5f3dfbfc2409fdf4f42ea07427d95ff4d6 |
| crates/mu-tui/tests/update.rs | 13ae9a94d6109ea666ffbb2b6a26d828949d8037 |
| docs/src/content/docs/architecture/terminal-client.mdx | ccfc8c554db92758bd86992f44cc03e75c13b22a |
| docs/src/content/docs/guides/client.md | ceae8b79af85af7ce46ce0056d04a20a92ac612c |
| openspec/changes/replay-draw-once/.openspec.yaml | ce1e5be3c292d1d335c89ba4b2aade6a058f794f |
| openspec/changes/replay-draw-once/clarify.md | 32f1030d2dfdddaf19433a9aade33c4cbee5e821 |
| openspec/changes/replay-draw-once/design.md | bdf125c6a2991ebbff5fa82495de3f85d2df5473 |
| openspec/changes/replay-draw-once/proposal.md | 45b6eeb42cd262ea093374508feec60c91a84edf |
| openspec/changes/replay-draw-once/specs/event-journal/spec.md | 6ff0315cf1e5fdc206c14c42bece8c4671fa6cf8 |
| openspec/changes/replay-draw-once/specs/terminal-client/spec.md | 1ecd8052a25c1829b850cd05c7f2356fcdb6dd57 |
| openspec/changes/replay-draw-once/tasks.md | sha256:570cf5b2f0eb75de10b2160243b8e8c42ae06f040719a4c03a43cb8a1f9d711f |
| openspec/review.json | absent |

## Plan review (2026-12-12)

Verdict approve at head 5913f43d219e6ebb06244bf7e22aa1e4c65b141f.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
