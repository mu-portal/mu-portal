# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: Each world of the file has a world key`
- TO: `### Requirement: Each world of the journal has an id`

## MODIFIED Requirements

### Requirement: Each world of the journal has an id
Each world that the server loads, and each world with an event in a journal file, SHALL have an id, a ULID. WHEN the server loads a world whose name the journal does not hold, the journal SHALL make the id and store it before the server lists the world. The file SHALL hold the id and the current name of each world, and no two worlds SHALL have the same name. Each event SHALL store the id of its world. The id of a world SHALL never change. The format of the journal file SHALL stay the format 4.

#### Scenario: The keys of two worlds
- **GIVEN** a server with `--journal-file <dir>/j.db` recorded events for the fake worlds `alpha/aria` and `beta/bryn`, and then stopped
- **WHEN** a test reads each world and each event from `<dir>/j.db`
- **THEN** the file holds one id of 16 bytes for `alpha/aria` and another for `beta/bryn`
- **AND** each event of `alpha/aria` stores the id of `alpha/aria`

#### Scenario: A key outlives a restart
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` recorded events 1 to 5, and then stopped
- **WHEN** a new server starts on the same file, records event 6 for `alpha/aria`, and stops
- **THEN** event 6 stores the same id as event 1

#### Scenario: A loaded world with no event
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` recorded no event, and then stopped
- **WHEN** a test reads each world from `<dir>/j.db`
- **THEN** the file holds one id of 16 bytes for `alpha/aria`, and the format of the file is 4

#### Scenario: The first event stores the id of the load
- **GIVEN** a server with a journal file gave the fake world `alpha/aria` the id `<id>` at its load
- **WHEN** `alpha/aria` records its first event
- **THEN** the event stores the id `<id>`

#### Scenario: A journal file of an older build
- **GIVEN** a journal file of the format 4 that an older build wrote, with events of `alpha/aria` under the key `<id>`
- **WHEN** a server of this build starts on the file with the world `alpha/aria`, and a client calls `ListWorlds`
- **THEN** `alpha/aria` has the id `<id>`, and each hash of the file checks

### Requirement: Each event of the file is chained by a hash
Each event in a journal file SHALL carry a SHA3-512 hash. The hash of event n SHALL cover the hash of event n-1 and each field of event n. For the world of the event, the hash SHALL cover the 16 bytes of the id of the world, and not the world name. The hash before the first event SHALL be the SHA3-512 hash of three parts. The parts are the text `mu-journal-v2`, a zero byte and the 16 bytes of the journal id. The decision page for the journal storage states the encoding.

#### Scenario: A test recomputes the chain
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` recorded events 1 to 5, and then stopped
- **WHEN** a test reads the journal id and each event from `<dir>/j.db`
- **AND** the test computes each hash from the journal id, the id of the world and the fields
- **THEN** each hash that the test computes equals the hash that the file holds for that event

## ADDED Requirements

### Requirement: A journal in memory gives ids
A journal in memory SHALL give each loaded world an id as a journal file does. It SHALL keep the ids for its run only.

#### Scenario: A world of a server with no journal file
- **GIVEN** a server with a journal in memory and the fake world `alpha/aria`
- **WHEN** the game sends the line `one`, and a client calls `ListWorlds`
- **THEN** `alpha/aria` has an id of 26 characters, and the event of the line holds the same id

### Requirement: The server lists a world only with an id
IF the journal cannot store the id of a world at the start of the server, THEN the server SHALL NOT serve, SHALL print one error that names the world, and SHALL end with the exit status 1. IF the journal cannot store the id of a world that the server loads later, THEN the server SHALL NOT list that world, and the answer or the notice of the load SHALL say that the journal failed. The next reload SHALL try the load of that world again.

#### Scenario: A journal that fails at the start
- **GIVEN** a journal that fails each write, and a configuration with the world `alpha/aria`
- **WHEN** the server starts
- **THEN** the start fails, and its error names `alpha/aria`

#### Scenario: A journal that fails at an add
- **GIVEN** a running server whose journal fails each write from now on
- **WHEN** the user adds the world `alpha/aria`
- **THEN** the answer holds no change of a world and one failure that names the journal, and `ListWorlds` does not hold `alpha/aria`

#### Scenario: A journal that works again
- **GIVEN** a reload did not list the new world `alpha/aria`, because the journal failed, and its notice named the journal
- **WHEN** the journal works again, and the user runs `mu config reload`
- **THEN** `ListWorlds` holds `alpha/aria` with an id of 26 characters

#### Scenario: One world of two with no id
- **GIVEN** a journal that fails the id of `beta/bryn` only
- **WHEN** an engine starts with the worlds `alpha/aria` and `beta/bryn`
- **THEN** the engine lists `alpha/aria` only, and the log holds one error that names `beta/bryn`

### Requirement: A restore gives each world the id of the backup
WHEN a restore puts a backup in the place of the journal, each world of the backup SHALL have the id that the backup holds for its name. Each loaded world that the backup does not hold SHALL get a new id. The server SHALL then count one change of the list of the worlds in each stream of `WatchConfig`, so each client reads the list again. It SHALL count the change also when the restore changed no id.

#### Scenario: A world of the backup
- **GIVEN** a version 2 backup in which each event of `alpha/aria` has the `world_key` `<key>`
- **AND** a server that waits for a restore, with the worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user restores the backup, and a client calls `ListWorlds`
- **THEN** `alpha/aria` has the id `<key>`, and `beta/bryn` has another id of 26 characters

#### Scenario: A client that reads the list
- **GIVEN** a server that waits for a restore, with the world `alpha/aria`, and a reader of `WatchConfig`
- **WHEN** the user restores a backup that holds `alpha/aria` with the `world_key` `<key>`
- **THEN** the reader gets a message with a new count of the list of the worlds, and `ListWorlds` then gives `alpha/aria` the id `<key>`

#### Scenario: A restore with no loaded world
- **GIVEN** a server that waits for a restore, with no world, and a reader of `WatchConfig`
- **WHEN** the user restores a backup
- **THEN** the reader gets a message with a new count of the list of the worlds
