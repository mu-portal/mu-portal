# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A pull request runs the Rust check on macOS only where the platform can matter`
- TO: `### Requirement: The Rust check runs on macOS only where the platform can matter`

## MODIFIED Requirements

### Requirement: The Rust check runs on macOS only where the platform can matter
WHEN a pull request or a push to `main` starts the job `rust` and no file that it changes can differ by platform, the CI workflow SHALL run the job on Linux only. For each other pull request and push, and for each decision that is uncertain, the workflow SHALL run the job on Linux and on macOS.

#### Scenario: Rust files with no platform condition
- **GIVEN** a pull request, or a push to `main`, that changes only Rust files under `crates/`, and each file holds no line that names a property of the target, such as `target_os`, `cfg(unix)` or `consts::OS`, before and after
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is not needed

#### Scenario: A Rust file with a platform condition
- **GIVEN** a pull request, or a push to `main`, that changes a Rust file under `crates/` whose text names an operating system, a vendor, a family, an architecture, an environment, a feature or an atomic size of the target, such as `target_os`, `cfg(unix)` or `consts::OS`
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is needed, and it names the file

#### Scenario: A platform condition that the pull request removes
- **GIVEN** a pull request, or a push to `main`, that deletes the last line of a Rust file under `crates/` that names a property of the target, such as `cfg(unix)`, or that deletes such a file
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is needed

#### Scenario: A build file
- **GIVEN** a pull request, or a push to `main`, that changes a `Cargo.toml`, a `build.rs` or a file in the folder `build/` of a crate under `crates/`
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is needed, and it names the file

#### Scenario: A file outside the known folders
- **GIVEN** a pull request, or a push to `main`, that changes `mise.toml`, `.github/workflows/ci.yml` or a new file `example.toml` in the root
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is needed, and it names the file

#### Scenario: An uncertain answer
- **GIVEN** a pull request, or a push to `main`, with no known base commit (for a push, the commit that `main` had before it), no readable list of its changed files, or a git command that fails
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is needed, and it prints the reason

#### Scenario: The job rust follows the decision about the systems
- **WHEN** a reader reads the matrix of the job `rust` in `.github/workflows/ci.yml`
- **THEN** it holds Linux and macOS, and it holds Linux only if the job `affected` answered that macOS is not needed
- **AND** a missing answer gives both systems
- **AND** the job has no condition for one system, so a system that is not needed has no skipped job

#### Scenario: A push of only files with no platform difference
- **GIVEN** `main` at a commit, and one push of one commit that changes only `crates/mu-tui/src/lib.rs`, which holds no line that names a property of the target, such as `target_os`, `cfg(unix)` or `consts::OS`, before and after
- **WHEN** CI runs for the push
- **THEN** the job `rust` runs on Linux only: the run has the job `rust (ubuntu-latest)` and no job `rust (macos-latest)`
- **AND** the check `ci-ok` passes if every other job of the workflow succeeded

#### Scenario: A push of several commits
- **GIVEN** `main` at the commit A, and one push that adds the commit B, which changes `mise.toml`, and then the commit C, which changes only `crates/mu-tui/src/lib.rs`, which holds no line that names a property of the target, such as `target_os`, `cfg(unix)` or `consts::OS`
- **WHEN** CI runs for the push
- **THEN** it compares A with C, so the job `rust` runs on Linux and on macOS
- **AND** the log of the job `affected` names `mise.toml` as the reason

### Requirement: A pull request can ask for the macOS check
WHEN the description of a pull request holds the line `Check on macOS: yes`, the check of the systems SHALL answer that macOS is needed, whatever files the pull request changes.

#### Scenario: The line is there
- **GIVEN** a pull request that changes only Rust files with no platform condition, with the line `Check on macOS: yes` in its description
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is needed, and it names the request as the reason
- **AND** a bullet or a quote mark before the line, another letter case, and text after `yes` change nothing

#### Scenario: The words inside another line
- **GIVEN** the same pull request, whose description holds these words only inside a sentence or inside a comment of one line
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is not needed

#### Scenario: The push of a merge does not read the line
- **GIVEN** a merged pull request with the line `Check on macOS: yes` in its description, whose only changed file is `crates/mu-tui/src/lib.rs`, which holds no line that names a property of the target, such as `target_os`, `cfg(unix)` or `consts::OS`
- **WHEN** CI runs for the push of the merge commit to `main`
- **THEN** the job `rust` runs on Linux only

### Requirement: One task builds mu for use
The repository SHALL provide one task, `build`, that builds the `mu` binary and puts a copy at `target/local/mu`, on Linux and on macOS. IF a step of the task fails, THEN the task SHALL fail and SHALL keep the older file at that path. IF the binary that cargo built, the resolved signing identity and `target/local/mu` are the same as at the last placement, THEN the task SHALL leave the file as it is and say so.

#### Scenario: The build task builds and places the binary
- **GIVEN** the script of the `build` task in `mise.toml`, with stand-ins for `cargo`, `uname`, `security` and `codesign`
- **WHEN** the script runs as on a Mac with one identity
- **THEN** it calls `cargo build` for the package `mu-cli` with `--locked`
- **AND** `target/local/mu` is the file that `cargo` built and `codesign` signed, also with `CARGO_TARGET_DIR` or `CARGO_BUILD_TARGET` in the environment

#### Scenario: A failed step keeps the older file
- **GIVEN** the same script and stand-ins, and an older file at `target/local/mu`
- **WHEN** `cargo`, the copy, `security` or `codesign` fails, in a shell with no `errexit`
- **THEN** the script fails, the older file stays at `target/local/mu`, and no other file is left beside it

#### Scenario: CI runs the build task
- **WHEN** a reader reads the job `rust` in `.github/workflows/ci.yml`
- **THEN** one step runs `mise run build`, and the job runs on Linux, and on macOS where the requirement "The Rust check runs on macOS only where the platform can matter" asks for it
- **AND** the step has no `if`, and the job has no `if` but the condition on the output of the job `affected`
- **AND** neither the step nor the job has `continue-on-error`

#### Scenario: An unchanged build stays in place
- **GIVEN** the same script and stand-ins, after one run of the script
- **WHEN** the script runs again and `cargo` builds the same file
- **THEN** it calls `codesign` no more, and `target/local/mu` keeps its text and its modification time
- **AND** it says on stderr that `target/local/mu` is up to date

#### Scenario: A change places a new build
- **GIVEN** the same script and stand-ins, after one run of the script
- **WHEN** the script runs again and `cargo` builds another file, or `MU_SIGN_IDENTITY` names another identity, or `security` now finds an identity where it found none, or `target/local/mu` was changed or deleted
- **THEN** it copies, signs and places the build again

#### Scenario: A checksum that fails stops the task
- **GIVEN** the same script and stand-ins, after one run of the script
- **WHEN** the checksum command fails on the next run
- **THEN** the script fails and `target/local/mu` keeps the file of the first run

#### Scenario: A failed write of the stamp
- **GIVEN** the same script and stand-ins, with a stamp path that cannot be written
- **WHEN** the script runs
- **THEN** it places the new build, warns on stderr and exits with status 0
- **AND** the next run places the build again
