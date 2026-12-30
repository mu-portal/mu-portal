# live-games Specification

## Purpose

The live tests connect the engine to real games that run in containers. They show that a world of each Phase 1 family logs in, plays a short script and quits with no protocol error. The world uses the recipe of the server.

## Requirements

### Requirement: The repository holds an image of each Phase 1 game
The repository SHALL hold one Dockerfile for each of the families TinyMUX, AresMUSH and Evennia, in the tests of `mu-server`. Each base image SHALL carry a digest. The release of each game SHALL be an argument that Renovate reads: a release after a Renovate comment, or a commit of a branch that a `git-refs` custom manager of `renovate.json` reads. The TinyMUX image SHALL pin a commit of the TinyMUX `master` branch.

#### Scenario: Each family has its Dockerfile
- **WHEN** a reader lists the game directories in the tests of `mu-server`
- **THEN** the list is exactly `aresmush`, `evennia` and `tinymux`, and each one holds a `Dockerfile`

#### Scenario: Each pin is one that Renovate reads
- **WHEN** a reader reads each of the three Dockerfiles and `renovate.json`
- **THEN** each `FROM` line names an image with a tag and a `sha256` digest
- **AND** the argument that holds the release of the game follows a `# renovate:` comment that names its datasource and its package, or holds a commit of 40 hex digits that a `git-refs` custom manager of `renovate.json` reads in that Dockerfile

#### Scenario: The TinyMUX image follows master
- **WHEN** a reader reads `renovate.json`
- **THEN** one custom manager reads the TinyMUX Dockerfile of the live tests, with the datasource `git-refs`, the package `https://github.com/brazilofmux/tinymux` and the current value `master`

### Requirement: Renovate reads the game images
No pattern of `ignorePaths` in `renovate.json` SHALL match a Dockerfile of a game image. `renovate.json` SHALL say why it does not ignore `tests/` directories.

#### Scenario: No ignore pattern matches a game image
- **WHEN** a reader matches each pattern of `ignorePaths` in `renovate.json` against the path of each game Dockerfile
- **THEN** no pattern matches
- **AND** a list that holds `**/tests/**` matches each game Dockerfile

#### Scenario: The choice is stated next to the key
- **WHEN** a reader reads `renovate.json`
- **THEN** a `description` next to `ignorePaths` says that Renovate reads `tests/` directories for the game images

### Requirement: The live tests are off by default
Each live test SHALL be marked as ignored, with a reason that names Docker. The `test` task and the `check` task SHALL run no live test, so they need no Docker engine.

#### Scenario: Each live test is ignored
- **WHEN** a reader lists the test functions of the live test file
- **THEN** each one has an `ignore` attribute whose reason names Docker

#### Scenario: The check task needs no Docker
- **GIVEN** a host with no Docker engine
- **WHEN** the `test` task runs
- **THEN** it passes and reports each live test as skipped

### Requirement: One task runs the live tests
The repository SHALL provide a task, `test:games`, that runs only the ignored tests of the live test file. The task SHALL use a test profile whose bound for one test is 30 minutes.

#### Scenario: The task runs the ignored live tests
- **WHEN** a reader reads the task `test:games` in `mise.toml`
- **THEN** its one command runs the tests of the live test file of `mu-server` with the ignored tests only and the live profile

#### Scenario: The live profile has the longer bound
- **WHEN** a reader reads the live profile in `.config/nextest.toml`
- **THEN** a test of that profile ends after 30 minutes, and the default profile keeps its bound of 60 seconds

### Requirement: A live test fails when Docker is missing
If a live test cannot reach a Docker engine, or cannot build or start its game, the test SHALL fail and SHALL NOT pass. Its failure message SHALL name the family and the step that failed.

#### Scenario: No Docker engine
- **GIVEN** a host with no Docker engine
- **WHEN** the `test:games` task runs
- **THEN** each live test fails, and each failure message names its family and the build or the start of the game

### Requirement: A world of each family logs in to its game
For each family, the test SHALL resolve a world of the built-in world type of that family. The world SHALL have the address of the container and the default account of the game. The test SHALL connect the world through the recipe that the server uses. The world SHALL log in with the login template of its type. A line that names the start room SHALL prove the login, because a game shows that room only to a player who logged in.

#### Scenario: TinyMUX login
- **GIVEN** the TinyMUX game in its container, and a world of type `tinymux` with the account `wizard`
- **WHEN** the world connects
- **THEN** a login event comes within 60 seconds, and the game answers `look` with a line that names the start room of the game

#### Scenario: AresMUSH login
- **GIVEN** the AresMUSH game in its container, and a world of type `aresmush` with the account `Headwiz`
- **WHEN** the world connects and then sends `tos/agree`
- **THEN** a login event comes within 60 seconds, and the game answers `look` with a line that names the start room of the game

#### Scenario: Evennia login
- **GIVEN** the Evennia game in its container, and a world of type `evennia` with the account `admin`
- **WHEN** the world connects
- **THEN** a login event comes within 60 seconds, and the game answers `look` with a line that names the start room of the game

#### Scenario: A refused login fails the test
- **GIVEN** a world of any family with a wrong password
- **WHEN** the world connects and sends `look`
- **THEN** no line names the start room within 60 seconds, and the test fails

### Requirement: A live session has no protocol error
From the connect to the end of the session, the engine SHALL report no telnet protocol error for any family.

#### Scenario: No telnet message in a session
- **WHEN** a live test of any family runs its script to the end
- **THEN** the events of the world hold no message from the side protocol `telnet`

