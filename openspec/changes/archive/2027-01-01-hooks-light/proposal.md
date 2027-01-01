# Proposal

## Why

The git hooks cost much time for each commit and each push, and CI runs the same checks. In one measurement, the tests of the scripts alone took 169 seconds before a commit. The hook before a push takes minutes, with a cold build in each new worktree.

The issue of this change is #1199.

## What Changes

- **BREAKING** for contributors: the hook before a push goes away, with its steps `check` and `docs`.
- The hook before a commit keeps the secret scan, `cargo fmt --check`, the TOML check, the YAML syntax check and the check for merge conflict markers. The steps `actions`, `release`, `changes`, `specs`, `audit`, `scripts` and `config` leave it.
- The hook of the commit message stays.
- CI keeps every check. Its jobs do not change. Two comments in `.github/workflows/ci.yml` that become false are corrected.
- The list of the skipped paths loses its copy in `hk.pkl`. The test of the copies compares the two copies in `ci.yml`.
- The pages, the pull request template, the OpenSpec context file and the CodeRabbit instructions no longer name the removed hook or steps. They ask a contributor to run the tests of what changed.
- The page on versions asks the owner to run `mise run check` on the branch of a test version before the tag. CI does not run on a push of that branch.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: the hooks run only fast checks of a commit, there is no hook before a push, the skipped paths have no copy in `hk.pkl`, and CI runs each check.
- `release`: CI, and no hook, compares the release workflow with its settings.

## What the owner will notice

- A commit runs no tests of the project, and no check of the workflows, the change notes, the specs or the release workflow. A fault of one of these shows in CI.
- A push runs no check of `hk`. The hooks of the Entire CLI still run.
- If a change has no platform condition, no build file and no line `Check on macOS: yes`, a fault of macOS only can reach `main`. It then shows at the latest in the next release pull request.
- `mise run hooks:check` runs only the checks that stay in the hook.
- The task `test:config` stays, and no hook calls it.
- An installed entry of the hook before a push does nothing, so no clone must install the hooks again.
- No test holds the list of the hook steps or of the CI steps. Review covers them.

## Differences from the convention of the field

Many projects run their tests in a hook before a push. This project runs them in CI, and a contributor runs the tests of what changed.

## Not in this change

- The jobs and steps of CI.
- The skipped paths. A change of only the settings of Claude Code or Entire starts the Rust job (#1206).
- The hooks of the Entire CLI.
- A secret scan in CI. CI runs none today.
- Rust code.

## Impact

The change touches `hk.pkl`, `scripts/test_config.py`, comments of `.github/workflows/ci.yml`, the Contributing pages `build.md`, `review.md`, `changelog.md` and `scripts.md`, the decision page `developer-workflow.md`, `.github/pull_request_template.md`, `openspec/config.yaml` and two files in `.coderabbit/instructions/`. No user of `mu` sees the change, so it has no change note.
