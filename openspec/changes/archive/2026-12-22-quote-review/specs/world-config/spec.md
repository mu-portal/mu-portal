# Spec Delta

## MODIFIED Requirements

### Requirement: The fields of the tables names and quote
The table `names` SHALL hold `commands`, `patterns`, `who`, `reply` and `pages`. The table `quote` SHALL hold `prefix`, `escape`, `max_bytes`, `wait_ms`, `header`, `footer` and `exclude`.

#### Scenario: A wrong names table
- **GIVEN** the game `alpha` sets `names.commands = "page"`, `names.patterns = [1]` or `names.words = ["page"]`
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** stderr names `games/alpha.toml` and the field
- **AND** the exit status is 1

### Requirement: The table quote sets how a world takes a quote
A layer of the world configuration SHALL take the table `quote` with the fields `prefix`, `escape`, `max_bytes`, `wait_ms`, `header`, `footer` and `exclude`. `prefix` SHALL be a text of at most 64 characters with no control character. `max_bytes` SHALL be a number from 0 to 65536. `wait_ms` SHALL be a number from 0 to 60000. A value that breaks one of these rules, and a field of `quote` that the table does not have, SHALL be an error that names the file and the field.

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

### Requirement: A later layer replaces a field of quote
IF a later layer sets a field of `quote`, THEN its value SHALL replace the whole value of the layers before it, also for the table `escape` and the list `exclude`. A field that no later layer sets SHALL keep its value. With no layer that sets a field, `prefix`, `header` and `footer` SHALL be empty, `escape` and `exclude` SHALL be empty, `max_bytes` SHALL be 0 and `wait_ms` SHALL be 1000. `mu world show` SHALL print each field under `quote`, with the source of the layer that gave it.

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

#### Scenario: A character turns the header of its game off
- **GIVEN** the game `alpha` sets `quote.header = "replay starts"` and `quote.footer = "replay ends"`, and the character `alpha/aria` sets `quote.header = ""`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `quote`, `header = ""` has the source of the character file, and `footer = "replay ends"` has the source `games/alpha.toml`

#### Scenario: The default header and footer
- **GIVEN** the game `alpha` extends `tinymux` and sets no `quote`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** under `quote`, stdout shows `header = ""` and `footer = ""`, each with the source `default`

### Requirement: The quote values of the built-in types
The built-in type `tinymux` SHALL set `quote.prefix = "@emit "`, `quote.max_bytes = 3000`, and a `quote.escape` that gives `\` and the character for each of the characters `%`, `\`, `[`, `]`, `{`, `}`, `;`, `,`, `(`, `)`, `^` and `$`. The types `pennmush` and `rhostmush` SHALL get these values from `tinymux`. The types `aresmush` and `evennia` SHALL set no `quote` value. No built-in type SHALL set `quote.exclude`, `quote.wait_ms`, `quote.header` or `quote.footer`.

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

#### Scenario: A built-in type sets no header and no footer
- **WHEN** a test reads a built-in type file that sets `quote.header` or `quote.footer` with the schema of a built-in type
- **THEN** the read fails

## ADDED Requirements

### Requirement: The header and the footer of a quote
`quote.header` and `quote.footer` SHALL each be a text of at most 256 characters with no control character. A value that breaks one of these rules SHALL be an error that names the file and the field.

#### Scenario: The edges of the header and the footer
- **GIVEN** the game `alpha` sets `quote.header` or `quote.footer` to one of these texts: an empty text, `--- replay ---`, 256 letters `é`, 257 letters `é`, and `a` with a tab
- **WHEN** the user runs `mu world list --config <dir>`
- **THEN** the exit status is 0 for the first three texts
- **AND** for each other text, stderr names `games/alpha.toml` and the field, and the exit status is 1
