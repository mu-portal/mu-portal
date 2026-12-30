# Design

## Context

See proposal.md for the reason. Before this change, the CI job `hooks` runs each step of `hk.pkl` on each file, so it runs `test:scripts` for each pull request, on Linux and with no Rust build. D10 changes how the job starts the checks.

Facts, and how each one was checked:

- The filter of the job `affected`, the push hook and the sparse checkout read the new list in the same way. A run of `picomatch`, which the filter action uses, and `git ls-files` with the same patterns gave the same 741 of 2,537 files. A scratch clone with the sparse checkout left the same files out.
- After the move, no Rust file of `crates/` opens a file under a skipped path, and no command of the job `rust` starts a script of `scripts/`. A search of the crates and of the tasks showed both.
- `mise` installs PyYAML beside pytest from the option `with`. A scratch `mise.toml` with this option ran a test that imports it.
- PyYAML reads the key `on` of a workflow as the value true with its safe loader. A run showed it. Its `BaseLoader` gives each key and each value as a text, so the key stays `on`. Task 1.1 checks that.
- Renovate updates only the primary version of a tool in `mise.toml`, and it does not read the option `with`. Source: the page and the code of its mise manager, read through Context7.
- `cargo-deny` with `unused-allowed-source = "deny"` passes today, and it fails with one more fork in `allow-git`. Two runs showed both.
- `dist generate --check` refuses a release of `dist` that differs from the one in `dist-workspace.toml`. A run with another number showed it.
- `test:scripts` takes 37 seconds on a Mac today, with 197 tests.

## Goals / Non-Goals

**Goals:**

- Each moved test finds the same fault as the Rust test that it replaces, apart from the four that D1 names.
- The job `rust` does not start for a change of only the approved paths.

**Non-Goals:**

- A shorter time for `test:scripts`.
- One set of stand-ins for each Python test of the project.

## Decisions

### D1: The approved table decides about each test

`table.md` in this folder is the table that the owner approved, with one row and one reason for each of the 187 tests. A moved test keeps its name with `test_` in front, so a reader finds each row.

Four moved tests check less than before. `ci_skips_rust_by_the_decision_only` keeps the rule that a missing answer runs the job. `games_workflow_triggers` and `a_release_file_starts_a_dry_run` keep the rule that each path exists. `one_path_list_decides_the_skip` compares the three lists with each other, and not with a fourth copy in the test.

Three tests check more. `the_notes_check_refuses_a_bad_tree` gets the case of a `CHANGELOG.md` that somebody edited by hand, because a scenario asks for it and no test covers it. The tests of the secrets and of `mise` in a release find the workflows by the pattern `release*.yml`, so a new workflow of a release cannot pass unseen. `a_release_file_starts_a_dry_run` also asks for a file that fits the pattern `release*.yml`.

The alternative was to move each test. It keeps 87 tests that fail only for an edit on purpose, or for a fault that shows without them.

### D2: One file for each task of a release, and two files for the configuration

| File in `scripts/` | Tests |
|---|---|
| `test_config.py` | The 8 about CI, the hooks, the forks, the identity and the games workflow |
| `test_release_config.py` | The 15 about the workflows of a release |
| `test_release_gate.py` | `release:gate` and `release:start` |
| `test_release_verify.py` | `release:verify` |
| `test_release_licenses.py` | `release:crates`, `release:licenses` and `release:sbom` |
| `test_release_sign.py` | `release:sign` |
| `test_release_prove.py` | `release:prove` |
| `test_change_notes.py` | `lint:changes` and `lint:change-note` |
| `test_client_task.py` | `client` |

The alternative was one Python file for each Rust file. The Rust file for the tasks of a release has more than 2,000 lines.

### D3: The shared parts are fixtures in `conftest.py`

`task_script` gives the script of a task from `mise.toml`. `stand_ins` gives a directory with stand-ins that write their name and their arguments as one JSON line, and it runs a script with these stand-ins first on `PATH` and with no other environment. `workflow` reads a workflow with the `BaseLoader` of PyYAML. `repo` is the root of the repository, `signing_identifier` is the identifier of the signed program, and `release_targets` holds the two targets of a release. `test_release_tap.py` and `test_homebrew_cask.py` read `mise.toml` with code of their own, and they use `task_script` instead. They and `test_rust_check.py` use `repo`, and `test_homebrew_cask.py` uses `signing_identifier`.

