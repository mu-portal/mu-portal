# journal-backup Specification

## Purpose

Defines the backup of the journal to a JSON Lines file through the server API. It also defines the restore of a backup into the empty journal of a waiting server.

## Requirements

### Requirement: mu journal backup writes the journal to a file
`mu journal backup <file>` SHALL ask the server for its journal file and write it to `<file>` as JSON Lines, with one JSON object on each line. The first line SHALL be the header, and each other line SHALL be one event, in the order of the sequence numbers. The verb SHALL make `<file>` with the mode 0600, print `<file>: <n> events of the journal <journal id>` and exit with status 0. If no server runs, the verb SHALL start one, as the other verbs do.

#### Scenario: A backup of five events
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` recorded events 1 to 5
- **WHEN** the user runs `mu journal backup <dir>/b.jsonl` on its socket
- **THEN** stdout is `<dir>/b.jsonl: 5 events of the journal <id>` and a line end, where `<id>` is the journal id of the first message of a stream
- **AND** `<dir>/b.jsonl` has the mode 0600 and holds 6 lines
- **AND** each event line holds the fields that the journal file holds for that event, with its hash

#### Scenario: An empty journal
- **GIVEN** a server with `--journal-file <dir>/j.db` and no world
- **WHEN** the user runs `mu journal backup <dir>/b.jsonl`
- **THEN** `<dir>/b.jsonl` holds only the header line, and the exit status is 0

### Requirement: A backup holds the events up to its start
A backup SHALL hold each event from the first kept event up to the last event at the start of the call. An event that the journal records later SHALL NOT be in it.

#### Scenario: Events during a backup
- **GIVEN** a journal file with events 1 to 5
- **WHEN** a backup starts, and the journal records event 6 before the backup ends
- **THEN** the backup holds events 1 to 5, and its header names 5 as the last event

### Requirement: The header of a backup names the journal
The header line SHALL hold these fields:

- `format`, with the text `mu-journal-backup`
- `version`, with the number 2
- `mu`, with the version of the server
- `journal_id`, as 26 characters
- `created_ms`, `anchor_seq` and `anchor_hash`
- `last_seq` and `last_hash`

A hash SHALL be 128 lowercase hexadecimal digits. `last_seq` and `last_hash` SHALL name the last event of the backup. With no event, they SHALL name the anchor.

#### Scenario: The header of a backup
- **GIVEN** a backup of a journal file with events 1 to 5
- **WHEN** a test reads its first line
- **THEN** `format` is `mu-journal-backup`, `version` is 2, `anchor_seq` is 0 and `last_seq` is 5
- **AND** `anchor_hash` is the genesis hash of the journal id, and `last_hash` is the hash of event 5

### Requirement: An event line holds each field of the event
Each event line SHALL hold these fields:

- `seq`, and `id` as a ULID of 26 characters
- `origin_journal` and `origin_seq`
- `world`, and `world_key` as a ULID of 26 characters
- `kind`, `source` and `text`
- `time_ns` and `depth`
- `streams`, as a list of names
- `hash`
 `time_ns` SHALL be a JSON string that holds a decimal integer, so that a reader does not round it. `world` SHALL be the id that the world has at the start of the backup.

#### Scenario: The time of an event
- **GIVEN** a backup of a journal file whose event 1 has the time 1765000000123456789 nanoseconds after the Unix epoch
- **WHEN** a test reads the line of event 1
- **THEN** `time_ns` is the string `"1765000000123456789"`

#### Scenario: A rename during a backup
- **GIVEN** a journal with events of `alpha/aria`, and a backup that read its head and its first page
- **WHEN** a caller renames `alpha/aria` to `beta/bryn`, and the backup reads its next page
- **THEN** each event of the next page has the `world` `alpha/aria`

#### Scenario: The world of an event after a rename
- **GIVEN** a journal file with events 1 to 5 of `alpha/aria`, and the user renamed `alpha/aria` to `beta/bryn`
- **WHEN** the user makes a backup, and a test reads its event lines
- **THEN** each line has the `world` `beta/bryn`, and each line has the same `world_key`

### Requirement: The repository defines the lines of a backup with a JSON Schema
The repository SHALL hold one JSON Schema file for each version of a backup, the versions 1 and 2. The header line and each event line of each backup that the build writes SHALL match the schema file of the version 2.

#### Scenario: A backup matches its schema
- **GIVEN** a backup of a journal file with events of each kind and each source
- **WHEN** a test checks each line against the schema file of the version 2
- **THEN** each line matches

### Requirement: A backup refuses what it cannot write
IF `<file>` exists, THEN `mu journal backup` SHALL fail with an error that names `<file>`, and SHALL NOT change it. IF the server keeps its journal in memory, THEN the backup SHALL fail with an error that says so. IF a backup fails after it starts, THEN `<file>` SHALL NOT exist. Each failure SHALL exit with status 1.

#### Scenario: A file that exists
- **GIVEN** `<dir>/b.jsonl` holds the text `keep`
- **WHEN** the user runs `mu journal backup <dir>/b.jsonl`
- **THEN** stderr names `<dir>/b.jsonl`, the exit status is 1, and the file holds `keep`

#### Scenario: A memory journal
- **GIVEN** a server with `--journal-kind memory`
- **WHEN** the user runs `mu journal backup <dir>/b.jsonl` on its socket
- **THEN** stderr says that the server keeps its journal in memory, the exit status is 1, and no file `<dir>/b.jsonl` exists

#### Scenario: A stream that ends early
- **GIVEN** a backup whose stream ends with an error after the second event
- **WHEN** the verb writes the backup
- **THEN** the verb fails, and no file `<dir>/b.jsonl` exists

### Requirement: mu journal restore puts a backup in the place of an empty journal
`mu journal restore <file>` SHALL send the backup in `<file>` to the server. The server SHALL check the backup, and put a journal file with its events in the place of its journal. The verb SHALL print `<file>: <n> events restored to the journal <journal id>` and exit with status 0.

#### Scenario: A restore into a new journal
- **GIVEN** a backup `<dir>/b.jsonl` of a journal with events 1 to 5, and a server with `--journal-file <dir>/new.db --wait-for-restore`
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl` on its socket
- **THEN** stdout is `<dir>/b.jsonl: 5 events restored to the journal <id>` and a line end, where `<id>` is the journal id of the backup
- **AND** the first message of a new stream carries `<id>`, and the stream from sequence 1 gives the 5 events of the backup
- **AND** after the server restarts with `--journal-file <dir>/new.db`, a backup of it holds the same lines as `<dir>/b.jsonl` but the `mu` field of the header

