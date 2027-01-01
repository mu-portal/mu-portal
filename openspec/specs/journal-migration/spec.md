# journal-migration Specification

## Purpose

Defines the move of a journal file of an older format to the format that the build reads. The move happens at the open of the file, and it loses no event but the prompts of a game with no visible text.

## Requirements

### Requirement: The server moves an older journal file to the current format
The current format of a journal file SHALL be the format 5. WHEN the server opens a journal file of the format 1, 2, 3 or 4, it SHALL move the file to the format 5 before it serves. The creation time SHALL stay. Each event but a prompt with no visible text SHALL keep its id, its origin, its world name and each other field but its streams. IF the file holds no such prompt, THEN the journal id and each sequence number SHALL stay. The move SHALL need no flag and no question.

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
- **GIVEN** a server that moved a journal file with events 1 to 5 to the format 5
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

#### Scenario: A journal of the format 4
- **GIVEN** `<dir>/j.db` is a journal file of the format 4 with the journal id `<id>` and events 1 to 5 of `alpha/aria` and `beta/bryn`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`, and a client reads the stream from sequence 1
- **THEN** the first message carries `<id>`
- **AND** the stream gives events 1 to 5
- **AND** each event has the id, the world, the kind, the source, the text and the time that the format 4 file held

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
- **WHEN** a server opens it and moves it to the format 5
- **THEN** `<dir>/j.db.format-1` has the mode 0600 and the format 1
- **AND** a test that reads the copy finds events 1 to 5
- **AND** each hash that the test computes by the rules of the format 1 equals the hash in the copy

#### Scenario: The copy of a file of the format 2
- **GIVEN** a journal file `<dir>/j.db` of the format 2 with events 1 to 5
- **WHEN** a server opens it and moves it to the format 5
- **THEN** `<dir>/j.db.format-2` has the mode 0600 and the format 2, and it holds the same bytes as the file before the run
- **AND** no file `<dir>/j.db.format-1` exists

#### Scenario: The copy outlives a restart
- **GIVEN** a server moved `<dir>/j.db` to the format 5 and made `<dir>/j.db.format-2`
- **WHEN** the server restarts on `<dir>/j.db`
- **THEN** `<dir>/j.db.format-2` holds the same bytes as before the restart

#### Scenario: The copy keeps the removed prompts
- **GIVEN** a journal file `<dir>/j.db` of the format 3 with events 1 to 7, and three of them are prompts with no visible text
- **WHEN** a server opens it and moves it to the format 5
- **THEN** `<dir>/j.db.format-3` has the mode 0600, and it holds the same bytes as the file before the run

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
- **THEN** stderr holds one line that contains `<dir>/j.db`, `format 1`, `format 5` and `<dir>/j.db.format-1`

#### Scenario: The line of a move from the format 2
- **GIVEN** `<dir>/j.db` is a journal file of the format 2
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr holds one line that contains `<dir>/j.db`, `format 2`, `format 5` and `<dir>/j.db.format-2`

#### Scenario: No line for a current file
- **GIVEN** `<dir>/j.db` is a journal file of the format 5
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr holds no line with `moved from format`, and no file `<dir>/j.db.format-5` exists

### Requirement: The move of a file before the format 4 removes each prompt with no visible text
WHEN the server moves a journal file of the format 1, 2 or 3, it SHALL remove each prompt of a game with no visible text, as the capability `event-journal` defines it. The other events SHALL stay in their order. IF the move removes a prompt, THEN the kept events SHALL get sequence numbers with no gap from the first number of the file, and new hashes. A search SHALL find each line under its new number.

#### Scenario: A journal of the format 3 with empty prompts
- **GIVEN** `<dir>/j.db` is a journal file of the format 3 with events 1 to 7
- **AND** event 2 is a prompt of only ESC `[0m`, event 4 is the prompt `HP 10> `, event 5 is a prompt of two color resets, and event 7 is a prompt of only spaces
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`, and a client reads the stream from sequence 1
- **THEN** the stream gives events 1 to 4, which are the old events 1, 3, 4 and 6
- **AND** each event has the id, the origin, the world, the kind, the source, the text and the time that the old file held

#### Scenario: The next event after a removal
- **GIVEN** a server that moved that file
- **WHEN** the fake world `alpha/aria` records an event, and the server restarts on the same file
- **THEN** the event has the sequence number 5, and the restart passes the check of the chain

#### Scenario: A search after a removal
- **GIVEN** a server that moved that file, and the old event 3 is the line `Welcome, bryn.` of `beta/bryn`
- **WHEN** a client searches the lines of `beta/bryn` for `Welcome`
- **THEN** the search gives that line with the sequence number 2, and no other line

#### Scenario: A journal of only empty prompts
- **GIVEN** a journal file of the format 3 with three events, each a prompt with no visible text
- **WHEN** the server opens it
- **THEN** the journal holds no event, and the next event gets the sequence number 1

#### Scenario: A journal of the format 1 with empty prompts
- **GIVEN** a journal file of the format 1 with events 1 to 3, and event 2 is a prompt of only ESC `[0m`
- **WHEN** the server opens it
- **THEN** the journal holds the old events 1 and 3 as events 1 and 2

#### Scenario: A journal that starts after its first event
- **GIVEN** a journal file whose anchor is the number 3, with events 4 to 6, and event 5 is a prompt of only ESC `[0m`
- **WHEN** the server opens it
- **THEN** the journal holds the old events 4 and 6 as events 4 and 5, and the hash of the anchor stays

### Requirement: A move that removes a prompt gives the journal a new id
IF a move removes a prompt with no visible text, THEN the server SHALL give the journal a new journal id. So a client that read the old numbers reads the journal from its start. The origin of each kept event SHALL still name the old journal id and the old sequence number.

#### Scenario: The journal id after a removal
- **GIVEN** `<dir>/j.db` is a journal file of the format 3 with the journal id `<id>`, and event 2 of its events 1 to 7 is a prompt of only ESC `[0m`
- **WHEN** a server moves it to the format 5, and a client subscribes
- **THEN** the first message carries a journal id of 26 characters that is not `<id>`
- **AND** the origin of the old event 3 is `<id>` with the number 3

### Requirement: A move that loses another event fails
Before the new file takes the place of the journal file, the server SHALL compare the events of the two files. The new file SHALL hold each event of the old file but the prompts with no visible text, in the same order and with the same id, origin, world name, kind, source, text, time and depth. A move of a file of the format 4 SHALL lose no event at all. IF it does not, THEN the move SHALL fail, and the journal file SHALL hold the bytes of the old file.

#### Scenario: A new file that lacks a line
- **GIVEN** an old journal file with five lines, and a new file that holds four of them with a valid hash chain
- **WHEN** the server compares the two files
- **THEN** the comparison fails with an error that names the new file

### Requirement: A move names the count of the removed prompts
IF a move removes one prompt or more, THEN the line of the server and the line of `mu migrate --apply` about the move SHALL name the count of the removed prompts, as `1 prompt` or as `<n> prompts`. IF the move removes none, THEN the line SHALL name no count.

#### Scenario: The line of the server with a removal
- **GIVEN** `<dir>/j.db` is a journal file of the format 3, and three of its events are prompts with no visible text
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr holds one line that contains `format 3`, `format 5`, `3 prompts with no visible text` and `<dir>/j.db.format-3`

#### Scenario: The line of the verb with a removal
- **GIVEN** the same journal file, and no server serves `<dir>/s.sock`
- **WHEN** the user runs `mu migrate --apply --server unix://<dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stdout holds one line that contains `format 3`, `format 5` and `3 prompts with no visible text`, and the exit status is 0

#### Scenario: The line of a move that removes one prompt
- **GIVEN** a journal file of the format 3, and one of its events is a prompt with no visible text
- **WHEN** the server moves it
- **THEN** the line about the move contains `1 prompt with no visible text`

#### Scenario: The line of a move with no removal
- **GIVEN** `<dir>/j.db` is a journal file of the format 2 with no prompt
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** no line of stderr contains `no visible text`

### Requirement: The move to the format 5 takes the streams out
WHEN the server moves a journal file to the format 5, it SHALL give each line with the one stream `__player_names` the metadata `mu.reply` = `player_names`. It SHALL give each other event no metadata, and it SHALL drop the streams of each event. Each event SHALL get a new hash. The rules in use SHALL then decide the streams.

#### Scenario: The lines of a file of the format 4
- **GIVEN** `<dir>/j.db` is a journal file of the format 4 for the world `alpha/aria`, with the line `Bob pages: hi` in the stream `old`, the line `Bob waves.` in the stream `main`, and the line `Bob  1:02  3m` in the stream `__player_names`
- **AND** `<dir>` holds the configured world `alpha/aria` and the rule `mine` with `pattern = 'pages: '` and `stream = "new"`, and `global.toml` sets `disable.rules = ["mux-page"]`
- **WHEN** the user runs `mu server --config <dir> --socket <dir>/s.sock --journal-file <dir>/j.db`, and a client reads the stream from sequence 1
- **THEN** `Bob pages: hi` has the one stream `new`, `Bob waves.` has the one stream `main`, and `Bob  1:02  3m` has the one stream `__player_names`
- **AND** a test that reads `<dir>/j.db` finds the metadata `mu.reply` = `player_names` on `Bob  1:02  3m` and on no other event

### Requirement: A journal file of a later format stops the start
IF the journal file has a format after the format that the build reads, THEN the server SHALL exit with status 1. Its error SHALL name the file, the format of the file and the format that the build reads. The server SHALL NOT change the file.

#### Scenario: A journal of a later format
- **GIVEN** `<dir>/j.db` is a journal file of the format 5, and a test set its format to 6
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db`, `format 6` and `format 5`, and the exit status is 1
- **AND** `<dir>/j.db` holds the same bytes as before the run
