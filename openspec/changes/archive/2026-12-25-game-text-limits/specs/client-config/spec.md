# Spec Delta

## ADDED Requirements

### Requirement: The field game-blink sets the blink of game text
The field `game-blink` SHALL be `true` or `false`, and its default SHALL be `false`. With `false`, no text of a game SHALL blink. With `true`, text that the game sends with SGR 5 or SGR 6 SHALL blink. A change of the field SHALL act on the lines that come after it.

#### Scenario: The default with its source
- **GIVEN** the configuration directory of the server holds no `clients` directory
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `game-blink = false` with the source `default`

#### Scenario: No blink by default
- **GIVEN** no client layer holds `game-blink`, and the client shows `alpha/aria`
- **WHEN** the game sends a line with SGR 5, SGR 31 and the text `alarm`
- **THEN** the cells of `alarm` are red, and they do not blink

#### Scenario: Blink on
- **GIVEN** `clients/global.toml` holds `game-blink = true`, and the client shows `alpha/aria`
- **WHEN** the game sends a line with SGR 5 and the text `alarm`
- **THEN** the cells of `alarm` have slow blink

#### Scenario: A reload
- **GIVEN** no client layer holds `game-blink`, and the client shows the line `one` of the game, which came with SGR 5
- **WHEN** the user writes `game-blink = true` to `clients/global.toml`, runs `mu config reload`, and the game then sends the line `two` with SGR 5
- **THEN** the cells of `two` have slow blink, and the cells of `one` do not blink

#### Scenario: A device sets the field
- **GIVEN** `clients/global.toml` holds `game-blink = true`, and `clients/devices/laptop.toml` holds `game-blink = false`
- **WHEN** the user runs `mu config show --device laptop`
- **THEN** stdout holds `game-blink = false` with the source `clients/devices/laptop.toml`

#### Scenario: A bad value
- **GIVEN** `clients/global.toml` holds `game-blink = "slow"`, and a server serves that directory on `<dir>/s.sock`
- **WHEN** the user runs `mu config show --server unix://<dir>/s.sock --device laptop`
- **THEN** stderr holds one line that contains `clients/global.toml` and `game-blink`

## MODIFIED Requirements

### Requirement: The fields of a client layer
A client layer SHALL hold only the fields `echo`, `game-blink` and `layout`, and the tables `[keys]`, `[tabs]`, `[statusline]`, `[theme]`, `[seen]` and `[world-layouts]`. Each SHALL be optional. An unknown field or table SHALL make the layer bad. So SHALL a value of the wrong type. The notice SHALL name the file and the field.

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
