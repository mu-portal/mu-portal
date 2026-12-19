# Spec Delta

## MODIFIED Requirements

### Requirement: Each event names its source
Each event SHALL have exactly one source. The sources are the game, the player, a script, the system and a credential. A line from the game SHALL have the source game. A line that a client sends SHALL have the source player. A connect or a disconnect SHALL have the source system. A login line SHALL have the source credential. A typed text SHALL have the source player.

#### Scenario: Sources of a session
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client sends the line `hello` to `alpha/aria` and reads the stream
- **THEN** the event of the connect has the source system
- **AND** the event of the login line has the source credential
- **AND** the event of the sent line `hello` has the source player
- **AND** the event of the echo of `hello` from the fake world has the source game

#### Scenario: The source of a typed text
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `RecordTyped` for `alpha/aria` with `look` and reads the stream
- **THEN** the `typed` event `look` has the source player
