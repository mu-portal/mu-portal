# developer-workflow Specification

## Purpose
Defines how a contributor and CI install the project tools and run the project checks. Both use one tool list and one command list.

## Requirements

### Requirement: One task runs every check
The repository SHALL provide one task, `check`, that runs every check of the Rust workspace: formatting, lints, tests, documentation and dependency policy. A lint warning and a documentation warning SHALL each fail their task. The tests SHALL include the doc tests.

#### Scenario: The check task runs each check
- **WHEN** a reader lists the tasks that the `check` task depends on in `mise.toml`
- **THEN** the list holds `fmt`, `lint`, `test`, `doc` and `deny`

#### Scenario: A warning fails the lint task and the doc task
- **WHEN** a reader reads the `lint` task and the `doc` task in `mise.toml`
- **THEN** the `lint` task gives Clippy the arguments `-D warnings` and turns on every feature
- **AND** the `doc` task sets `RUSTDOCFLAGS` to `-D warnings`

#### Scenario: The test task runs the doc tests
- **WHEN** a reader reads the `test` task in `mise.toml`
- **THEN** the task holds a `cargo nextest run` command for the workspace
- **AND** the task holds a `cargo test` command with `--doc`

### Requirement: Dependency policy
The repository SHALL hold the dependency policy in `deny.toml`, and the `check` task SHALL run it. The policy SHALL allow no copyleft license. The policy SHALL apply to a crate that cannot be published and to a dependency behind an optional feature. The policy SHALL refuse a wildcard dependency, an unknown source and an allowed source that no crate uses.

#### Scenario: The policy file holds the policy
- **WHEN** a reader reads `deny.toml`
- **THEN** the allowed list holds at least one license and no license of the GPL, AGPL, LGPL or SSPL families
- **AND** the option that ignores a private crate is off
- **AND** the dependency tree is read with all features on
- **AND** a wildcard dependency, an unknown registry, an unknown git source and an allowed source that no crate uses are each denied

### Requirement: Pull request titles are conventional commits
The repository SHALL provide a task, `lint:pr-title`, that checks a pull request title against the Conventional Commits format. The task SHALL give the title to the check in a file, so that no title is read as an option. The CI workflow SHALL run the task for each pull request, and again after an edit of the title.

#### Scenario: The title reaches the check as a file
- **WHEN** a reader reads the `lint:pr-title` task in `mise.toml`
- **THEN** the task writes the `PR_TITLE` variable to a file
- **AND** the task gives that file to the conventional commit check, and not the title

#### Scenario: CI checks the title of each pull request
- **WHEN** a reader reads `.github/workflows/ci.yml`
- **THEN** one step runs `mise run lint:pr-title` with the title of the pull request in the `PR_TITLE` variable
- **AND** the workflow runs for the `edited` event of a pull request

### Requirement: CI runs the tasks
Each command step of each workflow in `.github/workflows/` SHALL be one `mise` task that `mise.toml` defines. A workflow SHALL NOT state a check command that a task already holds. A workflow SHALL NOT state the release of a tool that a pin file holds. The workflow `release.yml` is the one exception, because `dist` generates it.

#### Scenario: Workflow steps
- **WHEN** a reader lists the `run` steps of each workflow in `.github/workflows/`, except `release.yml`
- **THEN** each step is exactly `mise run` and one task name
- **AND** `mise.toml` defines that task

#### Scenario: No tool release in the workflow
- **WHEN** a reader searches each workflow in `.github/workflows/`, except `release.yml`, for the release of each tool in `mise.toml` and for the Rust release in `rust-toolchain.toml`
- **THEN** the search finds none of them, in the full form or in the form with no patch number
- **AND** a release that is part of a longer number does not count as a match

