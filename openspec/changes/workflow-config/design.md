# Design

## Context

`hk.pkl` has top-level steps, which hk uses for the `pre-commit` and `check` hooks, and the hooks
`commit-msg` and `pre-push`. CI runs `hk check --all` in the job `hooks`, so a top-level step
also runs in CI. `mise.toml` holds each tool and each task. The `build` task runs `cargo build`,
copies the binary, signs the copy on macOS and moves it to `target/local/mu` on each run. So each
run changes the file, and a running server then reports `build: different`.

`mu server status` reports `build: same`, `different` or `unknown`, from the size and the
modification time of the server's binary and of the caller's. A client of a newer build connects
to a server of an older build with no check of the version. A call that the older server does
not have fails with an error of the API. If no server runs, `mu client` starts one from its own
binary.

## Goals / Non-Goals

**Goals:**

- Put each agreed rule in the Contributing page that owns it, and point to it from
  `openspec/config.yaml`.
- Run the spec check, the secret scan, the audit tests and the docs check before the work leaves
  the machine.
- One command that starts the newest signed client.

**Non-Goals:**

- A migration for the draft change `output-worlds`, and the migration verbs of `mu doctor`.
- A secret scan in CI.

## Decisions

### D1: The rules live in Contributing pages, and the configuration points to them

A new page, `contributing/stored-data.md`, owns the rules for stored data: the server alone
writes the configuration files and the secret items it makes, no password goes into a file, the
public repository uses made-up names, and the migration rule. The migration part states what a
design names (the migration, the library, the copy of the journal before the migration, and a test
with data of an older build), that no downgrade is supported, and the planned run through
`mu doctor` and a verb of its own, with no names. The diagram page owns the rule for the target
architecture. The workspace page owns the rule for traits at a seam. The telemetry decision page
owns the rule for new code: spans and metrics for a new entry point, exit point or seam, or a
reason for none, and metrics and no span on a hot path. The build page documents the `client`
task. `openspec/config.yaml` gets short context and rules that name these pages: the direction
names the target architecture page, the safety context names the page on stored data, and the
apply guidance names `changie new`, the label `kind:change`, the sub-issue of the phase plan and
the OpenSpec page. Its existing seam rule also asks for two shipped implementations.

Alternative: write the rules into `openspec/config.yaml`. Rejected, because the owner asked for
one owner of each rule.

### D2: Top-level steps for the spec check and the audit tests

Each is a top-level step with a glob, so it runs before a commit that touches its files and in
CI through `hk check --all`. The spec check uses `--specs --strict`: it reads only the specs, so
the draft changes do not fail it. The OpenSpec CLI is pinned as `npm:@fission-ai/openspec`, and
Python as `python`, so Renovate reads both pins.

### D3: The secret scan is in an explicit `pre-commit` hook

The hk builtin `gitleaks` with `scan = "staged"` reads only the staged content. A top-level step
would also run in `hk check --all`, where nothing is staged, so it would pass with no scan. An
explicit `pre-commit` hook keeps the top-level steps for every other name, as the hk
documentation states, and a probe of the plan review confirmed. Task 1.1 runs
`hk run pre-commit --all --plan` to show the top-level steps beside the scan. The test of the
hook file reports the scan as a top-level step, the scan with no `scan = "staged"`, and the docs
check outside `pre-push`. `mise.toml` pins `gitleaks`.

### D4: The docs check runs before a push that changes its files

A `pre-push` step with globs `docs/**` and `architecture/**` calls `mise run docs:check`. hk
selects the files that the pushed commits change, and skips a step whose glob matches none.

### D5: The build task skips an unchanged build

The task still runs `cargo build`, so cargo decides what changed, also the commit of the version
stamp. Then it resolves the identity, after the `security` lookup, and compares a stamp with the
last placement: the `cksum` of the built binary, the resolved identity, and the `cksum` of
`target/local/mu`. `cksum` is POSIX and in `/usr/bin` on macOS and Linux. Each checksum is its own
assignment with no pipeline, so a failed `cksum` stops the task under `set -eu`. A missing
`target/local/mu` or stamp counts as a change. If all are the same, the task says on stderr that
`target/local/mu` is up to date and exits with status 0. Else it places the build as before and
then writes the stamp to `target/local-mu.stamp`, outside `target/local`. The new file is then
already in place, so a failed write of the stamp only warns on stderr: the task exits with status
0, and the next run builds again. A failure before the rename leaves the older stamp, so the
next run builds again too.

