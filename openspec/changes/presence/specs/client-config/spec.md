# Spec Delta

## ADDED Requirements

### Requirement: The table seen sets when a line counts as seen
`[seen]` SHALL hold `idle-minutes`, a whole number from 0 to 1440, and `terminal-focus`, true or false. Both SHALL be optional. The defaults SHALL be 10 and true. Each field SHALL come from the last layer that sets it. Another value or an unknown field SHALL make the layer bad. A running client SHALL use new values after a reload.

#### Scenario: The defaults
- **GIVEN** a server serves an empty configuration directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stdout holds `idle-minutes = 10` and `terminal-focus = true`, each with the source `default`

#### Scenario: One field for one device
- **GIVEN** `clients/global.toml` holds `[seen]` with `idle-minutes = 5` and `terminal-focus = false`, `clients/devices/tablet.toml` holds `[seen]` with `idle-minutes = 30`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device tablet`
- **THEN** stdout holds `idle-minutes = 30` with the source `clients/devices/tablet.toml`
- **AND** stdout holds `terminal-focus = false` with the source `clients/global.toml`

#### Scenario: The lowest and the highest number
- **GIVEN** `clients/global.toml` holds `[seen]` with `idle-minutes = 1440`, `clients/devices/tablet.toml` holds `[seen]` with `idle-minutes = 0`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock` with `--device laptop`, and then with `--device tablet`
- **THEN** the first stdout holds `idle-minutes = 1440`, the second one holds `idle-minutes = 0`, and both stderr are empty

#### Scenario: A number below 0
- **GIVEN** `clients/global.toml` holds `[seen]` with `idle-minutes = -1`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `idle-minutes`

#### Scenario: A number that is too high
- **GIVEN** `clients/global.toml` holds `[seen]` with `idle-minutes = 1441`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `idle-minutes`

#### Scenario: An unknown field of seen
- **GIVEN** `clients/global.toml` holds `[seen]` with `colour = "red"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `colour`

#### Scenario: A reload
- **GIVEN** a core whose configuration has `terminal-focus = true`, whose window has no focus, and whose visible pane holds an unseen line
- **WHEN** the core gets a configuration with `terminal-focus = false`
- **THEN** the core reports the position of the line

## MODIFIED Requirements

### Requirement: The fields of a client layer
A client layer SHALL hold only the field `echo` and the field `layout`, and the tables `[keys]`, `[tabs]`, `[statusline]`, `[theme]`, `[seen]` and `[world-layouts]`. Each SHALL be optional. An unknown field or table SHALL make the layer bad. So SHALL a value of the wrong type. The notice SHALL name the file and the field.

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
