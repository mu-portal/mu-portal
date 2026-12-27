# Proposal

## Why

An edit of the title or the description of a pull request runs the job `rust` again, on two systems, for files that did not change. The edit also cancels a run in progress, so the job starts from the beginning. Issue #812 tracks this.

## What Changes

- An edit that keeps the base branch waits for the run in progress, and does not cancel it.
- Such an edit skips the job `rust` only if the job already passed on each system for the same commit, and no other run of the commit failed the check.
- In each case of doubt, the changed files decide, as for any other run.
- An edit of the base branch, a push and a reopen act as today.

The owner notices:

- An edit during a run shows a second run as pending.
- For about a minute after the first run ends, its green `ci-ok` shows before the new title is checked. A merge in that time uses an unchecked title.
- A commit whose Rust check failed in one run keeps running the job on each edit.
- Two edits while a run is in progress do not reuse the result, so the changed files decide.

Not in this change: the jobs `docs`, `hooks` and `commits` still run for each edit. The ruleset of `main` does not change.

Difference from the convention of the field: none.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: CI reuses a passed Rust result after an edit of a pull request.

## Impact

`.github/workflows/ci.yml`, `mise.toml`, a new script in `scripts/` with its tests, the rules of the workflow in `crates/mu-cli/tests/repo_config.rs`, and the page about the build.
