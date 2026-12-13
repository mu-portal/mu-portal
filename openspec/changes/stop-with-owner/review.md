---
verdict: changes-requested
phase: implementation
plan: skipped
reviewed_at: 2026-12-13T23:39:34+00:00
head: ba9dd44ac758c8ad5f294abe8f857f68e24ac6e1
round: 3
next_id: 4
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
| R-3 | verify | blocker | in-change | a_background_server_stops_with_the_owner_of_its_verb opens the wait handle on the server only after owner.end(). With correct code the server can stop and be reaped before the open: owner ends, the watch thread sends SIGTERM, the server removes its socket and exits, init reaps it, and only then does ends() call WaitHandle::open, which returns ESRCH, so its unwrap panics. The wait needs the server process to still exist at the open, and nothing proves that. | crates/mu-cli/tests/server_control.rs:965 — "owner.end();" | Open the handle on the server process before owner.end(), for example by splitting ends() into an open step taken right after instance() and a wait step after owner.end(). Or treat ESRCH from the open as an ended process. |  |  | false-test |

## Repeats

None.

## Accepted

None.

## Rounds

| round | phase | kind | head | digest | specs | verdict | new | repeats | regressions | resolved | decision |
|---|---|---|---|---|---|---|---|---|---|---|---|
| 1 | plan | check | f9b1de7bb0114a8d590a94ee33a2f26385cbb383 | 4695ff3bc4d5be35974e92ddcc713f0d87ec329a8c3cd48f950d50963cde1587 | c292293aecaf | changes-requested | 2 | 0 | 0 | 0 |  |
| 2 | plan | check | cde9c85d0377a378aa07124d9bda6df7ded1e1df | 42610593c46498ec56b28f2a33b2a5471275c47ac4b17d1d655b54cca0b531c2 | c292293aecaf | approve | 0 | 0 | 0 | 2 |  |
| 3 | implementation | pass | ba9dd44ac758c8ad5f294abe8f857f68e24ac6e1 | bcd309d86634310f8e0c1decf7ea6f17ba961d636e0df407695c7bfaaf624b08 | c292293aecaf | changes-requested | 1 | 0 | 0 | 0 |  |

## Judge

judge: 2 questions, 0.000 USD

## Requirements

| requirement | grade | evidence | reason | round |
|---|---|---|---|---|
| A server stops with the process of MU_STOP_WITH_PID | MET | crates/mu-cli/src/server.rs:151 — "let owner = match stop_with(std::env::var_os(STOP_WITH_PID_ENV)) {"; crates/mu-cli/src/server.rs:159 — "Err(error) => return fail(&format_args!("{STOP_WITH_PID_ENV}: {error}")),"; crates/mu-cli/src/server.rs:193 — "let Some(value) = value.filter(\|value\| !value.is_empty()) else {"; crates/mu-cli/src/server.rs:199 — ".filter(\|pid\| *pid > 0)"; crates/mu-cli/src/server.rs:220 — "rustix::process::kill_process(rustix::process::getpid(), rustix::process::Signal::TERM);"; crates/mu-cli/src/server.rs:537 — "Ending::Restart(worlds) if !signalled => Next::RunAgain(restart::encode(&worlds)),"; crates/mu-cli/tests/server_control.rs:941 — "assert!(!server.socket().exists());"; crates/mu-cli/tests/server_control.rs:967 — "assert!(!socket.exists());"; crates/mu-cli/tests/server_control.rs:983 — "assert!(server.wait_exit().await.success());"; crates/mu-cli/tests/server_control.rs:988 — "for value in ["abc", "0", "-3"] {"; crates/mu-cli/tests/server_control.rs:1010 — "exits(&output, 1);"; crates/mu-cli/tests/server_control.rs:1025 — "assert!(server.socket().exists());"; crates/mu-cli/tests/server_control.rs:1033 — "!stdout(&output).contains(STOP_WITH_PID)," |  | 3 |

## Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|
| The server stops when its owner ends | crates/mu-cli/tests/server_control.rs: a_server_stops_when_its_owner_ends | covered | pass | 3 |
| A background server stops with the owner of the verb that started it | crates/mu-cli/tests/server_control.rs: a_background_server_stops_with_the_owner_of_its_verb | covered | pass | 3 |
| A restarted server still stops with its owner | crates/mu-cli/tests/server_control.rs: a_restarted_server_still_stops_with_its_owner | covered | pass | 3 |
| A value that is not a process id | crates/mu-cli/tests/server_control.rs: a_bad_owner_id_is_a_usage_error | covered | pass | 3 |
| An owner that is gone at the start | crates/mu-cli/tests/server_control.rs: an_owner_that_is_gone_stops_the_start | covered | pass | 3 |
| An empty value is unset | crates/mu-cli/tests/server_control.rs: an_empty_owner_id_is_unset | covered | pass | 3 |
| The help does not name the variable | crates/mu-cli/tests/server_control.rs: the_help_does_not_name_the_owner_variable | covered | pass | 3 |

### Not run

None.

## Verification runs

