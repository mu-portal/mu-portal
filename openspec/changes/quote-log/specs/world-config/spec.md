# Spec Delta

## ADDED Requirements

### Requirement: The table quote sets how a world takes a quote
A layer of the world configuration SHALL take the table `quote` with the fields `prefix`, `escape`, `max_bytes`, `wait_ms` and `exclude`. `prefix` SHALL be a text of at most 64 characters with no control character. `max_bytes` SHALL be a number from 0 to 65536. `wait_ms` SHALL be a number from 0 to 60000. A value that breaks one of these rules, and a field of `quote` that the table does not have, SHALL be an error that names the file and the field.

#### Scenario: The edges of the prefix
- **GIVEN** the game `alpha` sets `quote.prefix` to one of these texts: an empty text, `@emit `, 64 letters `é`, 65 letters `é`, and `a` with a tab
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for the first three texts
- **AND** for each other text, stderr names `games/alpha.toml` and `quote.prefix`, and the exit status is 1

#### Scenario: The edges of the numbers
- **GIVEN** the game `alpha` sets `quote.max_bytes` to 0, 65536, 65537 or -1, or `quote.wait_ms` to 0, 60000, 60001 or -1
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for 0, 65536 and 60000
- **AND** for each other value, stderr names `games/alpha.toml` and the field, and the exit status is 1

#### Scenario: A field that the table does not have
- **GIVEN** the game `alpha` sets `quote.delay = 5`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `quote.delay`, and the exit status is 1

### Requirement: The escape table of a quote
`quote.escape` SHALL be a table of at most 32 entries. A key SHALL be one character that is no control character. A value SHALL be a text of 1 to 8 characters with no control character. A value that breaks one of these rules SHALL be an error that names the file and `quote.escape`.

#### Scenario: The edges of an entry
- **GIVEN** the game `alpha` sets `quote.escape` to a table with one of these entries: `"%" = "\\%"`, `"é" = "e"`, `"x" = "12345678"`, `"x" = "éééééééé"`, which is a value of 8 characters and 16 bytes, `"ab" = "x"`, `"" = "x"`, `"x" = ""`, `"x" = "123456789"`, `"x" = "ééééééééé"`, a tab as the key, and `"x" = "a\tb"`, which is a value with a tab
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for the first four entries
- **AND** for each other entry, stderr names `games/alpha.toml` and `quote.escape`, and the exit status is 1

#### Scenario: The edges of the table
- **GIVEN** the game `alpha` sets `quote.escape` to a table of 0, 32 or 33 good entries
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for 0 and 32 entries
- **AND** for 33 entries, stderr names `games/alpha.toml` and `quote.escape`, and the exit status is 1

### Requirement: The exclude patterns of a quote
`quote.exclude` SHALL be a list of at most 32 texts. Each text SHALL be a regex in the syntax of a line rule, and SHALL NOT be empty. A value that breaks one of these rules SHALL be an error that names the file and `quote.exclude`.

#### Scenario: A bad exclude pattern
- **GIVEN** the game `alpha` sets `quote.exclude` to a list of one of these texts: `^(`, and an empty text
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and `quote.exclude`
- **AND** the exit status is 1

#### Scenario: The edges of the list
- **GIVEN** the game `alpha` sets `quote.exclude` to a list of 0, 32 or 33 good patterns
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for 0 and 32 patterns
- **AND** for 33 patterns, stderr names `games/alpha.toml` and `quote.exclude`, and the exit status is 1

### Requirement: A later layer replaces a field of quote
IF a later layer sets a field of `quote`, THEN its value SHALL replace the whole value of the layers before it, also for the table `escape` and the list `exclude`. A field that no later layer sets SHALL keep its value. With no layer that sets a field, `prefix` SHALL be empty, `escape` and `exclude` SHALL be empty, `max_bytes` SHALL be 0 and `wait_ms` SHALL be 1000. `mu world show` SHALL print each field under `quote`, with the source of the layer that gave it.

#### Scenario: A game with its own escape
- **GIVEN** the game `alpha` extends `tinymux` and sets `quote.escape` to the one entry `"%" = "%%"`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `quote`, `escape` holds exactly the entry for `%`, with the source `games/alpha.toml`
- **AND** `prefix = "@emit "` and `max_bytes = 3000` have the source `built-in tinymux`

#### Scenario: A character turns the groups off
- **GIVEN** the game `alpha` extends `tinymux`, and the character `alpha/aria` sets `quote.max_bytes = 0` and `quote.prefix = ""`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `quote`, `max_bytes = 0` and `prefix = ""` have the source of the character file

#### Scenario: The defaults of quote
- **GIVEN** the game `alpha` extends a user type that sets no `quote`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `quote`, stdout shows `prefix = ""`, `max_bytes = 0` and `wait_ms = 1000`, each with the source `default`

### Requirement: The quote values of the built-in types
The built-in type `tinymux` SHALL set `quote.prefix = "@emit "`, `quote.max_bytes = 3000`, and a `quote.escape` that gives `\` and the character for each of the characters `%`, `\`, `[`, `]`, `{`, `}`, `;`, `,`, `(`, `)`, `^` and `$`. The types `pennmush` and `rhostmush` SHALL get these values from `tinymux`. The types `aresmush` and `evennia` SHALL set no `quote` value. No built-in type SHALL set `quote.exclude` or `quote.wait_ms`.

#### Scenario: The values of tinymux
- **GIVEN** the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `quote`, stdout shows `prefix = "@emit "` and `max_bytes = 3000` with the source `built-in tinymux`
- **AND** `escape` holds 12 entries, and the entry for `%` is `\%`

#### Scenario: The family of tinymux
- **GIVEN** the games `beta` and `gamma` extend `pennmush` and `rhostmush`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** for each game, stdout shows `prefix = "@emit "` under `quote` on a line that names `built-in tinymux`

#### Scenario: A type with no quote value
- **GIVEN** the games `alpha` and `beta` extend `aresmush` and `evennia`
- **WHEN** the user runs `mu world show` for a character of each game with `--config <dir>`
- **THEN** for each game, stdout shows `prefix = ""` and `max_bytes = 0` under `quote`, with the source `default`

#### Scenario: A built-in type sets no wait and no exclude pattern
- **WHEN** a test reads a built-in type file that sets `quote.wait_ms` or `quote.exclude` with the schema of a built-in type
- **THEN** the read fails

## MODIFIED Requirements

### Requirement: Built-in types set only quirks and line rules
The binary SHALL hold the built-in types `tinymux`, `pennmush`, `rhostmush`, `aresmush` and `evennia`. A built-in type SHALL set only line rules and the quirk fields `charset`, `line_break`, `login.template`, `anti_idle.command`, `names.commands`, `names.patterns` and `quote`. With `extends`, it gets each quirk that it does not set from another built-in type. It can hold scripts. `pennmush` and `rhostmush` SHALL extend `tinymux`. A user type SHALL NOT have the name of a built-in type.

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
