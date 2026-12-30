# Proposal

## Why

Five Rust test files in `crates/mu-cli/tests/` check workflows, tasks and settings of the repository, and not the program `mu`. So a change of one line in a workflow waits for a Rust build that proves nothing about it, and many of these tests only restate the file that they read. Issue #1131 tracks the work, and this change completes it.

## What Changes

The owner approved a table with one row for each of the 187 tests. This change carries it out:

| File | Dropped | Moves to pytest | A tool checks it | Stays in Rust |
|---|---|---|---|---|
| `repo_config.rs` | 45 | 23 | 5 | 0 |
| `release_tasks.rs` | 8 | 48 | 0 | 0 |
| `workspace_boundary.rs` | 30 | 0 | 0 | 20 |
| `changelog.rs` | 0 | 3 | 0 | 0 |
| `client_task.rs` | 4 | 1 | 0 | 0 |

- The 75 tests that move stand in `scripts/`. `repo_config.rs`, `release_tasks.rs`, `changelog.rs` and `client_task.rs` go away as a whole. The crate `serde-saphyr` goes away too, because only these tests use it.
- `cargo-deny` refuses a fork in its list of sources that no crate uses. This setting in `deny.toml` takes the place of two tests. The checks `mise run lint:release` and `mise run lint:actions` already cover the other three.
- The skipped paths also hold `scripts/`, `packaging/`, `.github/rulesets/`, each workflow except `ci.yml`, `.github/zizmor.yml`, `hk.pkl`, `renovate.json`, `dist-workspace.toml`, `.changie.yaml` and `pytest.toml`. A change of only skipped paths starts no Rust check, in CI and before a push.
- The specs lose seven scenarios, three scenarios become one, and seven other scenarios or requirements get new words. The owner approved each one.
- **BREAKING** for the specs only: seven requirements get a new name and keep their text, because OpenSpec refuses a delta that takes a scenario out of a requirement. The first one also names the tasks `test:scripts` and `test:config`:

  | Name of today | New name |
  |---|---|
  | Hooks call the tasks | Git hooks call the tasks |
  | The main branch requires the checks | The main branch requires one check |
  | The signing identity stays out of the repository | The repository holds no signing identity |
  | Change notes are checked | A task checks the change notes |
  | The crate of the screen rules links no terminal | The crate of the screen rules links no terminal crate |
  | The terminal client reaches the server through the screen rules | The released terminal client depends on two crates of the workspace |
  | The client library names no network transport | The client library links no network transport |

- The Contributing pages about the build, the scripts, the review and the change notes say what is true after the change, and so do the two review instructions of CodeRabbit about tests, the page about the layers of the client and the comments that name a dropped test.

What the owner notices:

- A pull request that changes only a workflow of a release, a script or `renovate.json` runs no Rust job.
- A commit that changes a workflow, `hk.pkl` or `Cargo.lock` runs the new task `test:config`, which holds the tests of the configuration alone. A commit that changes `packaging/`, `.changie.yaml`, `dist-workspace.toml`, `pytest.toml` or the ruleset of `main` runs the whole task `test:scripts`, as a change of `scripts/` or `mise.toml` does today.
- The tests that move run on Linux only in CI. On a Mac, they run in the hooks and with `mise run test:scripts`.
- 87 rules have no test any more. A review of the change covers them.
- `scripts/rust_systems.py` has no exception for `renovate.json` any more, because CI does not give it a skipped file.

The change differs from no convention of the field.

Not in this change:

- `mise.toml`, `deny.toml`, `ci.yml`, `.github/actionlint.yaml` and the other files outside the approved list. A change of one of them still runs the Rust check.
- `build_task.rs`, which runs the build task of `mise.toml` and stays in Rust.
- The 16 tests in `workspace_boundary.rs` whose subject is the boundary check itself. Issue #1133 decides about them.
- A change to what a workflow, a task or a hook does, apart from the skipped paths, the two hook steps for tests and the way that CI starts the checks of the hooks.
- The runner of the macOS check, which issue #1127 changes.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: the list of the skipped paths is longer, and the hooks run the tests of the configuration, the dependency policy refuses an unused source, and scenarios about dropped tests go away or get new words.
- `release`: the paths that start a dry run name files that exist.
- `live-games`: the paths that start the live tests name files that exist.
- `client-connection`: two scenarios about a made-up workspace go away, and the rule stays.

## Impact

The Rust tests of `mu-cli`, `scripts/`, `hk.pkl`, `ci.yml`, `mise.toml`, `deny.toml`, `renovate.json`, `Cargo.toml`, `Cargo.lock`, four Contributing pages, the page about the layers of the client and two review instructions. `mise.toml` installs PyYAML beside pytest, because the tests read workflows, and `renovate.json` gets a rule that updates this pin. The change does not touch `mu` itself, so there is no change note.
