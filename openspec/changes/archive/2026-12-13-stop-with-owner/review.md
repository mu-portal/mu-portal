---
verdict: approve
phase: implementation
plan: skipped
reviewed_at: 2026-12-13T23:49:36+00:00
head: 285a3deb14d0b619276c9388c5f834e7247a4dd1
round: 4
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
| 4 | implementation | retry | 285a3deb14d0b619276c9388c5f834e7247a4dd1 | 607b2f52334f9882e129e0178229634fe591f03fee7887133278ee94b63e0618 | c292293aecaf | approve | 0 | 0 | 0 | 1 |  |

## Judge

judge: 0 questions, 0.000 USD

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

- verify: R-3 is gone at head: a_background_server_stops_with_the_owner_of_its_verb (crates/mu-cli/tests/server_control.rs:975-978) reads the server id through instance(), opens the handle with handle_on(process), and only then drops the owner. The owner (cat) still runs at the open, and nothing else stops the server before it, since the Reaper acts only at its drop. The server process therefore exists when WaitHandle::open runs.
- verify: The retry names no requirements, so this envelope grades none and writes no matrix rows. All six tasks of apply.json are done, and all verification runs exited 0.

## Ledger

| id | first | last | severity | scope | consequence | location | disposition | basis | fixed_after | override | judge | claim |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| R-1 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"verify tasks.md 1.1 the task holds no `Verify with` and a backticked command"] | resolved | resolved in round 2 from fixed cde9c85d0377a378aa07124d9bda6df7ded1e1df | 1 |  |  | spec_check.py: verify tasks.md 1.1 the task holds no `Verify with` and a backticked command |
| R-2 | 1 | 2 | blocker | in-change | unmet-requirement | ["artifact",["review","spec-check"],"verify tasks.md 3.3 the task holds no `Verify with` and a backticked command"] | resolved | resolved in round 2 from fixed cde9c85d0377a378aa07124d9bda6df7ded1e1df | 1 |  |  | spec_check.py: verify tasks.md 3.3 the task holds no `Verify with` and a backticked command |
| R-3 | 3 | 4 | blocker | in-change | false-test | ["path","crates/mu-cli/tests/server_control.rs",965] | resolved | resolved in round 4 from fixed 321ebb388a7e2ffecf7853ce254563617c4a99bc | 3 |  |  | a_background_server_stops_with_the_owner_of_its_verb opens the wait handle on the server only after owner.end(). With correct code the server can stop and be reaped before the open: owner ends, the watch thread sends SIGTERM, the server removes its socket and exits, init reaps it, and only then does ends() call WaitHandle::open, which returns ESRCH, so its unwrap panics. The wait needs the server process to still exist at the open, and nothing proves that. |

## Reviewed files

| path | content |
|---|---|
| Cargo.lock | ccd94d6064b9f6a2ef27aebb0a0417580838fe35 |
| Cargo.toml | a92501db2a39eee922e09212c6b60e42a6e60996 |
| crates/mu-cli/Cargo.toml | 42feecda642125b62bc8bf7066cf2380b3eadf29 |
| crates/mu-cli/src/server.rs | d82312c2ec850bbc295bb0375ddc2d68e1bd0f34 |
| crates/mu-cli/tests/server_control.rs | 09275fe380eaec75848ba7791080f8577639cb07 |
| crates/mu-cli/tests/support/mod.rs | 826b63c8b6938dcca29ef48681284d2af273f578 |
| crates/mu-cli/tests/workspace_boundary.rs | 93938cede194f155bbab1d980255de41466bd41a |
| crates/mu-server/tests/support/fake_op.py | 08c6f052e7e05fa8dc5be368bfbcffbfa47c4e1e |
| openspec/changes/stop-with-owner/.openspec.yaml | 7aa1f2995fc98d9fa4a9d0cccd1666b80626bb46 |
| openspec/changes/stop-with-owner/clarify.md | c3828e2cc57e7e029acc58512bbbd7dafec03399 |
| openspec/changes/stop-with-owner/design.md | 46674cab33cf38177e7d5cef74dde33ddf888d9a |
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