The stand-ins of `docs/pictures/test_make.py` and the `brew` of `test_homebrew_cask.py` stay. Each one acts as a program with a state, and the log of its calls is a small part of it.

### D4: PyYAML is pinned in the option `with` of pytest

The page about the scripts asks for this place. A rule in `renovate.json` finds the pin, in the form of the rules that already stand there for other pins. The alternative was `yq`, which the project has. The tests then start a program for each file that they read, and the owner chose PyYAML.

### D5: Two hook steps run the tests

The step `scripts` runs `test:scripts` for the files that a test of a script or of a task reads: `scripts/`, `packaging/`, `mise.toml`, `dist-workspace.toml`, `.changie.yaml`, `pytest.toml`, `.github/rulesets/main.json` and `ci.yml`. The new step `config` runs the new task `test:config` for the workflows, `hk.pkl` and `Cargo.lock`. That task holds `test_config.py` and `test_release_config.py` alone. They start no program, so a commit of a workflow of a release does not wait for the whole suite. In CI, `test:scripts` holds the tests of `test:config` too, so each test runs one time there.

The alternative was one step with each path. Then a commit of `Cargo.lock` waits for more than half a minute.

### D6: The longer list stands in the three places of today

`skippedPaths` in `hk.pkl`, the filter `rust` and the sparse checkout in `ci.yml` hold the 17 patterns of the spec. The patterns for the workflows are `games*.yml`, `release*.yml` and `site.yml`, so a new workflow with another name runs the Rust check. `scripts/rust_systems.py` loses its exception for `renovate.json`, because its input holds no skipped file.

The settings of `zizmor` are in the list, because the owner wants no Rust check for them. The alternative was `.github/workflows/**` with an exception for `ci.yml`. The spec says that the list has no exceptions.

### D7: A tool takes the place of five tests

| Dropped test | What checks it |
|---|---|
| `textarea_comes_from_the_fork`, `termina_comes_from_the_fork` | `cargo deny check` with `unused-allowed-source = "deny"` in `deny.toml` |
| `one_release_of_dist`, `the_button_starts_a_dry_run_by_default` | `mise run lint:release` |
| `each_action_of_a_release_has_a_commit` | `mise run lint:actions` |

`the_limits_of_the_token` moves to pytest. `zizmor` finds a token with no limit, but a run on edited copies showed that it accepts another repository and one more permission.

### D8: The boundary check keeps 20 tests

`workspace_boundary.rs` reads the Cargo manifests and the source of the crates. A change of these files runs the Rust check anyway, and the check uses `cargo_metadata` and `syn`, so it stays in Rust. The list of allowed crates loses the two that only the dropped tests used.

### D9: The pages and the instructions follow the change

The pages about the build, the scripts, the review and the change notes state the longer list, the tests in Python and the task `test:config`. The two instructions of CodeRabbit do the same. The page `decisions/client-layers.md` names two dropped tests, and it names the tests that stay instead. The library rows of `openspec/config.yaml` name `scripts/conftest.py`. Review alone covers these texts.

### D10: CI calls the checks as tasks

The job `hooks` of `ci.yml` has one step for each check of the hook before a commit: `lint:files`, `lint:actions`, `lint:changes`, `lint:release`, `lint:specs`, `test:audit` and `test:scripts`. Before, it ran `hk check --all`, and `hk.pkl` is a skipped path. So an edit of `hk.pkl` could take the tests out of CI, and `ci-ok` still passed. The new task `lint:files` runs the three steps of `hk.pkl` that have no task, by their names, and `hk` refuses a name that it does not know. The task `hooks:check` stays for a run by hand. The owner chose this after the suite review.

The alternative was one more step with `test:scripts` beside `hk check --all`. Then the tests run two times.

## Risks / Trade-offs

- [A dropped test guarded something that nobody sees] → The owner approved each row with its reason.
- [A moved test passes for a wrong reason] → For each moved test, the work breaks the checked file or script one time and sees the test fail.
- [Somebody adds a Rust test that opens a skipped file] → The job `rust` has no such file, so the test fails there.
- [A shell task fails on a Mac only] → The owner accepted that these tests run on Linux only in CI. The hooks run them on the Mac of the contributor, and a dry run of a release signs on a Mac.
- [A release starts from a commit whose Rust check was skipped] → `scripts/rust_check.py` goes back to the newest commit that ran the job. The commits between them change no file that a Rust check reads.

