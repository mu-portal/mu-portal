## MODIFIED Requirements

### Requirement: The check of the configuration reports each bad file and each old form
The check `configuration` SHALL load the configuration directory as the server does, with no write. It SHALL print one `problem` line for each bad file, with the path of the file and the reason that the server gives. A bad file SHALL NOT hide another: each world file, each client layer and `server.toml` SHALL get a line of its own. A file in an old form SHALL be a `problem` that names the step and `mu migrate --apply`. A missing directory SHALL be `ok`.

#### Scenario: A bad world file
- **GIVEN** `<dir>/conf/characters/alpha/aria.toml` holds `port = 0`, and `<dir>/conf/games/alpha.toml` is a good game
- **WHEN** the user runs `mu doctor --config <dir>/conf` with no server
- **THEN** a line holds `configuration`, `problem`, `characters/alpha/aria.toml` and `port`

#### Scenario: Each bad file at once
- **GIVEN** the games `alpha` and `beta` are good, `<dir>/conf/characters/alpha/aria.toml` and `<dir>/conf/characters/beta/bob.toml` each hold `port = 0`, `<dir>/conf/clients/devices/<id of laptop>.toml` holds `echo = "loud"`, and `<dir>/conf/server.toml` holds `colour = 1`
- **WHEN** the user runs `mu doctor --config <dir>/conf` with no server
- **THEN** four lines hold `configuration` and `problem`, one for each of the four files

#### Scenario: A bad client layer
- **GIVEN** `<dir>/conf/clients/devices/<id of laptop>.toml` holds `echo = "loud"`
- **WHEN** the user runs `mu doctor --config <dir>/conf` with no server
- **THEN** a line holds `configuration`, `problem` and `clients/devices/<id of laptop>.toml`

#### Scenario: A file in an old form
- **GIVEN** the list of steps holds the step `echo-mode`, which writes `echo` in place of `echo_mode` in a client layer
- **AND** `<dir>/conf/clients/global.toml` holds `echo_mode = "hide"`
- **WHEN** the check of the configuration runs on `<dir>/conf`
- **THEN** its line holds `problem`, `clients/global.toml`, `echo-mode` and `mu migrate --apply`