#### Scenario: CI runs the tests with a slow connect
- **WHEN** a reader reads the job `rust` in `.github/workflows/ci.yml` and the task `test:slow-connect` in `mise.toml`
- **THEN** the matrix of the job holds one entry for the slow connect beside the entry of each system, and that entry runs on `ubuntu-latest`
- **AND** one step of the job runs `mise run test:slow-connect`, and only in that entry
- **AND** that entry runs neither `mise run check` nor `mise run build`
- **AND** no step of the job removes the build output, because no entry makes two builds
- **AND** the entry of the slow connect sets another value for a key that the entry of each system holds, so it is a job of its own and not a part of the Linux entry
- **AND** the task runs the tests of `mu-cli` with the feature `slow-connect` of `mu-server`
- **AND** with that feature, each connect of the server to a game that succeeds takes 100 ms longer. The feature delays only the connect step, not the login and not a reload of the scripts

#### Scenario: One entry saves the Rust cache of GitHub
- **WHEN** a reader reads the step of `Swatinem/rust-cache` in the job `rust` in `.github/workflows/ci.yml`
- **THEN** the step saves the cache only in the entry of a system
- **AND** the entry of the slow connect reads that cache and does not save it

### Requirement: Production code includes no spike file
No Rust file in `crates/` SHALL include a file from `spikes/` at build time.

#### Scenario: No include of a spike file
- **WHEN** a reader searches each Rust file of a member crate of the main workspace for the macros `include!`, `include_str!` and `include_bytes!`, also inside the body of another macro, and for each attribute that sets `path`, also inside `cfg_attr`
- **THEN** no joined string argument of a match has `spikes` as a path component
- **AND** a file that cannot be read as Rust tokens is reported, not skipped

### Requirement: The design rule sends a spike change to the spikes page
The `design` rules in `openspec/config.yaml` SHALL hold one rule for a change that builds on a spike. The rule SHALL send the design to the part "Using a spike" of the spikes page.

#### Scenario: The design rules name the spikes page
- **WHEN** a reader reads the `rules.design` list in `openspec/config.yaml`
- **THEN** one rule holds both the text `builds on a spike` and the text `Using a spike`

### Requirement: The binary does not assemble the engine
The Rust source of `mu-cli` SHALL name no part of the recipe for a world. It SHALL name no part of the engine that the server host builds. The recipe parts are the TCP transport, the telnet framer, the telnet settings, the quiet login moment and the secret source of a world. The engine parts are the memory journal, the journal of the server and the `Portal`. The test of the source rules SHALL read each Rust file of `mu-cli` as tokens, so a comment or a string does not count.

#### Scenario: The source of the repository passes
- **GIVEN** the Rust files under `crates/mu-cli/src` of the repository
- **WHEN** the test of the source rules runs
- **THEN** it reports no hit of this rule

#### Scenario: A file that names a part of the recipe fails
- **GIVEN** a Rust file of `mu-cli` whose code names the telnet framer
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names the file, the line and the name

#### Scenario: A comment or a string does not count
- **GIVEN** a Rust file of `mu-cli` that names the `Portal` only in a comment and in a string
- **WHEN** the test of the source rules scans it
- **THEN** the test reports no hit of this rule

#### Scenario: A path to a part counts
- **GIVEN** a Rust file of `mu-cli` whose code names the memory journal by its full path through `mu_core`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names the file and the line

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
- **THEN** one step runs `mise run build`, and it runs in the entry of each system: on Linux, and on macOS where the requirement "The Rust check runs on macOS only where the platform can matter" asks for it
- **AND** the step has no `if` but the condition that leaves out the entry of the slow connect, and the job has no `if` but the condition on the output of the job `affected`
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

### Requirement: The build task signs mu on macOS
WHERE the host is macOS and a signing identity is at hand, the `build` task SHALL sign the copy before it puts it in place. The signing identifier SHALL be `io.github.mu-portal.mu-portal`, whatever the name of the binary is. The designated requirement SHALL be the default of `codesign`. The signature SHALL turn on the hardened runtime with no entitlement, so that another program cannot load its own code into the signed `mu`. The signature SHALL need no network.

#### Scenario: The signing command
- **GIVEN** the script of the `build` task in `mise.toml`, with the stand-ins
- **WHEN** the script runs as on a Mac with one identity
- **THEN** it calls `codesign` one time, for the copy, with `--force`, `--sign`, `--identifier io.github.mu-portal.mu-portal`, `--options runtime` and `--timestamp=none`
- **AND** the call has no other option, so it has no requirement and no entitlement

