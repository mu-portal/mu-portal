# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A device file of the format 1 moves to the format 2`
- TO: `### Requirement: A device file of the format 1 moves to the format 3`

## MODIFIED Requirements

### Requirement: The host of the server is one device
Each client on the Unix socket of the server SHALL be a client of one device, the host. The host SHALL become a device, with an id, when a client first runs on it or when a call on the socket first writes its settings, such as the call of `mu layout use`. No other call SHALL make the host a device. A request SHALL hold no name of the device of its caller.

#### Scenario: Two clients on the host
- **GIVEN** a server with no paired device
- **WHEN** `mu client` and `mu client --surface chat` run on its Unix socket at the same time, and the user runs `mu device list --json`
- **THEN** the array holds one entry, with `host` set to `true` and `attached` set to `true`

#### Scenario: A layout before the first client
- **GIVEN** a server on which no client ever ran on the Unix socket, and no paired device
- **WHEN** the user runs `mu layout use default` and then `mu device list --json` on the host
- **THEN** the array holds one entry with `host` set to `true`, and `clients/devices/<id of the host>.toml` holds `layout = "default"`

#### Scenario: No client ran on the host
- **GIVEN** a server on which no client ever ran on the Unix socket, and the device `laptop` is paired
- **WHEN** the user runs `mu world list --json` and then `mu device list --json` on the host
- **THEN** the array of the second command holds one entry, `laptop`

#### Scenario: The old verb
- **GIVEN** the host is a device with the name `desk`
- **WHEN** the user runs `mu device forget desk`
- **THEN** the exit status is 2, stderr contains `forget`, and `mu device list` still shows `desk`

### Requirement: The settings of a device are found by its id
The settings of a device SHALL be the file `clients/devices/<id>.toml` of the configuration directory, where `<id>` is the id of the device. The server SHALL use them for each client of that device, before the settings of its surface. It SHALL find the device from the Unix socket or from the key of the connection. A device with no such file SHALL have no settings of its own, and this SHALL NOT be an error. A notice about the file SHALL hold the path of the file and the name of the device.

#### Scenario: The settings of the host
- **GIVEN** the host is a device, `clients/global.toml` holds `echo = "show"`, and `clients/devices/<id of the host>.toml` holds `echo = "hide"`
- **WHEN** the user runs `mu config show` on the host
- **THEN** stdout holds `echo = "hide"` with the source `clients/devices/<id of the host>.toml`

#### Scenario: A paired device
- **GIVEN** the device `laptop` is paired, and `clients/devices/<id of laptop>.toml` holds `echo = "hide"`
- **WHEN** the user runs `mu config show` on `laptop` with the URL of the joined server
- **THEN** stdout holds `echo = "hide"` with the source `clients/devices/<id of laptop>.toml`

#### Scenario: Bad settings
- **GIVEN** the device `laptop` is paired, and `clients/devices/<id of laptop>.toml` holds `echo = "loud"`
- **WHEN** the server starts
- **THEN** stderr of the server holds one line with `clients/devices/<id of laptop>.toml`, `laptop` and `echo`

### Requirement: A device file of the format 1 moves to the format 3
WHEN the server opens a device file of the format 1, it SHALL keep a copy with the mode 0600 at `<journal>.devices.format-1` and move the file to the format 3. Each paired device SHALL keep its key, its name, its scope and its day, and SHALL get an id. The keys of the server SHALL stay.

#### Scenario: A device from an older build
- **GIVEN** a stopped server with a device file of the format 1 that holds the device `laptop` with the scope `play`
- **WHEN** the server of this build starts, and `laptop` runs `mu config show` with no new pairing
- **THEN** the exit status is 0, and `mu device list --json` on the host holds `laptop` with the scope `play` and an `id` of 26 characters

### Requirement: A presence file of the format 2 keeps only the positions of the person
WHEN the server opens a presence file of the format 1 or 2, it SHALL keep a copy with the mode 0600 at `<journal>.presence.format-<n>` and move the file to the format 4. The read positions of the person SHALL stay. The record and the positions of each device SHALL go. A presence file of the format 4 SHALL name a device by its id, and hold no name of a device and no hash of a key.

#### Scenario: A presence file from an older build
- **GIVEN** a stopped server with a presence file of the format 2, in which the person has the position 10 for the stream `main` of `alpha/aria`, and the device `desk` has a last use
- **WHEN** the server of this build starts, and a client reads the presence
- **THEN** the position of the person is 10, and no device has a last use
