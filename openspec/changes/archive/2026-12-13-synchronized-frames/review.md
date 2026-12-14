---
verdict: approve
phase: implementation
plan: skipped
reviewed_at: 2026-12-13T23:19:05+00:00
head: b650efcf4dcdec9c3bf5b0c5a7ccae076fec67ea
round: 4
next_id: 8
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
| R-5 | verify | blocker | in-change | a verification run failed and matches no matrix row: exit 100 | review > unmatched-failure — "cargo nextest run --workspace --locked --no-fail-fast" | map the run to a scenario or fix it |  |  | unmet-requirement |
| R-6 | verify | blocker | in-change | a verification run failed and matches no matrix row: exit 100 | review > unmatched-failure — "cargo nextest run --workspace --locked --no-fail-fast" | map the run to a scenario or fix it |  |  | unmet-requirement |
| R-7 | verify | blocker | in-change | a verification run failed and matches no matrix row: exit 100 | review > unmatched-failure — "cargo nextest run --workspace --locked --no-fail-fast" | map the run to a scenario or fix it |  |  | unmet-requirement |

## Repeats

| id | lens | severity | claim | evidence |
|---|---|---|---|---|
| R-1 | verify | blocker | Task 1.5 is not done: the recorded run of `mise run check` at this head exited 100. The log (run-5.log) names 16 failed tests, all in mu-cli::script_watch, each a 20 s timeout waiting for a system line of the event stream. The change touches no file of script_watch, and that test reads the server event stream, not the frames of mu-tui. So the failure looks unrelated to the change, but the task still says the check passes and it does not. | tasks.md > 1. Synchronized frames — "- [ ] 1.5 Run every check of the workspace and make sure that it passes. Verify with `mise run check`. Covers: none" |
| R-3 | verify | blocker | a verification run failed and matches no matrix row: exit 100 | review > unmatched-failure — "mise run check" |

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
| 3 | implementation | retry | 616afa24ae3aa724c6dabf7e426331e9b9df4a1e | 890dd950f0be63d39dc39b216bf3a6934206bf0a4f7ef1df8e32ab171beff9e1 | b104dd4d1809 | approve | 0 | 1 | 0 | 1 |  |
| 4 | implementation | pass | b650efcf4dcdec9c3bf5b0c5a7ccae076fec67ea | a35195487fa7ffe665421470bf64ee7bbba32ace56b42dad030fa2662d00ea9b | 190e10cb6140 | changes-requested | 3 | 2 | 0 | 0 |  |

## Judge

