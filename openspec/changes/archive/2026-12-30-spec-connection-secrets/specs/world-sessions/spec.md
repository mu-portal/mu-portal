# Spec Delta

## MODIFIED Requirements

### Requirement: A server whose watcher cannot start runs on
The watcher SHALL NOT start IF, at the start of the server, the group or others can write the configuration directory or its `scripts/`, or one of the two belongs to a user other than root and the user of the server. IF the watcher cannot start, THEN the server SHALL write one warning that names the watcher and the cause to its log, and SHALL serve as before. `mu config reload` SHALL still apply a changed script.

#### Scenario: A configuration directory that does not exist
- **WHEN** a server starts with `--config <dir>`, and `<dir>` does not exist
- **THEN** stderr of the server holds one warning that names the watcher of the scripts
- **AND** the server serves `ListWorlds`

#### Scenario: A reload still applies a script with no watcher
- **GIVEN** a server started with `--config <dir>`, and `<dir>` did not exist at the start
- **WHEN** the user makes `<dir>` with the files of `alpha/aria` and `scripts/global/a.lua` that adds `!`, and runs `mu config reload`
- **AND** the user changes the script to add `?` and runs `mu config reload`
- **THEN** stdout of the second reload holds the line `alpha/aria: scripts changed, applied`

#### Scenario: A scripts directory that the group can write
- **GIVEN** `<dir>` has the mode 0755 and holds `scripts/global/a.lua`, and `<dir>/scripts` has the mode 0775
- **WHEN** a server starts with `--config <dir>`
- **THEN** stderr of the server holds exactly one warning that names the watcher of the scripts, and it contains `scripts has the mode 0775`

#### Scenario: A configuration directory that others can write
- **GIVEN** `<dir>` has the mode 0777
- **WHEN** a server starts with `--config <dir>`
- **THEN** stderr of the server holds exactly one warning that names the watcher of the scripts, and it contains `0777`

#### Scenario: A scripts directory that others can only read
- **GIVEN** `<dir>` and `<dir>/scripts` have the mode 0755 and belong to the user of the server
- **WHEN** a server starts with `--config <dir>`
- **THEN** stderr of the server holds no warning that names the watcher of the scripts

#### Scenario: The owner of a directory
- **GIVEN** a server that runs as the user 501, and three directories with the mode 0755 that belong to the users 501, 0 (root) and 502
- **WHEN** a test asks for each directory if the watcher refuses it
- **THEN** the watcher refuses only the directory of the user 502

## ADDED Requirements

### Requirement: A reload reports a world whose secret it cannot read
IF a reload connects a world by itself and the server cannot read the secret of that world, THEN the reload SHALL still apply the change of the world. `mu config reload` SHALL write a line to stderr that names the world and the cause, and this line SHALL NOT change the exit status. IF the world gets more attempts, THEN the line SHALL end with `, and the server tries again`.

#### Scenario: A new world whose variable is not set
- **GIVEN** a running server whose environment does not set `BRYN_PW`
- **WHEN** the user adds the world `beta/bryn` with `autoconnect = true` and `login.secret = "env:BRYN_PW"`, and runs `mu config reload`
- **THEN** stdout holds `beta/bryn: added`, and the exit status is 0
- **AND** stderr holds a line that contains `beta/bryn` and `env:BRYN_PW`, and it does not contain `the server tries again`
- **AND** `ListWorlds` holds `beta/bryn` in the state `disconnected`

#### Scenario: A new world whose store cannot be reached
- **GIVEN** a running server with a service account of 1Password, and a fake `op` that writes `network is unreachable` to stderr and exits with status 1
- **WHEN** the user adds the world `beta/bryn` with `autoconnect = true` and `login.secret = "op://MUSH/bryn/password"`, and runs `mu config reload`
- **THEN** stdout holds `beta/bryn: added`, and the exit status is 0
- **AND** stderr holds a line that contains `beta/bryn` and `network is unreachable`, and ends with `, and the server tries again`
- **AND** `ListWorlds` holds `beta/bryn` in the state `reconnecting`

#### Scenario: Autoconnect turns on while the store cannot be reached
- **GIVEN** a running server with the disconnected world `alpha/aria`, which has `login.secret = "op://MUSH/aria/password"` and no `autoconnect`, and a fake `op` that writes `network is unreachable` to stderr and exits with status 1
- **WHEN** the user sets `autoconnect = true` for `alpha/aria`, and runs `mu config reload`
- **THEN** stderr holds a line that contains `alpha/aria` and `network is unreachable`, and ends with `, and the server tries again`
- **AND** the exit status is 0, and `ListWorlds` holds `alpha/aria` in the state `reconnecting`
