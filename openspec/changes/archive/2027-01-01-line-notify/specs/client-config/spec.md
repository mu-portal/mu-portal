# Spec Delta

## ADDED Requirements

### Requirement: The table notify turns each way off
`[notify]` SHALL hold `notice`, `bell` and `desktop`, each true or false. Each SHALL be optional, and the default of each SHALL be true. Each field SHALL come from the last layer that sets it. Another value or an unknown field SHALL make the layer bad. A running client SHALL use new values after a reload.

#### Scenario: The defaults of notify
- **GIVEN** a server serves an empty configuration directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `notify.notice = true`, `notify.bell = true` and `notify.desktop = true`, each with the source `default`

#### Scenario: One way off for one device
- **GIVEN** `clients/global.toml` holds `[notify]` with `bell = false`, `clients/devices/<id of tablet>.toml` holds `[notify]` with `bell = true` and `desktop = false`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device tablet`
- **THEN** stdout holds `notify.bell = true` and `notify.desktop = false` with the source `clients/devices/<id of tablet>.toml`
- **AND** stdout holds `notify.notice = true` with the source `default`

#### Scenario: A bad value of notify
- **GIVEN** `clients/global.toml` holds `[notify]` with `bell = "loud"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `bell`

#### Scenario: An unknown field of notify
- **GIVEN** `clients/global.toml` holds `[notify]` with `phone = true`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `phone`

#### Scenario: A reload turns a way off
- **GIVEN** a running client whose configuration has `notify.bell = true`, and a line of `alpha/aria` with the one way `bell` that the client got 1 second ago and that nobody saw
- **WHEN** the client gets a configuration with `notify.bell = false`, and 1 more second passes
- **THEN** the client rings no bell for the line

## MODIFIED Requirements

### Requirement: The fields of a client layer
A client layer SHALL hold only the fields `echo`, `game-blink` and `layout`, and the tables `[keys]`, `[tabs]`, `[statusline]`, `[theme]`, `[seen]`, `[notify]`, `[time-dividers]`, `[world-layouts]` and `[editor-counts]`. Each SHALL be optional. An unknown field or table SHALL make the layer bad. So SHALL a value of the wrong type. The notice SHALL name the file and the field.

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
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock`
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
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock`
- **THEN** stderr is empty
- **AND** stdout holds `world-layouts."alpha/aria" = "bare"` with the source `clients/global.toml`