### Requirement: A restored journal keeps the identity of the backup
The restored journal SHALL have the journal id, the creation time, the anchor, the sequence numbers, the event ids and the origins of the backup. For a version 2 backup, it SHALL also have the world keys and the hashes of the backup. For a version 1 backup, it SHALL have new world keys and new hashes. The next start of the server on the restored file SHALL pass the check of the chain.

#### Scenario: The journal goes on after a restore
- **GIVEN** a journal restored from a backup of events 1 to 5
- **WHEN** the fake world `alpha/aria` records an event
- **THEN** the event has the sequence number 6, and the next start of the server passes the check of the chain

#### Scenario: A restored world keeps its key
- **GIVEN** a version 2 backup in which each event of `alpha/aria` has the `world_key` `<key>`
- **WHEN** the user restores it, the fake world `alpha/aria` records an event, and the user makes a new backup
- **THEN** the line of the new event has the `world_key` `<key>`

### Requirement: A restore refuses a journal that holds events
IF the journal of the server holds an event, or kept an event before, THEN a restore SHALL fail. Its error SHALL say that the journal holds events, and the journal SHALL stay as it was. IF the server keeps its journal in memory, THEN a restore SHALL fail with an error that says so. Each failure SHALL exit with status 1.

#### Scenario: A journal with events
- **GIVEN** a server whose journal file holds events 1 to 3
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl`
- **THEN** stderr says that the journal holds events, the exit status is 1
- **AND** a stream from sequence 1 gives the same 3 events and the same journal id as before

#### Scenario: A memory journal refuses a restore
- **GIVEN** a server with `--journal-kind memory`
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl`
- **THEN** stderr says that the server keeps its journal in memory, and the exit status is 1

