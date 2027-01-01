# event-journal Specification

## Purpose
Defines the journal of events that the server keeps for all worlds, and the one event stream through which a client reads it and resumes.

## Requirements

### Requirement: One sequence for all worlds
The server SHALL give each event a sequence number. The numbers SHALL start at 1 and grow by 1 for each event, across all worlds, with no gap. Each event SHALL carry the name of its world, its kind, its source and its text.

#### Scenario: Events of two worlds share one sequence
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** a client sends `one` to `alpha/aria` and `two` to `beta/bryn`, and reads the stream from sequence 1
- **THEN** the sequence numbers of the events are 1, 2, 3 and so on, with no gap and no repeat
- **AND** each event names `alpha/aria` or `beta/bryn` as its world

### Requirement: Each event names its source
Each event SHALL have exactly one source. The sources are the game, the player, a script, the system and a credential. A line from the game SHALL have the source game. A line that a client sends SHALL have the source player. A connect or a disconnect SHALL have the source system. A login line SHALL have the source credential. A typed text SHALL have the source player.

#### Scenario: Sources of a session
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client sends the line `hello` to `alpha/aria` and reads the stream
- **THEN** the event of the connect has the source system
- **AND** the event of the login line has the source credential
- **AND** the event of the sent line `hello` has the source player
- **AND** the event of the echo of `hello` from the fake world has the source game

#### Scenario: The source of a typed text
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `RecordTyped` for `alpha/aria` with `look` and reads the stream
- **THEN** the `typed` event `look` has the source player

### Requirement: The journal never holds a password
The server SHALL send the real password to the game. The server SHALL mask each event of a world before the journal records it. To mask, it SHALL replace each occurrence of the password of that world with `****`. If the result still holds the password, the whole text SHALL become `****`. No event, and no line that the server writes to stderr or to its log, SHALL contain the password.

#### Scenario: The password is replaced
- **GIVEN** the environment variable `ALPHA_PW` holds `s3cret-pw`, and the fake world `alpha/aria` reads its password from it
- **WHEN** the world connects and logs in
- **THEN** the stream holds a game event with the text `Welcome, aria.`
- **AND** the stream holds a login event with the text `connect aria ****`
- **AND** no event in the stream contains `s3cret-pw`
- **AND** the stderr of the server does not contain `s3cret-pw`

#### Scenario: A typed password is masked
- **GIVEN** the fake world `alpha/aria` reads its password `s3cret-pw` from `ALPHA_PW`
- **WHEN** a client sends `my pw is s3cret-pw` to `alpha/aria`
- **THEN** the stream holds a player event with the text `my pw is ****`
- **AND** the stream holds a game event with the text `You say, "my pw is ****"`
- **AND** no event in the stream contains `s3cret-pw`

#### Scenario: A password with a star
- **GIVEN** the password of the fake world `alpha/aria` is `a*`
- **WHEN** a client sends `aa*` to `alpha/aria`
- **THEN** the player event of the line has the text `****`
- **AND** no event in the stream contains `a*`

### Requirement: A password that cannot be masked is refused
At the start, the server SHALL refuse a password that `****` holds, and a password with CR or LF. It SHALL write an error that names the world and the variable, and exit with status 1.

