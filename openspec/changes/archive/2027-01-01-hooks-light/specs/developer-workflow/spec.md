# Spec Delta

## ADDED Requirements

### Requirement: CI runs each check
For each pull request and each push to `main`, the CI workflow SHALL run these tasks with no condition: `lint:files`, `lint:actions`, `lint:changes`, `lint:release`, `lint:specs`, `test:audit` and `test:scripts` in the job `hooks`, and `docs:check` in the job `docs`.

#### Scenario: The jobs hold the checks
- **WHEN** a reader reads `.github/workflows/ci.yml`
- **THEN** the workflow runs for a pull request and for a push to `main`
- **AND** the job `hooks` has one step for each of the tasks `lint:files`, `lint:actions`, `lint:changes`, `lint:release`, `lint:specs`, `test:audit` and `test:scripts`
- **AND** the job `docs` has a step `mise run docs:check`
- **AND** neither job and none of these steps has a condition

#### Scenario: CI runs the tests of the configuration
- **WHEN** a reader compares the tasks `test:config` and `test:scripts` in `mise.toml`
- **THEN** each test file that `test:config` names is in the folder that `test:scripts` gives to `pytest`

### Requirement: Git hooks run only fast checks of a commit
The repository SHALL provide git hooks through `hk`. The hook before a commit SHALL run only the `fmt` task, a TOML check, a YAML syntax check, a search for merge conflict markers and a secret scan of the staged content. The repository SHALL provide no hook before a push. The hook for a commit message SHALL hold the conventional commit check.

#### Scenario: The hook file wires the tasks
- **WHEN** a reader reads `hk.pkl`
- **THEN** the top-level steps are `fmt`, `toml`, `yaml` and `merge-conflict`, and no other, and the step `fmt` calls `mise run fmt`
- **AND** the `pre-commit` hook adds the `gitleaks` builtin with the scan `staged`, and no other step
- **AND** the `commit-msg` hook holds the conventional commit check
- **AND** the file holds no `pre-push` hook

#### Scenario: The explicit hook keeps the top-level steps
- **WHEN** a contributor runs `hk run pre-commit --all --plan`
- **THEN** the plan holds the steps `fmt`, `toml`, `yaml`, `merge-conflict` and `secrets`, and no other

## MODIFIED Requirements

### Requirement: One list of paths has no exceptions
The repository SHALL hold one list of the paths that cannot break the Rust check, the skipped paths: `openspec/`, `architecture/`, `docs/`, `.changes/`, `scripts/`, `packaging/`, `.github/rulesets/`, each workflow except `ci.yml`, each file whose name ends in `.md`, and the files `.github/zizmor.yml`, `hk.pkl`, `renovate.json`, `dist-workspace.toml`, `.changie.yaml` and `pytest.toml`. It SHALL have no exceptions, and its two copies in the CI workflow SHALL be equal.

#### Scenario: The copies of the list are equal
- **WHEN** a reader compares the filter `rust` of the job `affected` with the sparse checkout of the job `rust`, both in `.github/workflows/ci.yml`
- **THEN** the filter holds `**`, then each of `openspec/**`, `architecture/**`, `docs/**`, `.changes/**`, `scripts/**`, `packaging/**`, `.github/rulesets/**`, `.github/workflows/games*.yml`, `.github/workflows/release*.yml`, `.github/workflows/site.yml`, `.github/zizmor.yml`, `hk.pkl`, `renovate.json`, `dist-workspace.toml`, `.changie.yaml`, `pytest.toml` and `**/*.md` with `!` in front, and no other pattern
- **AND** the sparse checkout holds `/*`, then the same patterns with `!` in front, and no other pattern

## REMOVED Requirements

### Requirement: A push of the default keys checks the documentation
**Reason**: The repository has no hook before a push any more.
**Migration**: CI runs `docs:check` for each pull request and each push to `main`. A contributor who changes the default keys runs `mise run docs:check`.

### Requirement: The push hook skips the Rust check for a push of only skipped paths
**Reason**: The repository has no hook before a push any more.
**Migration**: CI skips the Rust job for a change of only skipped paths, as before. A contributor runs the tests of what changed.

### Requirement: Git hooks call the tasks
**Reason**: The hooks call only one task now, and there is no hook before a push.
**Migration**: The requirement "Git hooks run only fast checks of a commit" takes its place. CI runs the other tasks.
