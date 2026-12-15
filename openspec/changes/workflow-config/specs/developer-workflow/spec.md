## MODIFIED Requirements

### Requirement: Hooks call the tasks
The repository SHALL provide git hooks through `hk`. The steps before a commit SHALL call the `fmt` task, the `lint:actions` task, the `lint:changes` task, the `lint:specs` task and the `test:audit` task. The hook before a commit SHALL also scan the staged content for secrets. The hook before a push SHALL call the `check` task, and the `docs:check` task for a push that changes `docs/` or `architecture/`. The hook for a commit message SHALL hold the conventional commit check.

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

### Requirement: One task builds mu for use
The repository SHALL provide one task, `build`, that builds the `mu` binary and puts a copy at `target/local/mu`, on Linux and on macOS. IF a step of the task fails, THEN the task SHALL fail and SHALL keep the older file at that path. IF the binary that cargo built and the signing identity are the same as at the last placement, and `target/local/mu` is the file of that placement, THEN the task SHALL leave the file as it is and say so.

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
- **AND** neither the step nor the job has `if` or `continue-on-error`

#### Scenario: An unchanged build stays in place
- **GIVEN** the same script and stand-ins, after one run of the script
- **WHEN** the script runs again and `cargo` builds the same file
- **THEN** it calls `codesign` no more, and `target/local/mu` keeps its text and its modification time
- **AND** it says on stderr that `target/local/mu` is up to date

#### Scenario: A change places a new build
- **GIVEN** the same script and stand-ins, after one run of the script
- **WHEN** the script runs again and `cargo` builds another file, or `MU_SIGN_IDENTITY` names another identity, or `target/local/mu` was changed or deleted
- **THEN** it copies, signs and places the build again

## ADDED Requirements

### Requirement: The specs are validated
The repository SHALL provide a task, `lint:specs`, that validates every spec in `openspec/specs/` in strict mode, and not the changes. `mise.toml` SHALL pin the OpenSpec CLI. CI SHALL run the task.

#### Scenario: The task validates the specs
- **WHEN** a reader reads the `lint:specs` task in `mise.toml`
- **THEN** the task runs `openspec validate` with `--specs`, `--strict` and `--no-interactive`
- **AND** `[tools]` pins the npm package `@fission-ai/openspec`

#### Scenario: The specs of the repository pass
- **WHEN** the `lint:specs` task runs on the repository
- **THEN** it succeeds

### Requirement: The tests of the tracking audit run
The repository SHALL provide a task, `test:audit`, that runs the tests of the tracking audit skill with a Python release that `mise.toml` pins. CI SHALL run the task.

#### Scenario: The task runs the audit tests
- **WHEN** a reader reads the `test:audit` task in `mise.toml`
- **THEN** the task runs `python -m unittest` on `.agents/skills/tracking-audit`
- **AND** `[tools]` pins `python`

### Requirement: Secrets are scanned before a commit
The hook before a commit SHALL scan the staged content for secrets with `gitleaks`, and `mise.toml` SHALL pin `gitleaks`.

#### Scenario: The scanner is pinned
- **WHEN** a reader reads `[tools]` in `mise.toml`
- **THEN** it pins `gitleaks`

### Requirement: One task starts the client
The repository SHALL provide a task, `client`, that runs the `build` task and then starts `target/local/mu client` with the arguments of the task. IF a server runs and `mu server status` reports a different build, THEN the task SHALL say on stderr that the server runs an older build and name the command that restarts it, and SHALL still start the client. The task SHALL NOT restart or stop a server.

#### Scenario: The task builds and starts the client
- **WHEN** a reader reads the `client` task in `mise.toml`
- **THEN** it depends on the `build` task
- **AND** its last command is `target/local/mu client`

#### Scenario: A server of an older build
- **GIVEN** the script of the `client` task, with a stand-in for `target/local/mu` whose `server status` prints `build:   different`
- **WHEN** the script runs
- **THEN** stderr names `target/local/mu server restart`
- **AND** the stand-in gets no `server restart` and no `server stop`

#### Scenario: A server of the same build, or no server
- **GIVEN** the same script, with a stand-in whose `server status` prints `build:   same`, or exits with status 3
- **WHEN** the script runs
- **THEN** it succeeds and says nothing on stderr

### Requirement: The OpenSpec rules point to the pages that own them
The `design` rules in `openspec/config.yaml` SHALL hold one rule for a change to the format of stored data, which names the page on stored data, and one rule for a change that builds a planned part of the target architecture, which names the diagram page. The `apply` guidance SHALL name `changie new` and the label `kind:change`.

#### Scenario: The rules name the pages
- **WHEN** a reader reads `openspec/config.yaml`
- **THEN** one `rules.design` rule holds the text `stored data` and the text `contributing/stored-data`
- **AND** one `rules.design` rule holds the text `target architecture` and the text `contributing/diagrams`
- **AND** the `operations.apply.guidance` list holds `changie new` and `kind:change`

#### Scenario: The pages exist
- **WHEN** a reader lists `docs/src/content/docs/contributing/`
- **THEN** the files `stored-data.md` and `diagrams.md` exist
