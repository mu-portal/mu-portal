# Spec Delta

## MODIFIED Requirements

### Requirement: The presence file names a world by its id
The presence file of the format 4 SHALL hold the id of the current world of each record and of each surface, and the id of the world of each position, as text of 26 characters. It SHALL hold no name of a world.

#### Scenario: The rows of a report
- **GIVEN** a server with a journal file and the fake world `alpha/aria`
- **WHEN** the client `desk` reports the current world `alpha/aria` and the position 10 for the stream `main`, the server stops, and a test reads each row of `<journal>.presence`
- **THEN** the row of the record and the row of the position each hold the field `id` of `alpha/aria` from `ListWorlds`
- **AND** no row holds the text `alpha/aria`, and the format of the file is 4

### Requirement: The server copies a presence file before it moves it
Before the server moves a presence file of the format `<n>` to a later format, it SHALL keep a copy of the file, with the mode 0600, at `<journal>.presence.format-<n>`. IF that path is in use, THEN the server SHALL leave what is there and take the first free path with `.2`, `.3` and so on after it, unless a copy with the same data exists. IF the server cannot write the copy, THEN it SHALL NOT move the file, and the file SHALL count as a presence file that the server cannot use.

#### Scenario: The copy of the format 1
- **GIVEN** a presence file of the format 1 with the records of `desk` and `attic`
- **WHEN** the server starts
- **THEN** `<journal>.presence.format-1` has the mode 0600 and the format 1, and it holds the records of `desk` and `attic`

#### Scenario: A copy from an earlier start
- **GIVEN** a presence file of the format 1 with the record of `desk`, and `<journal>.presence.format-1` is a presence file of the format 1 with the record of `attic` only
- **WHEN** the server starts
- **THEN** the bytes of `<journal>.presence.format-1` did not change, and the format of the presence file is 4
- **AND** `<journal>.presence.format-1.2` has the mode 0600 and the format 1, and it holds the record of `desk` only

#### Scenario: Two copies from earlier starts
- **GIVEN** a presence file of the format 1, and other presence files of the format 1 are at `<journal>.presence.format-1` and `<journal>.presence.format-1.2`
- **WHEN** the server starts
- **THEN** the bytes of these two files did not change, and `<journal>.presence.format-1.3` is the copy

#### Scenario: A copy with the same data
- **GIVEN** a server moved a presence file of the format 1 and wrote `<journal>.presence.format-1`, and then the same file of the format 1 is put back
- **WHEN** the server starts
- **THEN** `<journal>.presence.format-1` is the only copy, and the format of the presence file is 4

#### Scenario: Another thing at the path of the copy
- **GIVEN** a presence file of the format 1 with the record of `desk`, and `<journal>.presence.format-1` is a directory
- **WHEN** the server starts
- **THEN** the directory is still there, `<journal>.presence.format-1.2` holds the record of `desk`, and the format of the presence file is 4

#### Scenario: A path that the server cannot write
- **GIVEN** a presence file of the format 1, and `<journal>.presence.format-1.part` is a directory
- **WHEN** the server starts, and a client reports
- **THEN** the log has one warning that names the copy, the presence file holds the same bytes, and the record of the client is attached

#### Scenario: A file of the current format
- **GIVEN** a presence file of the format 4
- **WHEN** the server starts
- **THEN** no file `<journal>.presence.format-4` and no file `<journal>.presence.format-1` exists

### Requirement: A value with an id that the journal does not hold goes
WHEN the server reads the presence file, and after a restore, it SHALL drop the current world of each record and of each surface, and each position whose id the journal does not hold. It SHALL keep each record and each surface. An answer SHALL hold no current world and no position for an id that the journal does not hold.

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
- **THEN** the record of `desk` has no current world, and none of its surfaces has one

#### Scenario: A rename that takes the name of a removed world
- **GIVEN** the client `desk` left with the current world `alpha/bryn`, which recorded no event, and the user removed `alpha/bryn`
- **WHEN** the user renames `alpha/aria` to `alpha/bryn`
- **THEN** the record of `desk` holds an empty `current_world` and an empty `current_world_id`