#### Scenario: A password of stars is refused
- **GIVEN** the environment variable `ALPHA_PW` holds `**`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --fake-world alpha/aria=env:ALPHA_PW`
- **THEN** stderr contains `alpha/aria` and `ALPHA_PW`
- **AND** the exit status is 1

### Requirement: A stream starts from a sequence number
The `Subscribe` call SHALL take the first sequence number the client wants. The stream SHALL send every recorded event from that number in order, and then each new event as it arrives. 0 and 1 SHALL both mean the start of the journal. The first message of each stream SHALL carry the id of the server instance and the last sequence number at the time of the call. It SHALL also carry the oldest sequence number that the journal holds at that time, or 0 for an empty journal.

#### Scenario: A stream from the middle
- **GIVEN** the journal holds events 1 to 6
- **WHEN** a client subscribes from sequence 4
- **THEN** the first message carries the id of the server instance, the last sequence number 6 and the oldest sequence number 1
- **AND** the stream then sends the events 4, 5 and 6 in order
- **AND** the next event that the server records arrives on the same stream as event 7

#### Scenario: A stream from 0
- **GIVEN** the journal holds events 1 to 6
- **WHEN** a client subscribes from sequence 0
- **THEN** the stream sends the events 1 to 6 in order after the first message

#### Scenario: A stream from the next number
- **GIVEN** the journal holds events 1 to 6
- **WHEN** a client subscribes from sequence 7
- **THEN** the first message carries the last sequence number 6
- **AND** the next event on the stream is the next event that the server records, as event 7

#### Scenario: A stream from an empty journal
- **GIVEN** a journal that holds no event
- **WHEN** a client subscribes from sequence 1
- **THEN** the first message carries the last sequence number 0 and the oldest sequence number 0

#### Scenario: A stream past the end carries the oldest number
- **GIVEN** the journal holds events 1 to 6
- **WHEN** a client subscribes from sequence 8
- **THEN** the first message carries the last sequence number 6 and the oldest sequence number 1
- **AND** the stream then ends with the code `out_of_range`

### Requirement: A stream past the end ends
The first number of a `Subscribe` call can be greater than the last sequence number plus 1. Then the stream SHALL send the first message and end with the code `out_of_range`. Thus a client that resumes after a restart reads the journal id and the new server instance id first.

#### Scenario: A stream past the end
- **GIVEN** the journal holds events 1 to 6
- **WHEN** a client subscribes from sequence 8
- **THEN** the first message carries the journal id, the id of the server instance and the last sequence number 6
- **AND** the stream then ends with the code `out_of_range`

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

### Requirement: A slow subscriber cannot block the server
If a subscriber falls too far behind the live events, the server SHALL end its stream with the code `resource_exhausted`. The other subscribers and the worlds SHALL go on without a pause.

#### Scenario: A subscriber that does not read
- **GIVEN** a journal whose live buffer holds 4 events, one subscriber that reads nothing yet, and a second subscriber that reads
- **WHEN** the journal records 5 events, and the first subscriber then reads
- **THEN** the first read of the first subscriber gives a lag
- **AND** the stream of that subscriber ends with the code `resource_exhausted`
- **AND** the second subscriber reads every event, in order

#### Scenario: A subscriber at the edge of the buffer
- **GIVEN** a journal whose live buffer holds 4 events, and one subscriber that reads nothing yet
- **WHEN** the journal records 4 events, and the subscriber then reads
- **THEN** the subscriber reads the events 1 to 4 in order

### Requirement: Each event has a unique id
Each event SHALL carry the field `id`. The `id` SHALL be a ULID, and the server SHALL make it at the record of the event. No two events SHALL have the same id, also across a restart of the server. A stream from an earlier sequence number SHALL carry the same id for each event as the live stream. This SHALL hold also across a restart of a server with a journal file. The sequence number SHALL stay the order and the point of resume.

#### Scenario: Ids in one stream
- **GIVEN** a server runs with the fake world `alpha/aria`
- **WHEN** a client sends `one`, `two` and `three` to `alpha/aria` and reads the stream
- **THEN** each event on the stream has an `id` of 26 characters
- **AND** no two events on the stream have the same `id`

#### Scenario: Ids after a restart
- **GIVEN** a client read the ids of the events of a server with `--journal-kind memory` and the fake world `alpha/aria`
- **AND** the server then restarted with the same flags
- **WHEN** the client reads the stream from sequence 1
- **THEN** no event on the new stream has an `id` that the client read before

#### Scenario: Ids after a restart with a journal file
- **GIVEN** a client read the events 1 to 5 and their ids from a server with `--journal-file <dir>/j.db`, and the server then restarted with `--journal-file <dir>/j.db`
- **WHEN** a test sends `after` to `alpha/aria`, and the client reads the stream from sequence 1
- **THEN** the events 1 to 5 carry the same ids as before the restart
- **AND** no event after event 5 has an id that the client read before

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

### Requirement: A stream from a dropped number starts at the oldest kept event
A journal can drop its oldest events. A `Subscribe` call can ask for a number below the oldest kept number. Then the stream SHALL start at the oldest kept event. The first message SHALL carry that oldest number, so the client can tell that events are missing.

#### Scenario: A subscribe below the oldest kept event
- **GIVEN** a memory journal with a limit of 4 events that recorded events 1 to 6, so it holds events 3 to 6
- **WHEN** a client subscribes from sequence 1
- **THEN** the first message carries the last sequence number 6 and the oldest sequence number 3
- **AND** the stream then sends the events 3, 4, 5 and 6 in order

### Requirement: A stream never skips a number
After its first event, a stream SHALL send each sequence number in order with no gap. The journal can drop the next number before the stream sends it. Then the stream SHALL end with the code `resource_exhausted`, as for a subscriber that falls behind. A new `Subscribe` then starts at the oldest kept event.

#### Scenario: The journal drops the next number while a stream reads
- **GIVEN** a memory journal with a limit of 4 events holds events 1 to 4
- **AND** a subscriber from sequence 1 reads its backlog 2 events at a time, and it read event 1
- **WHEN** the journal records events 5, 6 and 7, so it holds events 4 to 7, and the subscriber reads again
- **THEN** the subscriber reads event 2, and then its stream ends with the code `resource_exhausted`
- **AND** a new subscribe from sequence 3 starts at event 4, and its first message carries the oldest sequence number 4

### Requirement: The memory journal keeps a bounded number of events
The memory journal SHALL keep at most a fixed number of events. When it is full, each new event SHALL drop the oldest event. The memory journal of `mu server` SHALL keep at most 100,000 events. The sequence numbers SHALL go on with no gap after a drop.

#### Scenario: A full journal drops its oldest event
- **GIVEN** a memory journal with a limit of 4 events
- **WHEN** it records events 1 to 6
- **THEN** the journal holds events 3 to 6, its oldest sequence number is 3 and its last sequence number is 6
- **AND** the next event that it records has the sequence number 7

#### Scenario: The limit of the server journal
- **GIVEN** the memory journal that `mu server` uses
- **WHEN** it records 100,001 events
- **THEN** its oldest sequence number is 2 and its last sequence number is 100001

### Requirement: The journal reads the events of one world
The journal SHALL read the events of one world from a sequence number, in order, at most a given count at a time. The read SHALL hold no event of another world. A read from a number below the oldest kept event SHALL start at the oldest kept event of that world. A read past the last number SHALL give no event.

#### Scenario: A read of one world
- **GIVEN** a journal that recorded `a1` for `alpha/aria`, `b1` for `beta/bryn`, `a2` for `alpha/aria` and `b2` for `beta/bryn`
- **WHEN** a caller reads the events of `alpha/aria` from sequence 1
- **THEN** the read gives `a1` with the sequence number 1 and `a2` with the sequence number 3, in that order

#### Scenario: A read of one world in pages
- **GIVEN** a journal that recorded five events for `alpha/aria`
- **WHEN** a caller reads the events of `alpha/aria` from sequence 1 with a count of 2
- **AND** the caller reads again from the number after the last event it got
- **THEN** the first read gives the sequence numbers 1 and 2, and the second read gives 3 and 4

#### Scenario: A read of one world below the oldest kept event
- **GIVEN** a memory journal with a limit of 4 events that recorded six events for `alpha/aria`, so it holds events 3 to 6
- **WHEN** a caller reads the events of `alpha/aria` from sequence 1
- **THEN** the read gives the sequence numbers 3, 4, 5 and 6

#### Scenario: A read past the last number
- **GIVEN** a journal that holds events 1 to 6
- **WHEN** a caller reads the events of `alpha/aria`, or of every world, from sequence 9
- **THEN** each read gives no event

### Requirement: A failed record waits and tries again
If the journal fails to record an event of a world, the session of that world SHALL try again with a backoff. The first wait SHALL be 100 milliseconds, and each wait SHALL double, up to 10 seconds. While it waits, the world SHALL read nothing from the game. If a try succeeds, the event SHALL keep its place before each later event of that world.

#### Scenario: The journal recovers during the wait
- **GIVEN** a connected world `alpha/aria` and a journal that fails its next 3 records
- **WHEN** the game sends the line `one` and then the line `two`
- **THEN** the journal records `one` and then `two`, with no other event of `alpha/aria` between them
- **AND** the world stays connected

#### Scenario: The journal recovers on the last try
- **GIVEN** a connected world `alpha/aria` and a journal that fails its next 8 records
- **WHEN** the game sends the line `one`
- **THEN** the journal records `one` 22.7 seconds after the first failure
- **AND** the world stays connected

#### Scenario: Other worlds go on during a wait
- **GIVEN** connected worlds `alpha/aria` and `beta/bryn`, and a journal that fails each record of `alpha/aria` only
- **WHEN** the game of `alpha/aria` sends `one`, and then the game of `beta/bryn` sends `two`
- **THEN** the journal records `two` while `alpha/aria` is still connected and still waits

### Requirement: A record that fails for 30 seconds disconnects the world
The session SHALL stop trying before the sum of its waits passes 30 seconds. If no try succeeds, the world SHALL disconnect. The server SHALL then log an error that names the world and the cause. The session SHALL try once to record the disconnect, with no wait. The world SHALL NOT connect again by itself, even with a reconnect policy. A later connect of the world SHALL record events again.

#### Scenario: The journal fails for 30 seconds
- **GIVEN** a connected world `alpha/aria` with a reconnect policy, and a journal that fails each record
- **WHEN** the game sends the line `one`, and 30 seconds pass
- **THEN** the state of `alpha/aria` is disconnected
- **AND** the log holds an error that names `alpha/aria` and the journal error
- **AND** the world does not try to connect again by itself

#### Scenario: A connect after the journal recovers
- **GIVEN** the world `alpha/aria` disconnected after 30 seconds of failed records
- **WHEN** the journal works again, and a client connects `alpha/aria`
- **THEN** the journal records the connect of `alpha/aria`

#### Scenario: A halt records the disconnect when the journal works again
- **GIVEN** a connected world `alpha/aria`, and a journal that fails its next 9 records and then works
- **WHEN** the game sends the line `one`
- **THEN** the state of `alpha/aria` is disconnected
- **AND** the journal holds a disconnect event of `alpha/aria`
- **AND** the journal holds no event with the text `one`

### Requirement: A line that went to the game is reported when its record fails
A `Send` or a `Login` writes its line to the game before the journal records it. If the record fails for good, the call SHALL fail with an error that says that the line went to the game. The API SHALL give that error the code `internal`, so a client does not send the line again.

#### Scenario: A send whose record fails
- **GIVEN** a connected world `alpha/aria`, and a journal that fails each record
- **WHEN** a client sends `hello` to `alpha/aria`
- **THEN** the game got the line `hello` exactly once
- **AND** the call fails with an error whose text says that the line went to the game
- **AND** the API gives that error the code `internal`

### Requirement: A journal failure names its cause once
The error of a failed journal call SHALL name the cause once. A subscribe that fails because the journal cannot read SHALL fail with `the journal failed: ` and the cause, with no repeat of those words.

#### Scenario: A subscribe on a journal that cannot read
- **GIVEN** a journal whose next read fails with the cause `the disk is full`
- **WHEN** a client subscribes from sequence 1
- **THEN** the error text is `the journal failed: the disk is full`

### Requirement: A journal failure ends a stream with unavailable
If the journal fails to read while a stream sends its backlog, the stream SHALL end with the code `unavailable`, and the server SHALL log the cause. The client can subscribe again.

#### Scenario: A read that fails in the middle of a backlog
- **GIVEN** a journal that holds events 1 to 4 and whose reads fail after the first page, and a stream from sequence 1 with pages of 2
- **WHEN** the stream has sent events 1 and 2
- **THEN** the stream ends with the code `unavailable`

### Requirement: The server keeps its journal in a file
By default, `mu server` SHALL keep its journal in the file `mu/journal.db` under `XDG_DATA_HOME`. An empty or relative `XDG_DATA_HOME` SHALL count as unset, and then the file SHALL be `.local/share/mu/journal.db` under `HOME`. This is the kind `db` of `--journal-kind`, the default. `--journal-file <path>`, then `MU_JOURNAL_FILE`, SHALL name another file. If the file does not exist, the server SHALL create it.

#### Scenario: The default file
- **GIVEN** `XDG_DATA_HOME` is `<dir>/data`, and no `--journal-kind`, `MU_JOURNAL_KIND`, `--journal-file` or `MU_JOURNAL_FILE` is set
- **WHEN** the user runs `mu server --socket <dir>/s.sock --fake-world alpha/aria`
- **THEN** the file `<dir>/data/mu/journal.db` exists while the server serves

#### Scenario: The default file with no data directory
- **GIVEN** `XDG_DATA_HOME` is empty and `HOME` is `<dir>/home`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --fake-world alpha/aria`
- **THEN** the file `<dir>/home/.local/share/mu/journal.db` exists while the server serves

