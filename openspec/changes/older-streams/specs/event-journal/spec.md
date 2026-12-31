## ADDED Requirements

### Requirement: An event holds metadata
An event of the journal SHALL hold metadata: zero or more keys, each with a text as its value. A key SHALL be there one time at most. A key SHALL have 1 to 64 characters: lower-case letters, digits, `-` and `_`, in parts with a `.` between them. The keys and values of one event SHALL have at most 4096 bytes of UTF-8 together. Only mu SHALL write a key that starts with `mu.`. IF the metadata of an event breaks one of these rules, THEN the journal SHALL refuse the event and SHALL NOT cut a value.

#### Scenario: A line of the game has no metadata
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say'` and `stream = "chat"`, and a server runs with `--config <dir>`, `--journal-file <dir>/j.db` and the fake world `alpha/aria`
- **WHEN** a client sends `hi` to `alpha/aria`, the server stops, and a test reads the event `You say, "hi"` from `<dir>/j.db`
- **THEN** the event has no metadata, and no column of the table `events` holds the text `chat`

#### Scenario: Metadata of 4096 bytes and one more
- **GIVEN** a version 3 backup with the one event 1, whose metadata has the key `x.a` with a value of 4093 letters `v`, and a second backup whose value has 4094 letters `v`, each with a hash that matches
- **WHEN** the user restores each of them into a server of its own that waits for a restore
- **THEN** the first restore has the exit status 0
- **AND** the second one names line 2 on stderr and has the exit status 1, and its journal is empty

#### Scenario: A key that is there two times
- **GIVEN** a version 3 backup with the one event 1, whose metadata has the key `x.a` two times, with the values `1` and `2`, and a hash that matches the value `2`
- **WHEN** the user restores it into a server that waits for a restore
- **THEN** stderr names line 2, the exit status is 1, and the journal is empty

### Requirement: An unknown key of the metadata stays
IF the metadata of an event holds a key that this build does not know, THEN the server SHALL keep the key and its value, and the key SHALL change nothing else. The hash of the event SHALL cover it, and a backup SHALL hold it.

#### Scenario: A key of a later build
- **GIVEN** a version 3 backup `<dir>/b.jsonl` whose event 1 is the line `Bob waves.` with the metadata `mu.later` = `x`
- **WHEN** the user restores it into a server, runs `mu journal backup <dir>/c.jsonl` on that server, and a client reads the stream from sequence 1
- **THEN** the event line of event 1 in `<dir>/c.jsonl` has the metadata `mu.later` = `x` and the hash that `<dir>/b.jsonl` gives it
- **AND** the client gets `Bob waves.` with the one stream `main`

### Requirement: The first message names the version of the streams
The first message of each stream SHALL carry the version of the streams, a text. A change of the rules or of `match_kib` that can change the streams of a line of a world SHALL give another version. So SHALL a world that joins or leaves the configuration, if the journal holds a line of it. Any other change of the configuration SHALL keep the version, and so SHALL a restart of the server. WHEN the version changes, the server SHALL end each open stream after a message that names the new version.

#### Scenario: A rule that changes the streams
- **GIVEN** a server with a journal file and the configured world `alpha/aria`, and a client that reads the stream and got the version `<v1>`
- **WHEN** the user adds the rule `beep` with `pattern = 'beeps you'` and `stream = "pages"` to `global.toml` and runs `mu config reload`
- **THEN** the client gets a message with a version that is not `<v1>`, and its stream ends
- **AND** the first message of its next stream carries that new version

#### Scenario: A rule that changes only a color
- **GIVEN** a server with a journal file and the configured world `alpha/aria`, and a client that reads the stream and got the version `<v1>`
- **WHEN** the user adds the rule `me` with `pattern = 'Aria'` and `style = { fg = "cyan" }` to `global.toml` and runs `mu config reload`
- **THEN** the stream stays open, and the first message of a new stream carries `<v1>`

#### Scenario: A restart with the same rules
- **GIVEN** a server with `--journal-file <dir>/j.db` and `--config <dir>`, and a client got the version `<v1>`
- **WHEN** the server restarts with the same files, and the client subscribes again
- **THEN** the first message carries `<v1>`

#### Scenario: A world that leaves the configuration
- **GIVEN** a server with a journal file and the configured worlds `alpha/aria` and `beta/bryn`, whose journal holds one line of `alpha/aria`, in the stream `main`, and no event of `beta/bryn`, and a client got the version `<v1>`
- **WHEN** the user removes `beta/bryn` and a client opens a stream, and the user then removes `alpha/aria` and a client opens another stream
- **THEN** the first message of the first stream carries `<v1>`, and the first message of the second stream carries another version