### Requirement: The quit command ends the session
For each family, the quit command of the game SHALL end the session, and the world SHALL report the close by the game.

#### Scenario: The game closes after the quit
- **GIVEN** a world of any family that played its script
- **WHEN** the world sends `QUIT` on TinyMUX or `quit` on AresMUSH and Evennia
- **THEN** a disconnected event comes within 60 seconds, with the cause that the game closed the connection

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

### Requirement: The Build and test page tells how to run the live tests
The Build and test page SHALL name the task `test:games`, the need for a Docker engine and the games workflow. It SHALL say that Renovate reads `tests/` directories, and what to do with a fixture that holds a manifest.

#### Scenario: The page names the task and its needs
- **WHEN** a reader reads `docs/src/content/docs/contributing/build.md`
- **THEN** it names `mise run test:games`, a Docker engine and `.github/workflows/games.yml`

#### Scenario: The page states what Renovate reads
- **WHEN** a reader reads `docs/src/content/docs/contributing/build.md`
- **THEN** it says that Renovate reads `tests/` directories, and that a fixture with a manifest gets an entry in `ignorePaths`

### Requirement: The commands in their TinyMUX form reach each live game
For each family, the test SHALL send an emit, an `@emit`, a pose and a page in their TinyMUX form, through the scripts of the built-in type. The page SHALL go to the account of the world. Each line SHALL hold a text that no other line holds. For each line, a line from the game that does not hold the line as sent SHALL hold that text. AresMUSH refuses a page to the sender alone, so its check SHALL find the answer of the game to the page instead.

#### Scenario: The commands on TinyMUX
- **GIVEN** a world of type `tinymux` that logged in
- **WHEN** the world sends `emit` with a text, `@emit` with a second text, `:` with a third text, and `p wizard=:` with a fourth text
- **THEN** for each text, a line from the game holds it

#### Scenario: The commands on AresMUSH
- **GIVEN** a world of type `aresmush` that logged in
- **WHEN** the world sends `emit` with a text, `@emit` with a second text, `:` with a third text, and `p Headwiz,Headwiz=:` with a fourth text
- **THEN** for each of the first three texts, a line from the game holds it
- **AND** a line from the game holds `You can't PM just yourself.`

#### Scenario: The commands on Evennia
- **GIVEN** a world of type `evennia` that logged in
- **WHEN** the world sends `emit` with a text, `@emit` with a second text, `;'s` with a third text, `p admin=:` with a fourth text, `p admin=;'s` with a fifth text, `p ;'s` with a sixth text, and `w admin=` with a seventh text
- **THEN** for each of the first two texts, a line from the game holds it
- **AND** a line from the game holds `admin's` and the third text
- **AND** a line from the game holds `admin` and the fourth text
- **AND** a line from the game holds `admin 's` and the fifth text
- **AND** a line from the game holds `admin 's` and the sixth text
- **AND** a line from the game holds the seventh text

### Requirement: A line that a script refuses reaches no live game
WHEN the scripts of a built-in type refuse a line, the journal SHALL hold one echo event with the text of the refusal. No line from the game SHALL hold the text of the refused line, and the next line SHALL reach the game.

#### Scenario: A refused whisper on Evennia reaches no game
- **GIVEN** a world of type `evennia` that logged in
- **WHEN** the world sends `w admin=:` with a text, and then `:` with a second text
- **THEN** the journal holds one echo event with `Evennia has no pose in a whisper.`
- **AND** a line from the game holds the second text
- **AND** no line from the game before it holds the first text

### Requirement: Text reaches each game in UTF-8
The test SHALL send a line that holds ASCII text and the text `café ✓ 日本 😀` to each game, with a command that shows the line back. The line that comes back SHALL hold the same text, because each family reads and writes UTF-8.

#### Scenario: UTF-8 on each family
- **GIVEN** a world of type `tinymux`, `aresmush` or `evennia` that logged in
- **WHEN** the world sends the line with `think` on TinyMUX, `emit` on AresMUSH or `say` on Evennia
- **THEN** a line from the game holds `café ✓ 日本 😀`

### Requirement: A quote group reaches the live TinyMUX game
The live test of the family `tinymux` SHALL send one text that the quote values of the built-in type `tinymux` give for two lines: the prefix, the two lines after the escape, and a line feed between them. The first line SHALL hold each character of the escape table and a text that no other line holds. The second line SHALL hold a second such text. The game SHALL give back two lines, and each SHALL be equal to its line before the escape.

#### Scenario: Two lines with each escaped character
- **GIVEN** a world of type `tinymux` that logged in
- **WHEN** the world sends the text of a quote of the lines `50% \ [add(1,2)] {x}; (y) ^ $ ` with a first marker, and `second ` with a second marker
- **THEN** a line from the game is equal to the first line, and the next line from the game is equal to the second line

### Requirement: A quote group of the size limit comes back whole
The live test of the family `tinymux` SHALL send one text of a quote whose size is the `max_bytes` of the built-in type `tinymux`. Each line of the group SHALL come back from the game, and the last one SHALL NOT be cut.

#### Scenario: A group of the size of the limit
- **GIVEN** a world of type `tinymux` that logged in
- **WHEN** the world sends the text of a quote of lines of 70 letters, each with its number, and a last line of the length that makes the text exactly `max_bytes` bytes, with `%r` for each line feed
- **THEN** a line from the game is equal to each line of the group, the last one included
