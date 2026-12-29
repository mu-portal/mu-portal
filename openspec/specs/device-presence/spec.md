# device-presence Specification

## Purpose

The server keeps what it knows about the use of each device: whether it is attached, when a person used it last, its current world, and what the person saw on it. So each client shows the same news as unseen, and a later client can find out where the person is.

## Requirements

### Requirement: A device is attached while a client reports
WHILE a client holds the call `ReportPresence` open, the server SHALL show its device as attached. WHEN the last such call of a device ends, the server SHALL show the device as not attached. No other call SHALL attach a device.

#### Scenario: A client attaches and leaves
- **GIVEN** a client with the device name `desk` on the Unix socket that sent a first report
- **WHEN** the client ends its call
- **THEN** the record of `desk` was attached before the end of the call, and it is not attached after it

#### Scenario: Two clients of one device
- **GIVEN** two clients with the device name `desk` that each sent a report
- **WHEN** one of them ends its call
- **THEN** the record of `desk` is attached

#### Scenario: A client that only reads
- **WHEN** a client on the Unix socket calls `WatchPresence` and `ListWorlds`, and reports nothing
- **THEN** no record of its device exists

### Requirement: The record holds the last use and the current world
The record of a device SHALL hold the time of its last use and its current world. If several clients of the device are attached, both SHALL come from the client that was used last. After the last client left, the record SHALL keep both values.

#### Scenario: The client that was used last
- **GIVEN** two attached clients of `desk`, one with the current world `alpha/aria` that was used 5 seconds ago, and one with `beta/bryn` that was used 60 seconds ago
- **WHEN** a test reads the record of `desk`
- **THEN** its current world is `alpha/aria`

#### Scenario: The client that was used last leaves
- **GIVEN** the two clients of the scenario before
- **WHEN** the client with `alpha/aria` ends its call
- **THEN** the current world of the record is `beta/bryn`, and the time of its last use does not go back

#### Scenario: A device that left
- **GIVEN** the only client of `desk` reported the current world `alpha/aria`
- **WHEN** it ends its call
- **THEN** the record still holds `alpha/aria` and the time of the last use

### Requirement: The clock of the server gives the time of the last use
A report SHALL give the time of the last use as an age. The server SHALL subtract the age from its own clock. IF the result is before 1970, THEN the server SHALL take the start of 1970.

#### Scenario: A client with a wrong clock
- **GIVEN** the clock of the server says 14:02:10
- **WHEN** a client whose clock is one day ahead reports an age of 10 seconds
- **THEN** the time of the last use in the record is 14:02:00

#### Scenario: The highest age
- **WHEN** a client reports the highest age that the message can hold, and then an age of 0
- **THEN** the call is still open, and the time of the last use is the time of the second report

### Requirement: The connection identifies a paired device
The server SHALL take the device of a report over iroh from its connection, by the hash of its key, and SHALL ignore a name in the report. On the Unix socket it SHALL take the device name of the first report. A paired device and a client on the host SHALL NOT share a record.

#### Scenario: A paired device that names another one
- **GIVEN** the paired device `laptop` with the scope `play`
- **WHEN** it reports with the device name `desk`
- **THEN** the record of `laptop` is attached, and no record `desk` exists

#### Scenario: One name on the host and on a paired device
- **GIVEN** the paired device `desk`, and a client on the Unix socket with the device name `desk`
- **WHEN** both report
- **THEN** two records exist

#### Scenario: A pairing with a new name
- **GIVEN** the paired device `laptop` with a record
- **WHEN** the same key pairs again with the name `tablet`
- **THEN** the record has the name `tablet` and keeps its current world

#### Scenario: A bad device name
- **WHEN** a client on the Unix socket sends a first report with the device name `My Laptop`
- **THEN** the call ends with the code `invalid_argument`, and its message contains `My Laptop`

