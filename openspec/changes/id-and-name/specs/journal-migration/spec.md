## MODIFIED Requirements

### Requirement: The server moves an older journal file to the current format
The current format of a journal file SHALL be the format 4. WHEN the server opens a journal file of the format 1, 2 or 3, it SHALL move the file to the format 4 before it serves. The creation time SHALL stay. Each event but a prompt with no visible text SHALL keep its id, its origin, its world name and each other field. IF the file holds no such prompt, THEN the journal id and each sequence number SHALL stay. The move SHALL need no flag and no question.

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
- **GIVEN** a server that moved a journal file with events 1 to 5 to the format 4
- **WHEN** the fake world `alpha/aria` records an event, and the server restarts on the same file
- **THEN** the event has the sequence number 6, and the restart passes the check of the chain

#### Scenario: An empty journal of the format 1
- **GIVEN** `<dir>/j.db` is a journal file of the format 1 with no event
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** the server serves, and the first message of a stream carries the journal id that the file held

#### Scenario: A journal of the format 3
- **GIVEN** `<dir>/j.db` is a journal file of the format 3 with the journal id `<id>`, events 1 to 5 of `alpha/aria` and `beta/bryn`, and no prompt
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`, and a client reads the stream from sequence 1
- **THEN** the first message carries `<id>`
- **AND** the stream gives events 1 to 5
- **AND** each event has the id, the world, the kind, the source, the text and the time that the format 3 file held

### Requirement: A move that loses another event fails
Before the new file takes the place of the journal file, the server SHALL compare the events of the two files. The new file SHALL hold each event of the old file but the prompts with no visible text, in the same order and with the same id, origin, world name, kind, source, text, time, depth and streams. IF it does not, THEN the move SHALL fail, and the journal file SHALL hold the bytes of the old file.

#### Scenario: A new file that lacks a line
- **GIVEN** an old journal file with five lines, and a new file that holds four of them with a valid hash chain
- **WHEN** the server compares the two files
- **THEN** the comparison fails with an error that names the new file