#### Scenario: The flag names the file
- **GIVEN** `MU_JOURNAL_FILE` is `<dir>/other.db`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db --fake-world alpha/aria`
- **THEN** the file `<dir>/j.db` exists while the server serves
- **AND** no file `<dir>/other.db` exists

### Requirement: The server keeps its journal in memory on request
`--journal-kind memory`, or `MU_JOURNAL_KIND` with the value `memory`, SHALL make the server keep its journal in memory and write no journal file. A journal file, from `--journal-file` or from `MU_JOURNAL_FILE`, together with the kind `memory` SHALL be a usage error with exit status 2.

#### Scenario: A memory journal writes no file
- **GIVEN** `XDG_DATA_HOME` is `<dir>/data`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-kind memory --fake-world alpha/aria`, and a client sends `hi` to `alpha/aria`
- **THEN** the stream holds the player event `hi`
- **AND** no file `<dir>/data/mu/journal.db` exists

#### Scenario: A journal file with a memory journal
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-kind memory --journal-file <dir>/j.db`
- **THEN** the exit status is 2
- **AND** no file `<dir>/j.db` exists

#### Scenario: A journal file variable with a memory journal
- **GIVEN** `MU_JOURNAL_FILE` is `<dir>/j.db`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-kind memory`
- **THEN** the exit status is 2
- **AND** no file `<dir>/j.db` exists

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

