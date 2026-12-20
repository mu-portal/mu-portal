# Spec Delta

## ADDED Requirements

### Requirement: An old form names the migration
IF a file of the configuration directory holds a form that a step of the list of configuration steps changes, THEN the error or the notice of the server for that file SHALL name the file, the step and the command `mu migrate --apply`. The rules of a start and of a reload SHALL stay: an old world file or `server.toml` stops the start, and an old client layer is skipped.

#### Scenario: An old client layer at start
- **GIVEN** the list of steps holds the step `echo-mode`, which writes `echo` in place of `echo_mode` in a client layer
- **AND** `<dir>/clients/global.toml` holds `echo_mode = "hide"`, and `<dir>` holds the world `alpha/aria`
- **WHEN** a server with that list starts on `<dir>`
- **THEN** its notice of `clients/global.toml` holds `echo-mode` and `mu migrate --apply`
- **AND** an API call lists the world `alpha/aria`

#### Scenario: An old world file at start
- **GIVEN** the list of steps holds the step `port-name`, which writes `port` in place of `port_number` in a world layer
- **AND** `<dir>/characters/alpha/aria.toml` holds `port_number = 4201`
- **WHEN** a server with that list starts on `<dir>`
- **THEN** the start fails, and its error holds `characters/alpha/aria.toml`, `port-name` and `mu migrate --apply`

#### Scenario: An old server.toml at start
- **GIVEN** the list of steps holds the step `export-name`, which writes `export` in place of `exporter` in `server.toml`
- **AND** `<dir>/server.toml` holds `exporter = "none"`
- **WHEN** the check of `server.toml` that a start runs reads `<dir>` with that list
- **THEN** the check fails, and its error holds `server.toml`, `export-name` and `mu migrate --apply`

#### Scenario: A bad file in no old form
- **GIVEN** the list of steps holds the step `echo-mode`, and `<dir>/clients/global.toml` holds `echo = "loud"`
- **WHEN** a server with that list starts on `<dir>`
- **THEN** its notice of `clients/global.toml` holds `echo` and does not hold `mu migrate`

### Requirement: The server never migrates a configuration file by itself
The server SHALL NOT change a configuration file in an old form at a start or at a reload. Only a call of the migration SHALL change it.

#### Scenario: A start keeps the old file
- **GIVEN** the list of steps holds the step `echo-mode`, and `<dir>/clients/global.toml` holds `echo_mode = "hide"`
- **WHEN** a server with that list starts on `<dir>`, and the user runs `mu config reload`
- **THEN** `clients/global.toml` holds the same bytes as before the start, and no file `clients/global.toml.before-echo-mode` exists
