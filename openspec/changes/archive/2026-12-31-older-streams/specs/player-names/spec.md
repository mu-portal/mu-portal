## MODIFIED Requirements

### Requirement: The reply of a hidden command goes to an internal stream
WHILE a command that mu sent waits for its reply, the server SHALL give each line from the first line to the last line of the reply the one stream `__player_names`, and SHALL run no line rule on it. Lines before the first line SHALL keep their streams. The lines SHALL stay in the journal, each with the metadata `mu.reply` = `player_names`, and that metadata SHALL give them their stream. A `WHO` that the user types SHALL keep its streams.

#### Scenario: A hidden reply between other lines
- **GIVEN** a game that answers the hidden command with a line `before`, a reply and a line `after`
- **WHEN** a client reads the stream
- **THEN** each line of the reply has the one stream `__player_names`
- **AND** `before` and `after` have the stream `main`

#### Scenario: A rule that matches a row
- **GIVEN** a rule with `pattern = "Bob"` and `stream = "friends"`, and a hidden reply with a row of `Bob`
- **WHEN** a client reads the stream
- **THEN** the row has the one stream `__player_names`

#### Scenario: A reply that the user typed
- **GIVEN** a world whose hidden reply ended
- **WHEN** the user sends `command` and the game answers with a reply
- **THEN** each line of that reply has the stream `main`

#### Scenario: The metadata of a reply
- **GIVEN** a server with `--journal-file <dir>/j.db`, and a game that answers the hidden command with a line `before` and a reply
- **WHEN** the server stops, and a test reads the events from `<dir>/j.db`
- **THEN** each line of the reply has the metadata `mu.reply` = `player_names`, and `before` has none

#### Scenario: A reply of a world that left the configuration
- **GIVEN** a server with a journal file that holds a hidden reply of the configured world `alpha/aria`
- **WHEN** the user runs `mu world remove alpha/aria`, and a client reads the stream from sequence 1
- **THEN** each line of the reply has the one stream `__player_names`
