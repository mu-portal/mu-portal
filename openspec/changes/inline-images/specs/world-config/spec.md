# Spec Delta

## ADDED Requirements

### Requirement: The images of a world are off by default
The table `images` of a layer SHALL have the one field `mode`, with the value `"off"` or `"fetch"`. A world that no layer gives the field SHALL have `images.mode = "off"`, and `mu world show` SHALL name the source `default` for it. No built-in type SHALL set the field.

#### Scenario: The default
- **GIVEN** a world `alpha/aria` whose layers do not set `images.mode`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `mode = "off"` under `images`, with the source `default`

#### Scenario: The global layer
- **GIVEN** `global.toml` sets `images.mode = "fetch"`, and the character file of `beta/bryn` sets `images.mode = "off"`
- **WHEN** the user runs `mu world show` for `alpha/aria` and for `beta/bryn`
- **THEN** stdout shows `mode = "fetch"` with the source `global.toml` for the first, and `mode = "off"` with its character file for the second

#### Scenario: A bad value
- **GIVEN** a game file with `images.mode = "on"`
- **WHEN** the user runs `mu world show` for a world of that game
- **THEN** stderr names the file and `images.mode`, and the exit status is 1

### Requirement: A shared plugin layer cannot turn on the images
IF a layer from a shared plugin source sets `images.mode`, THEN the resolution SHALL fail with an error that names the source and the field.

#### Scenario: A plugin sets the mode
- **GIVEN** a layer from a shared plugin source named `colors` that sets `images.mode = "fetch"`
- **WHEN** the configuration resolves the world `alpha/aria` with that layer
- **THEN** the resolution fails with an error that names `colors` and `images.mode`

### Requirement: A reload applies the images to an open session
WHEN a reload changes `images.mode` of a connected world, the server SHALL use the new value for each event that it sends after the reload and for each later call of `GetImage`, with no new connect.

#### Scenario: The images turn on
- **GIVEN** `alpha/aria` is connected with `images.mode = "off"`
- **WHEN** the user sets `images.mode = "fetch"`, runs `mu config reload`, and the game sends `https://example.com/a.png`
- **THEN** the event of that line names the picture, and the game saw no new connection

## MODIFIED Requirements

### Requirement: The tables and arrays of a layer
The tables of a layer SHALL be `login`, `keepalive`, `anti_idle`, `reconnect`, `tls`, `names`, `images`, `rules` and `disable`. `login` holds `template`, `name` and `secret`. `keepalive` holds `mode` and `seconds`. `anti_idle` holds `mode`, `command` and `seconds`. `reconnect` holds `mode`, `initial`, `max` and `attempts`. `tls` holds `enabled` and `pin`. `names` holds `commands` and `patterns`. An unknown field or a wrong type SHALL be an error that names the file and the field.

#### Scenario: An unknown mode
- **GIVEN** the game `alpha` sets `keepalive.mode = "often"`, `keepalive.mode = "interval"`, `anti_idle.mode = "always"` or `reconnect.mode = "always"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and the field
- **AND** the exit status is 1

#### Scenario: A keepalive command
- **GIVEN** the game `alpha` sets `keepalive.command = "IDLE"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `keepalive.command`
- **AND** the exit status is 1

#### Scenario: A pin from the game and TLS from the global layer
- **GIVEN** `global.toml` sets `tls.enabled = true`, and the game `alpha` sets `tls.pin`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** the line of `enabled` under `tls` names `global.toml`, and the line of `pin` names `games/alpha.toml`

#### Scenario: A scripts array in a layer file
- **GIVEN** the game `alpha` holds the array `scripts` with one entry that has `id = "a"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `scripts`
- **AND** the exit status is 1

#### Scenario: A wrong names table
- **GIVEN** the game `alpha` sets `names.commands = "page"`, `names.patterns = [1]` or `names.words = ["page"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and the field
- **AND** the exit status is 1

#### Scenario: An array of rules
- **GIVEN** the game `alpha` holds the array `rules` with one entry that has `id = "chan"`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `rules`
- **AND** the exit status is 1

#### Scenario: A wrong disable table
- **GIVEN** the game `alpha` sets `disable = ["page"]`, `disable.rules = "page"` or `disable.macros = ["page"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and the field
- **AND** the exit status is 1
