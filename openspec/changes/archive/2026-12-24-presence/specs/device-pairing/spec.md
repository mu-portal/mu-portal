# Spec Delta

## ADDED Requirements

### Requirement: A line of mu device list shows the presence
A line of `mu device list` SHALL show `attached`, or `last used` with the local date and time. For a paired device that never attached, it SHALL show `not attached`. It SHALL then show the current world of the record, or `-`. For a client on the host, it SHALL show `host` as the scope, and `-` for the day and the hash.

#### Scenario: A client on the host
- **GIVEN** a client with the device name `desk` ran on the host with the current world `alpha/aria`, and left
- **WHEN** the user runs `mu device list`
- **THEN** stdout holds one line with `desk`, `host`, `last used` and `alpha/aria`

#### Scenario: A paired device that never attached
- **GIVEN** the device `laptop` is paired, and only `mu world list` ran on it
- **WHEN** the user runs `mu device list` on the host
- **THEN** stdout holds one line with `laptop` and `not attached`

## MODIFIED Requirements

### Requirement: mu device list shows the paired devices
`mu device list` SHALL print one line for each paired device, and for each record of a client on the host, in the order of the names. For equal names, the paired device SHALL come first. A line SHALL hold the name, the scope, the day of the pairing, the presence, and the first 16 characters of the hash of the key. With no line, it SHALL print `no devices`. IF the server cannot read its device file, THEN the verb SHALL exit with status 1 and name the file.

#### Scenario: A connected device
- **GIVEN** the device `laptop` is paired, and `mu client` runs on it with the current world `alpha/aria`
- **WHEN** the user runs `mu device list` on the host
- **THEN** stdout holds one line with `laptop`, `play`, `attached` and `alpha/aria`

#### Scenario: No device
- **WHEN** the user runs `mu device list` on a server with no paired device and no record
- **THEN** stdout is `no devices` and a line end, and the exit status is 0

#### Scenario: One name on the host and on a paired device
- **GIVEN** the device `desk` is paired, and a client with the device name `desk` ran on the host
- **WHEN** the user runs `mu device list`
- **THEN** stdout holds two lines with `desk`, first the one with `play` and then the one with `host`
