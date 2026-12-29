# Spec Delta

## ADDED Requirements

### Requirement: A revoke leaves no copy of the device file
WHEN the owner revokes a device, the server SHALL also delete each copy of the device file that a move to a later format left, `<journal>.devices.format-<n>` and the same name with `.2`, `.3` and so on, and the part file of a stopped copy. It SHALL leave each other thing at such a path as it is. IF it cannot delete a copy, THEN the revoke SHALL still take effect, and `mu device revoke` SHALL exit with status 1, say that the device is revoked, and name each copy that stays.

#### Scenario: Two copies
- **GIVEN** the device `laptop` is paired, and `<journal>.devices.format-1` and `<journal>.devices.format-1.2` are copies of the device file
- **WHEN** the user runs `mu device revoke laptop`
- **THEN** stdout is `laptop: revoked` and a line end, and none of the two copies exists

#### Scenario: A device file of another name
- **GIVEN** the device `laptop` is paired, `<journal>.devices.format-1` is a text file, and `<journal>.devices.old` is a copy of the device file
- **WHEN** the user runs `mu device revoke laptop`
- **THEN** the exit status is 0, and both files are still there

#### Scenario: A copy that stays
- **GIVEN** the device `laptop` is paired, and `<journal>.devices.format-1` is a file that the server cannot read
- **WHEN** the user runs `mu device revoke laptop`
- **THEN** the exit status is 1, and stderr says that `laptop` is revoked and names `<journal>.devices.format-1`
- **AND** `mu device list` does not show `laptop`, and `laptop` cannot connect

#### Scenario: A revoke that fails
- **GIVEN** the device `laptop` is paired, `<journal>.devices.format-1` is a file that the server cannot read, and the server cannot write the device file
- **WHEN** the user runs `mu device revoke laptop`
- **THEN** the exit status is 1, and stderr names `<journal>.devices` and does not say that `laptop` is revoked

## MODIFIED Requirements

### Requirement: mu device revoke removes a device
`mu device revoke <name>` SHALL remove the device from the store, print `<name>: revoked` and exit with status 0, unless a copy of the device file stays. IF no paired device has the name, THEN it SHALL exit with status 1 and name the device. A revoked device SHALL NOT connect again without a new pairing, also after a restart of the server.

#### Scenario: A revoked device
- **GIVEN** the device `laptop` is paired
- **WHEN** the user runs `mu device revoke laptop` on the host, and then `laptop` runs `mu config show`
- **THEN** stdout of the first command is `laptop: revoked` and a line end
- **AND** the second command exits with status 1

#### Scenario: An unknown device
- **WHEN** the user runs `mu device revoke tablet`
- **THEN** the exit status is 1, and stderr contains `tablet`
