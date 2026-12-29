# Spec Delta

## ADDED Requirements

### Requirement: A restore needs a server that waits for it
IF the server does not wait for a restore and its journal file holds no event, THEN it SHALL refuse a restore with the code `failed_precondition` and an error that names `--wait-for-restore`. The journal SHALL stay as it was. This SHALL hold for a server that started without the flag, and for one that released its worlds after a restore.

#### Scenario: A server that started without the flag
- **GIVEN** a server with `--journal-file <dir>/new.db`, whose journal holds no event
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl`
- **THEN** stderr names `--wait-for-restore`, and the exit status is 1
- **AND** the journal id of the server is the same as before, and the directory holds no `new.db.new`

#### Scenario: A server with events names no flag
- **GIVEN** a server that started without the flag, whose journal file holds events 1 to 3
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl`
- **THEN** stderr says that the journal holds events and does not name `--wait-for-restore`, and the exit status is 1

#### Scenario: A second restore after a backup with no event
- **GIVEN** a server that started with `--wait-for-restore`, and the user restored a backup with no event into it
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl`
- **THEN** stderr names `--wait-for-restore`, the exit status is 1, and the journal holds no event

### Requirement: One restore runs at a time
WHILE a restore runs, from the header of its backup until the server releases its worlds, the server SHALL refuse each other restore, and the first one SHALL go on. The code SHALL be `aborted`, with an error that says that another restore runs. IF the journal already holds the events of the first backup, THEN the code SHALL be `failed_precondition`, with an error that says that the journal holds events. WHEN a restore ends early, the server SHALL take another one.

#### Scenario: A restore during an upload
- **GIVEN** a server that waits for a restore, and a client that sent the header of a backup and no event yet
- **WHEN** another client starts a restore
- **THEN** the second call fails with `aborted`
- **AND** when the first client sends the events, its restore ends with the count of the events

#### Scenario: A restore between the swap and the release
- **GIVEN** a server that waits for a restore, and a restore of a backup with no event replaced the journal, and the server did not release its worlds yet
- **WHEN** another client starts a restore
- **THEN** the second call fails with `aborted`

#### Scenario: A restore after the swap of a backup with events
- **GIVEN** a server that waits for a restore, and a restore of a backup with 3 events replaced the journal, and the server did not release its worlds yet
- **WHEN** another client starts a restore
- **THEN** the second call fails with `failed_precondition`, and its error says that the journal holds events

#### Scenario: A client that leaves during its upload
- **GIVEN** a server that waits for a restore, and a client that sent the header of a backup and then left
- **WHEN** another client restores a backup
- **THEN** the restore ends with the count of the events

### Requirement: A restore says that the journal cannot store an id
IF the journal cannot store the id of a world after a restore put the backup in its place, THEN the restore SHALL fail. Its error SHALL name each such world and say that the restored journal is in place and that the person starts the server again. The server SHALL connect no world.

#### Scenario: Two worlds that the backup does not hold
- **GIVEN** a server that waits for a restore, with the worlds `alpha/aria`, `beta/bryn` and `gamma/gil`, and a journal that cannot store a new id after the restore
- **WHEN** the user restores a backup that holds only `alpha/aria`
- **THEN** the call fails with `internal`, and the error names `beta/bryn` and then `gamma/gil`, and not `alpha/aria`
- **AND** a `Connect` call for `alpha/aria` fails with `failed_precondition`
- **AND** `ListWorlds` gives `alpha/aria` the id that the backup holds

## MODIFIED Requirements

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
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr names line 3
