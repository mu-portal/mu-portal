# Spec Delta

## MODIFIED Requirements

### Requirement: Dependency policy
The repository SHALL hold the dependency policy in `deny.toml`, and the `check` task SHALL run it. The policy SHALL allow no copyleft license. The policy SHALL apply to a crate that cannot be published and to a dependency behind an optional feature. The policy SHALL refuse a wildcard dependency, an unknown source and an allowed source that no crate uses.

#### Scenario: The policy file holds the policy
- **WHEN** a reader reads `deny.toml`
- **THEN** the allowed list holds at least one license and no license of the GPL, AGPL, LGPL or SSPL families
- **AND** the option that ignores a private crate is off
- **AND** the dependency tree is read with all features on
- **AND** a wildcard dependency, an unknown registry, an unknown git source and an allowed source that no crate uses are each denied

### Requirement: One list of paths has no exceptions
The repository SHALL hold one list of the paths that cannot break the Rust check, the skipped paths: `openspec/`, `architecture/`, `docs/`, `.changes/`, `scripts/`, `packaging/`, `.github/rulesets/`, each workflow except `ci.yml`, each file whose name ends in `.md`, and the files `.github/zizmor.yml`, `hk.pkl`, `renovate.json`, `dist-workspace.toml`, `.changie.yaml` and `pytest.toml`. The list SHALL have no exceptions. The CI workflow and the hook before a push SHALL each hold the same list.

#### Scenario: The copies of the list are equal
- **WHEN** a reader compares `skippedPaths` in `hk.pkl` with the filter `rust` of the job `affected` and with the sparse checkout of the job `rust`, both in `.github/workflows/ci.yml`
- **THEN** `skippedPaths` holds `openspec/**`, `architecture/**`, `docs/**`, `.changes/**`, `scripts/**`, `packaging/**`, `.github/rulesets/**`, `.github/workflows/games*.yml`, `.github/workflows/release*.yml`, `.github/workflows/site.yml`, `.github/zizmor.yml`, `hk.pkl`, `renovate.json`, `dist-workspace.toml`, `.changie.yaml`, `pytest.toml` and `**/*.md`, and no other pattern
- **AND** the filter holds `**` and then each of these patterns with `!` in front, and no other pattern
- **AND** the sparse checkout holds `/*` and then each of these patterns with `!` in front, and no other pattern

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
- **GIVEN** a pull request that changes `mise.toml`, `.github/workflows/ci.yml` or a new file in the root that no skipped path covers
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

## REMOVED Requirements

### Requirement: Hooks call the tasks
**Reason**: The scenario "A scan or a docs check in the wrong place fails" goes away, because its test goes away. OpenSpec refuses a delta that takes a scenario out of a requirement, so the requirement gets a new name.
**Migration**: The requirement "Git hooks call the tasks" holds the same rules, two more tasks for the hook before a commit, and each other scenario.

### Requirement: The main branch requires the checks
**Reason**: The scenario "A skip of rust with no decision fails" goes away, because its test goes away. OpenSpec refuses a delta that takes a scenario out of a requirement, so the requirement gets a new name.
**Migration**: The requirement "The main branch requires one check" holds the same text and each other scenario.

### Requirement: The signing identity stays out of the repository
**Reason**: The scenario "A file with a name fails" goes away, because its subject is the test itself. OpenSpec refuses a delta that takes a scenario out of a requirement, so the requirement gets a new name.
**Migration**: The requirement "The repository holds no signing identity" holds the same text and each other scenario.

### Requirement: Change notes are checked
**Reason**: The scenario "A note with a kind that the configuration does not have" goes away, because it describes Changie and not the project. OpenSpec refuses a delta that takes a scenario out of a requirement, so the requirement gets a new name.
**Migration**: The requirement "A task checks the change notes" holds the same text and each other scenario.

### Requirement: The crate of the screen rules links no terminal
**Reason**: The scenario "A terminal crate in the screen rules" goes away, because its test goes away. OpenSpec refuses a delta that takes a scenario out of a requirement, so the requirement gets a new name.
**Migration**: The requirement "The crate of the screen rules links no terminal crate" holds the same text and each other scenario.

### Requirement: The terminal client reaches the server through the screen rules
**Reason**: Three scenarios about a made-up workspace become one about the workspace of the project. OpenSpec refuses a delta that takes a scenario out of a requirement, so the requirement gets a new name.
**Migration**: The requirement "The released terminal client depends on two crates of the workspace" holds the same text and the new scenario.

## ADDED Requirements

