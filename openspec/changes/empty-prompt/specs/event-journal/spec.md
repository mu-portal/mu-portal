# Spec Delta

## MODIFIED Requirements

### Requirement: The journal file keeps each event across a restart
A server that opens a journal file SHALL keep each event that the file holds, with its sequence number, its id and its fields. The one exception is the move of an older file to the format 4, which removes each prompt with no visible text. The next event that it records SHALL take the number after the last number in the file. The file SHALL keep every event, with no limit.

#### Scenario: Events outlive a restart
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` recorded events 1 to 5, and one of them is the player event `before`
- **WHEN** the server stops, a new server starts with `--journal-file <dir>/j.db` and the fake world `alpha/aria`, and a client reads the stream from sequence 1
- **THEN** the stream holds the player event `before` with the same sequence number and the same `id` as before the restart
- **AND** the first event that the new server records has the number after the last number in the file

#### Scenario: A read of one world after a restart
- **GIVEN** a server with `--journal-file <dir>/j.db` recorded `a1` for `alpha/aria` and `b1` for `beta/bryn`, and then stopped
- **WHEN** a new server starts with `--journal-file <dir>/j.db`, and a caller reads the events of `alpha/aria` from sequence 1
- **THEN** the read gives `a1` and no event of `beta/bryn`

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
- **GIVEN** a backup of a journal with the journal id `<id>` and no prompt with no visible text, restored into a server with `--journal-file <dir>/new.db`
- **WHEN** the server restarts with `--journal-file <dir>/new.db`, and a client subscribes
- **THEN** the first message carries `<id>`

### Requirement: The check of a restart reads the journal file
The check mode of a restart SHALL check the directories of the journal file and read the header of the file, with no lock. A file that is no journal of mu SHALL fail the check, and its error SHALL name the file. A journal of a later format SHALL fail in the same way. A journal of an older format SHALL pass. A missing file or a missing directory SHALL pass the check, and the check SHALL NOT create it. The check SHALL NOT change or migrate the file.

#### Scenario: A file that is not a journal fails the check
- **GIVEN** `<dir>/j.db` holds the text `not a journal`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db --check`
- **THEN** stderr contains `<dir>/j.db`
- **AND** the exit status is 1
- **AND** `<dir>/j.db` still holds the text `not a journal`

#### Scenario: A missing directory passes the check
- **GIVEN** no directory `<dir>/mu` exists
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/mu/j.db --check`
- **THEN** the exit status is 0
- **AND** no directory `<dir>/mu` exists

#### Scenario: An older format passes the check
- **GIVEN** `<dir>/j.db` is a journal file of the format 1
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db --check`
- **THEN** the exit status is 0
- **AND** `<dir>/j.db` holds the same bytes as before the run, and no file `<dir>/j.db.format-1` exists

#### Scenario: The format 2 passes the check
- **GIVEN** `<dir>/j.db` is a journal file of the format 2
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db --check`
- **THEN** the exit status is 0
- **AND** `<dir>/j.db` holds the same bytes as before the run, and no file `<dir>/j.db.format-2` exists

#### Scenario: A later format fails the check
- **GIVEN** `<dir>/j.db` is a journal file of the format 4, and a test set its format to 5
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db --check`
- **THEN** stderr contains `<dir>/j.db` and `format 5`, and the exit status is 1

#### Scenario: The format 3 passes the check
- **GIVEN** `<dir>/j.db` is a journal file of the format 3
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db --check`
- **THEN** the exit status is 0
- **AND** `<dir>/j.db` holds the same bytes as before the run, and no file `<dir>/j.db.format-3` exists

## ADDED Requirements

### Requirement: A prompt with no visible text gives no event
The text of a prompt is visible if it holds a character that is not white space after the escape codes go. IF a prompt of a game holds no visible text, THEN the server SHALL record no event for it. IF neither GA nor EOR ended that prompt, THEN its bytes SHALL stay in the unfinished line, so a later prompt or line holds them.

#### Scenario: A keepalive of only a color code
- **GIVEN** the world `alpha/aria` is connected to a fake game that sent the line `Bryn waves.`
- **WHEN** the game sends ESC `[0m` with no line end in one read, and the line `Cato nods.` in a later read
- **THEN** the journal holds no prompt event of `alpha/aria`
- **AND** the event after the line `Bryn waves.` is the line ESC `[0mCato nods.`

#### Scenario: A prompt of only spaces
- **WHEN** the game sends two spaces and GA
- **THEN** the journal gets no event

#### Scenario: A part of an escape sequence
- **WHEN** a read ends with ESC `[3` and holds no other text of the unfinished line
- **THEN** the journal gets no event

#### Scenario: Visible text after a keepalive
- **WHEN** the game sends ESC `[0m` with no line end in one read, and `Name: ` with no line end in a later read
- **THEN** the journal gets one prompt event, with the text ESC `[0mName: `

#### Scenario: A control character is visible
- **WHEN** the game sends the byte 7 (BEL) and GA
- **THEN** the journal gets one prompt event, because the screen shows a sign for that character
