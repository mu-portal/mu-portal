# Spec Delta

## MODIFIED Requirements

### Requirement: CI runs the live tests for the changes that can break them
A workflow apart from `ci.yml` SHALL run the `test:games` task on Linux. It SHALL run for a pull request that changes a file that the live tests depend on. The scenarios list these files. It SHALL also run once a week, and a contributor SHALL be able to start it by hand. The ruleset of `main` SHALL NOT require it.

#### Scenario: The triggers of the games workflow
- **WHEN** a reader reads `.github/workflows/games.yml`
- **THEN** it runs on a pull request that changes one of these paths: the game images, the telnet code of `mu-core`, the built-in world types and the recipe of the server
- **AND** the same holds for the session, the connection, the transport, the portal, the resolver and the name finder of `mu-core`, the names of players of `mu-config`, `Cargo.lock`, the live test file, `mise.toml`, `.config/nextest.toml` and the workflow itself
- **AND** it has a weekly schedule and a start by hand
- **AND** each path in its list names a file or a directory of the repository

#### Scenario: The games workflow runs one task on Linux
- **WHEN** a reader lists the jobs and the `run` steps of `.github/workflows/games.yml`
- **THEN** each job runs on Linux, and its one `run` step is `mise run test:games`

#### Scenario: The games workflow blocks no merge
- **WHEN** a reader reads the required checks of `.github/rulesets/main.json`
- **THEN** no required check is the name of a job of `.github/workflows/games.yml`
