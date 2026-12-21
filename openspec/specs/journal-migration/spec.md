# journal-migration Specification

## Purpose

Defines the move of a journal file of an older format to the format that the build reads. The move happens at the open of the file, and it loses no event but the prompts of a game with no visible text.

## Requirements

### Requirement: The server moves an older journal file to the current format
The current format of a journal file SHALL be the format 3. WHEN the server opens a journal file of the format 1 or of the format 2, it SHALL move the file to the format 3 before it serves. The journal id and the creation time SHALL stay. Each event SHALL keep its sequence number, its id, its origin, its world id and each other field. The move SHALL need no flag and no question.

#### Scenario: A journal of the format 1
- **GIVEN** `<dir>/j.db` is a journal file of the format 1 with the journal id `<id>` and events 1 to 5 of `alpha/aria` and `beta/bryn`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`, and a client reads the stream from sequence 1
- **THEN** the first message carries `<id>`
- **AND** the stream gives events 1 to 5
- **AND** each event has the id, the world, the kind, the source, the text and the time that the format 1 file held

#### Scenario: A journal of the format 2
- **GIVEN** `<dir>/j.db` is a journal file of the format 2 with the journal id `<id>` and events 1 to 5 of `alpha/aria` and `beta/bryn`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`, and a client reads the stream from sequence 1
- **THEN** the first message carries `<id>`
- **AND** the stream gives events 1 to 5
- **AND** each event has the id, the world, the kind, the source, the text and the time that the format 2 file held

#### Scenario: The journal goes on after a migration
- **GIVEN** a server that moved a journal file with events 1 to 5 to the format 3
- **WHEN** the fake world `alpha/aria` records an event, and the server restarts on the same file
- **THEN** the event has the sequence number 6, and the restart passes the check of the chain

#### Scenario: An empty journal of the format 1
- **GIVEN** `<dir>/j.db` is a journal file of the format 1 with no event
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** the server serves, and the first message of a stream carries the journal id that the file held

### Requirement: A migration checks the old chain first
Before a migration writes a file, the server SHALL check the hash chain of the old file by the rules of its format. IF the old chain does not check, THEN the server SHALL exit with status 1 and name the file and the first bad event. It SHALL NOT change the file, and it SHALL make no copy.

#### Scenario: A changed event in a format 1 file
- **GIVEN** a journal file `<dir>/j.db` of the format 1 with events 1 to 5
- **AND** a test changed the text of event 3 in the file
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db` and `event 3`, and the exit status is 1
- **AND** `<dir>/j.db` holds the same bytes as before the run, and no file `<dir>/j.db.format-1` exists

### Requirement: A migration keeps a copy of the old file
Before the new file takes the place of the journal file, the server SHALL write a copy of the old file. The copy SHALL be at `<file>.format-<n>`, where `<n>` is the format of the old file, with the mode 0600. The copy SHALL be a journal file of that format with each event and each hash of the old file. The server SHALL NOT delete the copy.

#### Scenario: The copy of a migration
- **GIVEN** a journal file `<dir>/j.db` of the format 1 with events 1 to 5
- **WHEN** a server opens it and moves it to the format 3
- **THEN** `<dir>/j.db.format-1` has the mode 0600 and the format 1
- **AND** a test that reads the copy finds events 1 to 5
- **AND** each hash that the test computes by the rules of the format 1 equals the hash in the copy

#### Scenario: The copy of a file of the format 2
- **GIVEN** a journal file `<dir>/j.db` of the format 2 with events 1 to 5
- **WHEN** a server opens it and moves it to the format 3
- **THEN** `<dir>/j.db.format-2` has the mode 0600 and the format 2, and it holds the same bytes as the file before the run
- **AND** no file `<dir>/j.db.format-1` exists

#### Scenario: The copy outlives a restart
- **GIVEN** a server moved `<dir>/j.db` to the format 3 and made `<dir>/j.db.format-2`
- **WHEN** the server restarts on `<dir>/j.db`
- **THEN** `<dir>/j.db.format-2` holds the same bytes as before the restart

### Requirement: A migration never replaces a copy
IF a file `<file>.format-<n>` exists for the format `<n>` of the old file, and its bytes differ from the old file, THEN the server SHALL exit with status 1. Its error SHALL name the copy and say to move it away. The server SHALL change neither file. IF the bytes are equal, THEN the migration SHALL go on with that copy.

#### Scenario: A copy of another journal
- **GIVEN** `<dir>/j.db` is a journal file of the format 1, and `<dir>/j.db.format-1` holds the text `keep`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db.format-1`, and the exit status is 1
- **AND** `<dir>/j.db.format-1` holds the text `keep`, and `<dir>/j.db` holds the same bytes as before the run