Alternative: `sources` and `outputs` of mise. Rejected, because a new commit changes no source
file, so mise would keep a binary with the older version stamp.

### D6: The client task warns about an older server

`client` depends on `build`. Its run list has two commands, and mise passes the arguments of the
task only to the last one, `target/local/mu client`. The first command runs
`target/local/mu server status` and, for a line that is `build:`, any spaces and `different`
(the server prints three spaces), prints that the server runs
an older build and that `target/local/mu server restart` runs the new one. The task does not
restart the server itself, because a restart refuses live worlds and a player can be in a game.
For `same`, `unknown` or no server, it says nothing. The tests run each command of the run list
in order, as mise does, with the task arguments added to the last one, against a logging
stand-in for `target/local/mu`.

### What enforces each rule

| Rule | Enforcement |
|---|---|
| Hook wiring | Test `hooks_call_the_tasks` in `repo_config.rs` |
| Spec task and pin | Test `specs_task_validates_the_specs` in `repo_config.rs`, and the task in CI |
| Audit task and pin | Test `audit_task_runs_the_tests` in `repo_config.rs`, and the task in CI |
| Scanner pin | Test `gitleaks_is_pinned` in `repo_config.rs` |
| Up-to-date build | Tests in `build_task.rs` |
| Client task | Tests in a new file `client_task.rs` |
| Config rules point to pages | Review alone. The configuration is prose for agents, and a test of its words would test wording, not behavior |
| The pages state the agreed rules | Review alone, because no test reads the prose of a page |
| The explicit hook keeps the top-level steps | The run of task 1.1, because hk owns the merge |
| The hooks run as wired, and gitleaks finds a secret | Review alone, because hk and gitleaks own that behavior |

### Facts about third-party tools

Checked against current documentation: the hk 2.16.0 `gitleaks` builtin and its `scan` values,
explicit hooks beside top-level steps, the file selection of `pre-push`, and mise argument
passing and `sources`. Task 1.1 runs the hooks once to confirm them.

## Requirement map

| Requirement | Decision |
|---|---|
| Hooks call the tasks | D2, D3, D4 |
| One task builds mu for use | D5 |
| The specs are validated | D2 |
| The tests of the tracking audit run | D2 |
| Secrets are scanned before a commit | D3 |
| One task starts the client | D6 |
| The OpenSpec rules point to the pages that own them | D1 |
| The OpenSpec context and apply guidance point to the pages | D1 |
| The pages state the agreed rules | D1 |

## Reuse

- The hk builtins `gitleaks` and `check_conventional_commit`, and the `Builtins` import of `hk.pkl`.
- `hook_gaps`, `hook_block`, `task_of` and `commands_of` in `crates/mu-cli/tests/repo_config.rs`.
- `Workspace` and its stand-ins in `crates/mu-cli/tests/build_task.rs`. Task 2.2 moves the
  stand-in parts (`new`, `tool`, `path`, `calls`) into `crates/mu-cli/tests/support/mod.rs`, so
  `build_task.rs` and `client_task.rs` share them. `task_script` and `run_script` there, with a
  new helper that returns each command of a run list.
- `mu server status` and its line `build`, for the warning of D6.

## Invariants

- I1: A failed build keeps the older `target/local/mu` and leaves no other file in
  `target/local` (D5). Enforced: the order of the `build` script, with the stamp written last.
  Test: `build_task_keeps_the_older_mu_after_a_failure`.
- I2: The `client` task never restarts or stops a server (D6). Enforced: the `client` script.
  Test: the scenario "A server of an older build" in `client_task.rs`.
- I3: No check task signs or runs `mise` (the existing rule). Enforced: the new tasks are not
  dependencies of `check`. Test: `checks_sign_nothing`.

## Not covered

- A secret scan in CI, and a scan of the commits of a push.
- A test that hk runs a step as wired, or that gitleaks finds a secret. hk and gitleaks own that.
- Instrumentation of the code, which issue 579 holds.
- A server that `mu server status` cannot reach in time. The task then says nothing and starts
  the client, which reports the error of the connection.

## Risks / Trade-offs

- `docs:check` before a push takes minutes. It runs only for a push that changes its files.
- Python, gitleaks and the OpenSpec CLI add to `mise install` in each CI job.
