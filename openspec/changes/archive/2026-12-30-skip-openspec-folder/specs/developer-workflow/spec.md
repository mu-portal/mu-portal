# Spec Delta

## MODIFIED Requirements

### Requirement: One list of paths has no exceptions
The repository SHALL hold one list of the paths that cannot break the Rust check, the skipped paths: `openspec/`, `architecture/`, `docs/`, `.changes/` and each file whose name ends in `.md`. The list SHALL have no exceptions. The CI workflow and the hook before a push SHALL each hold the same list.

#### Scenario: The copies of the list are equal
- **WHEN** a reader compares `skippedPaths` in `hk.pkl` with the filter `rust` of the job `affected` and with the sparse checkout of the job `rust`, both in `.github/workflows/ci.yml`
- **THEN** `skippedPaths` holds `openspec/**`, `architecture/**`, `docs/**`, `.changes/**` and `**/*.md`, and no other pattern
- **AND** the filter holds `**` and then each of these five patterns with `!` in front, and no other pattern
- **AND** the sparse checkout holds `/*` and then each of these five patterns with `!` in front, and no other pattern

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

#### Scenario: A change of only the OpenSpec configuration
- **GIVEN** an open pull request whose only changed file is `openspec/config.yaml`
- **WHEN** CI runs for a new commit of the pull request
- **THEN** the job `affected` answers that the job `rust` does not run
- **AND** the job `rust` runs neither on Linux nor on macOS
- **AND** the check `ci-ok` passes if every other job of the workflow succeeded

### Requirement: The push hook skips the Rust check for a push of only skipped paths
WHEN each file that a push adds, changes, moves or deletes is under a skipped path, the hook before a push SHALL NOT call the `check` task. For each other push, the hook SHALL call the task. IF git cannot compare the pushed commits, or the push updates more than one ref, THEN the hook SHALL call the task.

#### Scenario: The condition asks git for the pushed changes
- **WHEN** a reader reads the step `check` of the `pre-push` hook in `hk.pkl`
- **THEN** its condition compares the old commit and the new commit of the remote branch with git, with no detection of renames
- **AND** for a branch that the remote does not have, it compares the new commit with the point where the branch left `main`
- **AND** the step runs unless git reports with its exit code that no file outside the skipped paths changed
- **AND** the step has no glob and no exclude

#### Scenario: A push of two refs
- **WHEN** a reader reads the condition of the step `check`
- **THEN** the step runs if the hook gets more than one line of refs from git

#### Scenario: A forced push that drops a commit
- **WHEN** a reader reads the condition of the step `check`
- **THEN** a push to a branch that the remote has compares the two commits directly, and not from their merge base, so a dropped Rust commit counts as a change

#### Scenario: A push of only the OpenSpec configuration
- **GIVEN** a branch that the remote has, with one new local commit whose only changed file is `openspec/config.yaml`
- **WHEN** a contributor pushes that one branch, and git can compare the old and the new commit
- **THEN** the hook before the push does not call `mise run check`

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
- **GIVEN** a pull request that changes a file such as `mise.toml`, a workflow, a script or a new file in the root: the file is not under `openspec/`, `architecture/`, `docs/`, `.changes/`, `crates/`, `spikes/` or `.agents/`, its name does not end in `.md`, and it is not `renovate.json`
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
