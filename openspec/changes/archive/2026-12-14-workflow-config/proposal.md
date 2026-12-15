# Proposal

## Why

Some decisions of the project are in no file that an agent or a check reads, and some checks run
late or not at all. A bad spec passes each hook, the documentation check runs only in CI, no hook
looks for a secret in a public repository, and the tests of the tracking audit run nowhere. A
player who wants the newest signed build builds it and starts the client by hand. Issue #577
tracks the change.

## What Changes

- `openspec/config.yaml` gets context about the direction and about safety, two design rules
  (stored data, and planned parts of the target architecture), and apply guidance for the change
  note and the place of the issue in the phase plan. Each entry points to the page that owns the
  rule, and restates no rule.
- A new Contributing page, "Stored data and safety", owns the rules for stored data: who writes
  it, that no password goes into a file, the made-up names of the public repository, and the
  migration rule from version 0.1.0. It states the planned way a migration runs: `mu doctor`
  finds the state and runs the pending migrations in its fix mode, and the migrations also get a
  verb of their own. It names no verb, because the names are open.
- The telemetry decision page states a rule for new code: a change with a new entry point, exit
  point or seam names its spans and metrics, or says why it needs none, and a hot path gets
  metrics and no span. A design rule of `openspec/config.yaml` points to it.
- The diagram page states that a change that builds a planned part of the target architecture
  updates the model and the diagrams.
- The workspace page gets a rule under Seams: a seam gets a trait only if two or more
  implementations ship.
- New tasks: `lint:specs` validates the specs with the pinned OpenSpec CLI, `test:audit` runs the
  tests of the tracking audit, and `client` builds `mu` if needed and starts the client.
- The hooks: before a commit, a secret scan of the staged content, the spec check for a change
  under `openspec/`, and the audit tests for a change of the audit skill. Before a push that
  changes `docs/` or `architecture/`, `mise run docs:check`. CI runs the two new checks through
  the existing `hooks` job.
- The `build` task leaves `target/local/mu` alone when the binary that cargo built and the
  signing identity are the same as at the last placement. So a running server still reports
  `build: same`, and no signature dialog opens.

Choices that the owner notices in use:

| Choice | Value |
|---|---|
| Spec check | `openspec validate --specs --strict --no-interactive`. It reads only the specs, so the draft changes do not fail it |
| Spec check runs | Before a commit that changes a file under `openspec/`, and in CI |
| Secret scan | The `gitleaks` builtin of hk, on the staged content, before each commit |
| Secret scan in CI | None. The scan runs before a commit only |
| Audit tests | Python's `unittest`, with the Python release that `mise.toml` pins |
| Audit tests run | Before a commit that changes the audit skill, and in CI |
| Docs check before a push | Only when the pushed commits change a file under `docs/` or `architecture/` |
| New pins | The OpenSpec CLI, `gitleaks` and Python, in `mise.toml` |
| `mise run client` | Runs `build`, says when the running server is an older build, then runs `target/local/mu client` with the arguments of the task |
| A server of an older build | The task does not restart it. It prints the command that does |
| An unchanged build | `mise run build` prints that `target/local/mu` is up to date, and does not copy or sign |
| A forced build | Delete `target/local/mu`, or change `MU_SIGN_IDENTITY` |
| A failed write of the build stamp | A warning on stderr. The new build stays, and the next run builds again |
| `build:   unknown` from the server | No warning, as for `same` |
| Untested | The hooks themselves, which hk runs. The secret scan, which gitleaks does |

Where the change differs from the convention of the field: most projects scan for secrets in CI
too. This change scans only before a commit, as the owner asked.

Not in the change:

- A migration for the draft change `output-worlds`, which removes `all_worlds`. The owner did not
  decide it, and this change does not edit that draft.
- Instrumentation of the code. Issue #579 holds the gap in the code of today.
- The verbs of the migrations and of `mu doctor`. Another change builds them.
- The change note check before a push. It needs the title of the pull request, so it stays in CI.
- A full `openspec validate`, which fails on the draft changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: the hooks, the new tasks, the pins, the up-to-date build and the rules of
  `openspec/config.yaml`.

## Impact

- `mise.toml`, `hk.pkl` and `openspec/config.yaml`.
- `crates/mu-cli/tests/repo_config.rs`, `crates/mu-cli/tests/build_task.rs` and a new test file
  for the `client` task.
- Docs: the Contributing pages for build, workspace, diagrams and the new page on stored data,
  the telemetry decision page, and `CONTRIBUTING.md`.
- No new crate.
