# Spec Delta

## MODIFIED Requirements

### Requirement: A reload prints each change of a world
The command SHALL print one line on stdout for each world that the reload changed: `<id>: added`, `<id>: changed, applied`, `<id>: scripts changed, applied`, `<id>: removed` or `<id>: removed, stays until it disconnects`. A change line SHALL name each of `host`, `port`, `tls` and `login` that waits for the next connect. A world with the same values and scripts, and a script that the watcher already applied, SHALL get no line.

#### Scenario: Each kind of change
- **GIVEN** a server serves `<dir>` with the disconnected worlds `alpha/aria` and `alpha/ann`
- **WHEN** the user sets `columns = 72` in `characters/alpha/aria.toml`, removes `characters/alpha/ann.toml`, adds `characters/alpha/amy.toml`, and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: changed, applied`, `alpha/ann: removed` and `alpha/amy: added`

#### Scenario: A change is listed once
- **GIVEN** a reload printed `alpha/amy: added`
- **WHEN** the user runs `mu config reload` again with no change of a file
- **THEN** stdout holds no line that contains `alpha/`

#### Scenario: A comment is no change
- **WHEN** the user adds only a comment line to `characters/alpha/aria.toml` and runs `mu config reload`
- **THEN** stdout holds no line that contains `alpha/aria`

#### Scenario: A changed script
- **GIVEN** a server with `--script-watch off` serves `<dir>` with the world `alpha/aria`, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user changes the script to add `?` and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: scripts changed, applied`
- **AND** stdout holds no line with `alpha/aria: changed`

#### Scenario: A script and a field
- **GIVEN** a server with `--script-watch off` serves `<dir>` with the world `alpha/aria`, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user changes the script, sets `columns = 72` in `characters/alpha/aria.toml`, and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: scripts changed, applied` and `alpha/aria: changed, applied`

#### Scenario: A connected world with a new host and port
- **GIVEN** `alpha/aria` is connected to a fake game
- **WHEN** the user changes only the host and the port and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: changed, host and port apply at the next connect`

#### Scenario: A connected world with a new port and a new line break
- **GIVEN** `alpha/aria` is connected to a fake game
- **WHEN** the user changes the port and `line_break` and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: changed, applied, port applies at the next connect`

#### Scenario: A disconnected world with a new port
- **GIVEN** `alpha/aria` is disconnected
- **WHEN** the user changes the port and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: changed, applied`

#### Scenario: Every field that can wait
- **GIVEN** `alpha/aria` is connected to a fake game
- **WHEN** the user changes the host, the port, the TLS and the login name, and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: changed, host, port, tls and login apply at the next connect`

#### Scenario: A world that waits to reconnect
- **GIVEN** `alpha/aria` is in the state `reconnecting`
- **WHEN** the user changes the port and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: changed, applied`

#### Scenario: A world that is connecting
- **GIVEN** `alpha/aria` is in the state `connecting`
- **WHEN** the user changes the port and runs `mu config reload`
- **THEN** stdout holds `alpha/aria: changed, port applies at the next connect`