judge: 0 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| Each frame is one synchronized update | MET | crates/mu-tui/src/run.rs:587 — "restore.check()?;"; crates/mu-tui/src/run.rs:588 — "let drawn = screen::synchronize(terminal.backend_mut(), true).and_then(\|()\| {"; crates/mu-tui/src/run.rs:594 — "let ended = screen::synchronize(terminal.backend_mut(), false);"; crates/mu-tui/src/screen.rs:154 — "out.flush()"; crates/mu-tui/tests/screen.rs:252 — "&[BEGIN, "flush", "cells"].map(str::to_owned)[..],"; crates/mu-tui/tests/screen.rs:285 — "[BEGIN, "flush", END, "flush"].map(str::to_owned).to_vec()"; crates/mu-tui/tests/send.rs:253 — "&Vec::<String>::new()"; crates/mu-cli/tests/client.rs:692 — "holds(&output, BEGIN_UPDATE) && !moves_or_shows_the_cursor(&outside_updates(&output))," |  | 4 |
| The client restores the terminal | MET | crates/mu-tui/src/screen.rs:175 — "private_mode(DecPrivateModeCode::SynchronizedOutput, false)"; crates/mu-tui/src/screen.rs:241 — "let _ = leave(out, &hook_restore);"; crates/mu-tui/tests/screen.rs:215 — "assert!(left(&Restore::default()).starts_with("\\x1b[?2026l"));"; crates/mu-cli/tests/client.rs:710 — "let reset = last_at(&output, b"\\x1b[?2026l\\x1b[?1006l");"; crates/mu-cli/tests/client.rs:716 — "(count(BEGIN_UPDATE) + 1, true)," |  | 4 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| A line that scrolls the pane | crates/mu-cli/tests/client.rs: a_scroll_is_one_synchronized_update | covered | pass | 4 |
| The end comes after the cursor | crates/mu-tui/tests/screen.rs: a_frame_is_one_synchronized_update | covered | pass | 4 |
| A frame that fails | crates/mu-tui/tests/screen.rs: a_failed_frame_still_ends | covered | pass | 4 |
| A begin that fails | crates/mu-tui/tests/screen.rs: a_failed_begin_still_ends | covered | pass | 4 |
| No frame after the panic hook | crates/mu-tui/tests/send.rs: no_frame_after_the_panic_hook, no_frame_after_a_panic_outside_a_call | covered | pass | 4 |
| The modes at exit | crates/mu-cli/tests/client.rs: modes_at_exit | covered | pass | 4 |
| Mode 2027 was already on | crates/mu-cli/tests/client.rs: mode_2027_already_on | covered | pass | 4 |
| Bracketed paste at the start and at exit | crates/mu-cli/tests/client.rs: bracketed_paste_at_the_start_and_at_exit | covered | pass | 4 |
| Mode 2026 at exit | crates/mu-cli/tests/client.rs: mode_2026_at_exit | covered | pass | 4 |
| A panic in the middle of a frame | crates/mu-tui/tests/screen.rs: leave_turns_off_mode_2026_first | covered | pass | 4 |

### Not run

None.

## Verification runs

- exit 0: `rg -n 2026 openspec/changes/synchronized-frames/design.md`
- exit 0: `cargo nextest run -p mu-tui --test screen --test send --locked`
- exit 0: `cargo nextest run -p mu-tui --test screen --test send --locked && cargo nextest run -p mu-cli --test client --locked`
- exit 0: `mise run docs:check`
- exit 100: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=a_scroll_is_one_synchronized_update)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=modes_at_exit)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=mode_2027_already_on)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=bracketed_paste_at_the_start_and_at_exit)'`
- exit 0: `cargo nextest run -p mu-cli --test client --locked -E 'test(=mode_2026_at_exit)'`
- exit 0: `cargo nextest run -p mu-tui --test screen --locked -E 'test(=a_frame_is_one_synchronized_update)'`
- exit 0: `cargo nextest run -p mu-tui --test screen --locked -E 'test(=a_failed_frame_still_ends)'`
- exit 0: `cargo nextest run -p mu-tui --test screen --locked -E 'test(=a_failed_begin_still_ends)'`
- exit 0: `cargo nextest run -p mu-tui --test screen --locked -E 'test(=leave_turns_off_mode_2026_first)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=no_frame_after_the_panic_hook)'`
- exit 0: `cargo nextest run -p mu-tui --test send --locked -E 'test(=no_frame_after_a_panic_outside_a_call)'`
- exit 100: `cargo nextest run --workspace --locked --no-fail-fast`
- exit 0: `cargo test --workspace --doc --locked`
- exit 100: `cargo nextest run --workspace --locked --no-fail-fast`
- exit 100: `cargo nextest run --workspace --locked --no-fail-fast`

## Dropped

None.

## Lens notes