#### Scenario: A copy of another journal beside a file of the format 2
- **GIVEN** `<dir>/j.db` is a journal file of the format 2, and `<dir>/j.db.format-2` holds the text `keep`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db.format-2`, and the exit status is 1
- **AND** `<dir>/j.db.format-2` holds the text `keep`, and `<dir>/j.db` holds the same bytes as before the run

#### Scenario: An equal copy of an earlier try
- **GIVEN** `<dir>/j.db` is a journal file of the format 1 with events 1 to 5, and `<dir>/j.db.format-1` holds the same bytes
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`, and a client reads the stream from sequence 1
- **THEN** the stream gives events 1 to 5

#### Scenario: The copy of an older move stays
- **GIVEN** `<dir>/j.db` is a journal file of the format 2, and `<dir>/j.db.format-1` holds the text `keep`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** the server serves, and `<dir>/j.db.format-1` holds the text `keep`

### Requirement: The new file takes the place of the journal only when it is complete
The server SHALL write the migrated journal to another path beside the journal file. It SHALL check the hash chain of the new file, and then put it in the place of the journal file with one rename. IF the migration fails before that rename, THEN the journal file SHALL hold the bytes of the old file. The next start SHALL run the migration again.

#### Scenario: A file of an earlier try
- **GIVEN** `<dir>/j.db` is a journal file of the format 1 with events 1 to 5, and `<dir>/j.db.new` holds the text `half`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`, and a client reads the stream from sequence 1
- **THEN** the stream gives events 1 to 5, and no file `<dir>/j.db.new` exists

#### Scenario: A migration that fails on the new file
- **GIVEN** `<dir>/j.db` is a journal file of the format 1 with events 1 to 5
- **AND** a test added a table with the name `worlds` to it, so the migration of the copy fails
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** the exit status is 1, and `<dir>/j.db` holds the same bytes as before the run
- **AND** no file `<dir>/j.db.format-1` and no file `<dir>/j.db.new` exists

#### Scenario: A directory that takes no new file
- **GIVEN** the test runs as a user that is not root, and `<dir>/j.db` is a journal file of the format 1
- **AND** the file `<dir>/j.db.lock` exists, and `<dir>` has the mode 0500
- **WHEN** the user runs `mu server --socket <other>/s.sock --journal-file <dir>/j.db`
- **THEN** the exit status is 1, and stderr names a path in `<dir>`
- **AND** `<dir>/j.db` holds the same bytes as before the run

### Requirement: The server reports a migration
WHEN a migration succeeds, the server SHALL write one line to stderr. The line SHALL name the journal file, the old format, the new format and the copy.

#### Scenario: The line of a migration
- **GIVEN** `<dir>/j.db` is a journal file of the format 1
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr holds one line that contains `<dir>/j.db`, `format 1`, `format 3` and `<dir>/j.db.format-1`

#### Scenario: The line of a move from the format 2
- **GIVEN** `<dir>/j.db` is a journal file of the format 2
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr holds one line that contains `<dir>/j.db`, `format 2`, `format 3` and `<dir>/j.db.format-2`

#### Scenario: No line for a current file
- **GIVEN** `<dir>/j.db` is a journal file of the format 3
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr holds no line with `format 2`, and no file `<dir>/j.db.format-2` exists

### Requirement: A journal file of a later format stops the start
IF the journal file has a format after the format that the build reads, THEN the server SHALL exit with status 1. Its error SHALL name the file, the format of the file and the format that the build reads. The server SHALL NOT change the file.

#### Scenario: A journal of the format 3
- **GIVEN** `<dir>/j.db` is a journal file of the format 3, and a test set its format to 4
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db`, `format 4` and `format 3`, and the exit status is 1
- **AND** `<dir>/j.db` holds the same bytes as before the run
