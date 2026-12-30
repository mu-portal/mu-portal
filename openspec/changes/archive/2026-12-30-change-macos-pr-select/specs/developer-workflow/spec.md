# Spec Delta

## ADDED Requirements

### Requirement: A pull request runs the Rust check on macOS only where the platform can matter
WHEN a pull request starts the job `rust` and no file that it changes can differ by platform, the CI workflow SHALL run the job on Linux only. For each other pull request, for each push to `main` and for each decision that is uncertain, the workflow SHALL run the job on Linux and on macOS.

#### Scenario: Rust files with no platform condition
- **GIVEN** a pull request that changes only Rust files under `crates/` that hold no platform condition
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is not needed

#### Scenario: A Rust file with a platform condition
- **GIVEN** a pull request that changes a Rust file under `crates/` whose text names an operating system, a vendor, a family, an architecture, an environment, a feature or an atomic size of the target, such as `target_os`, `cfg(unix)` or `consts::OS`
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is needed, and it names the file

#### Scenario: A platform condition that the pull request removes
- **GIVEN** a pull request that deletes the last platform condition of a Rust file under `crates/`, or deletes the file
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is needed

#### Scenario: A build file
- **GIVEN** a pull request that changes a `Cargo.toml`, a `build.rs` or a file in the folder `build/` of a crate under `crates/`
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is needed, and it names the file

#### Scenario: A file outside the known folders
- **GIVEN** a pull request that changes a file outside the skipped paths, `crates/`, `spikes/`, `.agents/` and `openspec/` that is not `renovate.json`, such as `mise.toml`, a workflow, a script or a new file in the root
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is needed, and it names the file

#### Scenario: An uncertain answer
- **GIVEN** a pull request with no known base commit, no readable list of its changed files, or a git command that fails
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is needed, and it prints the reason

#### Scenario: The job rust follows the decision about the systems
- **WHEN** a reader reads the matrix of the job `rust` in `.github/workflows/ci.yml`
- **THEN** it holds Linux and macOS, and it holds Linux only if the job `affected` answered that macOS is not needed
- **AND** a missing answer gives both systems, and a push to `main` gets no answer
- **AND** the job has no condition for one system, so a system that is not needed has no skipped job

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

## MODIFIED Requirements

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
- **THEN** one step runs `mise run build`, and the job runs on Linux, and on macOS where the requirement "A pull request runs the Rust check on macOS only where the platform can matter" asks for it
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

### Requirement: An edit reuses a passed Rust result
WHEN a pull request is edited, its base branch stays the same, the newest Rust result of each system that ran for the head commit passed, macOS ran if the pull request needs it, and no doubt of the requirement "A doubt runs the Rust check" holds, the job `affected` SHALL answer that the job `rust` does not run.

#### Scenario: Each system passed
- **GIVEN** a commit whose job `rust` passed on each system
- **WHEN** the check of the earlier result runs for that commit
- **THEN** it answers that the commit passed

#### Scenario: Only Linux ran, and macOS is not needed
- **GIVEN** a commit whose job `rust` ran on Linux only and passed, and a pull request that does not need macOS
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit passed

#### Scenario: A later run skipped the job
- **GIVEN** a commit whose job `rust` passed, and a later run that skipped the job
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit passed

#### Scenario: Only an edit asks for the earlier result
- **WHEN** a reader reads the job `affected` in `.github/workflows/ci.yml`
- **THEN** the step that asks for the earlier result runs only for an `edited` event with the same base branch

### Requirement: A doubt runs the Rust check
IF an edit asks for the earlier results and they do not prove that the Rust check passed, THEN the changed files SHALL decide if the job `rust` runs, and it SHALL then run on both systems. They do not prove it after a missing result, a missing macOS result that the pull request needs, a Rust check that failed in the newest attempt of any run, a newer run that was cancelled, a newer Rust check that still runs, an answer that is incomplete or not readable, or when a person runs the run again.

#### Scenario: One system failed
- **GIVEN** a commit whose job `rust` failed on one system
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit did not pass

#### Scenario: macOS is needed and did not run
- **GIVEN** a commit whose job `rust` ran on Linux only and passed, and a pull request that needs macOS, for example after an edit that asks for it
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit did not pass

#### Scenario: A doubt runs both systems
- **WHEN** a reader reads the output of the job `affected` that says if macOS is needed
- **THEN** the output is true if the check of the earlier result answered that the commit did not pass
- **AND** so an edit that takes back a request for macOS does not hide a macOS job that failed or was cancelled for that commit

#### Scenario: A failure in another run of the commit
- **GIVEN** a commit with a failed Rust check in one run and a passed one in a newer run
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit did not pass

#### Scenario: A newer run was cancelled before its decision
- **GIVEN** a commit whose job `rust` passed, and a newer run whose job `affected` was cancelled
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit did not pass

#### Scenario: A newer run was cancelled while it waited
- **GIVEN** a commit whose job `rust` passed, and a newer run that was cancelled before any of its jobs started
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit did not pass

#### Scenario: A person runs the run again
- **GIVEN** a second attempt of the run that asks
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit did not pass

#### Scenario: No run decided yet
- **GIVEN** a commit with no result of the job `rust`
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit did not pass

#### Scenario: GitHub does not answer
- **GIVEN** a request for the check runs that fails or that lists only a part of them
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit did not pass, and it prints the reason

#### Scenario: The run that asks does not count
- **GIVEN** a commit that passed, and the running job `affected` of the run that asks
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit passed
