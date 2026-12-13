---
verdict: changes-requested
phase: implementation
plan: skipped
reviewed_at: 2026-12-13T22:38:14+00:00
head: 6a97f0f25d60ad84ac2a55cf2b988b62a35641b2
round: 2
next_id: 5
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
| R-1 | verify | blocker | in-change | Task 1.5 is not done: the workspace check has not passed. Both recorded runs of `mise run check` exited 100, the code of a nextest test failure, and the record does not name the failing test. | tasks.md > 1. Synchronized frames — "- [ ] 1.5 Run every check of the workspace and make sure that it passes. Verify with `mise run check`. Covers: none" | Find the failing test of `mise run check`, fix it or report it as a failure that already existed, then run the check again and tick 1.5 when it exits 0. |  |  | unmet-requirement |
| R-2 | verify | blocker | in-change | mode_2026_at_exit still passes when `leave` writes no ESC [?2026l. draw_frame ends the last frame with ESC [?2026l, and the loop then returns, so `run` calls `leave`, which writes ESC [?1006l next. The pair the test looks for is there either way. | crates/mu-cli/tests/client.rs:692 — "let reset = last_at(&output, b"\\x1b[?2026l\\x1b[?1006l");" | Make the test tell the two writes apart. For example, count the ESC [?2026l after the last ESC [?2026h and require two of them, or assert that ESC [?2026l comes directly before ESC [?1006l and that another ESC [?2026l comes before it, after the last ESC [?2026h. |  | severity? should-fix 0.76 | false-test |
| R-3 | verify | blocker | in-change | a verification run failed and matches no matrix row: exit 100 | review > unmatched-failure — "mise run check" | map the run to a scenario or fix it |  |  | unmet-requirement |
| R-4 | verify | blocker | in-change | a verification run failed and matches no matrix row: exit 100 | review > unmatched-failure — "NEXTEST_TEST_THREADS=4 mise run check" | map the run to a scenario or fix it |  |  | unmet-requirement |

## Repeats

None.

## Accepted

| id | severity | disposition | reason | ticket |
|---|---|---|---|---|
| R-1 | blocker | accepted | Only mu-cli script_watch tests fail, with 'no the system line of alpha/aria within 20s' while fseventsd uses a full CPU. The same full run on main (f9b1de7b) fails 19 script_watch tests and nothing else, and each script_watch test passes alone. Issue #521 tracks this failure, which already existed. Every other check of mise run check passes: fmt, lint, doc, deny, the doc tests and 3817 of 3819 nextest tests. |  |
| R-3 | blocker | accepted | Only mu-cli script_watch tests fail, with 'no the system line of alpha/aria within 20s' while fseventsd uses a full CPU. The same full run on main (f9b1de7b) fails 19 script_watch tests and nothing else, and each script_watch test passes alone. Issue #521 tracks this failure, which already existed. Every other check of mise run check passes: fmt, lint, doc, deny, the doc tests and 3817 of 3819 nextest tests. |  |
| R-4 | blocker | accepted | Only mu-cli script_watch tests fail, with 'no the system line of alpha/aria within 20s' while fseventsd uses a full CPU. The same full run on main (f9b1de7b) fails 19 script_watch tests and nothing else, and each script_watch test passes alone. Issue #521 tracks this failure, which already existed. Every other check of mise run check passes: fmt, lint, doc, deny, the doc tests and 3817 of 3819 nextest tests. |  |

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | check | f5719b3d8dc730f32aeba644b86caf04ef8caf26 | 728cfd19ce1e378578e96451657f8d04a7258f71e0259e6e3f269ce1a64906a9 | b104dd4d1809 | approve | 0 | 0 | 0 | 0 |  |
| 2 | implementation | pass | 6a97f0f25d60ad84ac2a55cf2b988b62a35641b2 | 890dd950f0be63d39dc39b216bf3a6934206bf0a4f7ef1df8e32ab171beff9e1 | b104dd4d1809 | changes-requested | 4 | 0 | 0 | 0 |  |

## Judge

judge: 4 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Each frame is one synchronized update | MET | crates/mu-tui/src/run.rs:584 — "restore.check()?;"; crates/mu-tui/src/run.rs:585 — "screen::synchronize(terminal.backend_mut(), true)?;"; crates/mu-tui/src/run.rs:590 — "let ended = screen::synchronize(terminal.backend_mut(), false);"; crates/mu-tui/src/screen.rs:154 — "out.flush()"; crates/mu-tui/tests/screen.rs:252 — "&[BEGIN, "flush", "cells"].map(str::to_owned)[..],"; crates/mu-tui/tests/screen.rs:267 — "[BEGIN, "flush", "cells", END, "flush"]"; crates/mu-tui/tests/send.rs:253 — "&Vec::<String>::new()"; crates/mu-cli/tests/client.rs:683 — "holds(&output, BEGIN_UPDATE) && !moves_or_shows_the_cursor(&outside_updates(&output))," |  | 2 |
| The client restores the terminal | MET | crates/mu-tui/src/screen.rs:174 — "private_mode(DecPrivateModeCode::SynchronizedOutput, false)"; crates/mu-tui/src/screen.rs:240 — "let _ = leave(out, &hook_restore);"; crates/mu-tui/src/run.rs:96 — "let left = screen::leave(terminal.backend_mut(), &restore);"; crates/mu-tui/tests/screen.rs:215 — "assert!(left(&Restore::default()).starts_with("\\x1b[?2026l"));"; crates/mu-cli/tests/client.rs:595 — "assert_eq!(off, [true; 5], "{}", output.escape_ascii());" |  | 2 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A line that scrolls the pane | crates/mu-cli/tests/client.rs: a_scroll_is_one_synchronized_update | covered | pass | 2 |
| The end comes after the cursor | crates/mu-tui/tests/screen.rs: a_frame_is_one_synchronized_update | covered | pass | 2 |
| A frame that fails | crates/mu-tui/tests/screen.rs: a_failed_frame_still_ends | covered | pass | 2 |
| No frame after the panic hook | crates/mu-tui/tests/send.rs: no_frame_after_the_panic_hook; no_frame_after_a_panic_outside_a_call | covered | pass | 2 |
| The modes at exit | crates/mu-cli/tests/client.rs: modes_at_exit | covered | pass | 2 |
| Mode 2027 was already on | crates/mu-cli/tests/client.rs: mode_2027_already_on | covered | pass | 2 |
| Bracketed paste at the start and at exit | crates/mu-cli/tests/client.rs: bracketed_paste_at_the_start_and_at_exit | covered | pass | 2 |
| Mode 2026 at exit | crates/mu-tui/tests/screen.rs: leave_turns_off_mode_2026_first; crates/mu-cli/tests/client.rs: mode_2026_at_exit | covered | pass | 2 |
| A panic in the middle of a frame | crates/mu-tui/tests/screen.rs: leave_turns_off_mode_2026_first | covered | pass | 2 |

### Not run

None.

## Verification runs

- exit 0: `rg -n 2026 openspec/changes/synchronized-frames/design.md`
- exit 0: `cargo nextest run -p mu-tui --test screen --test send --locked`
- exit 0: `cargo nextest run -p mu-tui --test screen --test send --locked && cargo nextest run -p mu-cli --test client --locked`
- exit 0: `mise run docs:check`
- exit 100: `mise run check`
- exit 100: `NEXTEST_TEST_THREADS=4 mise run check`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_scroll_is_one_synchronized_update)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=modes_at_exit)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=mode_2027_already_on)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=bracketed_paste_at_the_start_and_at_exit)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=mode_2026_at_exit)'`
- exit 0: `cargo nextest run -p mu-tui --test screen --locked -E 'test(=a_frame_is_one_synchronized_update)'`
- exit 0: `cargo nextest run -p mu-tui --test screen --locked -E 'test(=a_failed_frame_still_ends)'`
- exit 0: `cargo nextest run -p mu-tui --test screen --locked -E 'test(=leave_turns_off_mode_2026_first)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=no_frame_after_the_panic_hook)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=no_frame_after_a_panic_outside_a_call)'`

## Dropped

None.

## Lens notes

- verify: verification-runs: runs 1 to 4 exited 0, the covering tests of screen, send and client included. `mise run check` exited 100 two times, the second time with NEXTEST_TEST_THREADS=4. The record names no test, so this review cannot say whether a test of this change fails there. See ver-1.
- verify: Production path checked: TerminaBackend's io::Write and its Backend calls write to the same terminal writer (ratatui-termina lib.rs:120-131, 195-226). The begin that synchronize flushes therefore reaches the terminal before the cells, as D2 says.
- verify: a_scroll_is_one_synchronized_update waits for the text on the screen, which can come before the last show and move of the cursor arrive. outside_updates counts a begin with no end yet as inside an update, so correct code cannot fail on this. The ordering of the end after the cursor rests on a_frame_is_one_synchronized_update.
- verify: Decisions D1, D2 and D3 match the code at head: draw_frame at crates/mu-tui/src/run.rs:584-591, synchronize at crates/mu-tui/src/screen.rs:148-155, and leave at crates/mu-tui/src/screen.rs:171-175. Invariants I1 and I2 have the Enforced paths and the Tests that design.md names.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","1. Synchronized frames"],"- [ ] 1.5 Run every check of the workspace and make sure that it passes. Verify with `mise run check`. Covers: none"] | accepted | ticket: none; reason: Only mu-cli script_watch tests fail, with 'no the system line of alpha/aria within 20s' while fseventsd uses a full CPU. The same full run on main (f9b1de7b) fails 19 script_watch tests and nothing else, and each script_watch test passes alone. Issue #521 tracks this failure, which already existed. Every other check of mise run check passes: fmt, lint, doc, deny, the doc tests and 3817 of 3819 nextest tests. |  | operator override |  | Task 1.5 is not done: the workspace check has not passed. Both recorded runs of `mise run check` exited 100, the code of a nextest test failure, and the record does not name the failing test. |
| R-2 | 2 | 2 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",692] | fixed | 18b16402b8f90b60428f71337d8abd2b5f253f5b | 2 |  | severity? should-fix 0.76 | mode_2026_at_exit still passes when `leave` writes no ESC [?2026l. draw_frame ends the last frame with ESC [?2026l, and the loop then returns, so `run` calls `leave`, which writes ESC [?1006l next. The pair the test looks for is there either way. |
| R-3 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"mise run check"] | accepted | ticket: none; reason: Only mu-cli script_watch tests fail, with 'no the system line of alpha/aria within 20s' while fseventsd uses a full CPU. The same full run on main (f9b1de7b) fails 19 script_watch tests and nothing else, and each script_watch test passes alone. Issue #521 tracks this failure, which already existed. Every other check of mise run check passes: fmt, lint, doc, deny, the doc tests and 3817 of 3819 nextest tests. |  | operator override |  | a verification run failed and matches no matrix row: exit 100 |
| R-4 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"NEXTEST_TEST_THREADS=4 mise run check"] | accepted | ticket: none; reason: Only mu-cli script_watch tests fail, with 'no the system line of alpha/aria within 20s' while fseventsd uses a full CPU. The same full run on main (f9b1de7b) fails 19 script_watch tests and nothing else, and each script_watch test passes alone. Issue #521 tracks this failure, which already existed. Every other check of mise run check passes: fmt, lint, doc, deny, the doc tests and 3817 of 3819 nextest tests. |  | operator override |  | a verification run failed and matches no matrix row: exit 100 |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/client.rs | 315c3e5f24c6358f784ef8d9b64ecd4240b083ba |
| crates/mu-tui/src/run.rs | ffa1b2997031fce495bb4395d0d719cf9d4983ef |
| crates/mu-tui/src/screen.rs | 118aedcf8fb31e6bc62d5f0ee24be61bb25ebd0f |
| crates/mu-tui/tests/screen.rs | 53c611b8847067194f4212836c4c93367b5f630c |
| crates/mu-tui/tests/send.rs | a0e56a220b9e90b97d3f5dbc353a0d18b018b53e |
| crates/mu-tui/tests/support/mod.rs | e1399e3a722aa8f3dd108c6093dccd92a8e04dab |
| docs/src/content/docs/architecture/terminal-client.mdx | 7a4fc97cb9f9a86d47789e510e38ab148e9dfbff |
| openspec/changes/synchronized-frames/.openspec.yaml | 68f33e9af1757c2110a5193052558c2c3a22c9ed |
| openspec/changes/synchronized-frames/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |
| openspec/changes/synchronized-frames/design.md | 1aae024979c33a660964e187607c0d9857526308 |
| openspec/changes/synchronized-frames/proposal.md | e1e9cfda60325c89ab359a03ea3fa59d4141535f |
| openspec/changes/synchronized-frames/specs/terminal-client/spec.md | 83db23cad02154e77ca2077221dd39a1dd56b8e9 |
| openspec/changes/synchronized-frames/tasks.md | sha256:efe48dfe5a7e1dc6c9177fb30a5c80ff9f16e96e8a692df721fcc35aabf4e839 |
| openspec/review.json | absent |

## Plan review (2026-12-13)

Verdict approve at head f5719b3d8dc730f32aeba644b86caf04ef8caf26.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
