## ADDED Requirements

### Requirement: The connection identifies the device of a report
The server SHALL take the device of a report from its connection. For a report on the Unix socket, it SHALL be the host. For a report over iroh, it SHALL be the device whose key the connection proved. A report SHALL hold no name and no id of a device.

#### Scenario: The host and a paired device
- **GIVEN** the host is a device with the name `desk`, and the device `laptop` is paired with the scope `play`
- **WHEN** a client on the Unix socket and a client on `laptop` each report
- **THEN** `WatchPresence` gives two records, one for `desk` and one for `laptop`, and both are attached

#### Scenario: A pairing with a new name
- **GIVEN** the paired device `laptop` has a record with the current world `alpha/aria`
- **WHEN** the same key pairs again with the name `tablet`
- **THEN** the record has the name `tablet`, the same id and the current world `alpha/aria`

### Requirement: The positions of a presence file of the format 1 stay
WHEN the server moves a presence file of the format 1, it SHALL write the id that the journal holds for the name of the world of each position of the person. IF the journal holds no id for a name, THEN the position SHALL go.

#### Scenario: A name that the journal holds
- **GIVEN** a journal file with events 1 to 20 of `alpha/aria`, and a presence file of the format 1 with the position 10 of the person for the stream `main` of `alpha/aria`
- **WHEN** the server starts with the world `alpha/aria`
- **THEN** the position of the person for the stream `main` of `alpha/aria` is 10

#### Scenario: A name that the journal does not hold
- **GIVEN** a presence file of the format 1 with a position of the person for the stream `main` of `gamma/gone`, and the journal holds no world `gamma/gone`
- **WHEN** the server starts
- **THEN** the person has no position

### Requirement: A revoked device leaves no copy of the presence file
WHEN the owner revokes a device, the server SHALL also delete each copy of the presence file that a move to a later format left, and the part file of a stopped copy. It SHALL leave each other thing at such a path as it is. IF it cannot delete a copy, THEN it SHALL still revoke the device, write one warning that names the copy into its log, and try again at its next write.

#### Scenario: Two copies and a part file
- **GIVEN** `<journal>.presence.format-1` and `<journal>.presence.format-1.2` are copies with the record of `laptop`, and `<journal>.presence.format-1.part` is the part file of a stopped copy
- **WHEN** the owner revokes the paired device `laptop`, and the server stops
- **THEN** none of the three files exists, and the presence file holds no record of `laptop`

#### Scenario: One copy
- **GIVEN** `<journal>.presence.format-1` is a copy, and the paired device `laptop` has a record
- **WHEN** the owner revokes `laptop`, and the server stops
- **THEN** `<journal>.presence.format-1` does not exist

#### Scenario: A file that is no copy
- **GIVEN** `<journal>.presence.format-1` is a text file, `<journal>.presence.format-1.2` is a directory, and `<journal>.presence.format-1.old` is a presence file
- **WHEN** the owner revokes the paired device `laptop`, and the server stops
- **THEN** the three things are still there

#### Scenario: A copy that the server cannot delete
- **GIVEN** `<journal>.presence.format-1` is a file that the server cannot read
- **WHEN** the owner revokes the paired device `laptop`, and the server stops
- **THEN** the presence file holds no record of `laptop`, and the log has one warning that names `<journal>.presence.format-1`

#### Scenario: A second try
- **GIVEN** the server could not read `<journal>.presence.format-1` at the revoke of `laptop`, and can read it now
- **WHEN** a client on the host reports, and the server stops
- **THEN** `<journal>.presence.format-1` does not exist

#### Scenario: A write that fails after a copy that stays
- **GIVEN** the server could not delete `<journal>.presence.format-1` and wrote a warning
- **WHEN** a client reports, and the write into the presence file fails
- **THEN** the log also has one warning that says that the server cannot keep the presence

#### Scenario: A copy that stays after a write that failed
- **GIVEN** a write into the presence file failed, the server wrote a warning, and `<journal>.presence.format-1` is a file that the server cannot read
- **WHEN** the presence file works again, the owner revokes the paired device `laptop`, and the server stops
- **THEN** the log also has one warning that names `<journal>.presence.format-1`

