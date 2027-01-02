# Proposal

## Why

A person sets the development version in `Cargo.toml` by hand after each release, and the number is a guess. After the first note of the kind `Added`, the next release is `0.3.0`, but a build of `main` still shows `0.2.1-dev`. Issue 1265 tracks this change.

The CI job `rust` runs `mise run build` on a checkout that leaves out the skipped paths, among them the files of Changie. The owner decided to stop that filtering, and to stop copying the list of the skipped paths into a spec and a page.

## What Changes

- The task `build` of `mise.toml` builds `mu` with the variable `MU_VERSION`, which holds the number of the next release from `changie next`, with `-dev` at its end.
- `mu` takes its version from `MU_VERSION` at compile time. With no value, it takes the version of `Cargo.toml`.
- `Cargo.toml` holds the version of the last release. Only a release commit changes it.
- **BREAKING** for contributors: the task `lint:changes` no longer checks the version in `Cargo.toml`.
- The page `contributing/changelog` loses the steps for the development version. The page `contributing/build` states which builds show `-dev`.

- The CI job `rust` checks out the whole repository.
- The list of the skipped paths stands only in `.github/workflows/ci.yml`.

## Choices that the owner notices

- A build other than `mise run build`, such as a plain `cargo build` or `cargo install`, shows the version of `Cargo.toml` with no `-dev` mark.
- A local `mise run build` of a release commit shows the next patch version with `-dev`, because no note is left. The binary of the release shows the plain version.
- If Changie fails, for example on a note with an unknown kind, `mise run build` fails with the message of Changie.
- A hand edit of the version in `Cargo.toml` passes a pull request. `dist` refuses the tag of a release that differs from it.
- A switch between `mise run test` and `mise run build` can compile `mu-cli` again.
- A new Rust test that reads a file under a skipped path passes in its pull request. A later change of only that file does not run it.

## Difference from the convention of the field

A Rust project often keeps the next development version in `Cargo.toml`, as `cargo-release` does. Here `Cargo.toml` holds the last release, and the build computes the next number.

## Not in this change

- The release script of issue 1159. Its planned task `release:next` has no work after this change.
- Another source for the number than Changie.
- A value in the shell of a developer, through `[env]` of mise or through direnv.

## Capabilities

### New Capabilities

None.

### Modified Capabilities

- `release`: `Cargo.toml` holds the released version, not a development version.
- `cli-entrypoint`: the version of a build comes from `MU_VERSION`, with `Cargo.toml` as the other source.
- `developer-workflow`: the task `build` gives the development version. The job `rust` no longer leaves files out of its checkout, and no requirement lists the skipped paths.

## Impact

`mise.toml` (tasks `build` and `lint:changes`), `crates/mu-cli/src/build_info.rs`, `crates/mu-cli/tests/cli.rs`, `scripts/test_change_notes.py`, `.github/workflows/ci.yml`, `scripts/test_config.py`, two contributing pages and one change note. No API, stored format, dependency or release workflow changes.
