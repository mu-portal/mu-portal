# Spec Delta

## ADDED Requirements

### Requirement: The version between two releases is a development version
Between two releases, `Cargo.toml` SHALL hold a development version: a version that comes after the newest released version and ends in `-dev`. A release commit SHALL replace it with the version of the release. IF the version in `Cargo.toml` is neither the newest version of the version files in `.changes/` nor the next patch, minor or major version after it with `-dev`, THEN the task `lint:changes` SHALL fail.

#### Scenario: A development version passes
- **GIVEN** a tree whose newest version file is `.changes/v0.1.0.md`
- **WHEN** the task `lint:changes` runs with the version `0.1.1-dev`, `0.2.0-dev` or `1.0.0-dev` in `Cargo.toml`
- **THEN** it succeeds

#### Scenario: A release commit passes
- **GIVEN** a tree whose newest version file is `.changes/v0.2.0.md`, with a `CHANGELOG.md` that matches the version files
- **WHEN** the task `lint:changes` runs with the version `0.2.0` in `Cargo.toml`
- **THEN** it succeeds

#### Scenario: A version that is not released and has no mark
- **GIVEN** a tree whose newest version file is `.changes/v0.1.0.md`
- **WHEN** the task `lint:changes` runs with the version `0.2.0` in `Cargo.toml`
- **THEN** it fails, and it names the version `0.2.0` and the file `Cargo.toml`

#### Scenario: A development version that is too old
- **GIVEN** a tree whose newest version file is `.changes/v0.2.0.md`
- **WHEN** the task `lint:changes` runs with the version `0.2.0-dev` in `Cargo.toml`
- **THEN** it fails, and it names the version `0.2.0-dev` and the file `Cargo.toml`

#### Scenario: A development version that skips a step
- **GIVEN** a tree whose newest version file is `.changes/v0.1.0.md`
- **WHEN** the task `lint:changes` runs with the version `0.1.2-dev`, `0.3.0-dev` or `2.0.0-dev` in `Cargo.toml`
- **THEN** it fails, and it names the version and the file `Cargo.toml`

### Requirement: A release commit gets the Rust check on both systems
WHEN a pull request or a push to `main` replaces the development version in `Cargo.toml` with the version of a release, the CI workflow SHALL run the job `rust` on Linux and on macOS.

#### Scenario: The commit of a release
- **GIVEN** `main` with the version `0.2.0-dev` in `Cargo.toml`, and a commit that sets the version `0.2.0` in `Cargo.toml` and `Cargo.lock`, adds `.changes/v0.2.0.md`, deletes the notes in `.changes/unreleased/` and changes `CHANGELOG.md`, and no other file
- **WHEN** CI runs for the pull request with this commit, or for the push of this commit to `main`
- **THEN** the run has the jobs `rust (ubuntu-latest)` and `rust (macos-latest)`, and both run
- **AND** the log of the job `affected` names `Cargo.lock` or `Cargo.toml` as the reason