#### Scenario: A write that removes no record
- **GIVEN** the server moved a presence file of the format 1 and wrote `<journal>.presence.format-1`
- **WHEN** a client reports a position, and the server stops
- **THEN** the bytes of `<journal>.presence.format-1` did not change

#### Scenario: A revoke of a device with no record
- **GIVEN** `<journal>.presence.format-1` is a copy, and the paired device `laptop` has no record
- **WHEN** the owner revokes `laptop`, and the server stops
- **THEN** `<journal>.presence.format-1` does not exist

## MODIFIED Requirements

### Requirement: A device is attached while a client reports
WHILE a client holds the call `ReportPresence` open, the server SHALL show its device as attached. WHEN the last such call of a device ends, the server SHALL show the device as not attached. No other call SHALL attach a device.

#### Scenario: A client attaches and leaves
- **GIVEN** a client on the device `desk` on the Unix socket that sent a first report
- **WHEN** the client ends its call
- **THEN** the record of `desk` was attached before the end of the call, and it is not attached after it

#### Scenario: Two clients of one device
- **GIVEN** two clients on the device `desk` that each sent a report
- **WHEN** one of them ends its call
- **THEN** the record of `desk` is attached

#### Scenario: A client that only reads
- **WHEN** a client on the Unix socket calls `WatchPresence` and `ListWorlds`, and reports nothing
- **THEN** no record of its device exists

### Requirement: WatchPresence gives the records and the positions
The first message of `WatchPresence` SHALL hold the id of the journal, each record and each position of the person. A later message SHALL hold each record that exists then, and each position that changed. A record SHALL hold the id and the name of the device, whether it is a paired device, whether it is attached, the time of the last use and the current world. It SHALL hold no key hash and no position of the device.

#### Scenario: A change
- **GIVEN** a client that read the first message of `WatchPresence`
- **WHEN** another client reports 10 for the stream `main` of `alpha/aria`
- **THEN** the next messages give the position 10 for that stream and the record of the other client

#### Scenario: A record that went
- **GIVEN** a client that read the record of the paired device `laptop` in the first message of `WatchPresence`
- **WHEN** the user runs `mu device revoke laptop --yes`
- **THEN** the next message holds no record of `laptop`

#### Scenario: A slow reader
- **GIVEN** a client that opened `WatchPresence` and reads nothing
- **WHEN** another client reports 1000 positions of one stream, one after the other, and the first client then reads
- **THEN** the first client gets the last position, and it does not get each of the 1000

#### Scenario: A caller with the scope read
- **GIVEN** a paired device with the scope `read`
- **WHEN** it calls `WatchPresence`
- **THEN** it gets the records and the positions of the person, and no record of it is attached

### Requirement: A revoke removes the record of the device
WHEN the owner revokes a device, the server SHALL remove the record and the positions of that device. It SHALL keep the positions of the person. WHEN the server starts, it SHALL remove each record with the id of a device that its device file does not hold. IF it cannot read the device file, THEN it SHALL remove none.

#### Scenario: A revoke of an attached device
- **GIVEN** `laptop` is attached and reported 10 for the stream `main` of `alpha/aria`
- **WHEN** the owner runs `mu device revoke laptop --yes`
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

### Requirement: The presence file names a world by its id
The presence file of the format 3 SHALL hold the id of the current world of each record, and the id of the world of each position, as text of 26 characters. It SHALL hold no name of a world.

#### Scenario: The rows of a report
- **GIVEN** a server with a journal file and the fake world `alpha/aria`
- **WHEN** the client `desk` reports the current world `alpha/aria` and the position 10 for the stream `main`, the server stops, and a test reads each row of `<journal>.presence`
- **THEN** the row of the record and the row of the position each hold the field `id` of `alpha/aria` from `ListWorlds`
- **AND** no row holds the text `alpha/aria`, and the format of the file is 3

