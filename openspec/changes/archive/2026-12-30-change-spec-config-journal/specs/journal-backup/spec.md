# Spec Delta

## ADDED Requirements

### Requirement: A restored journal has the identity of its backup
WHERE the backup holds no prompt with no visible text, the restored journal SHALL have the journal id, the creation time, the anchor, the sequence numbers, the event ids and the origins of the backup. For a version 2 backup, it SHALL also have the world ids and the hashes of the backup. For a version 1 backup, it SHALL have new world ids and new hashes. The next start of the server on the restored file SHALL pass the check of the chain.

#### Scenario: The journal goes on after a restore
- **GIVEN** a journal restored from a backup of events 1 to 5
- **WHEN** the fake world `alpha/aria` records an event
- **THEN** the event has the sequence number 6, and the next start of the server passes the check of the chain

#### Scenario: A restored world keeps its id
- **GIVEN** a version 2 backup in which each event of `alpha/aria` has the id `<id>` of the world in the field `world_key`
- **AND** the user restored that backup into a server, and the fake world `alpha/aria` of that server then recorded a new event
- **WHEN** the user runs `mu journal backup <dir>/b2.jsonl` on the socket of that server
- **THEN** the line of the new event in `<dir>/b2.jsonl` has the same `<id>` in the field `world_key`

### Requirement: A restore refuses a backup that fails its check
IF one of these conditions is true, THEN the server SHALL refuse the backup and keep its journal as it was:

- A line is not JSON.
- A line does not have the fields of its format.
- The header names another `format`, or a `version` that the server does not read.
- A hash does not match the chain from the anchor.
- The last event does not equal `last_seq` and `last_hash` of the header.
- Two lines give one `world_key` two world names, or one world name two ids.

The verb SHALL exit with status 1.

#### Scenario: A changed text
- **GIVEN** a backup of events 1 to 5 in which the user changed the text of event 3
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr names line 4, the exit status is 1, and the server still waits for a restore with an empty journal

#### Scenario: A backup that ends early
- **GIVEN** a backup of events 1 to 5 with its last line removed
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr says that the backup ends before event 5, and the exit status is 1

#### Scenario: A later version
- **GIVEN** a backup whose header has `version` 3
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr names line 1 and the version 3, and the exit status is 1

#### Scenario: A line that is not JSON
- **GIVEN** a backup whose third line is `{"seq":`
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr names line 3, and the exit status is 1

#### Scenario: A version 2 line with no world id
- **GIVEN** a version 2 backup `<dir>/bad.jsonl` with the header on line 1 and the events 1 to 5 on the lines 2 to 6, in which the user removed the field `world_key`, which holds the id of the world, from event 3
- **AND** a server that waits for a restore, with an empty journal
- **WHEN** the user runs `mu journal restore <dir>/bad.jsonl` on its socket
- **THEN** stderr names line 4, and the exit status is 1
- **AND** the server still waits for a restore with an empty journal

#### Scenario: A version 1 line with a world id
- **GIVEN** a version 1 backup `<dir>/bad.jsonl` with the header on line 1 and the events 1 to 5 on the lines 2 to 6, and no line of the version 1 has the field `world_key`
- **AND** the user added the field `world_key` with the id of a world to event 3
- **AND** a server that waits for a restore, with an empty journal
- **WHEN** the user runs `mu journal restore <dir>/bad.jsonl` on its socket
- **THEN** stderr names line 4, and the exit status is 1
- **AND** the server still waits for a restore with an empty journal

#### Scenario: A world id with two names
- **GIVEN** a version 2 backup `<dir>/bad.jsonl` with the header on line 1 and the events 1 to 5 on the lines 2 to 6, and each event has the world `alpha/aria` and the same id in the field `world_key`
- **AND** the user changed the field `world` of event 3 to `beta/bryn` and kept its `world_key`
- **AND** a server that waits for a restore, with an empty journal
- **WHEN** the user runs `mu journal restore <dir>/bad.jsonl` on its socket
- **THEN** stderr names line 4 and the worlds `alpha/aria` and `beta/bryn`, and the exit status is 1
- **AND** the server still waits for a restore with an empty journal

## MODIFIED Requirements

### Requirement: A restore reads a backup of the version 1
`mu journal restore` SHALL read a backup whose header has `version` 1. The server SHALL check each line of it against the hash chain of the journal format 1. It SHALL then write a journal of the current format, with a new world id for each world name of the backup. IF a line does not check, THEN the server SHALL refuse the backup, as for the version 2.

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

## REMOVED Requirements

### Requirement: A restored journal keeps the identity of the backup
**Reason**: The requirement and its scenarios use the word key for the id of a world. OpenSpec cannot change the title of a scenario in a modified requirement.
**Migration**: The requirement "A restored journal has the identity of its backup" replaces it. The behavior is the same.

### Requirement: A restore refuses a backup that does not check
**Reason**: The requirement and its scenarios use the word key for the id of a world. OpenSpec cannot change the title of a scenario in a modified requirement.
**Migration**: The requirement "A restore refuses a backup that fails its check" replaces it. The behavior is the same.
