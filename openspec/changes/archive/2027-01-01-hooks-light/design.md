# Design

## Context

See proposal.md, part Why. These facts shape the approach.

`hk.pkl` holds the top-level steps. `hk` builds the hook before a commit and the `check` hook from them, and the `pre-commit` hook adds the secret scan. The `pre-push` hook has the steps `check` and `docs`.

CI does not run the hooks. Each command step of CI is one task of `mise`. The task `lint:files` runs `hk check --all --step toml --step yaml --step merge-conflict`, and it is the only use of `hk check` in CI.

The installed git hooks are entries of the git configuration, one for each event. The clone and its worktrees share them. A probe used a scratch repository and the `hk` release of `mise.toml`. If `hk.pkl` has no `pre-push` hook, `hk run pre-push --from-hook` exits with status 0.

## Goals / Non-Goals

**Goals:**

- A commit runs only checks that take seconds.
- A push runs no check of `hk`.
- Each check that leaves a hook keeps its run in CI.

**Non-Goals:**

- A change of a job, a step or a trigger of CI.
- A change of the skipped paths.
- A change of the hooks of the Entire CLI.

## Decisions

### D1: The hooks lose their slow steps

`hk.pkl` keeps the top-level steps `fmt`, `toml`, `yaml` and `merge-conflict`, and the hooks `pre-commit` and `commit-msg`. The other steps and the `pre-push` hook go away. So do the values that only the `pre-push` hook used: the list of the skipped paths, the git command for the pushed changes, and the line that shows a skipped step.

The other choice was to keep the steps and run them only on request. Rejected: the tasks of `mise` already do that.

### D2: CI stays as it is

Each check that leaves a hook has a step in CI today:

| Check that leaves a hook | Where CI runs it |
|---|---|
| `actions` | Job `hooks`, `mise run lint:actions` |
| `release` | Job `hooks`, `mise run lint:release` |
| `changes` | Job `hooks`, `mise run lint:changes` |
| `specs` | Job `hooks`, `mise run lint:specs` |
| `audit` | Job `hooks`, `mise run test:audit` |
| `scripts` | Job `hooks`, `mise run test:scripts` |
| `config` | Job `hooks`, `mise run test:scripts`, which runs each file in `scripts/` |
| `check` before a push | Job `rust`, `mise run check`, for a change outside the skipped paths |
| `docs` before a push | Job `docs`, `mise run docs:check` |

The checks `toml`, `yaml` and `merge-conflict` stay in the hook, and job `hooks` runs them with `mise run lint:files`. The check `fmt` stays in the hook, and `mise run check` holds it in CI. The secret scan stays in the hook.

Only two comments of `.github/workflows/ci.yml` change. One says that `hk.pkl` holds the same paths. One calls the steps of job `hooks` the checks of the hook before a commit.

The other choice was to let CI run `hk check`. Rejected: CI calls each task itself, so that a change of `hk.pkl` cannot take a check out of CI.

Enforced by review alone. A test of these steps can only repeat lines of the workflow.

### D3: The test of the skipped paths compares the two copies in CI

`test_one_path_list_decides_the_skip` in `scripts/test_config.py` takes the list from the filter `rust`, and no longer from `hk.pkl`. It checks that the filter starts with `**`, that each other pattern starts with `!`, that there is at least one, and that the sparse checkout holds the same patterns. It keeps its check that the sparse checkout is not in cone mode.

A review checks that the patterns are the ones of the spec, as it did for the list in `hk.pkl`.

### D4: The owner checks the branch of a test version

CI does not run on a push of that branch, and the gate of a release asks no check of a test version. The page `changelog.md` asks the owner to run `mise run check` on the branch before the tag.

The other choices were a draft pull request, a CI trigger for these branches and no check. The owner chose the manual run.

### D5: The pages map a change to its tests

The page `build.md` gets a table that says which task to run for which kind of change. It takes the place of the paths of the removed steps. The page `review.md` and the pull request template ask for the tests of what changed. The decision page `developer-workflow.md` states that the hooks run only fast checks and that CI runs every check.

Enforced by review alone.

### D6: The task `test:config` stays

No hook calls it any more. A contributor can run it by hand, because it is quick.

## Risks / Trade-offs

- A fault now shows in CI and not before a commit or a push, so a pull request can need one more push. → The table of D5 names the task to run first.
- A fault of macOS only can reach `main`. → The owner accepted it. The line `Check on macOS: yes` asks CI for the macOS run.
- A change of `ci.yml` starts the Rust job on both systems for this pull request. → The owner accepted it for the two comments.
- A branch without this change keeps the old hooks until it merges `main`. → No action, because the old hooks still work there.

## Requirement map

| Requirement | Decision |
|---|---|
| CI runs each check | D2 |
| Git hooks run only fast checks of a commit | D1 |
| One list of paths has no exceptions | D1, D3 |
| The release workflow matches its settings | D2 |

## Reuse

None. The change adds no component. It edits `hk.pkl`, `scripts/test_config.py` and `.github/workflows/ci.yml`.

## Invariants

- I1: Each check that no hook runs has a step in a CI job that runs for each pull request and each push to `main`, except that the Rust job skips a change of only skipped paths. Enforced: `.github/workflows/ci.yml`. Test: none: a test could only repeat lines of the workflow.
- I2: The filter `rust` and the sparse checkout hold the same skipped paths. Enforced: `scripts/test_config.py`. Test: `test_one_path_list_decides_the_skip`.

## Not covered

- A push of a branch with no pull request runs no check. CI runs only for a pull request and for a push to `main`.
- A clone that did not install the hooks commits with no secret scan, as today. CI runs no secret scan.
- A commit message is checked only by the hook. CI checks the title of the pull request, as today.
- The silent end of an installed `pre-push` entry is the behavior of `hk`. The project does not test it.
- `mise run hooks:check` runs only the checks that stay in the hook.
