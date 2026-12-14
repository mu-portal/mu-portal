# Proposal

## Why

The project has no changelog and no version policy. The tag `v0.1.0` marks the end of Phase 1. Issue #551 tracks this change. It is the changelog and version policy part of #19, which keeps the publishing of releases.

## What Changes

- [Changie](https://changie.dev) keeps the change notes. A note is one file in `.changes/unreleased/`. `CHANGELOG.md` is built from the files of the released versions.
- A 0.1.0 entry records the first version for daily use, at the end of Phase 1.
- The workspace version becomes 0.2.0, the version of the next release.
- `changie merge` also writes the workspace version in `Cargo.toml`.
- `mise.toml` pins Changie.
- A task `lint:changes` checks the notes and `CHANGELOG.md`. A step of `hk` runs it before a commit, and the `hooks` job of CI runs it on every file.
- A task `lint:change-note` requires a note from a pull request with a change that a user can see. The `commits` job of CI runs it.
- The Contributing pages, `AGENTS.md` and the pull request template describe the notes, the versions and the release steps.

Choices that the owner will notice:

- If the title has the type `feat`, `fix` or `perf`, or has a `!`, the pull request needs a note.
- No note is needed for the scopes `deps`, `ci`, `docs`, `openspec`, `skills`, `spikes`, `test` and `tests`. No note is needed for another type, so dependency updates and OpenSpec archives pass.
- A line `Changelog: none` with a reason, in the body of the pull request, skips the requirement. There is no label for this.
- The pre-push hook gets no new step, because the title of a pull request is not known at a push.
- A note with no body, a file in `.changes/unreleased/` that is not `*.yaml`, and a `CHANGELOG.md` edited by hand are refused.
- The kinds are those of Keep a Changelog. Before 1.0.0, `changie batch auto` raises the minor number for `Added`, `Changed`, `Deprecated` and `Removed`, and the patch number for `Fixed` and `Security`.
- A release is made at the end of a phase and raises the minor number. A release between two phases raises the patch number.
- `changie merge` between two releases sets the workspace version back to the newest released one. Only review catches this.

Not in this change: a tag, a release, the publishing of binaries (#19), a workflow that makes a release pull request, and links from a note to an issue.

A difference from the convention of the field: the CI example of Changie asks every pull request for a note and skips it with a label. Most pull requests of this repository are dependency updates and OpenSpec work, so this change asks by the title.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `developer-workflow`: the change notes, their checks, the hook step and the workspace version that a merge writes.

## Impact

- Build and tools: `Cargo.toml`, `Cargo.lock`, `mise.toml` and `hk.pkl`.
- CI: `.github/workflows/ci.yml` and `.github/pull_request_template.md`.
- New files: `.changie.yaml`, `.changes/` and `CHANGELOG.md`.
- Tests in `crates/mu-cli/tests/`.
- Text: `AGENTS.md`, `CONTRIBUTING.md`, `README.md` and `docs/`.

No code of `mu` changes. `mu version` prints the new version.