### Requirement: The first message carries the journal id
The first message of each stream SHALL carry the journal id, beside the id of the server instance.

#### Scenario: The journal id in the first message
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` serves
- **WHEN** a client subscribes from sequence 1
- **THEN** the first message carries a journal id of 26 characters and a server instance id
- **AND** a stream from sequence 99 carries the same journal id in its first message, and then ends with the code `out_of_range`

### Requirement: Each event of the file records its origin
Each event in a journal file SHALL record its origin: the journal id and the sequence number under which a journal first recorded it. An event that the server records SHALL have the journal id of its own file and its own sequence number as its origin. The hash of the event SHALL cover its origin.

#### Scenario: The origin of a recorded event
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` recorded events 1 to 5, and then stopped
- **WHEN** a test reads the journal id and each event from `<dir>/j.db`
- **THEN** the origin of each event is the journal id of the file and the sequence number of that event

### Requirement: Each event of the file is chained by a hash
Each event in a journal file SHALL carry a SHA3-512 hash. The hash of event n SHALL cover the hash of event n-1 and each field of event n, its metadata included. For the world of the event, the hash SHALL cover the 16 bytes of the id of the world, and not the world name. The hash before the first event SHALL be the SHA3-512 hash of three parts. The parts are the text `mu-journal-v3`, a zero byte and the 16 bytes of the journal id. The decision page for the journal storage states the encoding.