### Requirement: A restore refuses a backup that does not check
IF one of these conditions is true, THEN the server SHALL refuse the backup and keep its journal as it was:

- A line is not JSON.
- A line does not have the fields of its format.
- The header names another `format`, or a `version` that the server does not read.
- A hash does not match the chain from the anchor.
- The last event does not equal `last_seq` and `last_hash` of the header.
- Two lines give one `world_key` two world ids, or one world id two keys.
 The verb SHALL exit with status 1.

#### Scenario: A changed text
- **GIVEN** a backup of events 1 to 5 in which the user changed the text of event 3
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr names line 4, the exit status is 1, and the server still waits for a restore with an empty journal

#### Scenario: A backup that ends early
- **GIVEN** a backup of events 1 to 5 with its last line removed
- **WHEN** the user runs `mu journal restore` with it
- **THEN** stderr says that the backup ends before event 5, and the exit status is 1

#### Scenario: A later version
- **GIVEN** a backup whose header has `version` 3
- **WHEN** the user runs `mu journal restore` with it
- **THEN** stderr names line 1 and the version 3, and the exit status is 1

#### Scenario: A line that is not JSON
- **GIVEN** a backup whose third line is `{"seq":`
- **WHEN** the user runs `mu journal restore` with it
- **THEN** stderr names line 3, and the exit status is 1

#### Scenario: A version 2 line with no world key
- **GIVEN** a version 2 backup of events 1 to 5 in which the user removed `world_key` from event 3
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr names line 4, and the exit status is 1

#### Scenario: A version 1 line with a world key
- **GIVEN** a version 1 backup of events 1 to 5 in which the user added a `world_key` to event 3
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr names line 4, and the exit status is 1

#### Scenario: A key with two world ids
- **GIVEN** a version 2 backup of events 1 to 5 of `alpha/aria`, in which the user changed the `world` of event 3 to `beta/bryn`
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr names line 4, and the exit status is 1

### Requirement: A refused backup names its first bad line
The error of a refused backup SHALL name the line number of the first bad line. For a backup that ends before `last_seq`, it SHALL say so.

#### Scenario: The line of a bad hash
- **GIVEN** a backup of events 1 to 5 in which the hash of event 2 is changed
- **WHEN** the user runs `mu journal restore` with it
- **THEN** stderr names line 3

### Requirement: mu journal restore starts no server
IF no server answers, THEN `mu journal restore` SHALL fail and SHALL start no server. Its error SHALL say to start the server with `--wait-for-restore`, and the exit status SHALL be 1.

