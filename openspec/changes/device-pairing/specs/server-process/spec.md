# Spec Delta

## ADDED Requirements

### Requirement: The verbs of the host refuse a joined server
`mu server start`, `stop`, `restart` and `status`, `mu doctor`, `mu migrate`, `mu pair` and `mu device` SHALL act only on a server of this machine. IF `--server` or `MU_SERVER` names a joined server, THEN each of them SHALL change nothing, exit with status 1 and say that it works only on the host of the server.

#### Scenario: A stop of a joined server
- **GIVEN** the device joined the server `desk` with the scope `owner`
- **WHEN** the user runs `mu server stop --server mu://desk`
- **THEN** the exit status is 1, stderr says that the command works only on the host, and `desk` still runs

#### Scenario: A variable that names a joined server
- **GIVEN** `MU_SERVER` is `mu://desk`
- **WHEN** the user runs `mu device list`
- **THEN** the exit status is 1, and stderr contains `mu://desk`

### Requirement: mu server status reports iroh
`mu server status` SHALL print one line that starts with `iroh:`. Its value SHALL be `off` if `server.toml` turns iroh off or the journal is in memory, `idle` if no device is paired and no pairing is open, `failed` if iroh could not start or `<journal>.devices` cannot be used, and else `on` with the number of the paired devices and of the connected ones.

#### Scenario: One paired device
- **GIVEN** the device `laptop` is paired and not connected
- **WHEN** the user runs `mu server status` on the host
- **THEN** stdout holds the line `iroh:    on, 1 paired device, 0 connected`

#### Scenario: A journal in memory
- **GIVEN** a server that runs with `--journal-kind memory`
- **WHEN** the user runs `mu server status`
- **THEN** stdout holds the line `iroh:    off`

## MODIFIED Requirements

### Requirement: The server verbs find the server by its URL
`mu server start`, `stop`, `restart` and `status` SHALL take the server URL from `--server`, then `MU_SERVER`, then the default socket. A URL SHALL follow the rules of `client-bootstrap`. A joined server SHALL NOT change the default of these verbs. `MU_SOCKET` SHALL NOT change it. A flag of `mu server` before one of these verbs SHALL be a usage error with exit status 2. `mu server` with no verb SHALL serve in the foreground.

#### Scenario: The server flag names the server
- **GIVEN** a server serves `<dir>/s.sock`
- **WHEN** the user runs `mu server status --server unix://<dir>/s.sock`
- **THEN** the exit status is 0, and stdout contains `<dir>/s.sock`

#### Scenario: The socket variable does not count
- **GIVEN** a server serves `<dir>/other.sock`, nothing serves the default socket, and `MU_SOCKET` is `<dir>/other.sock`
- **WHEN** the user runs `mu server status`
- **THEN** the exit status is 3

#### Scenario: No verb serves in the foreground
- **WHEN** the user runs `mu server --socket <dir>/s.sock` with no verb
- **THEN** that process serves `<dir>/s.sock` and does not exit

#### Scenario: A flag before a verb
- **WHEN** the user runs `mu server --socket <dir>/s.sock stop`
- **THEN** the exit status is 2
- **AND** no file `<dir>/s.sock` exists

#### Scenario: A joined server does not count
- **GIVEN** the device joined the server `desk`, nothing serves the default socket, and neither `--server` nor `MU_SERVER` is given
- **WHEN** the user runs `mu server status`
- **THEN** the exit status is 3, and stdout names the default socket path