### Requirement: The checks sign nothing
The tasks `check` and `test` SHALL run no signing command and SHALL NOT depend on the `build` task. So a check never uses the signing key of a person.

#### Scenario: The check tasks hold no signature
- **WHEN** a reader reads the `check` task and each task that it depends on in `mise.toml`
- **THEN** no command of them runs `codesign` or `mise`
- **AND** none of them depends on the `build` task or runs it

### Requirement: The documentation covers the signed build
The documentation SHALL tell how to make a signed build and where it is, how to set up the signing identity, and which builds share their Keychain items. It SHALL tell what to do with an item that an unsigned build made. A decision page SHALL record the signing identifier, the kind of the certificate and the hardened runtime, with the reason for each.

#### Scenario: A contributor sets up the signature
- **WHEN** a contributor with a certificate reads the contributing page "Build and test"
- **THEN** the page names `mise run build`, `target/local/mu` and `MU_SIGN_IDENTITY`
- **AND** it tells what the task does with no identity, that each signed build can read the Keychain items of mu, and what "Always Allow" permits

#### Scenario: A user has an item of an unsigned build
- **WHEN** a user whose new build cannot read an old item reads the guide "Secrets and passwords"
- **THEN** the guide tells the user to delete the old item first, and then to set the value again
- **AND** it tells that the next signed build can read the new item

#### Scenario: A reader looks for the decision
- **WHEN** a reader opens the decision page on the code signature
- **THEN** the page names `io.github.mu-portal.mu-portal`, Developer ID Application and the hardened runtime, and gives the reason for each
- **AND** it says that the released builds use the same three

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

### Requirement: The documentation states the rules of the notes
The Contributing pages, `AGENTS.md` and the pull request template SHALL state when a pull request needs a note. A Contributing page SHALL state the version policy and the release steps.

#### Scenario: A contributor finds the rules
- **WHEN** a reader opens the Contributing page of the changelog
- **THEN** it states the notes, the checks, the versions and the release steps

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

### Requirement: The sub-models of the terminal client keep their fields private
No struct in a Rust file of the folders `crates/mu-tui/src/model` and `crates/mu-model/src/state` SHALL have a field with the word `pub` in any form. Each folder holds one file for each sub-model. The sub-models of `mu-tui` are the panes, the editors, the keys, the late answers of the probe, the edits and the album of the pictures. The sub-models of `mu-model` are the session, the layouts, the notices, the lines and the pictures. The test of the source rules SHALL read each file as tokens.

#### Scenario: The sub-models keep the rule
- **GIVEN** the Rust files of the two folders in the repository, where each folder holds the file of each of its sub-models
- **WHEN** the test of the source rules runs
- **THEN** it reports no hit of this rule

#### Scenario: An open field is reported
- **GIVEN** the text `pub(crate) struct Session { pub(crate) focus: Option<usize> }` as the file `src/state/session.rs` of `mu-model`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names the file, the line and `focus`

#### Scenario: An open field of a tuple struct is reported
- **GIVEN** the text `pub struct PaneId(pub(crate) usize);` as the file `src/model/panes.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names the file and `PaneId`

#### Scenario: An open method passes
- **GIVEN** the text `struct Keys { waiting: Vec<Step> } impl Keys { pub(crate) fn disarm(&mut self) {} }` as the file `src/model/keys.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports no hit of this rule

### Requirement: The terminal client changes its model without the view
The Rust source of `mu-tui` SHALL name the module `view` only in `src/run.rs` and `src/lib.rs`. The test of the source rules SHALL read each other Rust file under `crates/mu-tui/src` as tokens, so a comment or a string does not count.

#### Scenario: The source of mu-tui keeps the rule
- **GIVEN** the Rust files under `crates/mu-tui/src` of the repository
- **WHEN** the test of the source rules runs
- **THEN** it reports no hit of this rule

#### Scenario: A path to the view is reported
- **GIVEN** the text `fn f() { crate::view::solved_now(model); }` as the file `src/update.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names the file, the line and `crate::view`

#### Scenario: The view in a group of imports is reported
- **GIVEN** the text `use crate::{model::Model, view::front};` as the file `src/update.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names `crate::view`