## Migration Plan

Merge. To undo, revert the commit.

## Requirement map

| Requirement | Decision |
|---|---|
| One list of paths has no exceptions | D6 |
| A pull request runs the Rust check on macOS only where the platform can matter | D6 |
| Dependency policy | D7 |
| Git hooks call the tasks | D1, D5, D10 |
| The main branch requires one check | D1, D2 |
| The repository holds no signing identity | D1, D2 |
| A task checks the change notes | D1, D2 |
| The crate of the screen rules links no terminal crate | D8 |
| The released terminal client depends on two crates of the workspace | D8 |
| A change of a release file starts a dry run | D1, D2 |
| CI runs the live tests for the changes that can break them | D1, D2 |
| The client library links no network transport | D8 |

## Reuse

- `scripts/test_config.py` (new) and `scripts/test_release_config.py` (new) follow `scripts/test_rust_check.py`, which compares a script with the ruleset file.
- `scripts/test_release_gate.py` (new), `scripts/test_release_verify.py` (new), `scripts/test_release_licenses.py` (new), `scripts/test_release_sign.py` (new), `scripts/test_release_prove.py` (new), `scripts/test_change_notes.py` (new) and `scripts/test_client_task.py` (new) follow `scripts/test_release_tap.py`, which runs a shell task of `mise.toml`.
- The fixtures of D3 stand in `scripts/conftest.py`, beside the fixture `git`. For these tests they take over the work of `crates/mu-cli/tests/support/mod.rs`, which keeps what `crates/mu-cli/tests/build_task.rs` uses.
- The rule for PyYAML in `renovate.json` follows the rule for VHS in the same file.
- The step `config` in `hk.pkl` follows the step `scripts` in the same file.
- `openspec/changes/config-tests-to-pytest/table.md` (new) is the approved table.
- The Rust files that go away are `crates/mu-cli/tests/repo_config.rs` (removed), `crates/mu-cli/tests/release_tasks.rs` (removed), `crates/mu-cli/tests/changelog.rs` (removed) and `crates/mu-cli/tests/client_task.rs` (removed).

## Invariants

- I1: The three places hold one list of skipped paths. Enforced: `scripts/test_config.py` (new). Test: `test_one_path_list_decides_the_skip`.
- I2: The job `rust` is skipped only on a clear "no". Enforced: `.github/workflows/ci.yml`. Test: `test_ci_skips_rust_by_the_decision_only`.
- I3: `ci-ok` needs each other job of the workflow. Enforced: `.github/workflows/ci.yml`. Test: `test_ci_ok_covers_every_job`.
- I4: No Rust test opens a file under a skipped path. Enforced: `.github/workflows/ci.yml`. Test: none: the checkout of the job `rust` has no such file, so the test itself fails.
- I5: A workflow of a release shows its secrets to the two steps that need them, and to no other. Enforced: `scripts/test_release_config.py` (new). Test: `test_one_job_names_the_secrets` and `test_one_step_names_the_key_of_the_app`.

## Not covered

- A Rust test that only lists a directory under a skipped path. It can pass without the files, so a review must find it, as the page about the build says.
- A new workflow with another name than the patterns. It runs the Rust check until somebody adds it to the list.
- `.github/actionlint.yaml` and other files that no Rust check reads. They are not in the approved list, so a change of them still runs the Rust check.
- A pattern that is wrong in all three lists in the same way. Only a review finds it.
- The scenarios that review alone covers. The owner approved in `table.md` that their tests go away, and accepted review alone for them after the implementation review. They are "The policy file holds the policy", "The job rust follows the decision about the systems", "The hook file wires the tasks", "The hook file wires the new checks", "The explicit hook keeps the top-level steps", "The ruleset names the aggregate check", "The triggers of the games workflow", "The games workflow runs one task on Linux", "The games workflow blocks no merge" and "The files that start a dry run".
- The permissions of the jobs of a release. The owner decided that a review of the pull request covers them.
- A commit that deletes a file which a trigger path names. The hook before the commit can miss it, but the CI job `hooks` runs the test on each pull request.
