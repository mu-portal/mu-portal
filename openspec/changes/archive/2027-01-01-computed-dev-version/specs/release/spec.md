# Spec Delta

## ADDED Requirements

### Requirement: Cargo.toml holds the released version
`Cargo.toml` SHALL hold the version of the newest release. Only a release commit SHALL change it.

#### Scenario: A change after a release
- **GIVEN** a release commit for 0.3.0, and a later commit that adds a change note
- **WHEN** a reader reads `Cargo.toml` at the later commit
- **THEN** it holds `0.3.0`

## MODIFIED Requirements

### Requirement: A release commit gets the Rust check on both systems
WHEN a pull request or a push to `main` changes the version in `Cargo.toml` to the version of a new release, the CI workflow SHALL run the job `rust` on Linux and on macOS.

#### Scenario: The commit of a release
- **GIVEN** `main` with the version `0.2.0` in `Cargo.toml`, and a commit that sets the version `0.3.0` in `Cargo.toml` and `Cargo.lock`, adds `.changes/v0.3.0.md`, deletes the notes in `.changes/unreleased/` and changes `CHANGELOG.md`, and no other file
- **WHEN** CI runs for the pull request with this commit, or for the push of this commit to `main`
- **THEN** the run has the jobs `rust (ubuntu-latest)` and `rust (macos-latest)`, and both run
- **AND** the log of the job `affected` names `Cargo.lock` or `Cargo.toml` as the reason

## REMOVED Requirements

### Requirement: The version between two releases is a development version
**Reason**: The build computes the development version, so `Cargo.toml` holds the released version between two releases.
**Migration**: After a release, set no development version. Build with `mise run build` to get the `-dev` number.