#### Scenario: A path from a parent module is reported
- **GIVEN** the text `fn f() { super::super::view::front(m); }` as the file `src/model/keys.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit of this rule that names `view`

#### Scenario: Another name for the view is reported
- **GIVEN** the text `use crate::{view as v};` as the file `src/update.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports a hit that names `crate::view`

#### Scenario: The event loop names the view
- **GIVEN** the text `use crate::view::view;` as the file `src/run.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports no hit of this rule

#### Scenario: A variable with the name of the view passes
- **GIVEN** the text `fn f() { let view = open.view(); }` as the file `src/update.rs` of `mu-tui`
- **WHEN** the test of the source rules scans it
- **THEN** the test reports no hit of this rule

### Requirement: The Rust job has no skipped file
The job `rust` SHALL check out the repository without the files under the skipped paths. So a Rust test that opens a skipped file by its path fails in that job.

#### Scenario: The checkout leaves the skipped paths out
- **WHEN** a reader reads the checkout step of the job `rust`
- **THEN** its sparse checkout takes each file and then leaves out each skipped path, and it holds no other pattern
- **AND** the cone mode is off

### Requirement: Each commit on main keeps its own check
WHILE the CI workflow checks a commit of `main`, a later push SHALL NOT cancel that run and SHALL NOT take its place. WHEN a pull request gets a new commit, the workflow SHALL cancel the older run of that pull request.

#### Scenario: The run of a push has a group of its own
- **WHEN** a reader reads the concurrency group in `.github/workflows/ci.yml`
- **THEN** for a push the group holds the commit of the push, so no two commits share a group
- **AND** for a pull request the group holds its ref, and a new run cancels the run in progress, except a run for an edit that keeps the base branch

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

### Requirement: A push of the default keys checks the documentation
WHEN a push adds or edits the file of the default keys, the hook before a push SHALL call the `docs:check` task.

#### Scenario: The docs step of the push hook names the file
- **WHEN** a reader reads the step of the `pre-push` hook in `hk.pkl` that calls `mise run docs:check`
- **THEN** its globs hold the path of the file of the default keys, beside `docs/` and `architecture/`

### Requirement: One list of paths has no exceptions
The repository SHALL hold one list of the paths that cannot break the Rust check, the skipped paths: `openspec/`, `architecture/`, `docs/`, `.changes/`, `scripts/`, `packaging/`, `.github/rulesets/`, each workflow except `ci.yml`, each file whose name ends in `.md`, and the files `.github/zizmor.yml`, `hk.pkl`, `renovate.json`, `dist-workspace.toml`, `.changie.yaml` and `pytest.toml`. The list SHALL have no exceptions. The CI workflow and the hook before a push SHALL each hold the same list.

#### Scenario: The copies of the list are equal
- **WHEN** a reader compares `skippedPaths` in `hk.pkl` with the filter `rust` of the job `affected` and with the sparse checkout of the job `rust`, both in `.github/workflows/ci.yml`
- **THEN** `skippedPaths` holds `openspec/**`, `architecture/**`, `docs/**`, `.changes/**`, `scripts/**`, `packaging/**`, `.github/rulesets/**`, `.github/workflows/games*.yml`, `.github/workflows/release*.yml`, `.github/workflows/site.yml`, `.github/zizmor.yml`, `hk.pkl`, `renovate.json`, `dist-workspace.toml`, `.changie.yaml`, `pytest.toml` and `**/*.md`, and no other pattern
- **AND** the filter holds `**` and then each of these patterns with `!` in front, and no other pattern
- **AND** the sparse checkout holds `/*` and then each of these patterns with `!` in front, and no other pattern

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

### Requirement: An edit of a pull request keeps the run in progress
WHEN a pull request is edited and its base branch stays the same, the CI workflow SHALL NOT cancel the run in progress. WHEN a commit is pushed to the pull request, or its base branch changes, the workflow SHALL cancel the run in progress.

#### Scenario: The workflow states when it cancels
- **WHEN** a reader reads the concurrency of `.github/workflows/ci.yml`
- **THEN** it cancels the run in progress for each event except `edited`
- **AND** it also cancels for an `edited` event that changes the base branch

### Requirement: An edit reuses a passed Rust result
WHEN a pull request is edited, its base branch stays the same, the newest result of each entry of the job `rust` that ran for the head commit passed, macOS ran if the pull request needs it, and no doubt of the requirement "A doubt runs the Rust check" holds, the job `affected` SHALL answer that the job `rust` does not run.

#### Scenario: Each system passed
- **GIVEN** a commit whose job `rust` passed on each system and in the entry of the slow connect
- **WHEN** the check of the earlier result runs for that commit
- **THEN** it answers that the commit passed

#### Scenario: Only Linux ran, and macOS is not needed
- **GIVEN** a commit whose job `rust` ran on Linux only and passed, and a pull request that does not need macOS
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit passed

#### Scenario: A later run skipped the job
- **GIVEN** a commit whose job `rust` passed, and a later run that skipped the job
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit passed

#### Scenario: Only an edit asks for the earlier result
- **WHEN** a reader reads the job `affected` in `.github/workflows/ci.yml`
- **THEN** the step that asks for the earlier result runs only for an `edited` event with the same base branch

### Requirement: A doubt runs the Rust check
IF an edit asks for the earlier results and they do not prove that the Rust check passed, THEN the changed files SHALL decide if the job `rust` runs, and it SHALL then run on both systems. They do not prove it after a missing result, a missing macOS result that the pull request needs, a Rust check that failed in the newest attempt of any run, a newer run that was cancelled, a newer Rust check that still runs, an answer that is incomplete or not readable, or when a person runs the run again.

#### Scenario: One system failed
- **GIVEN** a commit whose job `rust` failed on one system
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit did not pass

#### Scenario: The run with a slow connect failed
- **GIVEN** a commit whose job `rust` passed on each system, and failed in the entry of the slow connect
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit did not pass

#### Scenario: macOS is needed and did not run
- **GIVEN** a commit whose job `rust` ran on Linux only and passed, and a pull request that needs macOS, for example after an edit that asks for it
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit did not pass

#### Scenario: A doubt runs both systems
- **WHEN** a reader reads the output of the job `affected` that says if macOS is needed
- **THEN** the output is true if the check of the earlier result answered that the commit did not pass
- **AND** so an edit that takes back a request for macOS does not hide a macOS job that failed or was cancelled for that commit

#### Scenario: A failure in another run of the commit
- **GIVEN** a commit with a failed Rust check in one run and a passed one in a newer run
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit did not pass

#### Scenario: A newer run was cancelled before its decision
- **GIVEN** a commit whose job `rust` passed, and a newer run whose job `affected` was cancelled
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit did not pass

#### Scenario: A newer run was cancelled while it waited
- **GIVEN** a commit whose job `rust` passed, and a newer run that was cancelled before any of its jobs started
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit did not pass

#### Scenario: A person runs the run again
- **GIVEN** a second attempt of the run that asks
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit did not pass

#### Scenario: No run decided yet
- **GIVEN** a commit with no result of the job `rust`
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit did not pass

#### Scenario: GitHub does not answer
- **GIVEN** a request for the check runs that fails or that lists only a part of them
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit did not pass, and it prints the reason

#### Scenario: The run that asks does not count
- **GIVEN** a commit that passed, and the running job `affected` of the run that asks
- **WHEN** the check of the earlier result runs
- **THEN** it answers that the commit passed

### Requirement: The Rust check runs on macOS only where the platform can matter
WHEN a pull request or a push to `main` starts the job `rust` and no file that it changes can differ by platform, the CI workflow SHALL run the job on Linux only. For each other pull request and push, and for each decision that is uncertain, the workflow SHALL run the job on Linux and on macOS.

#### Scenario: Rust files with no platform condition
- **GIVEN** a pull request, or a push to `main`, that changes only Rust files under `crates/`, and each file holds no line that names a property of the target, such as `target_os`, `cfg(unix)` or `consts::OS`, before and after
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is not needed

#### Scenario: A Rust file with a platform condition
- **GIVEN** a pull request, or a push to `main`, that changes a Rust file under `crates/` whose text names an operating system, a vendor, a family, an architecture, an environment, a feature or an atomic size of the target, such as `target_os`, `cfg(unix)` or `consts::OS`
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is needed, and it names the file

#### Scenario: A platform condition that the pull request removes
- **GIVEN** a pull request, or a push to `main`, that deletes the last line of a Rust file under `crates/` that names a property of the target, such as `cfg(unix)`, or that deletes such a file
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is needed

#### Scenario: A build file
- **GIVEN** a pull request, or a push to `main`, that changes a `Cargo.toml`, a `build.rs` or a file in the folder `build/` of a crate under `crates/`
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is needed, and it names the file

#### Scenario: A file outside the known folders
- **GIVEN** a pull request, or a push to `main`, that changes `mise.toml`, `.github/workflows/ci.yml` or a new file `example.toml` in the root
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is needed, and it names the file

#### Scenario: An uncertain answer
- **GIVEN** a pull request, or a push to `main`, with no known base commit (for a push, the commit that `main` had before it), no readable list of its changed files, or a git command that fails
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is needed, and it prints the reason

#### Scenario: The job rust follows the decision about the systems
- **WHEN** a reader reads the matrix of the job `rust` in `.github/workflows/ci.yml`
- **THEN** it holds Linux and macOS, and it holds Linux only if the job `affected` answered that macOS is not needed
- **AND** a missing answer gives both systems
- **AND** the job has no condition for one system, so a system that is not needed has no skipped job

#### Scenario: A push of only files with no platform difference
- **GIVEN** `main` at a commit, and one push of one commit that changes only `crates/mu-tui/src/lib.rs`, which holds no line that names a property of the target, such as `target_os`, `cfg(unix)` or `consts::OS`, before and after
- **WHEN** CI runs for the push
- **THEN** the job `rust` runs on Linux only: the run has the job `rust (ubuntu-latest)` and no job `rust (macos-latest)`
- **AND** the check `ci-ok` passes if every other job of the workflow succeeded

#### Scenario: A push of several commits
- **GIVEN** `main` at the commit A, and one push that adds the commit B, which changes `mise.toml`, and then the commit C, which changes only `crates/mu-tui/src/lib.rs`, which holds no line that names a property of the target, such as `target_os`, `cfg(unix)` or `consts::OS`
- **WHEN** CI runs for the push
- **THEN** it compares A with C, so the job `rust` runs on Linux and on macOS
- **AND** the log of the job `affected` names `mise.toml` as the reason

### Requirement: A pull request can ask for the macOS check
WHEN the description of a pull request holds the line `Check on macOS: yes`, the check of the systems SHALL answer that macOS is needed, whatever files the pull request changes.

#### Scenario: The line is there
- **GIVEN** a pull request that changes only Rust files with no platform condition, with the line `Check on macOS: yes` in its description
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is needed, and it names the request as the reason
- **AND** a bullet or a quote mark before the line, another letter case, and text after `yes` change nothing

#### Scenario: The words inside another line
- **GIVEN** the same pull request, whose description holds these words only inside a sentence or inside a comment of one line
- **WHEN** the check of the systems runs
- **THEN** it answers that macOS is not needed

#### Scenario: The push of a merge does not read the line
- **GIVEN** a merged pull request with the line `Check on macOS: yes` in its description, whose only changed file is `crates/mu-tui/src/lib.rs`, which holds no line that names a property of the target, such as `target_os`, `cfg(unix)` or `consts::OS`
- **WHEN** CI runs for the push of the merge commit to `main`
- **THEN** the job `rust` runs on Linux only

### Requirement: The workflows are scanned for security faults

The task `lint:actions` SHALL scan each workflow in `.github/workflows/` with `zizmor`, and `mise.toml` SHALL pin `zizmor`. The scan SHALL need no network. Each finding that the project ignores SHALL have its reason beside it.

#### Scenario: The task scans the workflows

- **WHEN** a reader reads the task `lint:actions` in `mise.toml`
- **THEN** it runs `actionlint`, and `zizmor` with `--offline` on `.github/workflows/`
- **AND** `[tools]` pins `zizmor`
- **AND** each ignored finding, in the settings of `zizmor` or in a workflow, has a comment that gives the reason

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