- exit 0: `cargo deny check licenses && cargo build -p mu-cli --locked`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked`
- exit 0: `cargo nextest run -p mu-cli --locked`
- exit 0: `cargo nextest run -p mu-server --locked && cargo nextest run -p mu-cli --test connection --locked`
- exit 0: `! pgrep -f 'fix-flaky-leaking-tests/target/debu[g]/mu server'`
- exit 0: `mise run check`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=a_server_stops_when_its_owner_ends)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=a_background_server_stops_with_the_owner_of_its_verb)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=a_restarted_server_still_stops_with_its_owner)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=a_bad_owner_id_is_a_usage_error)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=an_owner_that_is_gone_stops_the_start)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=an_empty_owner_id_is_unset)'`
- exit 0: `cargo nextest run -p mu-cli --test server_control --locked -E 'test(=the_help_does_not_name_the_owner_variable)'`

## Dropped

None.

## Lens notes

- verify: unlisted-edge: a MU_STOP_WITH_PID value above i32::MAX, such as 3000000000, is a positive whole number that names no process. The code makes it a usage error with status 2 (server.rs:198, parse::<i32>), and D1 picks a positive i32 on purpose, so the grade stays.
- verify: unlisted-edge: on Linux under a child subreaper, if the server ends between the start of fake_op.py and its os.getppid() call, the fake is reparented to the subreaper, getppid() is not 1, and the fake in the mode hang waits for the subreaper. The window is the start of Python.
- verify: The part of the requirement sentence that says a pending restart SHALL NOT run has no scenario. The code holds it, because the watch thread sends SIGTERM, the signal_hook flag is set, and next() at server.rs:537 refuses the restart when the flag is set.
- verify: An owner that ends after next() reads the flag and before the exec lets the restart run. The new run then fails its open with ESRCH and exits with status 1, or stops at once if the owner is a zombie on Linux, so it does not run on. A real SIGTERM had the same window before this change.
- verify: Each helper of the mu-cli tests that starts mu applies test_env (support/mod.rs, process.rs ServerBuilder, the PTY clients, server_control.rs run), so D3 reaches the servers that a client or mu server start starts.
- verify: I3 names no test. The project rules say review alone covers a test fixture, so that is no finding. D4 is implemented in fake_op.py end_with_parent and wait_for_end.
- verify: All six tasks are done, and all six verification runs exited 0.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"verify tasks.md 1.1 the task holds no `Verify with` and a backticked command"] | resolved | resolved in round 2 from fixed cde9c85d0377a378aa07124d9bda6df7ded1e1df | 1 |  |  | spec_check.py: verify tasks.md 1.1 the task holds no `Verify with` and a backticked command |
| R-2 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"verify tasks.md 3.3 the task holds no `Verify with` and a backticked command"] | resolved | resolved in round 2 from fixed cde9c85d0377a378aa07124d9bda6df7ded1e1df | 1 |  |  | spec_check.py: verify tasks.md 3.3 the task holds no `Verify with` and a backticked command |
| R-3 | 3 | 3 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/server_control.rs",965] | fixed | 321ebb388a7e2ffecf7853ce254563617c4a99bc | 3 |  |  | a_background_server_stops_with_the_owner_of_its_verb opens the wait handle on the server only after owner.end(). With correct code the server can stop and be reaped before the open: owner ends, the watch thread sends SIGTERM, the server removes its socket and exits, init reaps it, and only then does ends() call WaitHandle::open, which returns ESRCH, so its unwrap panics. The wait needs the server process to still exist at the open, and nothing proves that. |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | ccd94d6064b9f6a2ef27aebb0a0417580838fe35 |
| Cargo.toml | a92501db2a39eee922e09212c6b60e42a6e60996 |
| crates/mu-cli/Cargo.toml | 42feecda642125b62bc8bf7066cf2380b3eadf29 |
| crates/mu-cli/src/server.rs | 178d125405ad4c987346cf31a4c8ef606f657676 |
| crates/mu-cli/tests/server_control.rs | 7ecd77bccd0c8f12d0d73f8e702cfb59587003f3 |
| crates/mu-cli/tests/support/mod.rs | fa7d59a6fc61e100539072437d4319927f37630d |
| crates/mu-cli/tests/workspace_boundary.rs | 93938cede194f155bbab1d980255de41466bd41a |
| crates/mu-server/tests/support/fake_op.py | 78c85b6b296a16f5e9421067144ed741a5619681 |
| openspec/changes/stop-with-owner/.openspec.yaml | 7aa1f2995fc98d9fa4a9d0cccd1666b80626bb46 |
| openspec/changes/stop-with-owner/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |
| openspec/changes/stop-with-owner/design.md | 177b4067a1b153f05a656d33ea4b83ad94db4524 |
| openspec/changes/stop-with-owner/proposal.md | 287df4eb818fa96747eafb20e2fe8cad2e48596b |
| openspec/changes/stop-with-owner/specs/server-process/spec.md | b9b5757b8ffe7bb0c157e87219eda010c1695983 |
| openspec/changes/stop-with-owner/tasks.md | sha256:55a4f5613f7f96a4a5fe62160ef181bbc89991ad2c966c88ea49fede9702e955 |
| openspec/review.json | absent |

## Plan review (2026-12-13)

Verdict approve at head cde9c85d0377a378aa07124d9bda6df7ded1e1df.

### Findings

| id | lens | severity | scope | claim | evidence | action | mark | judge | consequence |
|---|---|---|---|---|---|---|---|---|---|

### Coverage matrix

| scenario | covered by | status | verified | added |
|---|---|---|---|---|

### Not run

Plan phase: no verification runs.