### Requirement: Another version of the streams resets the client
WHEN the first message of a stream carries the journal id that the client holds and another version of the streams, the client SHALL subscribe from sequence 1. It SHALL drop its events at the first message of that stream.

#### Scenario: The rules changed while the client was away
- **GIVEN** a client read the events 1 to 5 of a journal file, event 3 is `Bob beeps you.` with the one stream `main`, and the client lost its stream
- **WHEN** the user adds the rule `beep` with `pattern = 'beeps you'` and `stream = "pages"`, runs `mu config reload`, and the client subscribes again
- **THEN** the client drops its events and reads the events 1 to 5 again
- **AND** event 3 has the one stream `pages`

## MODIFIED Requirements

### Requirement: Each event carries its streams
Each event that a client gets SHALL carry the field `streams`, with 1 to 8 stream names. The server SHALL find the streams when it gives the event. The journal SHALL NOT keep them as a part of the event. A line of the game SHALL have the streams that the line rules in use give it. An event that no rule sends elsewhere SHALL have the one stream `main`. A stream from an earlier sequence number SHALL carry the same streams as the live stream, as long as the rules stay the same.

#### Scenario: A live event and a replay
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\[Public\]'` and `stream = ["public", "main"]`
- **AND** a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client sends `[Public] hi` to `alpha/aria`, and a second client then reads the stream from sequence 1
- **THEN** both clients get the game event `You say, "[Public] hi"` with the streams `public` and `main`, and with the same `id`
- **AND** both clients get the game event `Welcome, aria.` with the one stream `main`

#### Scenario: No event without a stream
- **GIVEN** a server runs with the fake world `alpha/aria`
- **WHEN** a client sends `hi` and `@drop` to `alpha/aria`, and reads the stream
- **THEN** each event on the stream has at least one stream

### Requirement: A client resumes without a gap
A client that loses its stream SHALL subscribe again from the sequence number after the last event it read. The events of both streams together SHALL hold each sequence number that the journal holds, exactly once and in order. A new journal id SHALL tell the client that the journal is a new one. In that case the client SHALL subscribe from sequence 1, and drop its events at the first message of that stream. A new server instance id alone SHALL NOT reset the client.

#### Scenario: Resume after a cut connection
- **GIVEN** a client reads the stream through a relay
- **WHEN** the relay cuts the connection, the server records two events, and the client resumes
- **THEN** the client reads each sequence number once, in order, with no gap

#### Scenario: Resume after a restart of the server
- **GIVEN** a client read events 1 to 5 from a server with `--journal-kind memory`, and one of them has the text `before`
- **WHEN** the server restarts with `--journal-kind memory`, a test sends `after` to `alpha/aria`, and the client resumes
- **THEN** the first message of the new stream carries a different journal id
- **AND** the first event that the client holds after the reset has the sequence number 1
- **AND** the client holds no event with the text `before`

#### Scenario: Resume after a restart of a server with a journal file
- **GIVEN** a client read events 1 to 5 from a server with `--journal-file <dir>/j.db`, and one of them has the text `before`
- **WHEN** the server restarts with `--journal-file <dir>/j.db`, a test sends `after` to `alpha/aria`, and the client resumes
- **THEN** the client does not reset, and it still holds the event with the text `before`
- **AND** the next event that the client reads has the sequence number 6
- **AND** the client reads the event with the text `after` once, with no gap before it

#### Scenario: Resume after the journal dropped the next number
- **GIVEN** a memory journal with a limit of 4 events, and a client that read events 1 and 2 and then lost its stream
- **WHEN** the journal records events 3 to 7, so it holds events 4 to 7, and the client subscribes again from sequence 3
- **THEN** the first message carries the oldest sequence number 4
- **AND** the client then reads the events 4, 5, 6 and 7, each once and in order

#### Scenario: The journal changes again before the new subscribe
- **GIVEN** a client read the events 1 to 6 of one journal, and lost its stream
- **AND** the first message of its next stream named a second journal with the last sequence number 500
- **WHEN** the client subscribes from sequence 1, and the first message of that stream names a third journal with the last sequence number 2
- **THEN** the client resets one time, to the third journal with the last sequence number 2

#### Scenario: A resume names the last number
- **GIVEN** a client read the events 1 to 6 of a journal, and then lost its stream
- **WHEN** the first message of the next stream names the same journal with the last sequence number 9
- **THEN** the client resumes with the last sequence number 9, and it does not reset

