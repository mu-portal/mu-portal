# Spec Delta

## ADDED Requirements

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