#### Scenario: No server runs
- **GIVEN** no server listens on the socket
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl`
- **THEN** stderr names `--wait-for-restore`, the exit status is 1, and no server listens on the socket

### Requirement: A server can wait for a restore
`mu server --wait-for-restore` SHALL serve the API and connect no world until a restore ends. Until then, the server SHALL refuse each connect with the code `failed_precondition` and a message that says that the server waits for a restore. This SHALL hold for a connect at the start, a `Connect` call, and a world that an add or a reload brings with `autoconnect`.

#### Scenario: An autoconnect world waits
- **GIVEN** the world `alpha/aria` has `autoconnect = true` and its fake game listens
- **WHEN** a server starts with `--journal-file <dir>/new.db --wait-for-restore`
- **THEN** the game gets no connection, and `ListWorlds` holds `alpha/aria` as disconnected
- **AND** a `Connect` call for `alpha/aria` fails with `failed_precondition`

### Requirement: The worlds connect after a restore
When a restore ends, a server that waits for it SHALL connect each world with `autoconnect`. A failed restore SHALL leave the server waiting.

#### Scenario: The worlds connect after a restore
- **GIVEN** a server with `--wait-for-restore`, and the world `alpha/aria` with `autoconnect = true`
- **WHEN** the user restores a backup into it
- **THEN** the game of `alpha/aria` gets a connection

### Requirement: A wait for a restore needs a journal with no events
IF the journal file holds events, THEN a start with `--wait-for-restore` SHALL exit with status 1. Its error SHALL say that the journal holds events.

#### Scenario: A wait on a journal with events
- **GIVEN** `<dir>/j.db` is a journal file with events 1 to 3
- **WHEN** the user runs `mu server --journal-file <dir>/j.db --wait-for-restore`
- **THEN** stderr says that the journal holds events, and the exit status is 1

### Requirement: A restart keeps the wait only while the journal is empty
`mu server restart` SHALL keep `--wait-for-restore`. IF the journal holds events at the restart, THEN the new server SHALL not wait. A restart while the server waits SHALL keep the `autoconnect` of each world.

#### Scenario: A restart after a restore does not wait
- **GIVEN** a server with `--wait-for-restore` and the world `alpha/aria` with `autoconnect = true`, after a restore of a backup with events 1 to 5
- **WHEN** the user runs `mu server restart --force`
- **THEN** the game of `alpha/aria` gets a connection from the new server

#### Scenario: A restart while the server waits keeps the autoconnect
- **GIVEN** a server with `--wait-for-restore` and the world `alpha/aria` with `autoconnect = true`
- **WHEN** the user runs `mu server restart`, then restores a backup into the new server
- **THEN** the new server waits until the restore, and then the game of `alpha/aria` gets a connection

### Requirement: A restore ends each open stream
After a restore, the server SHALL end each stream that was open before it. A client that subscribes again SHALL get the journal id of the backup in the first message.

#### Scenario: A client sees the restored journal
- **GIVEN** a client subscribed to a server that waits for a restore, and read the journal id of the empty journal
- **WHEN** the user restores a backup into the server
- **THEN** the stream of the client ends, and the first message of its next stream carries the journal id of the backup

### Requirement: A restore reads a backup of the version 1
`mu journal restore` SHALL read a backup whose header has `version` 1. The server SHALL check each line of it against the hash chain of the journal format 1. It SHALL then write a journal of the current format, with a new world key for each world id of the backup. IF a line does not check, THEN the server SHALL refuse the backup, as for the version 2.

#### Scenario: A restore of a version 1 backup
- **GIVEN** a version 1 backup `<dir>/b1.jsonl` of a journal with the journal id `<id>` and events 1 to 5 of `alpha/aria` and `beta/bryn`
- **AND** a server with `--journal-file <dir>/new.db --wait-for-restore`
- **WHEN** the user runs `mu journal restore <dir>/b1.jsonl` on its socket
- **THEN** stdout is `<dir>/b1.jsonl: 5 events restored to the journal <id>` and a line end
- **AND** a stream from sequence 1 gives the 5 events
- **AND** each event has the id, the world, the text and the time of its line in the backup
- **AND** after a restart of the server on `<dir>/new.db`, the start passes the check of the chain

#### Scenario: A backup of the restored journal has the version 2
- **GIVEN** a server restored the version 1 backup `<dir>/b1.jsonl`
- **WHEN** the user runs `mu journal backup <dir>/b2.jsonl`
- **THEN** the header of `<dir>/b2.jsonl` has `version` 2, and each event line has a `world_key`
- **AND** the two event lines of `alpha/aria` have the same `world_key`

#### Scenario: A changed text in a version 1 backup
- **GIVEN** a version 1 backup of events 1 to 5 in which the user changed the text of event 3
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr names line 4, the exit status is 1, and the server still waits for a restore with an empty journal
