# Proposal

## Why

A pull request that changes only `openspec/config.yaml` runs the job `rust` on Linux and on macOS. No Rust test opens that file, so the build proves nothing for the change. The list of skipped paths holds `openspec/changes/` and `openspec/specs/`, but not the folder `openspec/` as a whole. Issue #1113 tracks the change.

## What Changes

- The folder `openspec/` takes the place of `openspec/changes/` and `openspec/specs/` in the list of skipped paths. The workflow `.github/workflows/ci.yml`, the file `hk.pkl` and the Contributing page for the build hold the new list.
- `scripts/rust_systems.py` no longer names `openspec/` as a known folder, because the script gets only changed files outside the skipped paths.

What the owner notices:

- A pull request or a push to `main` that changes only files under `openspec/`, such as `openspec/config.yaml`, runs no job `rust`.
- A push of only such files does not run `mise run check`.
- The job `hooks` still checks that `openspec/config.yaml` is valid YAML and validates the specs.

The change differs from no convention of the field.

Not in this change:

- Another new skipped path.
- A change to the ruleset of `main`, a runner setting or a repository variable.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: the list of skipped paths holds `openspec/` as a whole.

## Impact

`.github/workflows/ci.yml`, `hk.pkl`, `scripts/rust_systems.py`, `scripts/test_rust_systems.py`, `crates/mu-cli/tests/repo_config.rs` where it states the list, and `docs/src/content/docs/contributing/build.md`. No change to `mu` itself, so there is no change note.
