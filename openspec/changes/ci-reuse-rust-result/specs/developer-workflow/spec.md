# Spec Delta

## ADDED Requirements

### Requirement: An edit of a pull request keeps the run in progress
WHEN a pull request is edited and its base branch stays the same, the CI workflow SHALL NOT cancel the run in progress. WHEN a commit is pushed to the pull request, or its base branch changes, the workflow SHALL cancel the run in progress.

#### Scenario: The workflow states when it cancels
- **WHEN** a reader reads the concurrency of `.github/workflows/ci.yml`
- **THEN** it cancels the run in progress for each event except `edited`
- **AND** it also cancels for an `edited` event that changes the base branch

### Requirement: An edit reuses a passed Rust result
WHEN a pull request is edited, its base branch stays the same, and the newest Rust result of each system of the head commit passed, the job `affected` SHALL answer that the job `rust` does not run.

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
IF the earlier results of the commit do not prove that the Rust check passed, THEN the job `affected` SHALL leave the decision to the changed files. It does not prove it after a missing result, a failed Rust check in any run, a newer run that was cancelled or still runs, or an answer that is incomplete or not readable.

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
