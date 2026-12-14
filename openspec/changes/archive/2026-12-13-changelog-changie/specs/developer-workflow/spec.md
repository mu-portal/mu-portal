# Spec Delta

## ADDED Requirements

### Requirement: Change notes are checked
The repository SHALL provide a task, `lint:changes`, over the change notes of Changie. IF a note cannot be read, has no body or shares its file with another note, THEN the task SHALL fail. It SHALL also fail for another file in `.changes/unreleased/` than `.gitkeep` or `*.yaml`, also a hidden one. It SHALL fail for a `CHANGELOG.md` that differs from the version files. `mise.toml` SHALL pin Changie.

#### Scenario: A good tree passes
- **WHEN** the script of `lint:changes` runs on the files of the repository, with a well formed note added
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

### Requirement: A change that a user can see has a note
IF a title has the type `feat`, `fix` or `perf`, or a `!` before its colon, and the branch adds no note, THEN `lint:change-note` SHALL fail. An edit of a note counts, a deletion does not. A scope outside the program needs none, also with a `!`. CI SHALL run it for each pull request.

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
- **WHEN** the title has the scope `deps`, `ci`, `docs`, `openspec`, `skills`, `spikes`, `test` or `tests`, such as `fix(deps): x` or `fix(deps)!: x`
- **THEN** the task succeeds with no note

#### Scenario: A mark in the text of a title
- **WHEN** the title is `docs: warn louder!`
- **THEN** the task succeeds with no note

#### Scenario: A deleted note
- **WHEN** the title is `feat: x` and the branch only deletes a note
- **THEN** the task fails

#### Scenario: A note of the base branch
- **WHEN** the base branch edits a note after the branch point, and the branch adds none
- **THEN** the task fails

#### Scenario: A stated exception
- **WHEN** the body holds a line `Changelog: none` with a reason after a comma, a colon, a dash or a parenthesis, also with a list mark before it or with CRLF line ends
- **THEN** the task succeeds with no note

#### Scenario: An exception with no reason
- **WHEN** the body holds a line `Changelog: none` and no reason, such as `none yet` or the placeholder `<reason>`, or the words are only inside a longer line
- **THEN** the task fails

#### Scenario: CI runs the requirement
- **WHEN** a reader reads `.github/workflows/ci.yml`
- **THEN** one step of the job `commits` runs `mise run lint:change-note` with the title in `PR_TITLE`, the body in `PR_BODY` and the base commit in `CHANGE_NOTE_BASE`
- **AND** the checkout of that job has the head of the branch with the full history

### Requirement: The notes follow the version policy
The kinds SHALL be those of Keep a Changelog. WHILE the version is below 1.0.0, no kind SHALL raise the major number. `CHANGELOG.md` SHALL hold the entry of v0.1.0. The workspace version SHALL NOT be older than the newest entry.

#### Scenario: No kind raises the major number
- **WHEN** `changie batch auto` runs on a copy with one note of each kind
- **THEN** the new version raises the minor number

#### Scenario: The first entry
- **WHEN** a reader reads `CHANGELOG.md` and `Cargo.toml`
- **THEN** `CHANGELOG.md` holds a heading of `v0.1.0`
- **AND** the workspace version is not older than the newest heading

### Requirement: The documentation states the rules of the notes
The Contributing pages, `AGENTS.md` and the pull request template SHALL state when a pull request needs a note. A Contributing page SHALL state the version policy and the release steps.

#### Scenario: A contributor finds the rules
- **WHEN** a reader opens the Contributing page of the changelog
- **THEN** it states the notes, the checks, the versions and the release steps

### Requirement: A merge writes the workspace version
WHEN `changie merge` runs, it SHALL write the newest version, with no `v`, to `[workspace.package]` in `Cargo.toml`. It SHALL change no other line of that file.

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
