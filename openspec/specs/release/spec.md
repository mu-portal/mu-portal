# release Specification

## Purpose

Defines how a version of mu becomes a GitHub release: which archives it holds, what starts it, and which checks stop it.

## Requirements

### Requirement: A release holds one archive for each platform
A release SHALL hold one `.tar.gz` archive with a SHA-256 checksum for each of three targets: `aarch64-apple-darwin`, `x86_64-unknown-linux-musl` and `aarch64-unknown-linux-musl`. The name of an archive SHALL be `mu-portal-<target>.tar.gz`. A release SHALL hold no install script.

#### Scenario: The settings name the archives
- **WHEN** a reader reads the release settings of the repository
- **THEN** the targets are exactly the three
- **AND** the name is `mu-portal`, the format is `.tar.gz` and the checksum is SHA-256
- **AND** the list of the installers is empty

### Requirement: Each job of a release has a fixed machine
The build and the run of the macOS binary SHALL use the macOS machine of the project, which has the label `seattle-macos`. Each other job of a release SHALL run on a machine that GitHub hosts. No job SHALL take its machine from a variable of the repository.

#### Scenario: The runners of a release
- **WHEN** a reader reads each workflow of a release and the release settings
- **THEN** the build and the run for `aarch64-apple-darwin` name `seattle-macos`
- **AND** each other runner is a label of GitHub that starts with `ubuntu-`
- **AND** none of them names a variable of the repository

### Requirement: The release workflow follows its settings
The workflow that builds and publishes a release SHALL be the output of the tool `dist` for the release settings. IF the workflow and the settings differ, THEN a check of the project SHALL fail.

#### Scenario: A task compares the two
- **WHEN** a reader reads the task `lint:release` in `mise.toml`
- **THEN** it runs the generator of `dist` in its check mode, and it writes no file
- **AND** the release settings hold no `allow-dirty`, which turns that check off

#### Scenario: A hook step runs the task
- **WHEN** a reader reads `hk.pkl`
- **THEN** a top-level step calls `mise run lint:release`, with globs for the release settings, the setup steps and the generated workflow

#### Scenario: One release of dist
- **WHEN** a reader compares the release of `dist` in `mise.toml` with the one in the release settings
- **THEN** the two are the same

### Requirement: Each action of a release has a fixed commit
Each third-party action that a workflow of a release uses SHALL be named by a full commit. The file that holds that commit SHALL be one that Renovate reads.

#### Scenario: The actions of the workflows
- **WHEN** a reader lists each `uses` of the workflows of a release and of the setup steps
- **THEN** each one is a file of the repository or names a commit of 40 hexadecimal digits

#### Scenario: Renovate reads the settings
- **WHEN** a reader reads `renovate.json`
- **THEN** it holds a rule that reads the commits of the actions in the release settings, and one that reads the release of `dist` there
- **AND** it reads the setup steps, and it does not read the generated workflow

### Requirement: A pushed tag starts a release
WHEN a tag that starts with `v` is pushed, the project SHALL start the release workflow for that tag, and SHALL wait for its result. IF the release workflow fails, does not start or builds another commit, THEN the waiting run SHALL fail too.

#### Scenario: A tag starts the workflow
- **GIVEN** the script of the task `release:start`, with stand-ins for its tools
- **WHEN** it runs for the tag `v0.2.0-rc.1`
- **THEN** it starts `release.yml` one time, on that tag and with that tag as the version
- **AND** it waits for the run that it started

#### Scenario: The release workflow fails
- **GIVEN** the same script and stand-ins
- **WHEN** the run that it started fails
- **THEN** the script fails

#### Scenario: No run to wait for
- **GIVEN** the same script and stand-ins
- **WHEN** the start fails, or it names no run
- **THEN** the script fails and waits for no run

#### Scenario: A run of another commit
- **GIVEN** the same script and stand-ins
- **WHEN** the run that it started passed for another commit than the one of the release, or GitHub names no commit for it
- **THEN** the script fails

### Requirement: A button starts a release or a dry run
The release workflow SHALL offer a start by hand that asks for a tag. The default SHALL be a dry run, which builds and checks each binary and publishes nothing.

#### Scenario: The start by hand
- **WHEN** a reader reads the triggers of the release workflow
- **THEN** the only one is the start by hand, and its default tag is `dry-run`

### Requirement: A change of a release file starts a dry run
WHEN a pull request of a branch of this repository changes a file that shapes a release, the project SHALL start a dry run for the branch and SHALL wait for its result. A pull request from a fork SHALL start none, because its token cannot start a workflow.

#### Scenario: The files that start a dry run
- **WHEN** a reader reads the triggers of the workflow that starts a release
- **THEN** a pushed tag starts it only if the tag starts with `v`
- **AND** its list of paths holds the release settings, the setup steps, each workflow of a release, each file of the build script of `mu-cli`, the build profile, `rust-toolchain.toml` and `mise.toml`