### Requirement: A read position only goes forward
The server SHALL keep a read position of the person and one of each device, for each world and stream. A position SHALL be the number of an event. WHEN a report holds a higher position, the server SHALL raise the position of the device, and that of the person if it is lower. A report SHALL NOT lower a position.

#### Scenario: Two devices
- **GIVEN** `desk` reported 100 for the stream `main` of `alpha/aria`
- **WHEN** `laptop` reports 80 for the same stream
- **THEN** the position of the person is 100, and the position of `laptop` is 80

#### Scenario: A lower report of one device
- **GIVEN** `desk` reported 100 for the stream `main` of `alpha/aria`
- **WHEN** `desk` reports 90 for the same stream
- **THEN** the position of the person and the position of `desk` are 100

### Requirement: The server ignores a position that it cannot use
The server SHALL ignore a position with the id of a world that it does not list, one past the last event of the journal, and one from another journal. It SHALL take each other value of the report, and the call SHALL go on. IF the server does not list the id of the current world of a report, THEN the record SHALL hold no current world.

#### Scenario: A world that another client removed
- **GIVEN** the server has the world `alpha/aria`, and it lists no world with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **WHEN** a client reports 10 for the stream `main` of the id of `alpha/aria` and of the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **THEN** the position of `alpha/aria` is 10, no other position exists, and the call is still open

