## ADDED Requirements

### Requirement: mu device list shows the devices
`mu device list` SHALL print one line for the host, if it is a device, and for each paired device, in the order of the names. A line SHALL hold the name, the scope, the day of the pairing, the presence, and the first 16 characters of the hash of the key. With no line, it SHALL print `no devices`. IF the server cannot read its device file, THEN the verb SHALL exit with status 1 and name the file.

#### Scenario: A connected device
- **GIVEN** the device `laptop` is paired with the scope `play`, and `mu client` runs on it with the current world `alpha/aria`
- **WHEN** the user runs `mu device list` on the host
- **THEN** stdout holds one line with `laptop`, `play`, `attached` and `alpha/aria`

#### Scenario: No device
- **WHEN** the user runs `mu device list` on a server with no paired device, on whose host no client ever ran
- **THEN** stdout is `no devices` and a line end, and the exit status is 0

## MODIFIED Requirements

### Requirement: The name of a paired device
The name of a paired device SHALL be the value of `mu join --device`, or the host name of its machine in lowercase. IF another device of the server has that name, the host included, THEN the server SHALL refuse the name before it shows a code, and it SHALL wait for another name on the same connection. A refused name SHALL NOT use up the link.

#### Scenario: A name that is taken
- **GIVEN** the device `laptop` is paired
- **WHEN** another device runs `mu join --device laptop` with a new link, and the user accepts the offered name
- **THEN** stderr of `mu join` says that `laptop` is in use, and both commands show the same code
- **AND** after a yes on the host, `mu device list` shows `laptop` and the offered name

#### Scenario: A taken name and no answer
- **GIVEN** the device `laptop` is paired, and `mu join --device laptop` of another device ended at the question for a name
- **WHEN** that device runs `mu join --device tablet` with the same link
- **THEN** both commands show the same code

### Requirement: The name of the server in the link
The name of the server in the link SHALL be the name of its host. `mu pair --device <name>` SHALL set that name. IF the host has no name yet and the host name of the machine is no valid device name, THEN `mu pair` SHALL offer a name before it opens the pairing. The server SHALL keep the accepted name for each later pairing.

#### Scenario: The host name
- **GIVEN** the host has the name `desk`
- **WHEN** a device joins with the link of `mu pair`
- **THEN** the pairing file of the device holds the server `desk`

#### Scenario: A host name that is no device name
- **GIVEN** the host name is `my desk!`, the host has no name yet, and `--device` is not given
- **WHEN** the user runs `mu pair` and accepts the offered name
- **THEN** the device that joins knows the server by the offered name
- **AND** the next `mu pair` uses that name and asks no question about it

### Requirement: The server keeps its keys and its devices in one private file
The server SHALL keep its ML-DSA-65 key, its iroh key, the host and its paired devices in the file `<journal>.devices`, with the mode 0600. It SHALL make the file at the first pairing or when the host becomes a device, whichever comes first. For each device it SHALL store the id and the name. For a paired device it SHALL also store the public key, the kind of the key, the scope and the time of the pairing. The file SHALL hold a format version.

#### Scenario: The file of the first pairing
- **GIVEN** a server with the journal `<dir>/journal.db`, and no file `<dir>/journal.db.devices`
- **WHEN** the user runs `mu pair`
- **THEN** the file `<dir>/journal.db.devices` exists with the mode 0600

#### Scenario: The file of the first client
- **GIVEN** a server with the journal `<dir>/journal.db`, and no file `<dir>/journal.db.devices`
- **WHEN** the user starts `mu client` on the Unix socket
- **THEN** the file `<dir>/journal.db.devices` exists with the mode 0600

#### Scenario: The devices after a restart
- **GIVEN** the device `laptop` is paired
- **WHEN** the user runs `mu server restart`, and `laptop` runs `mu config show`
- **THEN** the exit status of `mu config show` is 0

### Requirement: A device file that the server cannot use
IF `<journal>.devices` has a later format, is damaged, is of another kind, or gives access to the group or to others, THEN the server SHALL leave it as it is, log one warning that names it, and take no device. `mu pair` and each verb of `mu device` SHALL then exit with status 1 and name the file.

#### Scenario: A file of a later format
- **GIVEN** `<dir>/journal.db.devices` has a format version that this build does not know
- **WHEN** the server starts
- **THEN** its worlds connect, stderr holds one warning that names the file, and the bytes of the file do not change

#### Scenario: A file that others can read
- **GIVEN** `<dir>/journal.db.devices` has the mode 0644
- **WHEN** the server starts, and the user runs `mu device list`
- **THEN** the exit status of `mu device list` is 1, and stderr contains `journal.db.devices` and `0644`

#### Scenario: A damaged file
- **GIVEN** `<dir>/journal.db.devices` holds 4096 random bytes
- **WHEN** the server starts, and the user runs `mu pair`
- **THEN** the exit status of `mu pair` is 1, and the bytes of the file do not change