#### Scenario: A pull request publishes nothing
- **WHEN** a reader reads the job of that workflow
- **THEN** a pull request always gives the tag `dry-run`
- **AND** the job does not run for a pull request from a fork

### Requirement: A final version comes from a checked commit of main
IF the tag of a release has no pre-release part, THEN the release SHALL stop, unless its commit is on `main` and the check `ci-ok` of that commit passed. IF the tag exists and names another commit than the release, THEN the release SHALL stop. The check SHALL run before the release workflow starts for a tag, and again after each binary ran, before the release is published.

#### Scenario: A checked commit of main
- **GIVEN** the script of the task `release:gate`, with stand-ins for its tools
- **WHEN** it runs for `v0.2.0` and the newest or an older commit of `main` whose `ci-ok` passed
- **THEN** it exits with status 0

#### Scenario: A commit outside main
- **GIVEN** the same script and stand-ins
- **WHEN** the commit is ahead of `main`, or `main` and the commit have different histories
- **THEN** it fails and says that a final version comes from `main`

#### Scenario: A check that did not pass
- **GIVEN** the same script and stand-ins
- **WHEN** `ci-ok` failed, was cancelled, still runs or does not exist
- **THEN** it fails and names `ci-ok`

#### Scenario: GitHub gives no answer
- **GIVEN** the same script and stand-ins
- **WHEN** a question to GitHub fails, or its answer is empty
- **THEN** it fails

#### Scenario: A dry run
- **GIVEN** the same script and stand-ins
- **WHEN** it runs for `dry-run`
- **THEN** it exits with status 0 and asks GitHub nothing

#### Scenario: A test version
- **GIVEN** the same script and stand-ins
- **WHEN** it runs for `v0.2.0-rc.1` and a commit outside `main`
- **THEN** it exits with status 0

#### Scenario: A tag on another commit
- **GIVEN** the same script and stand-ins
- **WHEN** the tag `v0.2.0` or `v0.2.0-rc.1` exists on another commit than the one of the release
- **THEN** it fails and names the tag

#### Scenario: A tag that is no version
- **GIVEN** the same script and stand-ins
- **WHEN** it runs for `v2`, `0.2.0`, `v0.2.0-`, `v0.2.0+1` or an empty tag
- **THEN** it fails and names the form `v<version>`

#### Scenario: The gate runs two times
- **WHEN** a reader reads the task `release:start` and the workflow that verifies a release
- **THEN** each of them runs the task `release:gate`
- **AND** the workflow runs it after the runs of the binaries
- **AND** the release settings name the verifying workflow as a job that the publishing waits for
- **AND** no job and no step of that workflow has a condition or can fail without an effect

### Requirement: Each binary runs before a release is published
Before a release is published, the project SHALL run each binary on a machine of its own target. IF the archive, the version, the commit, the target or a start of the server is wrong, THEN nothing SHALL be published.

#### Scenario: One run for each target
- **WHEN** a reader compares the workflow that verifies a release with the release settings
- **THEN** the workflow has one run for each target of the settings and no other

#### Scenario: A good archive
- **GIVEN** the script of the task `release:verify`, and an archive with a stand-in for `mu`
- **WHEN** the archive is good
- **THEN** the script starts a server, asks for its status, stops it and exits with status 0

#### Scenario: A bad archive
- **GIVEN** the same script and stand-in
- **WHEN** the checksum differs or names another file, a file is missing or empty, or another file is in the archive
- **THEN** the script fails and names the reason

#### Scenario: A wrong build
- **GIVEN** the same script and stand-in
- **WHEN** `mu` reports another version, another commit, a commit with the mark `(dirty)`, no commit, another target, another profile than `release` or another builder than `ci`
- **THEN** the script fails and names the wrong field

#### Scenario: A Linux binary that is not static
- **GIVEN** the same script and stand-in
- **WHEN** the binary for a Linux target names a program interpreter
- **THEN** the script fails and says that the binary is not static
- **AND** it also fails if the tool that reads the binary fails or prints nothing

#### Scenario: A server that does not work
- **GIVEN** the same script and stand-in
- **WHEN** the start, the status or the stop of the server fails, or the server is gone before the stop
- **THEN** the script fails
- **AND** its output holds the log of the server, if there is one

#### Scenario: No other server is touched
- **GIVEN** the same script and stand-in
- **WHEN** the script runs
- **THEN** each `mu server` call names a socket in a new temporary directory
- **AND** the start names a configuration directory there, and the home directory of the call is there too
- **AND** no variable of the caller that names a journal, a data directory or a configuration reaches the call