#### Scenario: A test recomputes the chain
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` recorded events 1 to 5, and then stopped
- **WHEN** a test reads the journal id and each event from `<dir>/j.db`
- **AND** the test computes each hash from the journal id, the id of the world and the fields
- **THEN** each hash that the test computes equals the hash that the file holds for that event

### Requirement: A journal file that does not match its chain stops the start
At start, the server SHALL check the hash of each event in the journal file, and that the chain ends at the last event that the file recorded. If a hash does not match, the server SHALL exit with status 1. Its error on stderr SHALL name the file and the first bad event, as `event <n>`. The server SHALL NOT change the file or its `-wal` file, also when the last change of the file is still in the `-wal` file.

#### Scenario: A changed event
- **GIVEN** a journal file `<dir>/j.db` with events 1 to 5, and a test changed the text of event 3 in the file
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db` and `event 3`
- **AND** stderr does not contain `event 4`
- **AND** the exit status is 1
- **AND** the file `<dir>/j.db` holds the same bytes as before the run

#### Scenario: A changed event in the WAL
- **GIVEN** a journal file `<dir>/j.db` with events 1 to 5, and a test changed the text of event 3 through SQLite and left the change in `<dir>/j.db-wal`
- **WHEN** the file journal opens `<dir>/j.db`
- **THEN** the open fails with `event 3`
- **AND** `<dir>/j.db-wal` holds the same bytes as before the open