### Requirement: mu device revoke removes a device
`mu device revoke <name>` SHALL remove the device from the store, print `<name>: revoked` and exit with status 0, unless a copy of the device file stays. IF no device has the name, THEN it SHALL exit with status 1 and name the device. A revoked device SHALL NOT connect again without a new pairing, also after a restart of the server.

#### Scenario: A revoked device
- **GIVEN** the device `laptop` is paired
- **WHEN** the user runs `mu device revoke laptop --yes` on the host, and then `laptop` runs `mu config show`
- **THEN** stdout of the first command is `laptop: revoked` and a line end
- **AND** the second command exits with status 1

#### Scenario: An unknown device
- **WHEN** the user runs `mu device revoke tablet`
- **THEN** the exit status is 1, and stderr contains `tablet`

### Requirement: A line of mu device list shows the presence
A line of `mu device list` SHALL show `attached`, or `last used` with the local date and time. For a paired device that never attached, it SHALL show `not attached`. It SHALL then show the current world of the record, or `-`. For the host, it SHALL show `host` as the scope, and `-` for the day and the hash.

#### Scenario: A client on the host
- **GIVEN** a client on the device `desk` ran on the host with the current world `alpha/aria`, and left
- **WHEN** the user runs `mu device list`
- **THEN** stdout holds one line with `desk`, `host`, `last used` and `alpha/aria`

#### Scenario: A paired device that never attached
- **GIVEN** the device `laptop` is paired, and only `mu world list` ran on it
- **WHEN** the user runs `mu device list` on the host
- **THEN** stdout holds one line with `laptop` and `not attached`

### Requirement: A revoke leaves no copy of the device file
WHEN the owner revokes a device, the server SHALL also delete each copy of the device file that a move to a later format left, `<journal>.devices.format-<n>` and the same name with `.2`, `.3` and so on, and the part file of a stopped copy. It SHALL leave each other thing at such a path as it is. IF it cannot delete a copy, THEN the revoke SHALL still take effect, and `mu device revoke` SHALL exit with status 1, say that the device is revoked, and name each copy that stays.

#### Scenario: Two copies
- **GIVEN** the device `laptop` is paired, and `<journal>.devices.format-1` and `<journal>.devices.format-1.2` are copies of the device file
- **WHEN** the user runs `mu device revoke laptop --yes`
- **THEN** stdout is `laptop: revoked` and a line end, and none of the two copies exists

#### Scenario: A device file of another name
- **GIVEN** the device `laptop` is paired, `<journal>.devices.format-1` is a text file, and `<journal>.devices.old` is a copy of the device file
- **WHEN** the user runs `mu device revoke laptop --yes`
- **THEN** the exit status is 0, and both files are still there

#### Scenario: A copy that stays
- **GIVEN** the device `laptop` is paired, and `<journal>.devices.format-1` is a file that the server cannot read
- **WHEN** the user runs `mu device revoke laptop --yes`
- **THEN** the exit status is 1, and stderr says that `laptop` is revoked and names `<journal>.devices.format-1`
- **AND** `mu device list` does not show `laptop`, and `laptop` cannot connect

#### Scenario: A revoke that fails
- **GIVEN** the device `laptop` is paired, `<journal>.devices.format-1` is a file that the server cannot read, and the server cannot write the device file
- **WHEN** the user runs `mu device revoke laptop --yes`
- **THEN** the exit status is 1, and stderr names `<journal>.devices` and does not say that `laptop` is revoked

### Requirement: The offer of a name
IF `mu pair` or `mu join` takes its name from a host name that is no valid device name, or IF the name of `mu join` is in use, THEN the command SHALL say why on stderr, offer a random name of two words with a hyphen, and ask. An empty line, `y` or `yes` SHALL take the offer. Another valid name SHALL take its place. At `n`, `no` or the end of stdin, the command SHALL exit with status 1 and name the flag that sets the name.

#### Scenario: The user accepts the offer
- **GIVEN** a name that is in use
- **WHEN** `mu join` offers `brave-otter`, and the user presses Enter
- **THEN** `mu join` goes on with the name `brave-otter`

#### Scenario: The user types another name
- **GIVEN** a name that is in use
- **WHEN** `mu join` offers a name, and the user types `tablet`
- **THEN** `mu join` goes on with the name `tablet`

#### Scenario: The user says no
- **GIVEN** a name that is in use
- **WHEN** `mu join` offers a name, and the user types `n`
- **THEN** the exit status is 1, and stderr contains `--device`

#### Scenario: A bad name as the answer
- **GIVEN** a name that is in use
- **WHEN** `mu join` offers a name, and the user types `My Tablet`
- **THEN** `mu join` says which characters a name can have, and it asks again

## REMOVED Requirements

### Requirement: mu device list shows the paired devices
**Reason**: No two devices have the same name. The requirement "mu device list shows the devices" replaces it.

**Migration**: None.
