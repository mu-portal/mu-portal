# Spec Delta

## MODIFIED Requirements

### Requirement: An attached client gets a new configuration
After a reload that changes `clients/`, the server SHALL send a new store hash to each watching client. A client SHALL fetch its configuration when the hash differs, and SHALL apply a new revision without a restart. After a gap in its watch stream, the client SHALL compare the hash again. If a layer that applies to the client is bad after the reload, the client SHALL show one notice for it.

#### Scenario: A new binding works without a restart
- **GIVEN** `mu client` runs with the device `laptop` on a server with the fake worlds `alpha/aria` and `beta/bryn`, and the top row shows `[alpha/aria]`
- **WHEN** the user writes `[keys]` with `"alt+n" = "world-next"` to `clients/devices/laptop.toml`, runs `mu config reload`, and presses Alt+N in the client
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A reload while the stream is down
- **GIVEN** `mu client` runs with the device `laptop` on a server with the fake worlds `alpha/aria` and `beta/bryn`, connects through a relay, and the top row shows `[alpha/aria]`
- **WHEN** the relay cuts the connection and holds, the user writes `[keys]` with `"alt+n" = "world-next"` to `clients/devices/laptop.toml` and runs `mu config reload`, and then the relay releases
- **AND** the top row no longer shows `disconnected`, and the user presses Alt+N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A reload across a server restart
- **GIVEN** `mu client` runs with the device `laptop` on a server with the fake worlds `alpha/aria` and `beta/bryn`, and the top row shows `[alpha/aria]`
- **WHEN** the server stops, the user writes `[keys]` with `"alt+n" = "world-next"` to `clients/devices/laptop.toml`, and a new server starts on the same socket with the same directory
- **AND** the top row no longer shows `disconnected`, and the user presses Alt+N
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A bad layer after a reload
- **GIVEN** `mu client` runs with the device `laptop`, `clients/devices/laptop.toml` holds `echo = "hide"`, and the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`
- **WHEN** the user writes `echo = "loud"` to that file and runs `mu config reload`
- **THEN** the screen shows a notice with `clients/devices/laptop.toml` and `echo`
- **AND** after the user types `hello` and presses Enter, the cells of `> hello` are dim

#### Scenario: A clients directory that turns unlistable
- **GIVEN** the test runs as a user that is not root, and `mu client` runs with the device `laptop` on a server that serves `<dir>`
- **WHEN** the user sets the mode of `<dir>/clients` to 000 and runs `mu config reload`
- **THEN** the screen shows a notice that contains `clients`
