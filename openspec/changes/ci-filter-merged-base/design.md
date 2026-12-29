# Design

## Context

The job `affected` of `.github/workflows/ci.yml` runs `dorny/paths-filter` with an empty token. For a pull request the action then compares the checked-out commit with `pull_request.base.sha` of the event, unless the input `base` names another commit. For a push it compares the commit before the push with the pushed commit.

A run of a pull request checks out the test merge of the head into the base branch. The recorded base can be older than the first parent of that merge. In run 52584824708 it was `02f5f317`, and GitHub had merged into `8542107e`.

## Goals / Non-Goals

**Goals:**

- The files of the decision are the changes that the merge of the pull request makes to the tree that CI tests.

**Non-Goals:**

- No change to the decision of a push or of an edit that reuses an earlier result.

## Decisions

### D1: The base is the first parent of the test merge

A step gives the first parent to the input `base`. The diff from it to the test merge is each change that the merge makes, so a pull request that changes code still lists that code.

Alternatives: the name of the base branch compares with the branch as it is at the time of the job, which can hold commits that the test merge does not hold. A token makes the action read the live list of files, which the requirement refuses. The action takes no expression such as `HEAD^1` as a base, so a step must give the commit.

The input is honored in the code of the action at the pinned commit (`src/main.ts`), although its `action.yml` says that a pull request event ignores `base`. With an empty token, the code passes `base` to `git diff`.

Enforced by: the test of the script, and `decision_gaps` for the workflow.

### D2: A script names the commit, and each doubt names none

Each `run` step of a workflow is one `mise` task, and a test enforces this. So the task `ci:merged-base` runs a Python script, as `ci:earlier-rust` does. If the second parent is the head of the pull request, the script writes `base=<first parent>`. Otherwise it writes an empty value, and the action compares with the recorded base, which lists more files and so runs the job.

Alternative: a shell task in `mise.toml`. The script guards the skip of a check, so it has a test, and the pattern of the project for that is Python with pytest.

Enforced by: `scripts/test_merged_base.py`.

### D3: The checkout fetches depth 2

The default depth of 1 does not hold the parents. Depth 2 holds both, which a fetch of a real test merge showed.

Enforced by: `decision_gaps`.

## Risks / Trade-offs

- [A later release of the action ignores `base` for a pull request] → the filter compares with the recorded base, which runs the job without need and skips no check.
- [`mise` or `uv` does not install] → the job `affected` fails, and `ci-ok` fails with it.

## Requirement map

| Requirement | Decision |
|---|---|
| CI skips the Rust job for a change of only skipped paths | D1, D2, D3 |

## Reuse

- `scripts/merged_base.py` (new) follows `scripts/earlier_rust.py`, a script of the same job that writes to the output of its step.
- `scripts/test_merged_base.py` (new) follows `scripts/test_earlier_rust.py`.
- The task `ci:merged-base` in `mise.toml` follows the task `ci:earlier-rust`.
- The guard `decision_gaps` in `crates/mu-cli/tests/repo_config.rs` gets the new facts of the workflow. No new test reads the workflow.

## Invariants

- I1: If the filter gets a base, the second parent of the checked-out commit is the head of the pull request. Enforced: `scripts/merged_base.py` (new). Test: `scripts/test_merged_base.py::test_another_shape_of_the_commit_names_no_base`.
- I2: The workflow gives the filter no other `base` and no `ref`. Enforced: `crates/mu-cli/tests/repo_config.rs`. Test: `ci_skips_rust_by_the_decision_only`.

## Not covered

- A pull request whose code change the base branch already holds: the test merge does not change that file, so the job can skip it. The tree under test then holds the file of the base branch.
- No test of the project can show that the action honors the input, because GitHub runs it. The proof is a trial pull request after the change is pushed.
