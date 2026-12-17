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
- **AND** the filter compares the commit that the run checks with the base of the pull request, and not the live list of files

#### Scenario: A push to main runs the job
- **WHEN** a reader reads the job `affected`
- **THEN** its filter step runs for a pull request only, so a push has no answer and the output is true

#### Scenario: The job rust follows the decision
- **WHEN** a reader reads the job `rust`
- **THEN** it needs the job `affected`, and its condition is that the output is not false

### Requirement: The Rust job has no skipped file
The job `rust` SHALL check out the repository without the files under the skipped paths, and with the files under the read paths. So a Rust test that opens a skipped file by its path fails in that job.

#### Scenario: The checkout leaves the skipped paths out
- **WHEN** a reader reads the checkout step of the job `rust`
- **THEN** its sparse checkout takes each file, leaves out each skipped path and takes each read path again, in this order
- **AND** the cone mode is off

### Requirement: The push hook skips the Rust check for a push that cannot break it
WHEN each file that a push adds, changes, moves or deletes is under a skipped path and under no read path, the hook before a push SHALL NOT call the `check` task. For each other push, the hook SHALL call the task. IF git cannot compare the pushed commits, or the push updates more than one ref, THEN the hook SHALL call the task.

#### Scenario: The condition asks git for the pushed changes
- **WHEN** a reader reads the step `check` of the `pre-push` hook in `hk.pkl`
- **THEN** its condition compares the old commit and the new commit of the remote branch with git, with no detection of renames
- **AND** for a branch that the remote does not have, it compares the new commit with the point where the branch left `main`
- **AND** the step runs unless git reports that no file outside the skipped paths changed and that no file under the read paths changed

#### Scenario: A push of two refs
- **WHEN** a reader reads the condition of the step `check`
- **THEN** the step runs if the hook gets more than one line of refs from git

#### Scenario: A forced push that drops a commit
- **WHEN** a reader reads the condition of the step `check`
- **THEN** a push to a branch that the remote has compares the two commits directly, and not from their merge base, so a dropped Rust commit counts as a change

#### Scenario: A weaker condition fails
- **GIVEN** a `hk.pkl` whose condition leaves out the comparison of the read paths, always compares from the merge base, or reads the output of git in place of its exit code
- **WHEN** the test of the repository configuration reads it
- **THEN** the test reports the gap

#### Scenario: A file filter in place of the condition fails
- **GIVEN** a `hk.pkl` whose step `check` has a `glob` or an `exclude`, or has no condition
- **WHEN** the test of the repository configuration reads it
- **THEN** the test reports the gap

## MODIFIED Requirements

### Requirement: Hooks call the tasks
The repository SHALL provide git hooks through `hk`. The hook before a commit SHALL call the `fmt` task, the `lint:actions` task, the `lint:changes` task, the `lint:specs` task and the `test:audit` task. It SHALL also scan the staged content for secrets. The hook before a push SHALL call the `check` task if the push can break it, and the `docs:check` task if it adds or edits a text file in `docs/` or `architecture/`. The hook for a commit message SHALL hold the conventional commit check.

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
- **THEN** one step runs `mise run build`, and the job runs on Linux and on macOS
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
