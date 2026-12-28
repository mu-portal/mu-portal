# Spec Delta

## MODIFIED Requirements

### Requirement: A search reads one world or each world
A request SHALL name its scope: the id of one world, or each world. A request for one world SHALL get only the lines of that world. A request for each world SHALL get the lines of each world of the journal. IF the server lists no world with the id of the request, THEN the call SHALL fail with `not_found`. IF a request names no scope, THEN the call SHALL fail with `invalid_argument`.

#### Scenario: One world
- **GIVEN** the game of `alpha/aria` sent the line `a dragon`, and the game of `beta/bryn` sent the line `two dragons`
- **WHEN** a client calls `SearchLines` for the id of `alpha/aria` with the query `dragon`
- **THEN** the reply holds the line `a dragon` and no other line

#### Scenario: Each world
- **GIVEN** the game of `alpha/aria` sent the line `a dragon`, and then the game of `beta/bryn` sent the line `two dragons`
- **WHEN** a client calls `SearchLines` with the scope of each world and the query `dragon`
- **THEN** the reply holds the event `two dragons` with the world `beta/bryn`, and then the event `a dragon` with the world `alpha/aria`

#### Scenario: An unknown world
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `SearchLines` for the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, which the server does not list
- **THEN** the call fails with `not_found`

#### Scenario: A request with no scope
- **GIVEN** the game of `alpha/aria` sent the line `a dragon`
- **WHEN** a client calls `SearchLines` with the query `dragon` and no scope, as a client of an older build does
- **THEN** the call fails with `invalid_argument`, and the message contains `scope`

### Requirement: SearchLines gives the lines that match
The API SHALL have the unary call `SearchLines`. Its request SHALL name its scope, a query, the kinds of line, the number of an event to start from or none, and a limit. The call SHALL read the lines of the journal and give each line that matches the query by the rule of the capability `text-match`. Its reply SHALL hold the journal id and the lines. Each line SHALL be the event of the journal, with each field that `Subscribe` gives for that event. The call SHALL NOT change the journal.

#### Scenario: A line of an earlier run of the server
- **GIVEN** a server with `--journal-file <dir>/j.db` recorded the line `The dragon enters the cave.` of the game for `alpha/aria`, and the server restarted on the same file
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `drag cav`
- **THEN** the reply holds one event with the kind `line`, the source `game` and the text `The dragon enters the cave.`
- **AND** the event has the sequence number, the id and the time that a stream from sequence 1 gives for that line

#### Scenario: The line keeps its colors
- **GIVEN** the game of `alpha/aria` sent a line with the text `a `, the code for red, `red`, the code that ends the color, and ` dragon`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `dragon`
- **THEN** the text of the event in the reply holds both codes

#### Scenario: The reply names the journal
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query
- **THEN** the journal id of the reply equals the journal id of the first message of a stream

### Requirement: The exclude patterns of a world drop its lines
The call SHALL match each exclude pattern of `quote.exclude` of the world of a line against the text of that line with no code of a color. It SHALL give the pattern only the first `match_kib` KiB of that text, as a line rule gets it. A line that one pattern matches SHALL NOT be an IC line. The patterns SHALL be those of the configuration that the server holds at the call, so they also apply to a line that the journal got before them.

#### Scenario: A pattern drops a line
- **GIVEN** `global.toml` sets `quote.exclude = ['^<OOC>', 'has connected\.$']`, and a server runs with `--config <dir>` and the world `alpha/aria`
- **AND** the game of `alpha/aria` sent the lines `<OOC> Bob says hi`, `Bob has connected.` and `Bob waves.`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line `Bob waves.` and no other event

#### Scenario: A line with a color
- **GIVEN** `global.toml` sets `quote.exclude = ['^<OOC>']`, and the game of `alpha/aria` sent a line with the code for red and then the text `<OOC> hi`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds no event

#### Scenario: A pattern that comes after the line
- **GIVEN** a server runs with `--config <dir>` and the world `alpha/aria`, whose game sent the line `<OOC> hi`
- **WHEN** the user adds `quote.exclude = ['^<OOC>']` to the game `alpha`, runs `mu config reload`, and a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds no event

#### Scenario: Each world has its own patterns
- **GIVEN** the game `alpha` sets `quote.exclude = ['^<OOC>']` and the game `beta` sets no `quote`, and the games of `alpha/aria` and of `beta/bryn` each sent the line `<OOC> hi`
- **WHEN** a client calls `SearchLines` for each world, with an empty query and `ic` set
- **THEN** the reply holds the line of `beta/bryn` and no line of `alpha/aria`

#### Scenario: A world that the configuration no longer has
- **GIVEN** the journal holds the line `<OOC> hi` for a world that the configuration no longer has
- **WHEN** a client calls `SearchLines` for each world, with an empty query and `ic` set
- **THEN** the reply holds that line

#### Scenario: A pattern sees only the first KiB
- **GIVEN** `global.toml` sets `match_kib = 8` and `quote.exclude = ['END$']`
- **AND** the game of `alpha/aria` sent a line of 9000 letters `a` that ends with `END`, and the line `the END`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with an empty query and `ic` set
- **THEN** the reply holds the line of 9000 letters and no other event
