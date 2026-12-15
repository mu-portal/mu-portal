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

#### Scenario: A scan or a docs check in the wrong place fails
- **GIVEN** a `hk.pkl` with the `gitleaks` builtin only in the top-level steps, or in the `pre-commit` hook with no scan `staged`, or with the `docs:check` step outside the `pre-push` hook
- **WHEN** the test of the repository configuration reads it
- **THEN** the test reports the gap

#### Scenario: The explicit hook keeps the top-level steps
- **WHEN** a contributor runs `hk run pre-commit --all --plan`
- **THEN** the plan holds the top-level steps `fmt`, `specs` and `audit` beside the secret scan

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
- **AND** neither the step nor the job has `if` or `continue-on-error`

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
The repository SHALL provide a task, `client`, that runs the `build` task and then starts `target/local/mu client` with the arguments of the task. IF a server runs and `mu server status` reports the build `different`, THEN the task SHALL say on stderr that the server runs an older build and name the command that restarts it, and SHALL still start the client. The task SHALL NOT restart or stop a server.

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
- **GIVEN** the same script, with a stand-in whose `server status` prints `build:   same` or `build:   unknown`, or exits with status 3
- **WHEN** the script runs
- **THEN** it succeeds and says nothing on stderr

#### Scenario: The arguments reach the client
- **GIVEN** the same script and a stand-in
- **WHEN** the script runs with the arguments `a b` and `--flag`
- **THEN** the stand-in gets `client`, `a b` and `--flag` as three arguments, after `server status`

### Requirement: The OpenSpec rules point to the pages that own them
The `design` rules in `openspec/config.yaml` SHALL hold one rule for a change to the format of stored data, which names the page on stored data, one for a planned part of the target architecture, which names the diagram page, and one for telemetry, which names the telemetry decision page. The seam rule SHALL ask for two shipped implementations.

#### Scenario: The design rules name the pages
- **WHEN** a reviewer reads the `rules.design` list in `openspec/config.yaml`
- **THEN** one rule holds the text `stored data` and the text `contributing/stored-data`
- **AND** one rule holds the text `target architecture` and the text `contributing/diagrams`
- **AND** one rule holds the text `entry point` and the text `decisions/telemetry`
- **AND** the rule that holds `contract tests` also holds `two shipped implementations`

#### Scenario: The pages exist
- **WHEN** a reviewer lists the documentation pages
- **THEN** `contributing/stored-data.md`, `contributing/diagrams.md`, `contributing/openspec.md`, `decisions/telemetry.md` and `architecture/target.mdx` exist under `docs/src/content/docs/`

### Requirement: The OpenSpec context and apply guidance point to the pages
The `context` of `openspec/config.yaml` SHALL say that one server serves several surfaces and that the Mac app and the client core are planned, and name the target architecture page. It SHALL name the page on stored data for safety. The `apply` guidance SHALL name `changie new`, the label `kind:change`, the sub-issue of the phase plan and the OpenSpec page.

#### Scenario: The context names the direction and the safety page
- **WHEN** a reviewer reads the `context` of `openspec/config.yaml`
- **THEN** it holds the texts `surfaces`, `client core` and `architecture/target`
- **AND** it holds the texts `made-up names` and `contributing/stored-data`

#### Scenario: The apply guidance names the note and the plan
- **WHEN** a reviewer reads the `operations.apply.guidance` list in `openspec/config.yaml`
- **THEN** it holds `changie new`, `kind:change`, `sub-issue` and `contributing/openspec`

### Requirement: The pages state the agreed rules
The page on stored data SHALL state who writes stored data, that no password goes into a file, the made-up names, the migration rule and the planned run of a migration, with no verb names. The diagram page SHALL state the rule for planned parts. The workspace page SHALL state the trait rule. The build page SHALL document the `client` task. The telemetry decision page SHALL state the rule for new code.

#### Scenario: A reader finds the migration rule
- **WHEN** a reader opens the page on stored data
- **THEN** it says that a change to the format of stored data from version 0.1.0 names the migration, the library, the copy of the journal and a test with old data, and that no downgrade is supported
- **AND** it says that `mu doctor` is planned to find the state and run the pending migrations in its fix mode, and that the migrations get a verb of their own, and names no verb

#### Scenario: A reader finds the other rules
- **WHEN** a reader opens the diagram page, the workspace page, the build page and the telemetry decision page
- **THEN** they state the rule for planned parts, the trait rule, the `client` task with its warning about an older server, and the rule for spans and metrics of new code
