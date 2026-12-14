# Proposal

## Why

A test run can leave a debug `mu server` and the fake `op` of the tests running for hours. The processes hold their temporary directories and keep a worktree from being removed. This change is GitHub issue #516, part of #522.

The cause has two parts:

- A server that a client or `mu server start` starts runs in its own process group. The test runner ends only the process group of a test, so it does not reach that server. The test stops the server in a `Drop`, and a killed test runs no `Drop`.
- The server runs `op` in a new session. When the server gets SIGKILL, for example from the drop of a test, the `op` that it waits for keeps running. The fake `op` in the modes `hang` and `wait` never ends by itself.

A reproduction: kill the process group of the test `a_client_with_no_server_starts_one` just after its client starts the server. Each of five tries left one server running.

## What Changes

- `mu server` reads the new variable `MU_STOP_WITH_PID`. When the process with that id ends, the server stops as it does on SIGTERM, and a pending restart does not run. The variable is for tests: `mu server --help` does not name it.
- The environment of the tests of `mu-cli` sets `MU_STOP_WITH_PID` to the id of the test process. A test can start a server directly, through a client or through `mu server start`. If the test process ends, each of these servers stops. This also holds if the test runner kills the test process.
- If the process that started the fake `op` of the tests ends, the fake `op` ends too.

Choices that the owner notices:

| Choice | Value |
|---|---|
| Name | `MU_STOP_WITH_PID`, a variable only, with no flag |
| Empty value | Counts as unset |
| Value that is not a positive whole number | Usage error, exit status 2 |
| No process with that id at the start | The server does not start, exit status 1, and stderr names the variable |
| Owner ends | The server stops as on SIGTERM: exit status 0, socket removed |
| Owner ends during a restart | The restart does not run |
| `mu server --check` | Ignores the variable |
| Help | `mu server --help` does not name the variable |
| Untested | No test kills a test process to show that its servers stop. A test of the variable stands in for it |

Difference from the convention of the field: a language server gets the id of its parent in its first request. If that process ends, the language server exits. mu takes the id from the environment, so that it passes through a client and through `mu server start` to the server that they start.

Not in the change:

- A flag for the variable, or an entry in the user guide.
- A watch of a parent on the client side. If its terminal closes, a client in a terminal already ends.
- A change to the way the server runs the real `op`.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `server-process`: if the process of `MU_STOP_WITH_PID` ends, the server stops.

## Impact

- `mu-cli`: the server command reads the variable and starts the watch. The test support sets the variable.
- New dependency `waitpid-any` (MIT or Apache-2.0), which waits for the end of any process with `pidfd_open` on Linux and `kqueue` on macOS.
- `crates/mu-server/tests/support/fake_op.py`: the fake `op` ends with its parent.
