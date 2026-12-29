# Spec Delta

## MODIFIED Requirements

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

## ADDED Requirements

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
