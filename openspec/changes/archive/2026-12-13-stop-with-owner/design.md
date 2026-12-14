# Design

## Context

`mu server` stops on SIGTERM or SIGINT through `serve_worlds` in `crates/mu-cli/src/server.rs`. A handler sets the flag `signalled`, and a task sends the stop to the host. On an exit, the drop of the runtime drops each task. The drop of an `op` child kills its session (`KillOnDrop` in `crates/mu-server/src/secrets/onepassword.rs`). A restart closes the runtime and runs the command again with `exec`, so the process id and the environment stay. See proposal.md for the motivation.

## Goals / Non-Goals

**Goals:**

- One mechanism that reaches every server of a test, however the test started it: `ServerBuilder`, `PtyServer`, a client, or `mu server start`.
- The stop is the stop of SIGTERM, so the server ends its `op` children and removes its socket.

**Non-Goals:**

- A guarantee for a server that gets SIGKILL. Its `op` children are the subject of D4.

## Decisions

### D1: The server reads MU_STOP_WITH_PID before the load

`run` reads the variable with `std::env::var_os`, after the branch of a verb and the branch of `--check`. An empty value is unset. A value that does not parse as a positive `i32` is a usage error through `usage_error`. The server then opens a wait handle on the process. If the open fails, the server exits through `fail` with a line that names the variable, the process id and the error. The open comes before the load, so an owner that ends during the load is still seen: the wait of D2 then returns at once.

The variable is not a clap argument. A clap `env` argument also makes a flag, and the proposal names no flag. The variable takes the pattern of `MU_KEYCHAIN` in `crates/mu-cli/src/server_config.rs`.

Alternative: a hidden flag `--stop-with-pid`. A client and `mu server start` do not pass flags of their own to the server that they start, so a flag does not reach that server.

### D2: A thread waits for the owner and sends SIGTERM to the server

After `serve_worlds` installs the handlers of the signals, it starts one thread. The thread blocks in `WaitHandle::wait` of the crate `waitpid-any`, and retries on `EINTR`. When the wait returns, the thread sends SIGTERM to its own process. The handlers then do all the work of a signal: the flag `signalled` makes the restart rule refuse a restart, and the stop runs as for SIGTERM. The thread writes a log line that names the process before it sends the signal. A wait that fails with another error writes an error and also stops the server, so the server never runs on after its owner. If the signal itself fails, the thread writes an error and ends the process with status 1.

`waitpid-any` uses `pidfd_open` and `poll` on Linux and `kqueue` with `NOTE_EXIT` on macOS. A handle holds the process, so a reuse of the id after the open does not confuse the wait. The crate depends only on `rustix`, which the workspace already has.

Alternative: send the stop through the watch channel of `serve_worlds`. That duplicates the path of a signal and misses the flag `signalled`, which the restart reads after the runtime ends.

Alternative: poll `kill(pid, 0)` on a timer. It wakes the server for nothing, and it sees a reused id as the owner.

### D3: The tests set the variable in test_env

`test_env` in `crates/mu-cli/tests/support/mod.rs` sets `MU_STOP_WITH_PID` to `std::process::id()`. Each helper that starts `mu` applies `test_env`, so the variable reaches each server and each client. A client passes its environment to the server that it starts, and `mu server start` does the same. The `Reaper` and the drops stay: if the test process runs on after the test, as in `cargo test`, they stop the server at the end of the test.

### D4: The fake op ends with its parent

At its start, `fake_op.py` reads the id of its parent. A daemon thread waits for the end of that process and then calls `os._exit(1)`. It uses `select.kqueue` with `KQ_NOTE_EXIT` on macOS and `os.pidfd_open` on Linux. If the parent is gone already, the fake ends at once. If the server or the test that started the fake ends, the modes `hang` and `wait` then end too, also after SIGKILL.

Alternative: the server sends SIGTERM to its `op` children on SIGKILL. No process can act on its own SIGKILL.

## Risks / Trade-offs

- [The server of a developer inherits a stale `MU_STOP_WITH_PID` from a shell] → The variable is not in the help or the guide. A stale value names a process that is gone, so the server refuses to start and names the variable.
- [A test that ends its owner process on purpose] → Only the tests of this change do this. They use a child process as the owner.
- [If its parent ends, the fake `op` ends with status 1] → No one reads that status, because the parent is gone.

## Requirement map

| Requirement | Decision |
|---|---|
| A server stops with the process of MU_STOP_WITH_PID | D1, D2, D3 |

## Reuse

- The read of the variable follows `MU_KEYCHAIN` in `crates/mu-cli/src/server_config.rs`.
- The usage error uses `usage_error` in `crates/mu-cli/src/server.rs`.
- The stop reuses the handlers of SIGTERM in `crates/mu-cli/src/server.rs`.
- The wait uses the crate `waitpid-any`, through `Cargo.toml` and `crates/mu-cli/Cargo.toml`.
- The tests follow the start of a server and the verb helpers in `crates/mu-cli/tests/server_control.rs`, and the variable goes into `test_env` in `crates/mu-cli/tests/support/mod.rs`.
- The fake `op` change is in `crates/mu-server/tests/support/fake_op.py`.

## Invariants

- I1: A server with a valid `MU_STOP_WITH_PID` never runs after its owner ended. Enforced: `crates/mu-cli/src/server.rs`. Test: `a_server_stops_when_its_owner_ends`, `a_background_server_stops_with_the_owner_of_its_verb`, `a_restarted_server_still_stops_with_its_owner`.
- I2: A server whose owner is gone at the start never takes its socket. Enforced: `crates/mu-cli/src/server.rs`. Test: `an_owner_that_is_gone_stops_the_start`.
- I3: A fake `op` never outlives the process that started it. Enforced: `crates/mu-server/tests/support/fake_op.py`. Test: none: a test of a test fixture, so review alone covers it.

## Not covered

- A test process that ends while a server it started is still in the load, before the open of the handle: the open then fails, and that server exits with status 1. It still does not run on.
- A server with no `MU_STOP_WITH_PID`, such as one that a developer starts by hand from a test binary. The tests set the variable in each helper, and review covers new helpers.
- An owner that ends after a restart reads the flag `signalled` and before the new run opens its handle: the open in the new run then fails, and the server exits with status 1. It still does not run on.
- Platforms other than Linux and macOS. The project supports only these two.
