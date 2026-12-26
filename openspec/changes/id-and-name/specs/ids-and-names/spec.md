## Purpose

Defines the words that mu uses for an id and for a name. An id comes from the system and never changes. A name comes from a person, and the person can change it.

## ADDED Requirements

### Requirement: mu says name for a name that a person chose
In each help text, each notice and each error that mu prints, mu SHALL say `name` for the name of a world, of a block, of a line rule and of a script. Such a text SHALL NOT say `id` for one of these names. The help text of no entry of the command registry SHALL hold the word `id`.

#### Scenario: A text that is no name of a world
- **WHEN** the user runs `mu world rename alpha/aria Alpha/Bryn`
- **THEN** stderr holds `"Alpha/Bryn" is not a world name of the form <game>/<character>`
- **AND** the exit status is 2

#### Scenario: A world that the configuration does not hold
- **GIVEN** a configuration directory with the world `alpha/aria` and no other world
- **WHEN** the user runs `mu world show alpha/zed --config <dir>`
- **THEN** stderr holds `alpha/zed: no configured world has this name`
- **AND** the exit status is 1

#### Scenario: A block name that starts with a digit
- **GIVEN** `clients/layouts/mine.toml` holds the lines `output`, `editor below main` and `output as 9x right of main`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3` and `a name starts with a letter from a to z`

#### Scenario: A block name that an earlier line has
- **GIVEN** `clients/layouts/mine.toml` holds the lines `editor`, `output as main above editor` and `output as main at right`
- **WHEN** the user runs `mu layout plan-show mine`
- **THEN** stderr holds one line that contains `line 3` and `give this block its own name`

#### Scenario: A disabled rule that no built-in type holds
- **GIVEN** `global.toml` sets `disable.rules = ["nope"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr holds `no built-in type has an entry of this kind with the name nope`
- **AND** the exit status is 1

#### Scenario: The help of the rename of a world
- **WHEN** the user runs `mu world rename --help`
- **THEN** stdout holds `The new name of the world`
- **AND** stdout does not hold the word `id`

#### Scenario: The help texts of the registry
- **WHEN** the client lists each entry of the command registry with its help text
- **THEN** no help text holds the word `id`

#### Scenario: A block command with no argument
- **GIVEN** a client with the built-in layout
- **WHEN** the user runs `/block-rename` with no argument
- **THEN** a notice holds `/block-rename needs the name of a block and a new name`
