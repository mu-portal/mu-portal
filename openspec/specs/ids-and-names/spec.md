# ids-and-names Specification

## Purpose

Defines the words that mu uses for an id and for a name. An id comes from the system and never changes. A name comes from a person, and the person can change it.

## Requirements

### Requirement: mu says name for a name that a person chose
In each help text, each notice and each error that mu prints, mu SHALL say `name` for the name of a world, of a block, of a line rule and of a script. Such a text SHALL NOT say `id` for one of these names. No entry of the command registry SHALL hold the word `id` in its help text or in the word of its argument. The help of no verb under `mu world` and `mu layout` SHALL hold the word `id`, in any case of its letters.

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
- **GIVEN** `global.toml` sets `disable.rules = ["mux-whisper"]`, and no built-in type holds a rule with that name
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr holds `no built-in type has an entry of this kind with the name mux-whisper`
- **AND** the exit status is 1

#### Scenario: A rename to a name that the journal knows
- **GIVEN** a server with `--journal-file <dir>/j.db`, the world `alpha/bryn` recorded an event, and the user then removed `alpha/bryn`
- **AND** the world `alpha/aria` is disconnected
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr holds `the journal holds the history of an earlier world with this name, so no world can take the name`
- **AND** the exit status is 1

#### Scenario: The help of the rename of a world
- **WHEN** the user runs `mu world rename --help`
- **THEN** stdout holds `The new name of the world`

#### Scenario: The help of the verbs for a world and for a layout
- **WHEN** the user runs each verb under `mu world` and under `mu layout` with `--help`
- **THEN** no help holds the word `id`, in any case of its letters

#### Scenario: The help texts of the registry
- **WHEN** the client lists each entry of the command registry with its help text and the word of its argument
- **THEN** no help text and no word of an argument holds the word `id`

#### Scenario: A block-rename with no new name
- **GIVEN** a client with the built-in layout
- **WHEN** the user runs `/block-rename main`
- **THEN** a notice holds `/block-rename needs the name of a block and a new name`

### Requirement: The API says name for a name that a person chose
The message `World` of the API SHALL hold the name of the world in the field `name`. The messages `OutputChange`, `SizeChange` and `DescribedBlock` SHALL each hold the name of their block in the field `name`. The message `DescribedBlock` SHALL hold the kind of the block in the field `kind`.

#### Scenario: The name of a world in the list of the worlds
- **GIVEN** a server with the one world `alpha/aria`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds one world, and its field `name` holds `alpha/aria`

#### Scenario: The name and the kind of a block of a layout
- **GIVEN** a server with the built-in layout `default`
- **WHEN** a client calls `DescribeLayout` with the name `default`, the width 80 and the height 24
- **THEN** one entry of the reply holds `main` in its field `name` and `output` in its field `kind`
