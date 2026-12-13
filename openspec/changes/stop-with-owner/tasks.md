# Tasks

Read the `rust-best-practices` skill before a task that changes Rust code.

## 1. Dependency

- [x] 1.1 Read the documentation of `waitpid-any` (docs.rs, the current version) for `WaitHandle::open`, `wait` and the `ESRCH` and `EINTR` cases. Add the crate to `[workspace.dependencies]` of `Cargo.toml` and to `crates/mu-cli/Cargo.toml`. Make sure that the licenses pass and the crate builds. Verify with `cargo deny check licenses && cargo build -p mu-cli --locked`. Covers: none

## 2. Server

- [x] 2.1 In `crates/mu-cli/src/server.rs`, read `MU_STOP_WITH_PID` after the verb and `--check` branches, open the wait handle, and start the thread of D2 after the handlers of the signals. Add to `crates/mu-cli/tests/server_control.rs` the tests `a_server_stops_when_its_owner_ends`, `a_background_server_stops_with_the_owner_of_its_verb`, `a_restarted_server_still_stops_with_its_owner`, `a_bad_owner_id_is_a_usage_error`, `an_owner_that_is_gone_stops_the_start`, `an_empty_owner_id_is_unset` and `the_help_does_not_name_the_owner_variable`. Each test uses a child process that it controls as the owner. Make sure that they pass. Verify with `cargo nextest run -p mu-cli --test server_control --locked`. Covers: A server stops with the process of MU_STOP_WITH_PID

## 3. Tests

- [x] 3.1 Set `MU_STOP_WITH_PID` to the id of the test process in `test_env` of `crates/mu-cli/tests/support/mod.rs`. Make sure that the tests of `mu-cli` pass. Verify with `cargo nextest run -p mu-cli --locked`. Covers: none
- [x] 3.2 Make the fake `op` of `crates/mu-server/tests/support/fake_op.py` end with its parent (D4). Review alone covers it, because it is a test fixture. Make sure that the tests that run it pass, and that a fake `op` in the mode `hang` ends after a SIGKILL of its parent, by hand. Verify with `cargo nextest run -p mu-server --locked && cargo nextest run -p mu-cli --test connection --locked`. Covers: none
- [x] 3.3 Repeat the reproduction of the proposal: kill the process group of `a_client_with_no_server_starts_one` five times just after its server starts. Make sure that no debug `mu server` of this worktree runs one second later. Verify with `! pgrep -f 'fix-flaky-leaking-tests/target/debu[g]/mu server'`. Covers: none

## 4. Checks

- [ ] 4.1 Run every check. Make sure that it passes, and that no `mu server` or fake `op` of this worktree runs after it. Verify with `mise run check`. Covers: none
