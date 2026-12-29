# Proposal

## Why

The job `rust` runs for a pull request of only skipped paths after `main` got new commits (issue #1016, which this change closes). The filter compares the test merge with the base that the event recorded, and that base can be older than the commit of `main` that GitHub merged. So the requirement "CI skips the Rust job for a change of only skipped paths" is broken.

## What Changes

- For a pull request, the job `affected` compares the test merge with its first parent, which is the commit of the base branch that GitHub merged.
- A script names that commit. If the second parent is not the head of the pull request, it names none. The filter then compares with the recorded base, as today.
- The checkout of the job `affected` fetches the parents of the test merge.
- A push to `main` compares as today.
- The page `contributing/build` says what a pull request is compared with, and the CodeRabbit instruction `no-rust-for-text` allows this one input `base`.

Not in this change: the skipped paths, the job `rust`, the hook before a push and the reuse of an earlier Rust result.

### Choices that the owner notices

- The job `affected` of each pull request now installs `mise` and `uv`, so it takes some seconds longer. Each step of the workflow is one `mise` task.
- A later release of the filter action can ignore the input `base` for a pull request, as its own description says. Then the job `rust` runs without need again, and no check is skipped.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: the requirement "CI skips the Rust job for a change of only skipped paths" names what a pull request is compared with.

## Impact

`.github/workflows/ci.yml`, `mise.toml`, `scripts/`, `crates/mu-cli/tests/repo_config.rs`, one Contributing page and one CodeRabbit instruction. No change that a user of `mu` can see.
