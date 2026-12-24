# Spec Delta

## ADDED Requirements

### Requirement: Each commit on main keeps its own check
WHILE the CI workflow checks a commit of `main`, a later push SHALL NOT cancel that run and SHALL NOT take its place. WHEN a pull request gets a new commit, the workflow SHALL cancel the older run of that pull request.

#### Scenario: The run of a push has a group of its own
- **WHEN** a reader reads the concurrency group in `.github/workflows/ci.yml`
- **THEN** for a push the group holds the commit of the push, so no two commits share a group
- **AND** for a pull request the group holds its ref, and a new run cancels the run in progress

#### Scenario: One group for all pushes fails
- **GIVEN** a workflow whose concurrency group holds the branch for a push
- **WHEN** the test of the repository configuration reads it
- **THEN** the test reports the gap

### Requirement: CI skips the Rust job for a change of only skipped paths
WHEN each file that a pull request or a push to `main` changes is under a skipped path, the CI workflow SHALL skip the job `rust`. For each other pull request and push, and for each decision that is uncertain, the workflow SHALL run the job.

#### Scenario: The decision is to run unless the answer is no
- **WHEN** a reader reads the output of the job `affected` in `.github/workflows/ci.yml`
- **THEN** the output is false only if the filter answered false for a file outside the skipped paths
- **AND** a missing answer gives true
- **AND** the filter compares the commit that the run checks with the base of the pull request, and not the live list of files

#### Scenario: A push to main gets the same decision
- **WHEN** a reader reads the filter step of the job `affected`
- **THEN** the step has no condition, so it runs for a push too
- **AND** it names no base and no head, so for a push the filter compares the commit before the push with the pushed commit

#### Scenario: The job rust follows the decision
- **WHEN** a reader reads the job `rust`
- **THEN** it needs the job `affected`, and its condition is that the output is not false

### Requirement: A push of the default keys checks the documentation
WHEN a push adds or edits the file of the default keys, the hook before a push SHALL call the `docs:check` task.

#### Scenario: The docs step of the push hook names the file
- **WHEN** a reader reads the step of the `pre-push` hook in `hk.pkl` that calls `mise run docs:check`
- **THEN** its globs hold the path of the file of the default keys, beside `docs/` and `architecture/`

#### Scenario: A docs step without the file fails
- **GIVEN** a `hk.pkl` whose step for `docs:check` does not hold that path
- **WHEN** the test of the repository configuration reads it
- **THEN** the test reports the gap

## MODIFIED Requirements

### Requirement: Change notes are checked
The repository SHALL provide a task, `lint:changes`, over the change notes of Changie. IF a note cannot be read, has no body or shares its file with another note, THEN the task SHALL fail. It SHALL also fail for another file in `.changes/unreleased/` than `.gitkeep` or `*.yaml`, also a hidden one. It SHALL fail for a `CHANGELOG.md` that differs from the version files. `mise.toml` SHALL pin Changie.

#### Scenario: A good tree passes
- **WHEN** the script of `lint:changes` runs with the `.changie.yaml` of the repository on made-up version files and their changelog, with a well formed note added
- **THEN** it succeeds

#### Scenario: A note with no body
- **WHEN** the script runs with a note that has a kind and no body, or an empty body
- **THEN** it fails

#### Scenario: A file with two notes
- **WHEN** the script runs with a file of two YAML documents
- **THEN** it fails

#### Scenario: A note with a kind that the configuration does not have
- **WHEN** the script runs with a note of an unknown kind
- **THEN** it fails

#### Scenario: A note that Changie does not read
- **WHEN** the script runs with a file `.changes/unreleased/note.yml`
- **THEN** it fails and names the file

#### Scenario: A changelog edited by hand
- **WHEN** the script runs with a line added to `CHANGELOG.md`
- **THEN** it fails

