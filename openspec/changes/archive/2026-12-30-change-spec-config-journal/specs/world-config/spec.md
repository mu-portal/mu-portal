# Spec Delta

## ADDED Requirements

### Requirement: A link to nothing under scripts counts by its name
A link to nothing is a symbolic link to a path that does not exist. IF the name of a link to nothing under `scripts` starts with `.`, or does not end in `.lua` in any case, THEN the server SHALL ignore the link, also in the place of the directory of a layer. IF the link has another name, THEN the configuration SHALL have an error that names the link.

#### Scenario: A link to nothing in the place of a layer directory
- **GIVEN** a directory `<dir>` with the world `alpha/aria`, and one of the paths `scripts/global`, `scripts/games` and `scripts/games/alpha` in it is a symbolic link to a path that does not exist
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/aria`, stderr is empty, and the exit status is 0

#### Scenario: The lock file of an editor
- **GIVEN** a directory `<dir>` with the world `alpha/aria`, and `scripts/global/.#a.lua` in it is a symbolic link to a path that does not exist
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the line `alpha/aria`, stderr is empty, and the exit status is 0

#### Scenario: A link to nothing with the name of a Lua file
- **GIVEN** a directory `<dir>` with the world `alpha/aria`, and `scripts/global/b.lua` in it is a symbolic link to a path that does not exist
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `scripts/global/b.lua`, and the exit status is 1

## MODIFIED Requirements

### Requirement: Each character file makes one world
Each character file SHALL make the world `<game>/<character>`, and its game SHALL be `games/<game>.toml`. A file name that is not a part of a world name SHALL be an error that names the file. So SHALL a character with no game file, and any other file that ends in `.toml`. So SHALL an entry that cannot be read, such as a link to nothing. This rule does not cover a link to nothing under `scripts`, which counts by its name.

#### Scenario: Worlds from character files
- **GIVEN** a directory with `games/alpha.toml`, `games/beta.toml`, `characters/alpha/aria.toml`, `characters/alpha/ann.toml` and `characters/beta/bryn.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout holds the lines `alpha/ann`, `alpha/aria` and `beta/bryn`, in that order

#### Scenario: A character with no game
- **GIVEN** a directory with `characters/gamma/gil.toml` and no `games/gamma.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `characters/gamma/gil.toml` and `games/gamma.toml`
- **AND** the exit status is 1

#### Scenario: A file name outside the id rule
- **GIVEN** a directory with `games/Beta.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/Beta.toml`
- **AND** the exit status is 1

#### Scenario: A stray file
- **GIVEN** `<dir>` holds `worlds.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr contains `worlds.toml`
- **AND** the exit status is 1

#### Scenario: A stray character file
- **GIVEN** `<dir>` holds `characters/alpha.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr contains `characters/alpha.toml`
- **AND** the exit status is 1

#### Scenario: A stray game file
- **GIVEN** `<dir>` holds `games/old/alpha.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr contains `games/old/alpha.toml`
- **AND** the exit status is 1

#### Scenario: A stray file under a character
- **GIVEN** `<dir>` holds `characters/alpha/aria/x.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr contains `characters/alpha/aria/x.toml`
- **AND** the exit status is 1

#### Scenario: A link to nothing
- **GIVEN** `games/beta` is a symbolic link to a path that does not exist
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/beta`
- **AND** the exit status is 1

## RENAMED Requirements

- FROM: `### Requirement: The tables and arrays of a layer`
- TO: `### Requirement: The tables of a layer`
