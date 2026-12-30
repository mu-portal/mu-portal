# Proposal

## Why

One self-hosted runner does each macOS job of a pull request, one at a time, in about 7 minutes. On a busy day a pull request waits 20 to 37 minutes for it (issue #1076, which this change closes). Many of these runs only repeat the result of Linux, because the change holds nothing that differs by platform.

## What Changes

- For a pull request, the job `affected` also decides if the job `rust` needs macOS. It needs macOS for a Rust file with a platform condition, for a build file, and for each doubt. Otherwise the job runs on Linux only.
- A script reads the changed files and searches for the platform conditions at the time of the run. No list of Rust files is kept.
- The line `Check on macOS: yes` in the description of a pull request asks for the macOS job by hand.
- The matrix of the job `rust` gets its systems from the decision. So a system that is not needed has no job, and nothing is skipped.
- An edit of a pull request reuses an earlier result only if it holds a passed macOS job where the pull request needs one. After a doubt about the earlier result, the job runs on both systems.
- The release gate accepts a Rust check of `main` only if it holds a passed macOS job.
- The Contributing pages `build` and `changelog` and the template of a pull request state the rule and the line.

Not in this change: batches for the runs of `main` (issue #1087), the runner that `MACOS_RUNNER` names, the ruleset, the skipped paths and the hook before a push. A push to `main` runs both systems, as today.

### Choices that the owner notices

- A difference between the platforms with no platform condition shows on `main` after the merge, and not in the pull request.
- The saving is smaller over a longer time than on the day of the issue. On 2026-12-29, 7 of the 23 open pull requests need macOS. Of the 255 commits of December that needed the job, 161 need macOS. Of those 161, 97 change a build file and no Rust file with a condition.
- The build files are more than the issue lists. For example, `rust-toolchain.toml`, `.cargo/config.toml`, `.config/nextest.toml` and `deny.toml` count too. A new file outside the known folders counts as a build file.
- `cfg(unix)` counts as a platform condition, although it is true on both systems. With it, the search finds the 18 files of the issue under `crates/`.
- If a pull request does not need macOS, it shows no macOS check. The log of the job `affected` gives the reason.
- An edit of the title after a failed Rust check runs both systems again.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: a pull request runs the Rust check on macOS only where the platform can matter, and a line in its description can ask for it. The reuse of an earlier result and the scenario of the build task follow.
- `release`: the Rust check that a final version needs includes macOS.

## Impact

`.github/workflows/ci.yml`, `mise.toml`, `scripts/`, `crates/mu-cli/tests/repo_config.rs`, `.github/pull_request_template.md` and two Contributing pages. No change that a user of `mu` can see, so no change note.