### Requirement: One list of paths decides the skip of the Rust check
The repository SHALL hold one list of the paths that cannot break the Rust check, the skipped paths: `openspec/changes/`, `openspec/specs/`, `architecture/`, `docs/`, `.changes/` and each file whose name ends in `.md`. The list SHALL have no exceptions. The CI workflow and the hook before a push SHALL each hold the same list.

#### Scenario: The copies of the list are equal
- **WHEN** a reader compares the list of the job `affected`, the checkout of the job `rust` and the list in `hk.pkl`
- **THEN** all three hold the same skipped paths

#### Scenario: A copy with another path fails
- **GIVEN** a workflow or a `hk.pkl` whose list has one path more or one path less than the others
- **WHEN** the test of the repository configuration reads it
- **THEN** the test reports the place that differs

### Requirement: The Rust job has no skipped file
The job `rust` SHALL check out the repository without the files under the skipped paths. So a Rust test that opens a skipped file by its path fails in that job.

#### Scenario: The checkout leaves the skipped paths out
- **WHEN** a reader reads the checkout step of the job `rust`
- **THEN** its sparse checkout takes each file and then leaves out each skipped path, and it holds no other pattern
- **AND** the cone mode is off

### Requirement: The push hook skips the Rust check for a push that cannot break it
WHEN each file that a push adds, changes, moves or deletes is under a skipped path, the hook before a push SHALL NOT call the `check` task. For each other push, the hook SHALL call the task. IF git cannot compare the pushed commits, or the push updates more than one ref, THEN the hook SHALL call the task.

#### Scenario: The condition asks git for the pushed changes
- **WHEN** a reader reads the step `check` of the `pre-push` hook in `hk.pkl`
- **THEN** its condition compares the old commit and the new commit of the remote branch with git, with no detection of renames
- **AND** for a branch that the remote does not have, it compares the new commit with the point where the branch left `main`
- **AND** the step runs unless git reports that no file outside the skipped paths changed

#### Scenario: A push of two refs
- **WHEN** a reader reads the condition of the step `check`
- **THEN** the step runs if the hook gets more than one line of refs from git

#### Scenario: A forced push that drops a commit
- **WHEN** a reader reads the condition of the step `check`
- **THEN** a push to a branch that the remote has compares the two commits directly, and not from their merge base, so a dropped Rust commit counts as a change

#### Scenario: A weaker condition fails
- **GIVEN** a `hk.pkl` whose condition leaves out the detection of a second ref, always compares from the merge base, or reads the output of git in place of its exit code
- **WHEN** the test of the repository configuration reads it
- **THEN** the test reports the gap

#### Scenario: A file filter in place of the condition fails
- **GIVEN** a `hk.pkl` whose step `check` has a `glob` or an `exclude`, or has no condition
- **WHEN** the test of the repository configuration reads it
- **THEN** the test reports the gap

## REMOVED Requirements

### Requirement: CI skips the Rust job for a change that cannot break it
**Reason**: It asks for the job `rust` on each push to `main`, and for exceptions under the skipped paths.
**Migration**: The requirement "CI skips the Rust job for a change of only skipped paths" takes its place.

### Requirement: Each spike has a decision record
**Reason**: The requirement is about the text of a page. Its tests read `docs/`, so each change of a decision page started a Rust build. It also asked for the numbers of an issue and a pull request, and a page names neither.
**Migration**: The page `contributing/spikes` keeps the rule, and the review of the pull request of a spike checks it.

### Requirement: The notes follow the version policy
**Reason**: Its tests read `CHANGELOG.md` and ran Changie to prove a setting. The project tests what it owns, and a review can read the setting.
**Migration**: The page `contributing/changelog` keeps the policy, and `.changie.yaml` states the rule for the major number beside the kinds. A review checks both.

### Requirement: A merge writes the workspace version
**Reason**: Its test ran Changie to prove a setting of `.changie.yaml`.
**Migration**: The comment beside the setting keeps the constraint, and a review checks it. `dist` refuses a release whose tag differs from the version in `Cargo.toml`.