#### Scenario: An unknown current world
- **GIVEN** the record of `desk` has the current world `alpha/aria`, and the server lists no world with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **WHEN** `desk` reports the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` as its current world
- **THEN** the record holds no current world, and the call is still open

#### Scenario: The last event
- **GIVEN** the last event of the journal has the number 50
- **WHEN** a client reports 50 for the stream `main` of `alpha/aria`
- **THEN** the position of that stream is 50

#### Scenario: A position past the last event
- **GIVEN** the last event of the journal has the number 50
- **WHEN** a client reports 51 for the stream `main` of `alpha/aria`
- **THEN** no position of that stream exists

#### Scenario: A report about another journal
- **WHEN** a client reports positions with the id of another journal
- **THEN** no position changes, and the device is attached

### Requirement: A world has the positions of at most 256 streams
The server SHALL keep the positions of at most 256 streams for each world, for the person and for each device. IF a report names a new stream past that limit, THEN the server SHALL ignore that position. IF a report names a stream with a bad name, THEN the server SHALL ignore that position.

#### Scenario: The 257th stream
- **GIVEN** the person has positions for 256 streams of `alpha/aria`
- **WHEN** a client reports a position for one more stream and a higher one for the first stream
- **THEN** the new stream has no position, and the first stream has the higher one

### Requirement: WatchPresence gives the records and the positions
The first message of `WatchPresence` SHALL hold the id of the journal, each record and each position of the person. A later message SHALL hold each record that exists then, and each position that changed. A record SHALL hold the name, whether it is a paired device, whether it is attached, the time of the last use and the current world. It SHALL hold no key hash and no position of the device.

#### Scenario: A change
- **GIVEN** a client that read the first message of `WatchPresence`
- **WHEN** another client reports 10 for the stream `main` of `alpha/aria`
- **THEN** the next messages give the position 10 for that stream and the record of the other client

#### Scenario: A record that went
- **GIVEN** a client that read the record `test-1` in the first message of `WatchPresence`
- **WHEN** the user runs `mu device forget test-1 --yes`
- **THEN** the next message holds no record `test-1`

#### Scenario: A slow reader
- **GIVEN** a client that opened `WatchPresence` and reads nothing
- **WHEN** another client reports 1000 positions of one stream, one after the other, and the first client then reads
- **THEN** the first client gets the last position, and it does not get each of the 1000

#### Scenario: A caller with the scope read
- **GIVEN** a paired device with the scope `read`
- **WHEN** it calls `WatchPresence`
- **THEN** it gets the records and the positions of the person, and no record of it is attached

### Requirement: The presence survives a restart
The server SHALL keep each record and each position in the file `<journal>.presence`. It SHALL make the file at the first report, with the mode 0600. It SHALL write a change within one second, and at its stop. A failed write SHALL give one warning and SHALL NOT end a call.

#### Scenario: A restart
- **GIVEN** the client `desk` reported 10 for the stream `main` of `alpha/aria` and the current world `alpha/aria`, and left
- **WHEN** the server stops and starts again with the same journal
- **THEN** the position of the person is 10, and the record of `desk` holds `alpha/aria` and is not attached

#### Scenario: A server that is killed
- **GIVEN** the client `desk` reported 10 for the stream `main` of `alpha/aria` 2 seconds ago
- **WHEN** the server gets SIGKILL and starts again with the same journal
- **THEN** the position of the person is 10

#### Scenario: No client yet
- **WHEN** a server starts with a new journal, and no client reports
- **THEN** no file `<journal>.presence` exists

#### Scenario: A journal in memory
- **WHEN** a server with a journal in memory gets a report
- **THEN** the record exists, and the server makes no file

### Requirement: A presence file that the server cannot use
IF the server cannot open `<journal>.presence`, THEN it SHALL start, write one warning that names the file, leave its bytes, and keep the presence of this run in memory. A damaged file, a file of a later format, a file of another kind, and a file that another user can read SHALL count as such a file.

#### Scenario: A damaged file
- **GIVEN** `<journal>.presence` holds the text `not a database`
- **WHEN** the server starts, and a client reports
- **THEN** the log has one warning that names the file, the record of the client is attached, and the file holds the same bytes

#### Scenario: A file of a later format
- **GIVEN** a presence file with a format that this build does not know
- **WHEN** the server starts, and a client reports
- **THEN** the file holds the same bytes, and the record of the client is attached

### Requirement: The positions belong to one journal
WHEN the id of the journal differs from the id in the presence file, the server SHALL drop each position and keep the records. WHEN the server starts, it SHALL drop each position past the last event of the journal, before a world records a new event.

#### Scenario: A restore of a backup
- **GIVEN** a server with an empty journal, an attached client `desk`, and a reader of `WatchPresence`
- **WHEN** a restore gives the journal another id and 60 events
- **THEN** the reader gets the new id with the record of `desk` and no position
- **AND** a report of `desk` with the new id and the position 10 raises the position of the person

#### Scenario: Another journal at the same path
- **GIVEN** the person has the position 10 for the stream `main` of `alpha/aria`, the record of `desk` exists, and the server stopped
- **WHEN** the server starts with a journal of another id at the same path
- **THEN** the person has no position, and the record of `desk` exists

#### Scenario: An old copy of the journal file
- **GIVEN** the person has the positions 60 for the stream `main`, 61 for `chat` and 100 for `pages` of `alpha/aria`, and the server stopped
- **WHEN** the server starts with a copy of the same journal whose last event has the number 60, and `alpha/aria` connects
- **THEN** the person has the position 60 for `main`, and none for `chat` and `pages`

### Requirement: A renamed world keeps its positions
WHEN a world gets a new name, the server SHALL give its positions under the new name. Each record whose current world is that world SHALL give the new name too, also for a client that is attached. The rename SHALL change no row of the presence file. A refused rename SHALL change nothing. WHEN a world is removed, the server SHALL keep its positions.

#### Scenario: A rename
- **GIVEN** the person has the position 10 for the stream `main` of `alpha/aria`
- **WHEN** the user renames `alpha/aria` to `alpha/ann`
- **THEN** the position of the stream `main` of `alpha/ann` is 10, and `alpha/aria` has none

#### Scenario: The current world of two devices
- **GIVEN** `desk` is attached with the current world `alpha/aria`, and `attic` left with the same current world
- **WHEN** the user renames `alpha/aria` to `alpha/ann`
- **THEN** both records have the current world `alpha/ann`, before `desk` sends another report

#### Scenario: The file at a rename
- **GIVEN** a server with a journal file, the client `desk` reported the current world `alpha/aria` and the position 10 for the stream `main`, and left, and a test read each row of `<journal>.presence`
- **WHEN** the user renames `alpha/aria` to `alpha/ann`, the server stops, and the test reads each row again
- **THEN** each row holds the same values as before the rename

### Requirement: A revoke removes the record of the device
WHEN the owner revokes a device, the server SHALL remove the record and the positions of that device. It SHALL keep the positions of the person. WHEN the server starts, it SHALL remove each record of a paired device that its device file does not hold. IF it cannot read the device file, THEN it SHALL remove none.

#### Scenario: A revoke of an attached device
- **GIVEN** `laptop` is attached and reported 10 for the stream `main` of `alpha/aria`
- **WHEN** the owner runs `mu device revoke laptop`
- **THEN** no record of `laptop` exists, also after its connection ended
- **AND** the position of the person is 10

#### Scenario: A caller that leaves during the revoke
- **GIVEN** `laptop` is attached, and its connection needs a moment to end
- **WHEN** the caller of the revoke leaves before the answer
- **THEN** no record of `laptop` exists after its connection ended

#### Scenario: A device file that the server cannot read
- **GIVEN** a stopped server with a record of the paired device `laptop`, and a device file that others can read
- **WHEN** the server starts
- **THEN** the record of `laptop` exists

### Requirement: mu device forget removes records of the host
`mu device forget` SHALL take one or more patterns, or `--all`. It SHALL match the names of the records of clients on the host that are not attached. A pattern SHALL take `*` for any text and `?` for one character. After a yes, it SHALL remove each match and print `<name>: forgotten` for each one. The exit status SHALL be 0 if nothing that a pattern named stays. The positions of the person SHALL stay.

#### Scenario: A pattern
- **GIVEN** the host has the records `desk`, `test-1` and `test-2`, and none is attached
- **WHEN** the user runs `mu device forget 'test-*' --yes`
- **THEN** stdout is `test-1: forgotten` and `test-2: forgotten`, each with a line end
- **AND** the exit status is 0, and `mu device list` still shows `desk`

#### Scenario: One character
- **GIVEN** the host has the records `test-1` and `test-10`, and none is attached
- **WHEN** the user runs `mu device forget 'test-?' --yes`
- **THEN** stdout is `test-1: forgotten` and a line end

#### Scenario: Each record of the host
- **GIVEN** the host has the records `desk` and `test-1`, `desk` is attached, and the device `laptop` is paired
- **WHEN** the user runs `mu device forget --all --yes`
- **THEN** stdout is `test-1: forgotten` and a line end, and the exit status is 0
- **AND** `mu device list` still shows `desk` and `laptop`

#### Scenario: No pattern and no flag
- **WHEN** the user runs `mu device forget`
- **THEN** the exit status is 2

#### Scenario: A pattern and the flag
- **WHEN** the user runs `mu device forget 'test-*' --all`
- **THEN** the exit status is 2

### Requirement: mu device forget asks first
Without `--yes`, `mu device forget` SHALL print each match with its last use, and ask one question that names the count. Only `y` or `yes` SHALL count as a yes. IF the answer is another text, or stdin ends, THEN it SHALL remove nothing and exit with status 1.

#### Scenario: A no
- **GIVEN** the host has the record `test-1`, which is not attached
- **WHEN** the user runs `mu device forget test-1` and answers `n`
- **THEN** the output holds `test-1` and `Forget this device? [y/N]`, the exit status is 1, and `mu device list` still shows `test-1`

#### Scenario: The end of stdin
- **GIVEN** the host has the record `test-1`, which is not attached
- **WHEN** the user runs `mu device forget test-1` with an empty stdin
- **THEN** the exit status is 1, and `mu device list` still shows `test-1`

#### Scenario: A yes
- **GIVEN** the host has the records `test-1` and `test-2`, which are not attached
- **WHEN** the user runs `mu device forget 'test-*'` and answers `y`
- **THEN** the output holds `Forget these 2 devices? [y/N]`, and both records are gone

### Requirement: mu device forget names what it cannot remove
IF a pattern matches nothing, an attached client or a paired device, THEN `mu device forget` SHALL still remove each other match, SHALL exit with status 1, and SHALL name on stderr what stays and why. For a paired device, stderr SHALL name `mu device revoke`. IF a client attaches after the question and is still attached at the answer, THEN the server SHALL keep its record. `--all` SHALL leave out attached clients and paired devices with no message.

#### Scenario: An attached client
- **GIVEN** `desk` is attached
- **WHEN** the user runs `mu device forget desk --yes`
- **THEN** the exit status is 1, and stderr contains `desk` and `attached`

#### Scenario: A paired device
- **GIVEN** the device `laptop` is paired, and the host has no record `laptop`
- **WHEN** the user runs `mu device forget laptop --yes`
- **THEN** the exit status is 1, and stderr contains `laptop` and `mu device revoke`

#### Scenario: An unknown name
- **WHEN** the user runs `mu device forget attic --yes`
- **THEN** the exit status is 1, and stderr contains `attic`

#### Scenario: One match goes and one stays
- **GIVEN** the host has the record `test-1`, which is not attached, and `desk` is attached
- **WHEN** the user runs `mu device forget 'test-*' desk --yes`
- **THEN** stdout is `test-1: forgotten` and a line end, stderr contains `desk` and `attached`, and the exit status is 1

#### Scenario: A client that attaches during the question
- **GIVEN** `mu device forget test-1` asks its question
- **WHEN** a client with the device name `test-1` attaches, and the user then answers `y`
- **THEN** the exit status is 1, stderr contains `test-1` and `attached`, and the record exists

### Requirement: The presence file names a world by its id
The presence file of the format 2 SHALL hold the id of the current world of each record, and the id of the world of each position, as text of 26 characters. It SHALL hold no name of a world.

#### Scenario: The rows of a report
- **GIVEN** a server with a journal file and the fake world `alpha/aria`
- **WHEN** the client `desk` reports the current world `alpha/aria` and the position 10 for the stream `main`, the server stops, and a test reads each row of `<journal>.presence`
- **THEN** the row of the record and the row of the position each hold the field `id` of `alpha/aria` from `ListWorlds`
- **AND** no row holds the text `alpha/aria`, and the format of the file is 2

### Requirement: The server moves a presence file of the format 1
WHEN the server opens a presence file of the format 1, it SHALL move the file to the format 2. It SHALL keep each record with its time of the last use. For each current world and each position, it SHALL write the id that the journal holds for the name. IF the journal holds no id for a name, THEN the value SHALL go, and its record SHALL stay. The move SHALL keep each value or change nothing.

#### Scenario: The records and the positions of the format 1
- **GIVEN** a journal file with events 1 to 20 of `alpha/aria`
- **AND** a presence file of the format 1 with the record of `desk`, whose current world is `alpha/aria`, and the position 10 for the stream `main` of `alpha/aria`
- **WHEN** the server starts with the world `alpha/aria`
- **THEN** the record of `desk` holds `alpha/aria` and the same time of the last use, and the position of the person is 10
- **AND** the format of the file is 2

#### Scenario: A current world with no event
- **GIVEN** a journal file with no event, and a presence file of the format 1 with the record of `desk`, whose current world is `alpha/aria`
- **WHEN** the server starts with the world `alpha/aria`
- **THEN** the record of `desk` holds the current world `alpha/aria`

#### Scenario: A name that the journal does not hold
- **GIVEN** a presence file of the format 1 with the record of `attic`, whose current world is `gamma/gone`, and a position for the stream `main` of `gamma/gone`
- **AND** the journal holds no world `gamma/gone`
- **WHEN** the server starts
- **THEN** the record of `attic` exists with the same time of the last use and no current world, and the person has no position

#### Scenario: A removed world that the journal holds
- **GIVEN** a journal file with events of the removed world `alpha/bryn`, and a presence file of the format 1 with the position 5 for the stream `main` of `alpha/bryn`
- **WHEN** the server starts with no world `alpha/bryn`, and the user then adds a world with the name `alpha/bryn`
- **THEN** the position of the person for the stream `main` of `alpha/bryn` is 5

### Requirement: The server copies a presence file before it moves it
Before the server moves a presence file of the format `<n>` to a later format, it SHALL keep a copy of the file, with the mode 0600, at `<journal>.presence.format-<n>`. IF that path is in use, THEN the server SHALL leave what is there and take the first free path with `.2`, `.3` and so on after it, unless a copy with the same data exists. IF the server cannot write the copy, THEN it SHALL NOT move the file, and the file SHALL count as a presence file that the server cannot use.

#### Scenario: The copy of the format 1
- **GIVEN** a presence file of the format 1 with the records of `desk` and `attic`
- **WHEN** the server starts
- **THEN** `<journal>.presence.format-1` has the mode 0600 and the format 1, and it holds the records of `desk` and `attic`

#### Scenario: A copy from an earlier start
- **GIVEN** a presence file of the format 1 with the record of `desk`, and `<journal>.presence.format-1` is a presence file of the format 1 with the record of `attic` only
- **WHEN** the server starts
- **THEN** the bytes of `<journal>.presence.format-1` did not change, and the format of the presence file is 2
- **AND** `<journal>.presence.format-1.2` has the mode 0600 and the format 1, and it holds the record of `desk` only

#### Scenario: Two copies from earlier starts
- **GIVEN** a presence file of the format 1, and other presence files of the format 1 are at `<journal>.presence.format-1` and `<journal>.presence.format-1.2`
- **WHEN** the server starts
- **THEN** the bytes of these two files did not change, and `<journal>.presence.format-1.3` is the copy

#### Scenario: A copy with the same data
- **GIVEN** a server moved a presence file of the format 1 and wrote `<journal>.presence.format-1`, and then the same file of the format 1 is put back
- **WHEN** the server starts
- **THEN** `<journal>.presence.format-1` is the only copy, and the format of the presence file is 2

#### Scenario: Another thing at the path of the copy
- **GIVEN** a presence file of the format 1 with the record of `desk`, and `<journal>.presence.format-1` is a directory
- **WHEN** the server starts
- **THEN** the directory is still there, `<journal>.presence.format-1.2` holds the record of `desk`, and the format of the presence file is 2

#### Scenario: A path that the server cannot write
- **GIVEN** a presence file of the format 1, and `<journal>.presence.format-1.part` is a directory
- **WHEN** the server starts, and a client reports
- **THEN** the log has one warning that names the copy, the presence file holds the same bytes, and the record of the client is attached

#### Scenario: A file of the current format
- **GIVEN** a presence file of the format 2
- **WHEN** the server starts
- **THEN** no file `<journal>.presence.format-2` and no file `<journal>.presence.format-1` exists

### Requirement: A value with an id that the journal does not hold goes
WHEN the server reads the presence file, and after a restore, it SHALL drop the current world of each record and each position whose id the journal does not hold. It SHALL keep each record. An answer SHALL hold no current world and no position for an id that the journal does not hold.

#### Scenario: A current world that another journal does not hold
- **GIVEN** the record of `desk` holds the current world `alpha/aria`, and the server stopped
- **WHEN** the server starts with a new journal at the same path and the world `alpha/aria`
- **THEN** the record of `desk` exists with the same time of the last use and no current world
- **AND** a report of `desk` with the current world `alpha/aria` gives the record that current world again

#### Scenario: A current world after a restore
- **GIVEN** a server that waits for a restore, with the world `alpha/aria`, and the attached client `desk` reported the current world `alpha/aria`
- **WHEN** the user restores a backup that holds `alpha/aria` with another id
- **THEN** the record of `desk` has no current world, until `desk` reports again

#### Scenario: Two clients of a device after a restore
- **GIVEN** a server that waits for a restore, with the world `alpha/aria`, and two attached clients of `desk` that each reported the current world `alpha/aria`
- **WHEN** the user restores a backup that holds `alpha/aria` with another id, and one of the two clients leaves
- **THEN** the record of `desk` has no current world

#### Scenario: A rename that takes the name of a removed world
- **GIVEN** the client `desk` left with the current world `alpha/bryn`, which recorded no event, and the user removed `alpha/bryn`
- **WHEN** the user renames `alpha/aria` to `alpha/bryn`
- **THEN** the record of `desk` holds an empty `current_world` and an empty `current_world_id`

### Requirement: A report says what its current world is
Each message of `ReportPresence` SHALL hold the id of the current world, or the value that says that the client has no current world. Each position of a message SHALL hold the id of its world. IF a message holds neither value, or a position holds no id, THEN the call SHALL end with `invalid_argument`, and the server SHALL take no value of that message.

#### Scenario: A report with no current world
- **GIVEN** the record of `desk` has the current world `alpha/aria`
- **WHEN** `desk` reports that it has no current world
- **THEN** the record holds no current world, and the call is still open

#### Scenario: A report that says nothing about its current world
- **GIVEN** the record of `desk` has the current world `alpha/aria`
- **WHEN** `desk` sends a message with neither value, as a client of an older build does
- **THEN** the call ends with `invalid_argument`, and the record still holds the current world `alpha/aria`

#### Scenario: A position with no id
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client reports 10 for the stream `main` in a position that holds the name `alpha/aria` and no id
- **THEN** the call ends with `invalid_argument`, and no position of `alpha/aria` exists

### Requirement: One open at a time moves a presence file
WHILE one open of a presence file copies the file and moves it to a later format, each other open of the same file SHALL wait, also one of another process. WHEN the move ends, each waiting open SHALL use the file in the new format. The one move SHALL leave one copy, which holds the old format and the old data.

#### Scenario: Four opens at one time
- **GIVEN** a presence file of the format 1 with the records of `desk` and `attic`
- **WHEN** four connections open it at one time
- **THEN** each open succeeds and reads the records of `desk` and `attic`
- **AND** the only copy is `<journal>.presence.format-1`, with the format 1 and the records of `desk` and `attic`

### Requirement: A removed record leaves no copy
WHEN the owner forgets a record or revokes a device, the server SHALL also delete each copy of the presence file that a move to a later format left, and the part file of a stopped copy. It SHALL leave each other thing at such a path as it is. IF it cannot delete a copy, THEN it SHALL still remove the record or the device, write one warning that names the copy into its log, and try again at its next write.

#### Scenario: A forget
- **GIVEN** `<journal>.presence.format-1` and `<journal>.presence.format-1.2` are copies with the record of `desk`, `<journal>.presence.format-1.part` is the part file of a stopped copy, and `desk` is not attached
- **WHEN** the owner forgets `desk`, and the server stops
- **THEN** none of the three files exists, and the presence file holds no record of `desk`

#### Scenario: A revoke
- **GIVEN** `<journal>.presence.format-1` is a copy, and the paired device `laptop` has a record
- **WHEN** the owner revokes `laptop`, and the server stops
- **THEN** `<journal>.presence.format-1` does not exist

#### Scenario: A file that is no copy
- **GIVEN** `<journal>.presence.format-1` is a text file, `<journal>.presence.format-1.2` is a directory, and `<journal>.presence.format-1.old` is a presence file
- **WHEN** the owner forgets `desk`, and the server stops
- **THEN** the three things are still there

#### Scenario: A copy that the server cannot delete
- **GIVEN** `<journal>.presence.format-1` is a file that the server cannot read
- **WHEN** the owner forgets `desk`, and the server stops
- **THEN** the presence file holds no record of `desk`, and the log has one warning that names `<journal>.presence.format-1`

#### Scenario: A second try
- **GIVEN** the server could not read `<journal>.presence.format-1` at a forget of `desk`, and can read it now
- **WHEN** `desk` reports again, and the server stops
- **THEN** `<journal>.presence.format-1` does not exist, and the presence file holds the record of `desk`

#### Scenario: A write that fails after a copy that stays
- **GIVEN** the server could not delete `<journal>.presence.format-1` and wrote a warning
- **WHEN** a client reports, and the write into the presence file fails
- **THEN** the log also has one warning that says that the server cannot keep the presence

#### Scenario: A copy that stays after a write that failed
- **GIVEN** a write into the presence file failed, the server wrote a warning, and `<journal>.presence.format-1` is a file that the server cannot read
- **WHEN** the presence file works again, the owner forgets `desk`, and the server stops
- **THEN** the log also has one warning that names `<journal>.presence.format-1`

#### Scenario: A write that removes no record
- **GIVEN** the server moved a presence file of the format 1 and wrote `<journal>.presence.format-1`
- **WHEN** a client reports a position, and the server stops
- **THEN** the bytes of `<journal>.presence.format-1` did not change

#### Scenario: A revoke of a device with no record
- **GIVEN** `<journal>.presence.format-1` is a copy, and the paired device `laptop` has no record
- **WHEN** the owner revokes `laptop`, and the server stops
- **THEN** `<journal>.presence.format-1` does not exist

### Requirement: A revoke that stops early can run again
At a revoke, the server SHALL delete the copies of the presence file before it removes the device from the device file. So IF the revoke stops before that removal, THEN the device is still paired, and a second revoke does the whole work.

#### Scenario: A device file that the server cannot write
- **GIVEN** `<journal>.presence.format-1` is a copy, `laptop` is paired, and the server cannot write the device file
- **WHEN** the owner revokes `laptop`
- **THEN** the revoke fails, and `<journal>.presence.format-1` does not exist
- **AND** when the server can write the device file again, a second revoke of `laptop` works

### Requirement: A start keeps the copies of the presence file
WHEN the server starts and removes the record of a device that is no longer paired, it SHALL leave each copy of the presence file as it is.

#### Scenario: A record of a device that is not paired
- **GIVEN** a presence file of the format 1 with the record of a paired device, and no device file that holds this device
- **WHEN** the server starts and stops
- **THEN** the presence file holds no record of the device, and `<journal>.presence.format-1` holds it

### Requirement: A presence file that the server cannot use keeps its copies
WHILE the server cannot use the presence file, it SHALL leave each copy of the file as it is. WHEN the owner forgets a record or revokes a device in that state, it SHALL write one warning into its log that names the presence file and says that the file and its copies can still hold the device.

#### Scenario: A revoke with a damaged file
- **GIVEN** the presence file is damaged, and `<journal>.presence.format-1` is a copy
- **WHEN** the owner revokes `laptop`, and the server stops
- **THEN** the bytes of `<journal>.presence.format-1` did not change, and the log has one warning that names the presence file and says that it can still hold the device

### Requirement: A report during a restore uses the ids of the restored journal
WHEN a device reports after a restore replaced the journal and before the server read the new ids, the server SHALL take the report after it has them. It SHALL then keep the current world and each position of the report under the id that the restored journal holds.

#### Scenario: A position that arrives before the new ids
- **GIVEN** a restore replaced the journal with one that holds 60 events of `alpha/aria`, and the server did not read the new id of `alpha/aria` yet
- **WHEN** `desk` reports the new journal id, the current world `alpha/aria` and the position 10 of its stream `main`, each with the new id of the world
- **THEN** after the restore, the person has the position 10 for `main` of `alpha/aria`, and the current world of `desk` is `alpha/aria`

#### Scenario: The client of the restore leaves
- **GIVEN** the same restore and the same report, and the client of the restore left after the server replaced the journal
- **WHEN** the server has the new ids
- **THEN** the person has the position 10 for `main` of `alpha/aria`