### Requirement: The server copies a presence file before it moves it
Before the server moves a presence file of the format `<n>` to a later format, it SHALL keep a copy of the file, with the mode 0600, at `<journal>.presence.format-<n>`. IF that path is in use, THEN the server SHALL leave what is there and take the first free path with `.2`, `.3` and so on after it, unless a copy with the same data exists. IF the server cannot write the copy, THEN it SHALL NOT move the file, and the file SHALL count as a presence file that the server cannot use.

#### Scenario: The copy of the format 1
- **GIVEN** a presence file of the format 1 with the records of `desk` and `attic`
- **WHEN** the server starts
- **THEN** `<journal>.presence.format-1` has the mode 0600 and the format 1, and it holds the records of `desk` and `attic`

#### Scenario: A copy from an earlier start
- **GIVEN** a presence file of the format 1 with the record of `desk`, and `<journal>.presence.format-1` is a presence file of the format 1 with the record of `attic` only
- **WHEN** the server starts
- **THEN** the bytes of `<journal>.presence.format-1` did not change, and the format of the presence file is 3
- **AND** `<journal>.presence.format-1.2` has the mode 0600 and the format 1, and it holds the record of `desk` only

#### Scenario: Two copies from earlier starts
- **GIVEN** a presence file of the format 1, and other presence files of the format 1 are at `<journal>.presence.format-1` and `<journal>.presence.format-1.2`
- **WHEN** the server starts
- **THEN** the bytes of these two files did not change, and `<journal>.presence.format-1.3` is the copy

#### Scenario: A copy with the same data
- **GIVEN** a server moved a presence file of the format 1 and wrote `<journal>.presence.format-1`, and then the same file of the format 1 is put back
- **WHEN** the server starts
- **THEN** `<journal>.presence.format-1` is the only copy, and the format of the presence file is 3

#### Scenario: Another thing at the path of the copy
- **GIVEN** a presence file of the format 1 with the record of `desk`, and `<journal>.presence.format-1` is a directory
- **WHEN** the server starts
- **THEN** the directory is still there, `<journal>.presence.format-1.2` holds the record of `desk`, and the format of the presence file is 3

#### Scenario: A path that the server cannot write
- **GIVEN** a presence file of the format 1, and `<journal>.presence.format-1.part` is a directory
- **WHEN** the server starts, and a client reports
- **THEN** the log has one warning that names the copy, the presence file holds the same bytes, and the record of the client is attached

#### Scenario: A file of the current format
- **GIVEN** a presence file of the format 3
- **WHEN** the server starts
- **THEN** no file `<journal>.presence.format-3` and no file `<journal>.presence.format-1` exists

### Requirement: A presence file that the server cannot use keeps its copies
WHILE the server cannot use the presence file, it SHALL leave each copy of the file as it is. WHEN the owner revokes a device in that state, it SHALL write one warning into its log that names the presence file and says that the file and its copies can still hold the device.

#### Scenario: A revoke with a damaged file
- **GIVEN** the presence file is damaged, and `<journal>.presence.format-1` is a copy
- **WHEN** the owner revokes `laptop`, and the server stops
- **THEN** the bytes of `<journal>.presence.format-1` did not change, and the log has one warning that names the presence file and says that it can still hold the device

## REMOVED Requirements

### Requirement: The connection identifies a paired device
**Reason**: A client on the host sends no name, and the host and a paired device have two ids. The requirement "The connection identifies the device of a report" replaces it.

**Migration**: None.

### Requirement: mu device forget removes records of the host
**Reason**: The host is one device, so no old host names pile up.

**Migration**: None.

### Requirement: mu device forget asks first
**Reason**: The verb goes.

**Migration**: None.

### Requirement: mu device forget names what it cannot remove
**Reason**: The verb goes.

**Migration**: None.

### Requirement: The server moves a presence file of the format 1
**Reason**: The format 3 keeps no record of an older format. The requirement "The positions of a presence file of the format 1 stay" and the requirement "A presence file of the format 2 keeps only the positions of the person" of `device-management` replace it.

**Migration**: None.

### Requirement: A removed record leaves no copy
**Reason**: Only a revoke removes a record now. The requirement "A revoked device leaves no copy of the presence file" replaces it.

**Migration**: None.