- verify: The one failed verification run is `mise run check` (exit 100). Its log names 16 failures, all in mu-cli::script_watch (20 s timeouts), and nextest cancelled the other 3099 tests. None of these tests is in the diff. The tests of this change passed in their own runs (lines 6 to 16 of verification-runs.txt).
- verify: Prior row R-2 (mode_2026_at_exit passes without the reset in leave) stays fixed: the test now asserts count(ESC [?2026l) == count(ESC [?2026h) + 1, which fails if leave writes no reset.
- verify: Waits of a_scroll_is_one_synchronized_update: wait_text waits on the screen parsed from the pty output. If the capture cuts a frame before its end, outside_updates counts the rest as inside an update, so correct code cannot fail on that order. No unproven wait found.
- verify: D1, D2 and D3 of design.md hold at head: draw_frame checks the hook, then begins and flushes, draws, and always ends and flushes (run.rs:587-595). leave writes ESC [?2026l before every other sequence with no flag (screen.rs:172-176). I1 and I2 are enforced at the paths named, and their tests exist.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",["tasks.md","1. Synchronized frames"],"- [ ] 1.5 Run every check of the workspace and make sure that it passes. Verify with `mise run check`. Covers: none"] | accepted | ticket: none; reason: Only mu-cli script_watch tests fail, with 'no the system line of alpha/aria within 20s' while fseventsd uses a full CPU. The same full run on main (f9b1de7b) fails 19 script_watch tests and nothing else, and each script_watch test passes alone. Issue #521 tracks this failure, which already existed. Every other check of mise run check passes: fmt, lint, doc, deny, the doc tests and 3817 of 3819 nextest tests. |  | operator override |  | Task 1.5 is not done: the workspace check has not passed. Both recorded runs of `mise run check` exited 100, the code of a nextest test failure, and the record does not name the failing test. |
| R-2 | 2 | 3 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/client.rs",692] | resolved | resolved in round 3 from fixed 18b16402b8f90b60428f71337d8abd2b5f253f5b | 2 |  | severity? should-fix 0.76 | mode_2026_at_exit still passes when `leave` writes no ESC [?2026l. draw_frame ends the last frame with ESC [?2026l, and the loop then returns, so `run` calls `leave`, which writes ESC [?1006l next. The pair the test looks for is there either way. |
| R-3 | 2 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"mise run check"] | accepted | ticket: none; reason: Only mu-cli script_watch tests fail, with 'no the system line of alpha/aria within 20s' while fseventsd uses a full CPU. The same full run on main (f9b1de7b) fails 19 script_watch tests and nothing else, and each script_watch test passes alone. Issue #521 tracks this failure, which already existed. Every other check of mise run check passes: fmt, lint, doc, deny, the doc tests and 3817 of 3819 nextest tests. |  | operator override |  | a verification run failed and matches no matrix row: exit 100 |
| R-4 | 2 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"NEXTEST_TEST_THREADS=4 mise run check"] | accepted | ticket: none; reason: Only mu-cli script_watch tests fail, with 'no the system line of alpha/aria within 20s' while fseventsd uses a full CPU. The same full run on main (f9b1de7b) fails 19 script_watch tests and nothing else, and each script_watch test passes alone. Issue #521 tracks this failure, which already existed. Every other check of mise run check passes: fmt, lint, doc, deny, the doc tests and 3817 of 3819 nextest tests. |  | operator override |  | a verification run failed and matches no matrix row: exit 100 |
| R-5 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"cargo nextest run --workspace --locked --no-fail-fast"] | refuted | Not reproduced. The same command, cargo nextest run --workspace --locked --no-fail-fast, from a clean build of e4481838 in a new worktree exited 0 with 3820 tests passed and 3 skipped. The logs of the three failed runs show NotFound errors in tests of mu-core tls, mu-core telnet_transcripts and mu-server secrets, which read fixtures through a path fixed at build time, plus script_watch time-outs of issue #521. One separate mise run check failed once on mu-cli world_edit another_new_file_waits_for_the_reload under load, which issue #533 tracks. |  | operator override |  | a verification run failed and matches no matrix row: exit 100 |
| R-6 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"cargo nextest run --workspace --locked --no-fail-fast"] | refuted | Not reproduced. The same command, cargo nextest run --workspace --locked --no-fail-fast, from a clean build of e4481838 in a new worktree exited 0 with 3820 tests passed and 3 skipped. The logs of the three failed runs show NotFound errors in tests of mu-core tls, mu-core telnet_transcripts and mu-server secrets, which read fixtures through a path fixed at build time, plus script_watch time-outs of issue #521. One separate mise run check failed once on mu-cli world_edit another_new_file_waits_for_the_reload under load, which issue #533 tracks. |  | operator override |  | a verification run failed and matches no matrix row: exit 100 |
| R-7 | 4 | 4 | blocker | in-change | unmet-requirement | ["artifact",["review","unmatched-failure"],"cargo nextest run --workspace --locked --no-fail-fast"] | refuted | Not reproduced. The same command, cargo nextest run --workspace --locked --no-fail-fast, from a clean build of e4481838 in a new worktree exited 0 with 3820 tests passed and 3 skipped. The logs of the three failed runs show NotFound errors in tests of mu-core tls, mu-core telnet_transcripts and mu-server secrets, which read fixtures through a path fixed at build time, plus script_watch time-outs of issue #521. One separate mise run check failed once on mu-cli world_edit another_new_file_waits_for_the_reload under load, which issue #533 tracks. |  | operator override |  | a verification run failed and matches no matrix row: exit 100 |

## Reviewed files

| path | content |
|---|---|
| crates/mu-cli/tests/client.rs | 1c1c28854aeec46a7ffee1efc8822e7798faaf2d |
| crates/mu-tui/src/run.rs | 9232d837b9299c7b6adcba20fdfbbba443b33fbd |
| crates/mu-tui/src/screen.rs | e729397bde956de31d128ae9c621b024ad11ad7b |
| crates/mu-tui/tests/screen.rs | f78edcda50973210224f365b1fffb2e45cb998ad |
| crates/mu-tui/tests/send.rs | a0e56a220b9e90b97d3f5dbc353a0d18b018b53e |
| crates/mu-tui/tests/support/mod.rs | 125d08baecb9281dcfb0cba3e884169dd04caddd |
| docs/src/content/docs/architecture/terminal-client.mdx | cfd68cb8c7a12ba87a2b16261b54231dd2de0bfe |
| openspec/changes/synchronized-frames/.openspec.yaml | 68f33e9af1757c2110a5193052558c2c3a22c9ed |
| openspec/changes/synchronized-frames/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |
| openspec/changes/synchronized-frames/design.md | 45c3838d1d1b6c3cf05908bbe02d0ea81d664029 |
| openspec/changes/synchronized-frames/proposal.md | e1e9cfda60325c89ab359a03ea3fa59d4141535f |
| openspec/changes/synchronized-frames/specs/terminal-client/spec.md | 4ae039be392d9727249720717de200156a972013 |
| openspec/changes/synchronized-frames/tasks.md | sha256:58b117e4c44e5e6bd9ad075abd96b62ac780bc769fffdedaf3ba68edde28a6fe |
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
