# Spec Delta

## ADDED Requirements

### Requirement: A restore needs a server that waits for it
IF the server does not wait for a restore, THEN it SHALL refuse a restore with the code `failed_precondition` and an error that names `--wait-for-restore`, and the journal SHALL stay as it was. This SHALL hold for a server that started without the flag, and for one that released its worlds after a restore.

#### Scenario: A server that started without the flag
- **GIVEN** a server with `--journal-file <dir>/new.db`, whose journal holds no event
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl`
- **THEN** stderr names `--wait-for-restore`, and the exit status is 1
- **AND** the journal id of the server is the same as before, and the directory holds no `new.db.new`

#### Scenario: A second restore after a backup with no event
- **GIVEN** a server that started with `--wait-for-restore`, and the user restored a backup with no event into it
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl`
- **THEN** stderr names `--wait-for-restore`, the exit status is 1, and the journal holds no event

### Requirement: One restore runs at a time
WHILE a restore runs, from the header of its backup until the server releases its worlds, the server SHALL refuse each other restore with the code `aborted` and an error that says that another restore runs. The first restore SHALL go on. WHEN a restore ends early, the server SHALL take another one.

#### Scenario: A restore during an upload
- **GIVEN** a server that waits for a restore, and a client that sent the header of a backup and no event yet
- **WHEN** another client starts a restore
- **THEN** the second call fails with `aborted`
- **AND** when the first client sends the events, its restore ends with the count of the events

#### Scenario: A restore between the swap and the release
- **GIVEN** a server that waits for a restore, and a restore of a backup with no event replaced the journal, and the server did not release its worlds yet
- **WHEN** another client starts a restore
- **THEN** the second call fails with `aborted`

#### Scenario: A client that leaves during its upload
- **GIVEN** a server that waits for a restore, and a client that sent the header of a backup and then left
- **WHEN** another client restores a backup
- **THEN** the restore ends with the count of the events

### Requirement: A restore says that the journal cannot store an id
IF the journal cannot store the id of a world after a restore put the backup in its place, THEN the restore SHALL fail. Its error SHALL name each such world and say that the restored journal is in place and that the person starts the server again. The server SHALL connect no world.

#### Scenario: A world that the backup does not hold
- **GIVEN** a server that waits for a restore, with the worlds `alpha/aria` and `beta/bryn`, and a journal that cannot store a new id after the restore
- **WHEN** the user restores a backup that holds only `alpha/aria`
- **THEN** the call fails with `internal`, and the error names `beta/bryn` and not `alpha/aria`
- **AND** a `Connect` call for `alpha/aria` fails with `failed_precondition`
- **AND** `ListWorlds` gives `alpha/aria` the id that the backup holds