#### Scenario: A deleted last event
- **GIVEN** a journal file `<dir>/j.db` with events 1 to 5, and a test deleted event 5 from the file
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db` and `event 5`
- **AND** the exit status is 1

### Requirement: A journal file that cannot open stops the start
If the server cannot open or create its journal file, it SHALL exit with status 1, and its error on stderr SHALL name the file and the cause. It SHALL NOT fall back to a memory journal. A path that is a symbolic link or not a plain file SHALL stop the start. A `-journal` file with data next to the file SHALL stop the start, and so SHALL a `-wal` file with data next to a missing or empty file, with an error that names the `-wal` file. The server SHALL NOT change these paths.

#### Scenario: A file that is not a journal
- **GIVEN** `<dir>/j.db` holds the text `not a journal`
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db`
- **AND** the exit status is 1
- **AND** `<dir>/j.db` still holds the text `not a journal`

#### Scenario: A WAL with no journal
- **GIVEN** `<dir>/j.db-wal` holds the text `pages`, and no file `<dir>/j.db` exists
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db-wal`
- **AND** the exit status is 1
- **AND** no file `<dir>/j.db` exists, and `<dir>/j.db-wal` still holds the text `pages`

#### Scenario: A linked journal file
- **GIVEN** `<dir>/j.db` is a symbolic link to `<dir>/real.db`, which does not exist
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db` and `symbolic link`
- **AND** the exit status is 1
- **AND** no file `<dir>/real.db` exists

#### Scenario: A directory at the path of the file
- **GIVEN** `<dir>/j.db` is a directory with the mode 0755
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db` and `not a file`
- **AND** the exit status is 1
- **AND** `<dir>/j.db` keeps the mode 0755

#### Scenario: A directory that cannot be made
- **GIVEN** `<dir>/f` is a file
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/f/j.db`
- **THEN** stderr contains `<dir>/f`
- **AND** the exit status is 1

### Requirement: One server for each journal file
Only one server SHALL use a journal file at a time. A second server that names the same file SHALL exit with status 1. Its error SHALL name the file and say that another server uses it.

#### Scenario: Two servers on one file
- **GIVEN** a server serves `<dir>/a.sock` with `--journal-file <dir>/j.db`
- **WHEN** the user runs `mu server --socket <dir>/b.sock --journal-file <dir>/j.db`
- **THEN** stderr contains `<dir>/j.db`
- **AND** the exit status is 1
- **AND** the first server still serves `<dir>/a.sock`

### Requirement: The journal file is private
The server SHALL give the journal file the mode 0600. If the directory of the file does not exist, the server SHALL create it with the mode 0700. An existing directory can give access to the group or to others, or another user can own it. Then the server SHALL exit with status 1, with an error that names the directory. A directory above it SHALL also stop the start if another user than root owns it, or if the group or others can write it with no sticky bit. Its error SHALL name that directory.

