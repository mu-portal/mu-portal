# Spec Delta

## ADDED Requirements

### Requirement: An edit of a pull request keeps the run in progress
WHEN a pull request is edited and its base branch stays the same, the CI workflow SHALL NOT cancel the run in progress. WHEN a commit is pushed to the pull request, or its base branch changes, the workflow SHALL cancel the run in progress.

#### Scenario: The workflow states when it cancels
- **WHEN** a reader reads the concurrency of `.github/workflows/ci.yml`
- **THEN** it cancels the run in progress for each event except `edited`
- **AND** it also cancels for an `edited` event that changes the base branch

### Requirement: An edit reuses a passed Rust result
WHEN a pull request is edited, its base branch stays the same, the newest Rust result of each system of the head commit passed, and no doubt of the requirement "A doubt runs the Rust check" holds, the job `affected` SHALL answer that the job `rust` does not run.

#### Scenario: Each system passed
- **GIVEN** a commit whose job `rust` passed on each system
- **WHEN** the check of the earlier result runs for that commit
- **THEN** it answers that the commit passed

#### Scenario: A later run skipped the job
- **GIVEN** a commit whose job `rust` passed, and a later run that skipped the job
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit passed

#### Scenario: Only an edit asks for the earlier result
- **WHEN** a reader reads the job `affected` in `.github/workflows/ci.yml`
- **THEN** the step that asks for the earlier result runs only for an `edited` event with the same base branch

### Requirement: A doubt runs the Rust check
IF the earlier results of the commit do not prove that the Rust check passed, THEN the job `affected` SHALL leave the decision to the changed files. It does not prove it after a missing result, a Rust check that failed in the newest attempt of any run, a newer run that was cancelled, a newer Rust check that still runs, an answer that is incomplete or not readable, or when a person runs the run again.

#### Scenario: One system failed
- **GIVEN** a commit whose job `rust` failed on one system
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit did not pass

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

## MODIFIED Requirements

### Requirement: Each commit on main keeps its own check
WHILE the CI workflow checks a commit of `main`, a later push SHALL NOT cancel that run and SHALL NOT take its place. WHEN a pull request gets a new commit, the workflow SHALL cancel the older run of that pull request.

#### Scenario: The run of a push has a group of its own
- **WHEN** a reader reads the concurrency group in `.github/workflows/ci.yml`
- **THEN** for a push the group holds the commit of the push, so no two commits share a group
- **AND** for a pull request the group holds its ref, and a new run cancels the run in progress, except a run for an edit that keeps the base branch

### Requirement: CI skips the Rust job for a change of only skipped paths
WHEN each file that a pull request or a push to `main` changes is under a skipped path, the CI workflow SHALL skip the job `rust`. For each other pull request and push, and for each decision that is uncertain, the workflow SHALL run the job, unless an edit reuses a passed Rust result.

#### Scenario: The decision is to run unless the answer is no
- **WHEN** a reader reads the output of the job `affected` in `.github/workflows/ci.yml`
- **THEN** the output is false only if the filter answered false for a file outside the skipped paths, or the check of the earlier result answered that the commit passed
- **AND** a missing answer gives true
- **AND** the filter compares the commit that the run checks with the base of the pull request, and not the live list of files

#### Scenario: A push to main gets the same decision
- **WHEN** a reader reads the filter step of the job `affected`
- **THEN** the step has no condition, so it runs for a push too
- **AND** it names no base and no head, so for a push the filter compares the commit before the push with the pushed commit

#### Scenario: The job rust follows the decision
- **WHEN** a reader reads the job `rust`
- **THEN** it needs the job `affected`, and its condition is that the output is not false
