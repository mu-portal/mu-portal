# Spec Delta

## MODIFIED Requirements

### Requirement: Each journal has a journal id
Each journal SHALL have a journal id, a ULID. At the creation of a journal file, the server SHALL make the id and store it in the file. A server that opens the same file again SHALL report the same id. A restore SHALL give a journal file the journal id of the backup, and the file SHALL keep that id. IF a move or a restore removes a prompt with no visible text, THEN the journal SHALL get a new id. A memory journal SHALL get a new id at each start of the server.

#### Scenario: The journal id of a file outlives a restart
- **GIVEN** a server with `--journal-file <dir>/j.db` served, and a client read the journal id from the first message of a stream
- **WHEN** the server restarts with `--journal-file <dir>/j.db`, and the client subscribes again
- **THEN** the first message carries the same journal id, as 26 characters
- **AND** it carries a different server instance id

#### Scenario: A new file has a new journal id
- **GIVEN** a server with `--journal-file <dir>/a.db` served, and a client read its journal id
- **WHEN** the server restarts with `--journal-file <dir>/b.db`, and the client subscribes again
- **THEN** the first message carries a different journal id

#### Scenario: A memory journal has a new journal id at each start
- **GIVEN** a server with `--journal-kind memory` served, and a client read its journal id
- **WHEN** the server restarts with `--journal-kind memory`, and the client subscribes again
- **THEN** the first message carries a different journal id

#### Scenario: A restored file keeps the journal id of the backup
- **GIVEN** a backup of a journal with the journal id `<id>` and no prompt with no visible text, restored into a server with `--journal-file <dir>/new.db --wait-for-restore`
- **WHEN** the server restarts with `--journal-file <dir>/new.db`, and a client subscribes
- **THEN** the first message carries `<id>`
