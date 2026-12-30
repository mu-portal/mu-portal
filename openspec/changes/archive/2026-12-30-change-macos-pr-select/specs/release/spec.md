# Spec Delta

## MODIFIED Requirements

### Requirement: A final version needs a passed Rust check
IF the tag of a release has no pre-release part and CI skipped the Rust check for its commit, THEN the release SHALL stop, unless the Rust check passed for the newest earlier commit of `main` that needed it. A Rust check SHALL count as passed only if each job of it passed and one of them ran on macOS. The task `release:gate` SHALL ask this question each time it runs.

#### Scenario: Only text changed after a checked commit
- **GIVEN** a release commit whose run skipped the job `rust`, and an earlier commit of `main` whose job `rust` passed
- **WHEN** each commit between them skipped the job too, by the decision of the job `affected`
- **THEN** the gate lets the release through

#### Scenario: The last commit with a Rust check did not pass
- **GIVEN** a release commit whose run skipped the job `rust`
- **WHEN** the job `rust` failed, was cancelled or still runs for the newest earlier commit that did not skip it
- **THEN** the gate fails and names that commit

#### Scenario: A Rust check with no macOS job
- **GIVEN** a commit of `main` whose job `rust` ran on Linux only and passed
- **WHEN** the gate comes to that commit
- **THEN** the gate fails and names that commit

#### Scenario: A commit with no decision
- **GIVEN** a release commit whose run skipped the job `rust`
- **WHEN** the gate comes to a commit that has no run, or whose job `affected` did not pass, before it finds a job `rust` that ran
- **THEN** it fails and names that commit

#### Scenario: No answer about the Rust check
- **GIVEN** a release commit whose run skipped the job `rust`
- **WHEN** a question to GitHub fails, or its answer is empty
- **THEN** the gate fails
