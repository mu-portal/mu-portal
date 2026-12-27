# Spec Delta

## ADDED Requirements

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
Before the server moves a presence file of the format `<n>` to a later format, it SHALL write a copy of the file to `<journal>.presence.format-<n>`, with the mode 0600. IF that path holds a presence file of the format `<n>`, THEN the server SHALL keep it and go on. IF the server cannot write the copy, or the path holds another thing, THEN the server SHALL NOT move the file, and the file SHALL count as a presence file that the server cannot use.

#### Scenario: The copy of the format 1
- **GIVEN** a presence file of the format 1 with the records of `desk` and `attic`
- **WHEN** the server starts
- **THEN** `<journal>.presence.format-1` has the mode 0600 and the format 1, and it holds the records of `desk` and `attic`

#### Scenario: A copy from an earlier start
- **GIVEN** a presence file of the format 1 with the record of `desk`, and `<journal>.presence.format-1` is a presence file of the format 1 with the record of `attic` only
- **WHEN** the server starts
- **THEN** `<journal>.presence.format-1` still holds the record of `attic` only, and the format of the presence file is 2

#### Scenario: A path that the server cannot write
- **GIVEN** a presence file of the format 1, and `<journal>.presence.format-1` is a directory
- **WHEN** the server starts, and a client reports
- **THEN** the log has one warning that names the copy, the presence file holds the same bytes, and the record of the client is attached

#### Scenario: A file of the current format
- **GIVEN** a presence file of the format 2
- **WHEN** the server starts
- **THEN** no file `<journal>.presence.format-2` and no file `<journal>.presence.format-1` exists

## MODIFIED Requirements

### Requirement: The positions belong to one journal
WHEN the id of the journal differs from the id in the presence file, the server SHALL drop each position and keep the records. WHEN the server starts, it SHALL drop each position past the last event of the journal, before a world records a new event. WHEN the server reads the presence file, and after a restore, it SHALL drop the current world of each record and each position whose id the journal does not hold, and it SHALL keep each record.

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

#### Scenario: A current world that another journal does not hold
- **GIVEN** the record of `desk` holds the current world `alpha/aria`, and the server stopped
- **WHEN** the server starts with a new journal at the same path and the world `alpha/aria`
- **THEN** the record of `desk` exists with the same time of the last use and no current world
- **AND** a report of `desk` with the current world `alpha/aria` gives the record that current world again

#### Scenario: A current world after a restore
- **GIVEN** a server that waits for a restore, with the world `alpha/aria`, and the attached client `desk` reported the current world `alpha/aria`
- **WHEN** the user restores a backup that holds `alpha/aria` with another id
- **THEN** the record of `desk` has no current world, until `desk` reports again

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