#### Scenario: A new file and its directory
- **GIVEN** no directory `<dir>/state` exists
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/state/j.db`
- **THEN** the mode of `<dir>/state` is 0700 and the mode of `<dir>/state/j.db` is 0600

#### Scenario: A shared directory above the file
- **GIVEN** the directory `<dir>/shared` has the mode 0777
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/shared/mu/j.db`
- **THEN** stderr contains `<dir>/shared`
- **AND** the exit status is 1
- **AND** no directory `<dir>/shared/mu` exists

#### Scenario: An open directory
- **GIVEN** the directory `<dir>/open` has the mode 0755
- **WHEN** the user runs `mu server --socket <dir>/s.sock --journal-file <dir>/open/j.db`
- **THEN** stderr contains `<dir>/open`
- **AND** the exit status is 1
- **AND** no file `<dir>/open/j.db` exists

### Requirement: A journal behind the client resets the client
If the first message of a stream carries the journal id that the client knows, but a last sequence number below the last number that the client read, the client SHALL drop its events and subscribe from sequence 1. A restored copy of a journal file gives this case.

#### Scenario: A journal behind the client
- **GIVEN** a client read events 1 to 5 from a journal, and the server then restarted with the same journal id and the last sequence number 3
- **WHEN** the client resumes
- **THEN** the client drops its events and subscribes from sequence 1

### Requirement: A journal id that is not a ULID resets the client
A journal id that is not a ULID, such as an empty one, SHALL match no journal. So the client SHALL drop its events and subscribe from sequence 1.

#### Scenario: A journal id that is not a ULID
- **GIVEN** a client read events 1 to 6 from a journal
- **WHEN** the first message of its next stream carries an empty journal id
- **THEN** the client drops its events and subscribes from sequence 1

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

### Requirement: The journal gives the history of a world a new name
WHEN a caller renames the world `<old>` to `<new>`, the journal SHALL give each event of `<old>` under the name `<new>`. The rename SHALL change no event. An event that the journal later records for the name `<old>` SHALL belong to another world. IF the journal holds an event under the name `<new>`, THEN the rename SHALL fail and change nothing. A rename of a world with no event SHALL succeed. The file journal and the memory journal SHALL both follow these rules.

#### Scenario: A read under the new id
- **GIVEN** a journal that recorded `a1` for `alpha/aria` and `b1` for `beta/bryn`
- **WHEN** a caller renames `alpha/aria` to `gamma/gil`, and reads the events of `gamma/gil` from sequence 1
- **THEN** the read gives `a1` with the sequence number 1 and the world `gamma/gil`
- **AND** a read of the events of `alpha/aria` gives no event, and a read of every world gives `a1` and `b1` in that order

#### Scenario: The old id starts again
- **GIVEN** a journal that recorded `a1` for `alpha/aria`, and a caller renamed `alpha/aria` to `gamma/gil`
- **WHEN** the journal records `a2` for `alpha/aria`
- **THEN** a read of the events of `alpha/aria` gives only `a2`, and a read of the events of `gamma/gil` gives only `a1`

#### Scenario: An id with events is refused
- **GIVEN** a journal that recorded `a1` for `alpha/aria` and `b1` for `beta/bryn`
- **WHEN** a caller renames `alpha/aria` to `beta/bryn`
- **THEN** the rename fails, and a read of the events of `alpha/aria` gives `a1`

#### Scenario: An id with events is refused for a world with no event
- **GIVEN** a journal that recorded `b1` for `beta/bryn`
- **WHEN** a caller renames `alpha/aria` to `beta/bryn`
- **THEN** the rename fails, and a read of the events of `beta/bryn` gives only `b1`

#### Scenario: An append under the new id
- **GIVEN** a journal that recorded `a1` for `alpha/aria`, and a caller renamed `alpha/aria` to `gamma/gil`
- **WHEN** the journal records `a2` for `gamma/gil`
- **THEN** a read of the events of `gamma/gil` gives `a1` and `a2` in that order

#### Scenario: A world with no event
- **GIVEN** a journal that recorded `b1` for `beta/bryn`
- **WHEN** a caller renames `alpha/aria` to `gamma/gil`
- **THEN** the rename succeeds, and a read of every world gives only `b1`

