# Spec Delta

## ADDED Requirements

### Requirement: Change notes are checked
The repository SHALL provide a task, `lint:changes`, over the change notes of Changie. The task SHALL fail for a note that Changie cannot read, for a note with no body, for a file in `.changes/unreleased/` that is not `.gitkeep` or `*.yaml`, and for a `CHANGELOG.md` that differs from the merge of the version files. `mise.toml` SHALL pin Changie.

#### Scenario: A good tree passes
- **WHEN** the script of `lint:changes` runs on the files of the repository, with a well formed note added
- **THEN** it succeeds

#### Scenario: A note with no body
- **WHEN** the script runs with a note that has a kind and no body, or an empty body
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

### Requirement: A change that a user can see has a note
The repository SHALL provide a task, `lint:change-note`, that fails for a pull request that adds or edits no note in `.changes/unreleased/`, when the title has the type `feat`, `fix` or `perf`, or has a `!`. CI SHALL run it for each pull request, with the title, the body and the base commit.

#### Scenario: A feature with no note
- **WHEN** the title is `feat(tui): x`, or `fix: x`, or `refactor!: x`, and the branch adds no note
- **THEN** the task fails

#### Scenario: A feature with a note
- **WHEN** the title is `feat: x` and the branch adds or edits a file `.changes/unreleased/*.yaml`
- **THEN** the task succeeds

#### Scenario: Work that needs no note
- **WHEN** the title has another type, such as `chore(openspec): x`, `docs: x` or `chore(deps): x`, with no `!`
- **THEN** the task succeeds with no note

#### Scenario: A scope outside the program
- **WHEN** the title has the scope `deps`, `ci`, `docs`, `openspec`, `skills`, `spikes`, `test` or `tests`, such as `fix(deps): x`
- **THEN** the task succeeds with no note

#### Scenario: A stated exception
- **WHEN** the body holds a line `Changelog: none` with a reason
- **THEN** the task succeeds with no note

#### Scenario: An exception with no reason
- **WHEN** the body holds a line `Changelog: none` and no reason, or the words are only inside a longer line
- **THEN** the task fails

#### Scenario: CI runs the requirement
- **WHEN** a reader reads `.github/workflows/ci.yml`
- **THEN** one step of the job `commits` runs `mise run lint:change-note` with the title in `PR_TITLE`, the body in `PR_BODY` and the base commit in `CHANGE_NOTE_BASE`
- **AND** the checkout of that job has the full history

### Requirement: A merge writes the workspace version
`changie merge` SHALL write the newest released version, with no `v`, to the version of `[workspace.package]` in `Cargo.toml`, and it SHALL change no other line of that file.

#### Scenario: A merge of a new version
- **WHEN** a new version is batched and merged in a copy of the repository files
- **THEN** the version of `[workspace.package]` is that version
- **AND** every other line of `Cargo.toml` is unchanged

## MODIFIED Requirements

### Requirement: Hooks call the tasks
The repository SHALL provide git hooks through `hk`. The steps before a commit SHALL call the `fmt` task, the `lint:actions` task and the `lint:changes` task. The hook before a push SHALL call the `check` task. The hook for a commit message SHALL hold the conventional commit check.

#### Scenario: The hook file wires the tasks
- **WHEN** a reader reads `hk.pkl`
- **THEN** a top-level step calls `mise run fmt`, another calls `mise run lint:actions` and another calls `mise run lint:changes`
- **AND** the `pre-push` hook calls `mise run check`
- **AND** the `commit-msg` hook holds the conventional commit check
