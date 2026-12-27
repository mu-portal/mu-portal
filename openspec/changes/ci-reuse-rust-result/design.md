# Design

## Context

The workflow `.github/workflows/ci.yml` runs for `edited`, because the job `commits` checks the title and the description. The ruleset requires only `ci-ok`, so a run that skips `rust` must be sure that the commit passed. GitHub keeps one check run for each job of each run of a commit.

## Goals / Non-Goals

**Goals:** no second Rust run for an edit of a commit that passed; no green `ci-ok` that hides a red Rust result.

**Non-Goals:** a change of the ruleset; a skip of `docs`, `hooks` or `commits`.

## Decisions

### D1: The concurrency cancels for each event except an edit with the same base

An edit waits, which costs no runner time. A second workflow for the title was rejected: its check needs a second required check in the ruleset.

### D2: A script reads the runs and the check runs of the head commit

`scripts/earlier_rust.py` asks GitHub for the check runs with `filter=latest`, which lists the newest attempt of each run, and for the runs of `ci.yml`. A run that was cancelled while it waited has no check run. A marker in the cache of Actions was rejected: it needs a new job and puts the decision into expressions that no test runs.

### D3: The rule of a pass

The script looks at the check runs of GitHub Actions named `affected` or starting with `rust (`, without those of its own run. The name of a system is a name `rust (...)` other than the unexpanded matrix name. It answers yes only if there is a system, the newest check run of each system is a success, no check run failed or timed out, each check run newer than those successes is a success or a skip, and no run of `ci.yml` newer than them ended in another way than with a success or a failure. A second attempt of the run that asks gets a no.

### D4: The answer goes into the output of `affected`

The output is false for an earlier pass, so the job `rust`, the allowed skips of `ci-ok` and the ruleset stay as they are.

### D5: A doubt answers no

The script never fails the job for an answer of GitHub. It prints the reason and leaves the output false, so `rust` runs.

## Risks / Trade-offs

- A merge in the minute between two runs takes a title that no check read. The owner accepted this.
- The result belongs to the merge with an older `main`. The ruleset already allows such a merge.

## Requirement map

| Requirement | Decision |
|---|---|
| An edit of a pull request keeps the run in progress | D1 |
| An edit reuses a passed Rust result | D2, D3, D4 |
| A doubt runs the Rust check | D3, D5 |

## Reuse

- The call of GitHub, its refusal and the page limit: `scripts/rust_check.py`.
- The tests with a stand-in for GitHub: `scripts/test_rust_check.py`.
- The script `scripts/earlier_rust.py` (new), with its tests in `scripts/test_earlier_rust.py` (new).
- The rules of the workflow: `crates/mu-cli/tests/repo_config.rs`.

## Invariants

- I1: A run skips `rust` for an earlier result only if each system passed, and the newest attempt of no run of the commit failed the check. Enforced: `scripts/earlier_rust.py`. Test: `scripts/test_earlier_rust.py`.
- I2: Only an edit with the same base asks for an earlier result. Enforced: `.github/workflows/ci.yml`. Test: `ci_skips_rust_by_the_decision_only` in `crates/mu-cli/tests/repo_config.rs`.

## Not covered

- A check run that somebody deletes through the API. It needs the rights to write checks.
- A change of the base branch that GitHub reports with no `edited` event. A later edit then reuses the result of the old base. No trial changed a base branch.
- Two pull requests with the same head commit and different bases. The result of one counts for the other.
- "Re-run failed jobs" on an old edit run keeps the decision of its job `affected`. The same holds for each old green run.
- Two edits in a row while a run is in progress: GitHub keeps one pending run, so the older pending edit is cancelled. The newer one cannot tell it from a run for a new base, so it runs `rust` again.