### Requirement: Git hooks call the tasks
The repository SHALL provide git hooks through `hk`. The hook before a commit SHALL call the tasks `fmt`, `lint:actions`, `lint:changes`, `lint:specs`, `test:audit`, `test:scripts` and `test:config`. It SHALL also scan the staged content for secrets. The hook before a push SHALL call the `check` task if the push can break it, and the `docs:check` task if it adds or edits a text file in `docs/` or `architecture/`. The hook for a commit message SHALL hold the conventional commit check.

#### Scenario: The hook file wires the tasks
- **WHEN** a reader reads `hk.pkl`
- **THEN** a top-level step calls `mise run fmt`, another calls `mise run lint:actions` and another calls `mise run lint:changes`
- **AND** the `pre-push` hook calls `mise run check`
- **AND** the `commit-msg` hook holds the conventional commit check

#### Scenario: The hook file wires the new checks
- **WHEN** a reader reads `hk.pkl`
- **THEN** a top-level step with a glob under `openspec/` calls `mise run lint:specs`
- **AND** a top-level step with a glob under `.agents/skills/tracking-audit/` calls `mise run test:audit`
- **AND** a top-level step with a glob under `scripts/` calls `mise run test:scripts`
- **AND** a top-level step with a glob under `.github/workflows/` calls `mise run test:config`
- **AND** the `pre-commit` hook holds the `gitleaks` builtin with the scan `staged`
- **AND** a step of the `pre-push` hook with globs under `docs/` and `architecture/` calls `mise run docs:check`

#### Scenario: The explicit hook keeps the top-level steps
- **WHEN** a contributor runs `hk run pre-commit --all --plan`
- **THEN** the plan holds the top-level steps `fmt`, `specs` and `audit` beside the secret scan

### Requirement: The main branch requires one check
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

### Requirement: The repository holds no signing identity
The `build` task SHALL take the signing identity from the variable `MU_SIGN_IDENTITY`. WHERE the variable is empty or not set, it SHALL take the `Developer ID Application` identity of the Keychain. WHERE no identity is at hand, or the variable is `-`, the task SHALL not sign, SHALL say so on stderr and SHALL exit with status 0. `mise.toml` SHALL hold no name of a person, no team id and no certificate hash.

#### Scenario: The source of the identity
- **GIVEN** the script of the `build` task in `mise.toml`, with the stand-ins
- **WHEN** the script runs as on a Mac with one identity
- **THEN** it signs with the value of `MU_SIGN_IDENTITY`
- **AND** with an empty value, it signs with exactly `Developer ID Application`

#### Scenario: The task reports an unsigned build
- **GIVEN** the same script and stand-ins
- **WHEN** the script runs as on Linux, on a Mac with no identity, or with `MU_SIGN_IDENTITY=-`
- **THEN** it does not call `codesign`, puts the copy in place and exits with status 0
- **AND** it says on stderr that `mu` is not signed, and why

#### Scenario: No name of an identity
- **WHEN** a reader searches the whole text of `mise.toml` for a certificate name and for a certificate hash
- **THEN** no text follows `Developer ID Application:` or `Apple Development:` before the closing quote
- **AND** the file holds no word of 40 hexadecimal digits, in uppercase or in lowercase, and sets no `MU_SIGN_IDENTITY`

### Requirement: A task checks the change notes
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

#### Scenario: A note that Changie does not read
- **WHEN** the script runs with a file `.changes/unreleased/note.yml`
- **THEN** it fails and names the file

#### Scenario: A changelog edited by hand
- **WHEN** the script runs with a line added to `CHANGELOG.md`
- **THEN** it fails

### Requirement: The crate of the screen rules links no terminal crate
The crate `mu-model` SHALL link none of `ratatui`, `ratatui-textarea`, `termina` and `uniffi`. This SHALL hold for a crate that `mu-model` names and for a crate that comes through another crate.

#### Scenario: The crates that the screen rules link
- **WHEN** the boundary check reads the resolved graph of the workspace
- **THEN** `mu-model` links none of `ratatui`, `ratatui-textarea`, `termina` and `uniffi`

### Requirement: The released terminal client depends on two crates of the workspace
The released code of `mu-tui` SHALL depend on no crate of the workspace but `mu-config` and `mu-model`. Only the tests of `mu-tui` SHALL name `mu-client` and `mu-proto`.

#### Scenario: The crates that the terminal client names
- **WHEN** a reader reads `crates/mu-tui/Cargo.toml`
- **THEN** the only crates of the workspace in `[dependencies]` are `mu-config` and `mu-model`
- **AND** the only ones in `[dev-dependencies]` are `mu-client` and `mu-proto`
- **AND** `crates/mu-model/Cargo.toml` does not name `mu-tui`
