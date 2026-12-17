# Spec Delta

## ADDED Requirements

### Requirement: One list of paths decides the skip of the Rust check
The repository SHALL hold one list of the paths that cannot break the Rust check. The list SHALL have the skipped paths, and the read paths under them that a Rust test reads. The CI workflow and the hook before a push SHALL each hold the same list.

#### Scenario: The copies of the list are equal
- **WHEN** a reader compares the list of the job `affected`, the checkout of the job `rust` and the list in `hk.pkl`
- **THEN** all three hold the same skipped paths and the same read paths

#### Scenario: A copy with another path fails
- **GIVEN** a workflow or a `hk.pkl` whose list has one path more or one path less than the others
- **WHEN** the test of the repository configuration reads it
- **THEN** the test reports the place that differs

### Requirement: CI skips the Rust job for a change that cannot break it
WHEN each file that a pull request changes is under a skipped path and under no read path, the CI workflow SHALL skip the job `rust`. For each other pull request, for each push to `main` and for each decision that is uncertain, the workflow SHALL run the job.

#### Scenario: The decision is to run unless the answer is no
- **WHEN** a reader reads the output of the job `affected` in `.github/workflows/ci.yml`
- **THEN** the output is false only if the filter answered false for a file outside the skipped paths and false for a file under the read paths
- **AND** a missing answer gives true
- **AND** a pull request with 3,000 changed files or more gives true

#### Scenario: A push to main runs the job
- **WHEN** a reader reads the job `affected`
- **THEN** its filter step runs for a pull request only, so a push has no answer and the output is true

#### Scenario: The job rust follows the decision
- **WHEN** a reader reads the job `rust`
- **THEN** it needs the job `affected`, and its condition is that the output is not false

### Requirement: The Rust job has no skipped file
The job `rust` SHALL check out the repository without the files under the skipped paths, and with the files under the read paths. So a Rust test that reads a skipped file fails in that job.

#### Scenario: The checkout leaves the skipped paths out
- **WHEN** a reader reads the checkout step of the job `rust`
- **THEN** its sparse checkout takes each file, leaves out each skipped path and takes each read path again, in this order
- **AND** the cone mode is off

### Requirement: The push hook skips the Rust check for a push that cannot break it
WHEN each file that a push adds, changes, moves or deletes is under a skipped path and under no read path, the hook before a push SHALL NOT call the `check` task. For each other push, the hook SHALL call the task. IF git cannot compare the pushed commits, or the push updates more than one ref, THEN the hook SHALL call the task.

#### Scenario: The condition asks git for the pushed changes
- **WHEN** a reader reads the step `check` of the `pre-push` hook in `hk.pkl`
- **THEN** its condition compares the two ends of the push with git, with no detection of renames
- **AND** the step runs unless git reports that no file outside the skipped paths changed and that no file under the read paths changed

#### Scenario: A push of two refs
- **WHEN** a reader reads the condition of the step `check`
- **THEN** the step runs if the hook gets more than one line of refs from git

#### Scenario: A file filter in place of the condition fails
- **GIVEN** a `hk.pkl` whose step `check` has a `glob` or an `exclude`, or has no condition
- **WHEN** the test of the repository configuration reads it
- **THEN** the test reports the gap

## MODIFIED Requirements

### Requirement: Hooks call the tasks
The repository SHALL provide git hooks through `hk`. The steps before a commit SHALL call the `fmt` task, the `lint:actions` task, the `lint:changes` task, the `lint:specs` task and the `test:audit` task. The hook before a commit SHALL also scan the staged content for secrets. The hook before a push SHALL call the `check` task for a push that can break the Rust check, and the `docs:check` task for a push that changes `docs/` or `architecture/`. The hook for a commit message SHALL hold the conventional commit check.

#### Scenario: The hook file wires the tasks
- **WHEN** a reader reads `hk.pkl`
- **THEN** a top-level step calls `mise run fmt`, another calls `mise run lint:actions` and another calls `mise run lint:changes`
- **AND** the `pre-push` hook calls `mise run check`
- **AND** the `commit-msg` hook holds the conventional commit check

#### Scenario: The hook file wires the new checks
- **WHEN** a reader reads `hk.pkl`
- **THEN** a top-level step with a glob under `openspec/` calls `mise run lint:specs`
- **AND** a top-level step with a glob under `.agents/skills/tracking-audit/` calls `mise run test:audit`
- **AND** the `pre-commit` hook holds the `gitleaks` builtin with the scan `staged`
- **AND** a step of the `pre-push` hook with globs under `docs/` and `architecture/` calls `mise run docs:check`

#### Scenario: A scan or a docs check in the wrong place fails
- **GIVEN** a `hk.pkl` with the `gitleaks` builtin only in the top-level steps, or in the `pre-commit` hook with no scan `staged`, or with the `docs:check` step outside the `pre-push` hook
- **WHEN** the test of the repository configuration reads it
- **THEN** the test reports the gap

#### Scenario: The explicit hook keeps the top-level steps
- **WHEN** a contributor runs `hk run pre-commit --all --plan`
- **THEN** the plan holds the top-level steps `fmt`, `specs` and `audit` beside the secret scan

### Requirement: The main branch requires the checks
The repository SHALL hold a ruleset file for the `main` branch. The ruleset SHALL require one check. That check SHALL always run, and it SHALL fail unless every other job of the CI workflow succeeded. It SHALL accept only two skipped jobs: the job `commits`, and the job `rust` if the job `affected` decided the skip.

#### Scenario: The ruleset names the aggregate check
- **WHEN** a reader compares `.github/rulesets/main.json` with `.github/workflows/ci.yml`
- **THEN** the one required check of the ruleset is the name that GitHub reports for the `ci-ok` job

#### Scenario: The aggregate check covers every job
- **WHEN** a reader lists the jobs of `.github/workflows/ci.yml`
- **THEN** the `ci-ok` job needs every other job, also the job `affected`
- **AND** the `ci-ok` job runs after a needed job fails

#### Scenario: The aggregate check accepts a decided skip only
- **WHEN** a reader reads the allowed skips of the `ci-ok` job
- **THEN** they hold `commits`, and they hold `rust` only if the output of the job `affected` is false
- **AND** they hold no other job, and no job is allowed to fail

#### Scenario: A skip of rust with no decision fails
- **GIVEN** a workflow whose `ci-ok` job always allows a skip of `rust`, or allows a skip or a failure of `affected`
- **WHEN** the test of the repository configuration reads it
- **THEN** the test reports the gap
