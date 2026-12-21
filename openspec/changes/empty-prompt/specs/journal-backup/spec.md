# Spec Delta

## MODIFIED Requirements

### Requirement: mu journal restore puts a backup in the place of an empty journal
`mu journal restore <file>` SHALL send the backup in `<file>` to the server. The server SHALL check the backup, and put a journal file with its events in the place of its journal, without each prompt with no visible text. The verb SHALL print `<file>: <n> events restored to the journal <journal id>` and exit with status 0, where `<n>` counts the events of the restored journal.

#### Scenario: A restore into a new journal
- **GIVEN** a backup `<dir>/b.jsonl` of a journal with events 1 to 5 and no prompt with no visible text, and a server with `--journal-file <dir>/new.db --wait-for-restore`
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl` on its socket
- **THEN** stdout is `<dir>/b.jsonl: 5 events restored to the journal <id>` and a line end, where `<id>` is the journal id of the backup
- **AND** the first message of a new stream carries `<id>`, and the stream from sequence 1 gives the 5 events of the backup
- **AND** after the server restarts with `--journal-file <dir>/new.db`, a backup of it holds the same lines as `<dir>/b.jsonl` but the `mu` field of the header

### Requirement: A restored journal keeps the identity of the backup
WHERE the backup holds no prompt with no visible text, the restored journal SHALL have the journal id, the creation time, the anchor, the sequence numbers, the event ids and the origins of the backup. For a version 2 backup, it SHALL also have the world keys and the hashes of the backup. For a version 1 backup, it SHALL have new world keys and new hashes. The next start of the server on the restored file SHALL pass the check of the chain.

#### Scenario: The journal goes on after a restore
- **GIVEN** a journal restored from a backup of events 1 to 5
- **WHEN** the fake world `alpha/aria` records an event
- **THEN** the event has the sequence number 6, and the next start of the server passes the check of the chain

#### Scenario: A restored world keeps its key
- **GIVEN** a version 2 backup in which each event of `alpha/aria` has the `world_key` `<key>`
- **WHEN** the user restores it, the fake world `alpha/aria` records an event, and the user makes a new backup
- **THEN** the line of the new event has the `world_key` `<key>`

### Requirement: A restore ends each open stream
After a restore, the server SHALL end each stream that was open before it. A client that subscribes again SHALL get the journal id of the restored journal in the first message.

#### Scenario: A client sees the restored journal
- **GIVEN** a client subscribed to a server that waits for a restore, and read the journal id of the empty journal
- **WHEN** the user restores a backup with no prompt into the server
- **THEN** the stream of the client ends, and the first message of its next stream carries the journal id of the backup

## ADDED Requirements

### Requirement: A restore leaves out each prompt with no visible text
WHEN a backup holds a prompt of a game with no visible text, a restore SHALL check the chain of the whole backup and SHALL then leave that prompt out. The other events SHALL keep their order, their ids, their origins, their worlds and each other field. They SHALL get sequence numbers with no gap and new hashes, and the journal SHALL get a new journal id. A second line on stdout SHALL be `<file>: left out <m> prompts with no visible text`.

#### Scenario: A restore of a backup with empty prompts
- **GIVEN** a version 2 backup `<dir>/b.jsonl` of a journal with the journal id `<id>` and events 1 to 7, and the events 2, 5 and 7 are prompts with no visible text
- **AND** a server with `--journal-file <dir>/new.db --wait-for-restore`
- **WHEN** the user runs `mu journal restore <dir>/b.jsonl` on its socket
- **THEN** the first line on stdout is `<dir>/b.jsonl: 4 events restored to the journal <new>`, where `<new>` is not `<id>`
- **AND** the second line is `<dir>/b.jsonl: left out 3 prompts with no visible text`, and the exit status is 0
- **AND** a stream from sequence 1 carries `<new>` and gives the old events 1, 3, 4 and 6 as events 1 to 4
- **AND** after a restart of the server on `<dir>/new.db`, the start passes the check of the chain

#### Scenario: A restore that leaves out one prompt
- **GIVEN** a backup `<dir>/b.jsonl` in which one event is a prompt with no visible text
- **WHEN** the user restores it
- **THEN** the second line on stdout is `<dir>/b.jsonl: left out 1 prompt with no visible text`

#### Scenario: A backup of only empty prompts
- **GIVEN** a backup with three events, each a prompt with no visible text
- **WHEN** the server restores it
- **THEN** the restore succeeds, and the journal holds no event

#### Scenario: A changed empty prompt
- **GIVEN** that backup, in which the user changed the text of event 2 to two spaces
- **WHEN** the user runs `mu journal restore` with it on a server that waits for a restore
- **THEN** stderr names line 3, the exit status is 1, and the server still waits for a restore with an empty journal

#### Scenario: A version 1 backup with empty prompts
- **GIVEN** a version 1 backup of events 1 to 3, and event 2 is a prompt of only ESC `[0m`
- **WHEN** the server restores it
- **THEN** the journal holds the old events 1 and 3 as events 1 and 2, with a new journal id
