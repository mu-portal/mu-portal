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

## RENAMED Requirements

- FROM: `### Requirement: The tables and arrays of a layer`
- TO: `### Requirement: The tables of a layer`
