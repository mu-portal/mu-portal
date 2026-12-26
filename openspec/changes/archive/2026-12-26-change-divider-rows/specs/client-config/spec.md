# Spec Delta

## ADDED Requirements

### Requirement: The table time-dividers turns each kind of time divider off
`[time-dividers]` SHALL hold `date` and `reconnect`, each true or false. Both SHALL be optional, and both defaults SHALL be true. Each field SHALL come from the last layer that sets it. Another value or an unknown field SHALL make the layer bad. With `date = false`, no time divider SHALL show a date, and with `reconnect = false`, none SHALL show a reconnect. A running client SHALL use new values after a reload, also for the lines on the screen.

#### Scenario: The defaults of the time dividers
- **GIVEN** a server serves an empty configuration directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `time-dividers.date = true` and `time-dividers.reconnect = true`, each with the source `default`

#### Scenario: One kind off for one device
- **GIVEN** `clients/global.toml` holds `[time-dividers]` with `date = false` and `reconnect = false`, `clients/devices/tablet.toml` holds `[time-dividers]` with `date = true`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device tablet`
- **THEN** stdout holds `time-dividers.date = true` with the source `clients/devices/tablet.toml`
- **AND** stdout holds `time-dividers.reconnect = false` with the source `clients/global.toml`

#### Scenario: A value that is no boolean
- **GIVEN** `clients/global.toml` holds `[time-dividers]` with `date = "no"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `date`

#### Scenario: An unknown field of time dividers
- **GIVEN** `clients/global.toml` holds `[time-dividers]` with `colour = "red"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `colour`

#### Scenario: The date goes off on the screen
- **GIVEN** a client shows a row `── Sat 26 Dec · reconnected 09:41, away 13 h ─` and a row `── Fri 25 Dec ─`
- **WHEN** the client gets a configuration with `date = false`
- **THEN** the first row starts with `── reconnected 09:41, away 13 h ─`, and the second row is gone
- **AND** both rows are back after a configuration with `date = true`

#### Scenario: Both kinds off
- **GIVEN** a client shows a row `── Sat 26 Dec · reconnected 09:41, away 13 h ─`
- **WHEN** the client gets a configuration with `date = false` and `reconnect = false`
- **THEN** no time divider shows, and each line stays

## MODIFIED Requirements

### Requirement: The fields of a client layer
A client layer SHALL hold only the fields `echo`, `game-blink` and `layout`, and the tables `[keys]`, `[tabs]`, `[statusline]`, `[theme]`, `[seen]`, `[time-dividers]` and `[world-layouts]`. Each SHALL be optional. An unknown field or table SHALL make the layer bad. So SHALL a value of the wrong type. The notice SHALL name the file and the field.

#### Scenario: A server table
- **GIVEN** `clients/global.toml` holds `[server]` with `connect_wait_seconds = 2`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `server`

#### Scenario: An unknown field
- **GIVEN** `clients/global.toml` holds `colour = "red"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `colour`

#### Scenario: Not TOML
- **GIVEN** `clients/global.toml` holds `echo = `, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and line 1

#### Scenario: A file that cannot be read
- **GIVEN** the test runs as a user that is not root, `<dir>/clients/global.toml` exists with mode 000, and a server serves `<dir>` on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml`
- **AND** the exit status is 0

#### Scenario: The three new fields
- **GIVEN** `clients/global.toml` holds `layout = "bare"`, `[tabs]` with `label = "{character}"`, and `[statusline]` with `left = ["world"]`
- **AND** `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr is empty
- **AND** stdout holds `layout = "bare"`, `label = "{character}"` and `left = ["world"]`, each with the source `clients/global.toml`

#### Scenario: A layout table
- **GIVEN** `clients/global.toml` holds `[layout]` with `shape = "wide"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `layout`

#### Scenario: An unknown field of tabs
- **GIVEN** `clients/global.toml` holds `[tabs]` with `colour = "red"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `colour`

#### Scenario: A world layouts table
- **GIVEN** `clients/global.toml` holds `[world-layouts]` with `"alpha/aria" = "bare"`, `clients/layouts/bare.toml` holds `place = ["output", "editor below main"]`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr is empty
- **AND** stdout holds `world-layouts."alpha/aria" = "bare"` with the source `clients/global.toml`