#### Scenario: A rename outlives a reopen
- **GIVEN** a file journal that recorded `a1` for `alpha/aria`, and a caller renamed `alpha/aria` to `gamma/gil`
- **WHEN** the journal closes and opens the same file again
- **THEN** the open passes the check of the chain, and a read of the events of `gamma/gil` gives `a1`

#### Scenario: A rename changes no hash
- **GIVEN** a server with `--journal-file <dir>/j.db` recorded events 1 to 5 for `alpha/aria`, and a test read each hash from the file
- **WHEN** the user renames `alpha/aria` to `beta/bryn`, and the server stops
- **THEN** the file holds the same hash for each of the events 1 to 5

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

### Requirement: A journal in memory gives ids
A journal in memory SHALL give each loaded world an id as a journal file does. It SHALL keep the ids for its run only.

#### Scenario: A world of a server with no journal file
- **GIVEN** a server with a journal in memory and the fake world `alpha/aria`
- **WHEN** the game sends the line `one`, and a client calls `ListWorlds`
- **THEN** `alpha/aria` has an id of 26 characters, and the event of the line holds the same id

### Requirement: The server lists a world only with an id
IF the journal cannot store the id of a world at the start of the server, THEN the server SHALL NOT serve, SHALL print one error that names the world, and SHALL end with the exit status 1. IF the journal cannot store the id of a world that the server loads later, THEN the server SHALL NOT list that world, and the answer or the notice of the load SHALL say that the journal failed. The next reload SHALL try the load of that world again.

#### Scenario: A journal that fails at the start
- **GIVEN** a journal that fails each write, and a configuration with the world `alpha/aria`
- **WHEN** the server starts
- **THEN** the start fails, and its error names `alpha/aria`

#### Scenario: A journal that fails at an add
- **GIVEN** a running server whose journal fails each write from now on
- **WHEN** the user adds the world `alpha/aria`
- **THEN** the answer holds no change of a world and one failure that names the journal, and `ListWorlds` does not hold `alpha/aria`

#### Scenario: A journal that works again
- **GIVEN** a reload did not list the new world `alpha/aria`, because the journal failed, and its notice named the journal
- **WHEN** the journal works again, and the user runs `mu config reload`
- **THEN** `ListWorlds` holds `alpha/aria` with an id of 26 characters

#### Scenario: One world of two with no id
- **GIVEN** a journal that fails the id of `beta/bryn` only
- **WHEN** an engine starts with the worlds `alpha/aria` and `beta/bryn`
- **THEN** the engine lists `alpha/aria` only, and the log holds one error that names `beta/bryn`

### Requirement: A restore gives each world the id of the backup
WHEN a restore puts a backup in the place of the journal, each world of the backup SHALL have the id that the backup holds for its name. Each loaded world that the backup does not hold SHALL get a new id. The server SHALL then count one change of the list of the worlds in each stream of `WatchConfig`, so each client reads the list again. It SHALL count the change also when the restore changed no id.

#### Scenario: A world of the backup
- **GIVEN** a version 2 backup in which each event of `alpha/aria` has the `world_key` `<key>`
- **AND** a server that waits for a restore, with the worlds `alpha/aria` and `beta/bryn`
- **WHEN** the user restores the backup, and a client calls `ListWorlds`
- **THEN** `alpha/aria` has the id `<key>`, and `beta/bryn` has another id of 26 characters

#### Scenario: A client that reads the list
- **GIVEN** a server that waits for a restore, with the world `alpha/aria`, and a reader of `WatchConfig`
- **WHEN** the user restores a backup that holds `alpha/aria` with the `world_key` `<key>`
- **THEN** the reader gets a message with a new count of the list of the worlds, and `ListWorlds` then gives `alpha/aria` the id `<key>`

#### Scenario: A restore with no loaded world
- **GIVEN** a server that waits for a restore, with no world, and a reader of `WatchConfig`
- **WHEN** the user restores a backup
- **THEN** the reader gets a message with a new count of the list of the worlds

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
