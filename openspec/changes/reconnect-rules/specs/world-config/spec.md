# Spec Delta

## ADDED Requirements

### Requirement: The quit pattern is a regex
The field `quit_pattern` SHALL be a regex in the syntax of the pattern of a line rule. It finds the line that asks the game to close the connection. An empty text SHALL mean that the world has no quit pattern, also when its type sets one. A world whose layers set none SHALL have none. A text that does not compile SHALL be an error that names the file and the field.

#### Scenario: A pattern that does not compile
- **GIVEN** the game `alpha` sets `quit_pattern = "("`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `quit_pattern`, and the exit status is 1

#### Scenario: A character replaces the pattern of the type
- **GIVEN** the game `alpha` extends `tinymux`, and the character file `alpha/aria.toml` sets `quit_pattern = "^(QUIT|LOGOUT)$"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows that pattern for `quit_pattern`, on a line that names the character file

#### Scenario: An empty pattern turns the pattern of the type off
- **GIVEN** the game `alpha` extends `tinymux` and sets `quit_pattern = ""`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows no `quit_pattern`, and the exit status is 0

#### Scenario: A world with no built-in type
- **GIVEN** the game `alpha` extends the user type `plain`, which sets no field
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows no `quit_pattern`

#### Scenario: A reload gives an open session a new pattern
- **GIVEN** `alpha/aria` of the type `tinymux` is connected to a fake game with the default reconnect
- **WHEN** the user sets `quit_pattern = "^bye$"` in the game file and runs `mu config reload`, a client sends `bye`, and the game closes the connection
- **THEN** `ListWorlds` returns `alpha/aria` in the state `disconnected`

### Requirement: Each built-in type sets a quit pattern
The types `tinymux`, `aresmush` and `evennia` SHALL set `quit_pattern = "(?i)^quit$"`, and `pennmush` and `rhostmush` SHALL get it from `tinymux`.

#### Scenario: The quit pattern of each built-in type
- **GIVEN** the games `alpha`, `beta`, `gamma`, `delta` and `epsilon` extend `tinymux`, `pennmush`, `rhostmush`, `evennia` and `aresmush`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** for each game, stdout shows `(?i)^quit$` for `quit_pattern`
- **AND** the line names `built-in tinymux` for `alpha`, `beta` and `gamma`

## MODIFIED Requirements

### Requirement: Built-in types set only quirks and line rules
The binary SHALL hold the built-in types `tinymux`, `pennmush`, `rhostmush`, `aresmush` and `evennia`. A built-in type SHALL set only line rules and the quirk fields `charset`, `line_break`, `login.template`, `anti_idle.command`, `names.commands`, `names.patterns`, `names.who`, `names.reply`, `names.pages`, `quote` and `quit_pattern`. With `extends`, it gets each other quirk from another built-in type. It can hold scripts. `pennmush` and `rhostmush` SHALL extend `tinymux`. A user type SHALL NOT have the name of a built-in type.

#### Scenario: Each built-in type reads as quirks
- **WHEN** a test reads each built-in type with the schema of a built-in type, which refuses every other field
- **THEN** each read succeeds

#### Scenario: A global preference is not hidden by a type
- **GIVEN** `global.toml` sets `columns = 100`, and the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `columns = 100`

#### Scenario: A user type with a built-in name
- **GIVEN** a directory with `types/tinymux.toml`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `types/tinymux.toml` and `tinymux`
- **AND** the exit status is 1

#### Scenario: A built-in type that extends another
- **GIVEN** the games `alpha` and `beta` extend `pennmush` and `rhostmush`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** for each game, stdout shows `charset = "utf-8"` and `line_break = "%r"`

#### Scenario: A built-in type extends only a built-in type
- **WHEN** a test reads each built-in type
- **THEN** each `extends` names another built-in type, and no chain of types returns to its start

### Requirement: The tables and arrays of a layer
The tables of a layer SHALL be `login`, `keepalive`, `anti_idle`, `reconnect`, `tls`, `names`, `quote`, `images`, `rules` and `disable`. `login` holds `template`, `name` and `secret`. `keepalive` holds `mode` and `seconds`, and `anti_idle` also `command`. `reconnect` holds `mode`, `initial`, `max`, `attempts`, `secret_factor` and `secret_max`. `tls` holds `enabled` and `pin`. `names` holds `commands`, `patterns`, `who`, `reply` and `pages`. `quote` holds `prefix`, `escape`, `max_bytes`, `wait_ms` and `exclude`. An unknown field or a wrong type SHALL be an error that names the file and the field.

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

### Requirement: Each value is in its range
The range of `port`, `columns` and `rows` SHALL be 1 to 65535. The range of `keepalive.seconds` and of `anti_idle.seconds` SHALL be 1 to 86400. The range of `reconnect.initial` SHALL be 1 to 3600, of `reconnect.max` and `reconnect.secret_max` 1 to 86400, of `reconnect.secret_factor` 1 to 10, and of `reconnect.attempts` 0 to 10000. The range of `match_kib` SHALL be 8 to 32. A value outside its range SHALL be an error that names the file and the field.

#### Scenario: The edges of each range
- **GIVEN** a field of `port`, `columns`, `rows`, `keepalive.seconds`, `anti_idle.seconds`, `reconnect.initial`, `reconnect.max`, `reconnect.secret_factor` and `reconnect.secret_max`
- **AND** for each field, a value at each of its edges: 0, 1, the top of its range, and one more than the top
- **AND** the game sets `reconnect.max = 86400` beside each value of `reconnect.initial`
- **WHEN** the user runs `mu world list --config <dir>` with the game `alpha` that sets that field to that value
- **THEN** the exit status is 0 for 1 and the top of the range
- **AND** for 0 and one more than the top, stderr names `games/alpha.toml` and the field, and the exit status is 1

#### Scenario: The edges of the attempts
- **GIVEN** the game `alpha` sets `reconnect.attempts` to 0, 10000 or 10001
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for 0 and 10000
- **AND** for 10001, stderr names `games/alpha.toml` and `reconnect.attempts`, and the exit status is 1

#### Scenario: The edges of match_kib
- **GIVEN** the game `alpha` sets `match_kib` to 7, 8, 32 or 33
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for 8 and 32
- **AND** for 7 and 33, stderr names `games/alpha.toml` and `match_kib`, and the exit status is 1

### Requirement: The connection fields have defaults
A world that no layer gives the field SHALL have `autoconnect = false`, `keepalive.mode = "idle"` and `keepalive.seconds = 60`. It SHALL have `anti_idle.mode = "off"` and `anti_idle.seconds = 600`. It SHALL have `reconnect.mode = "backoff"`, `reconnect.initial = 1`, `reconnect.max = 60`, `reconnect.attempts = 30`, `reconnect.secret_factor = 4` and `reconnect.secret_max = 600`. `mu world show` SHALL name the source `default` for each of them.

#### Scenario: The defaults
- **GIVEN** a world `alpha/aria` whose layers set none of these fields
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout shows `autoconnect = false`, and `mode = "idle"` and `seconds = 60` under `keepalive`
- **AND** stdout shows `mode = "off"` and `seconds = 600` under `anti_idle`
- **AND** stdout shows `mode = "backoff"`, `initial = 1`, `max = 60`, `attempts = 30`, `secret_factor = 4` and `secret_max = 600` under `reconnect`
- **AND** each of these lines names the source `default`
