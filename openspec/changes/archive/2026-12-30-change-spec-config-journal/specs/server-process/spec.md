# Spec Delta

## MODIFIED Requirements

### Requirement: A restart brings the worlds back
AFTER a restart, each world that was not disconnected SHALL connect again, and each world that was disconnected SHALL stay disconnected, whatever its `autoconnect` says. A world that the server already started to connect by itself SHALL count as not disconnected. A world that is new to the server SHALL follow its `autoconnect`. A world that the configuration no longer holds SHALL be ignored. IF the record of the worlds does not parse, THEN the server SHALL warn and follow `autoconnect`.

#### Scenario: A world connected by hand comes back
- **GIVEN** a world without `autoconnect` that the user connected
- **WHEN** the user restarts the server with `--force`
- **THEN** the world connects again

#### Scenario: A world that waits comes back
- **GIVEN** a world that waits for its next attempt
- **WHEN** the user restarts the server with `--force`
- **THEN** the new server tries to connect that world

#### Scenario: A world disconnected by hand stays down
- **GIVEN** a world with `autoconnect` that the user disconnected
- **WHEN** the user restarts the server
- **THEN** the world stays disconnected

#### Scenario: A new world follows autoconnect
- **GIVEN** the user adds a world with `autoconnect` to the directory of a running server
- **WHEN** the user restarts the server
- **THEN** the new world connects

#### Scenario: A bad record
- **WHEN** the server starts with `MU_RESTART_WORLDS` set to `alpha/aria=sideways`
- **THEN** stderr holds a warning that names `MU_RESTART_WORLDS`
- **AND** `alpha/aria` follows its `autoconnect`

#### Scenario: A removed world
- **GIVEN** a connected world whose file the user removes
- **WHEN** the user restarts the server with `--force`
- **THEN** the server starts and does not list that world

#### Scenario: A restart while the server reads the password of a world
- **GIVEN** a world with `autoconnect = true` and a password in a secret store, and a server that just started and still waits for the secret store to give the password, so the world is disconnected
- **WHEN** the user runs `mu server restart`
- **THEN** the new server connects the world
