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

### Requirement: A world has an id from the system
The server SHALL give an id to each world that it loads. The id SHALL be a ULID, and its text form SHALL be 26 upper-case characters. No two worlds SHALL have the same id. The id of a world SHALL stay the same across a restart of the server, a rename of the world, and a removal of the world that an add with the same name follows.

#### Scenario: A world with no event has an id
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria`, which recorded no event
- **WHEN** a client calls `ListWorlds`
- **THEN** the field `id` of `alpha/aria` holds 26 characters of the Crockford alphabet in upper case

#### Scenario: Two worlds
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** a client calls `ListWorlds`
- **THEN** the two worlds have different ids

#### Scenario: The id outlives a restart
- **GIVEN** a server with `--journal-file <dir>/j.db` gave `alpha/aria` the id `<id>`, recorded no event, and stopped
- **WHEN** a new server starts on the same file and a client calls `ListWorlds`
- **THEN** `alpha/aria` has the id `<id>`

#### Scenario: The id outlives a rename
- **GIVEN** a server with a journal file, and the disconnected world `alpha/aria` has the id `<id>`
- **WHEN** the user runs `mu world rename alpha/aria alpha/ann`, and a client calls `ListWorlds`
- **THEN** `alpha/ann` has the id `<id>`

#### Scenario: A world that is removed and added again
- **GIVEN** a server with a journal file, and the world `alpha/bryn` has the id `<id>` and one event
- **WHEN** the user removes `alpha/bryn`, adds a world with the name `alpha/bryn`, and a client calls `ListWorlds`
- **THEN** `alpha/bryn` has the id `<id>`, and a read of its events gives the event

### Requirement: The API gives the id of a world beside its name
Seven messages of the API SHALL hold the id of the world that they name, beside its name. `World` SHALL hold it in the field `id`. `WorldChange`, `Event`, `ReadPosition` and `StoredEvent` SHALL hold it in the field `world_id`. `Device` and `PresenceRecord` SHALL hold the id of the current world in the field `current_world_id`. The id SHALL be the text of 26 characters, except in `StoredEvent`, which SHALL hold the 16 bytes. No other message and no request SHALL hold an id of a world.

#### Scenario: The id of an event
- **GIVEN** a server with the fake world `alpha/aria`, and a client that reads the events
- **WHEN** the game of `alpha/aria` sends the line `one`
- **THEN** the event of the line holds `alpha/aria` in `world`, and its `world_id` equals the field `id` of `alpha/aria` in `ListWorlds`

#### Scenario: The id of an added world
- **GIVEN** a server with no world `alpha/aria`
- **WHEN** a client calls `AddWorld` for `alpha/aria`
- **THEN** the change of the answer holds `alpha/aria` in `world`, and its `world_id` equals the field `id` of `alpha/aria` in `ListWorlds`

#### Scenario: The id of the current world of a device
- **GIVEN** a server with the fake world `alpha/aria`, and a reader of `WatchPresence`
- **WHEN** the client `desk` reports the current world `alpha/aria` and the position 10 for the stream `main`
- **THEN** the record of `desk` holds `alpha/aria` in `current_world` and the id of `alpha/aria` in `current_world_id`
- **AND** the position holds `alpha/aria` in `world` and the same id in `world_id`

#### Scenario: A record with no current world
- **GIVEN** a server with a reader of `WatchPresence`
- **WHEN** the client `desk` reports no current world
- **THEN** the record of `desk` holds an empty `current_world` and an empty `current_world_id`

#### Scenario: The id in a line of a backup
- **GIVEN** a server with a journal file, and the fake world `alpha/aria` recorded one event
- **WHEN** the user runs `mu journal backup <dir>/b.jsonl`
- **THEN** the `world_key` of the event line is the field `id` of `alpha/aria` in `ListWorlds`

### Requirement: A message keeps the id of a world that left the list
A `WorldChange` and an `Event` that name a world that the server does not list any more SHALL hold the id that the journal keeps for that name.

#### Scenario: The id of a removed world
- **GIVEN** a server with a journal file and the world `alpha/bryn`, which recorded one typed text
- **WHEN** a client calls `RemoveWorld` for `alpha/bryn`, and a new reader then reads the events from the first one
- **THEN** the change of the answer holds `alpha/bryn` in `world`, and its `world_id` equals the field `id` that `ListWorlds` gave for `alpha/bryn` before
- **AND** the event of the typed text holds `alpha/bryn` in `world` and the same id in `world_id`

#### Scenario: The id of a world that a reload removes
- **GIVEN** a server with the world `alpha/aria` of its files
- **WHEN** the user deletes the file of the character, and a client calls `ReloadConfig`
- **THEN** the answer holds one change, of the kind removed, with `alpha/aria` in `world` and the id that `ListWorlds` gave for `alpha/aria` before in `world_id`

### Requirement: mu world list prints the id on request
WHERE the user gives `--json`, `mu world list` SHALL ask the running server and print one JSON array on stdout, in the order of the names. Each entry SHALL hold exactly the keys `name`, `id` and `state`. The value of `state` SHALL be `connecting`, `connected`, `reconnecting` or `disconnected`. IF no server answers, THEN the verb SHALL print one error on stderr, print nothing on stdout, and end with the exit status 1.

#### Scenario: The list as JSON
- **GIVEN** a server with the fake worlds `beta/bryn` and `alpha/aria`, both disconnected
- **WHEN** the user runs `mu world list --json`
- **THEN** stdout parses as a JSON array of two entries, the first with the `name` `alpha/aria` and the second with `beta/bryn`
- **AND** each entry has the three keys `name`, `id` and `state`, its `id` has 26 characters, and its `state` is `disconnected`

#### Scenario: The state of a connected world
- **GIVEN** a server with the fake world `alpha/aria`, which is connected
- **WHEN** the user runs `mu world list --json`
- **THEN** the entry of `alpha/aria` has the `state` `connected`

#### Scenario: No server
- **GIVEN** no server serves the address of the verb
- **WHEN** the user runs `mu world list --json`
- **THEN** stdout is empty, stderr holds one line, and the exit status is 1

### Requirement: mu world list with no flag prints no id
With no `--json`, `mu world list` SHALL print one name on each line and no id, and it SHALL need no server.

#### Scenario: The list with no flag
- **GIVEN** a configuration directory with the world `alpha/aria`, and no server
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stdout is the line `alpha/aria`, and the exit status is 0
