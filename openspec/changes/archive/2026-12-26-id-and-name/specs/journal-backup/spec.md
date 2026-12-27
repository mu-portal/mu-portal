## MODIFIED Requirements

### Requirement: An event line holds each field of the event
Each event line SHALL hold these fields:

- `seq`, and `id` as a ULID of 26 characters
- `origin_journal` and `origin_seq`
- `world`, and `world_key` as a ULID of 26 characters
- `kind`, `source` and `text`
- `time_ns` and `depth`
- `streams`, as a list of names
- `hash`
 `time_ns` SHALL be a JSON string that holds a decimal integer, so that a reader does not round it. `world` SHALL be the name that the world has at the start of the backup.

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

### Requirement: A restore refuses a backup that does not check
IF one of these conditions is true, THEN the server SHALL refuse the backup and keep its journal as it was:

- A line is not JSON.
- A line does not have the fields of its format.
- The header names another `format`, or a `version` that the server does not read.
- A hash does not match the chain from the anchor.
- The last event does not equal `last_seq` and `last_hash` of the header.
- Two lines give one `world_key` two world names, or one world name two keys.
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

### Requirement: A restore reads a backup of the version 1
`mu journal restore` SHALL read a backup whose header has `version` 1. The server SHALL check each line of it against the hash chain of the journal format 1. It SHALL then write a journal of the current format, with a new world key for each world name of the backup. IF a line does not check, THEN the server SHALL refuse the backup, as for the version 2.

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
