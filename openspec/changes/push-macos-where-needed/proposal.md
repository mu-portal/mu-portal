# Proposal

## Why

Each push to `main` that starts the job `rust` runs it on Linux and on macOS, although about half of these pushes change no file that can differ by platform. Such a macOS job proves nothing new, and it takes the one macOS runner from other work. Issue #1127 tracks this change.

A release needs a macOS check of its code. Today a release commit usually changes only text, so it runs no Rust check of its own and relies on an earlier push. After this change, that earlier push can have a check on Linux only. So the release commit must get its own check on both systems.

## What Changes

- A push to `main` gets the same decision about macOS as a pull request. The changed files of the whole push decide, and each doubt runs both systems.
- `Cargo.toml` holds a development version between two releases, such as `0.2.0-dev`. A release commit always replaces it, so it always changes `Cargo.toml`. That is a build file, so the Rust check runs on both systems, with no rule of its own for a release.
- The task `lint:changes` refuses a version in `Cargo.toml` that is neither the newest released version nor a development version after it.
- The change notes decide the number of a release, with `changie next auto`. The owner can still give another number.
- The version in `Cargo.toml` changes from `0.2.0` to `0.2.0-dev`.

Choices that the owner notices in use:

- `mu version` of a build from `main` shows `0.2.0-dev`.
- A note of the kind `Added`, `Changed`, `Deprecated` or `Removed` raises the minor number, and a release with only `Fixed` and `Security` notes raises the patch number. Until now, the end of a phase raised the minor number.
- After a release, a pull request sets the next development version. It replaces the pull request of today that sets the next version. `changie next patch -p dev` gives the number, because `auto` fails with no notes.
- A push does not read the line `Check on macOS: yes` of its pull request.
- A platform difference that no condition in the text shows can reach `main`. It shows at the next push or pull request that runs macOS, and at the latest in the pull request of the release.
- The release gate stays as it is. It refuses a final version if the tag names a later commit whose Rust check ran on Linux only.

This differs from the usual convention in one place. Many projects run every system on the default branch. This project has one macOS runner, so it asks for macOS where the platform can matter and at a release.

Not in this change: the runner of the macOS job, batches for the builds of `main`, a finer rule for which file can differ by platform, and the script and the skill that prepare a release (#1159).

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: a push gets the macOS decision of a pull request.
- `release`: the version between two releases is a development version, so a release commit gets the Rust check on both systems.

## Impact

`.github/workflows/ci.yml`, `scripts/rust_systems.py`, the comment of `scripts/rust_check.py`, `scripts/test_config.py`, `scripts/test_change_notes.py`, the task `lint:changes` in `mise.toml` and its globs in `hk.pkl`, `Cargo.toml`, `Cargo.lock`, and the Contributing pages build and changelog.

The change `config-tests-to-pytest` rewrites the same requirement about macOS. The spec deltas here start from its text, so its archive must merge first.
