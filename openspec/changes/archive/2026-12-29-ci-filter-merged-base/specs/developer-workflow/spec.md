# Spec Delta

## MODIFIED Requirements

### Requirement: CI skips the Rust job for a change of only skipped paths
WHEN each file that a pull request or a push to `main` changes is under a skipped path, the CI workflow SHALL skip the job `rust`. For each other pull request and push, and for each decision that is uncertain, the workflow SHALL run the job, unless an edit reuses a passed Rust result.

#### Scenario: The decision is to run unless the answer is no
- **WHEN** a reader reads the output of the job `affected` in `.github/workflows/ci.yml`
- **THEN** the output is false only if the filter answered false for a file outside the skipped paths, or the check of the earlier result answered that the commit passed
- **AND** a missing answer gives true
- **AND** the filter compares the commit that the run checks with one fixed commit, and not with the live list of files

#### Scenario: A push to main gets the same decision
- **WHEN** a reader reads the filter step of the job `affected`
- **THEN** the step has no condition, so it runs for a push too
- **AND** it names no head, and the base that it names is empty for a push, so for a push the filter compares the commit before the push with the pushed commit

#### Scenario: A pull request is compared with the commit that it merges into
- **WHEN** the checked-out commit of a pull request is a merge whose second parent is the head of the pull request
- **THEN** the filter compares that commit with its first parent, so a later commit of the base branch adds no file to the decision

#### Scenario: A commit of another shape keeps the recorded base
- **WHEN** the second parent of the checked-out commit is not the head of the pull request, or the commit has no second parent
- **THEN** the job names no base, and the filter compares with the base that the event of the pull request records

#### Scenario: A change of the base branch keeps the recorded base
- **WHEN** an edit of a pull request changes its base branch
- **THEN** the job names no base, because the checked-out merge can be the one into the old base branch

#### Scenario: The job rust follows the decision
- **WHEN** a reader reads the job `rust`
- **THEN** it needs the job `affected`, and its condition is that the output is not false