### Requirement: Each event of the file is chained by a hash
Each event in a journal file SHALL carry a SHA3-512 hash. The hash of event n SHALL cover the hash of event n-1 and each field of event n, its metadata included. For the world of the event, the hash SHALL cover the 16 bytes of the id of the world, and not the world name. The hash before the first event SHALL be the SHA3-512 hash of three parts. The parts are the text `mu-journal-v3`, a zero byte and the 16 bytes of the journal id. The decision page for the journal storage states the encoding.

#### Scenario: A test recomputes the chain
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` recorded events 1 to 5, and then stopped
- **WHEN** a test reads the journal id and each event from `<dir>/j.db`
- **AND** the test computes each hash from the journal id, the id of the world and the fields
- **THEN** each hash that the test computes equals the hash that the file holds for that event

### Requirement: The journal file keeps each event across a restart
A server that opens a journal file SHALL keep each event that the file holds, with its sequence number, its id and its fields. The one exception is the move of a file of the format 1, 2 or 3, which removes each prompt with no visible text. The next event that it records SHALL take the number after the last number in the file. The file SHALL keep every event, with no limit.

#### Scenario: Events outlive a restart
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` recorded events 1 to 5, and one of them is the player event `before`
- **WHEN** the server stops, a new server starts with `--journal-file <dir>/j.db` and the fake world `alpha/aria`, and a client reads the stream from sequence 1
- **THEN** the stream holds the player event `before` with the same sequence number and the same `id` as before the restart
- **AND** the first event that the new server records has the number after the last number in the file

#### Scenario: A read of one world after a restart
- **GIVEN** a server with `--journal-file <dir>/j.db` recorded `a1` for `alpha/aria` and `b1` for `beta/bryn`, and then stopped
- **WHEN** a new server starts with `--journal-file <dir>/j.db`, and a caller reads the events of `alpha/aria` from sequence 1
- **THEN** the read gives `a1` and no event of `beta/bryn`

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
- **GIVEN** `<dir>/j.db` is a journal file of the format 5, and a test set its format to 6
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db --check`
- **THEN** stderr contains `<dir>/j.db` and `format 6`, and the exit status is 1

#### Scenario: The format 3 passes the check
- **GIVEN** `<dir>/j.db` is a journal file of the format 3
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db --check`
- **THEN** the exit status is 0
- **AND** `<dir>/j.db` holds the same bytes as before the run, and no file `<dir>/j.db.format-3` exists

#### Scenario: The format 4 passes the check
- **GIVEN** `<dir>/j.db` is a journal file of the format 4
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db --check`
- **THEN** the exit status is 0
- **AND** `<dir>/j.db` holds the same bytes as before the run, and no file `<dir>/j.db.format-4` exists

### Requirement: Each world of the journal has an id
Each world that the server loads, and each world with an event in a journal file, SHALL have an id, a ULID. WHEN the server loads a world whose name the journal does not hold, the journal SHALL make the id and store it before the server lists the world. The file SHALL hold the id and the current name of each world, and no two worlds SHALL have the same name. Each event SHALL store the id of its world. The id of a world SHALL never change.

#### Scenario: The ids of two worlds
- **GIVEN** a server with `--journal-file <dir>/j.db` recorded events for the fake worlds `alpha/aria` and `beta/bryn`, and then stopped
- **WHEN** a test reads each world and each event from `<dir>/j.db`
- **THEN** the file holds one id of 16 bytes for `alpha/aria` and another for `beta/bryn`
- **AND** each event of `alpha/aria` stores the id of `alpha/aria`

#### Scenario: An id outlives a restart
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` recorded events 1 to 5, and then stopped
- **WHEN** a new server starts on the same file, records event 6 for `alpha/aria`, and stops
- **THEN** event 6 stores the same id as event 1

#### Scenario: A loaded world with no event
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` recorded no event, and then stopped
- **WHEN** a test reads each world from `<dir>/j.db`
- **THEN** the file holds one id of 16 bytes for `alpha/aria`, and the format of the file is 5

#### Scenario: The first event stores the id of the load
- **GIVEN** a server with a journal file gave the fake world `alpha/aria` the id `<id>` at its load
- **WHEN** `alpha/aria` records its first event
- **THEN** the event stores the id `<id>`

#### Scenario: A journal file of an older build
- **GIVEN** a journal file of the format 4 that an older build wrote, with events of `alpha/aria` under the id `<id>`
- **WHEN** a server of this build starts on the file with the world `alpha/aria`, and a client calls `ListWorlds`
- **THEN** `alpha/aria` has the id `<id>`, and each hash of the file checks
