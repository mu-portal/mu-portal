# Spec Delta

## MODIFIED Requirements

### Requirement: The core records each typed text
WHEN the core adds a text that the player sent or ran as a client command to the history of a world, the core SHALL call `RecordTyped` for that world with the text exactly as the editor held it. A text that goes into no history SHALL get no call.

#### Scenario: A sent text with an escaped slash
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `//me waves`
- **THEN** the journal holds a `typed` event `//me waves` and an `input` event `/me waves` for `alpha/aria`

#### Scenario: A sent text with a line break
- **GIVEN** the current world is the fake world `alpha/aria`, whose `line_break` is `%r`
- **WHEN** the user types `one`, Ctrl+J and `two`, and presses Enter
- **THEN** the journal holds a `typed` event whose text is `one`, a line feed and `two`, and an `input` event `one%rtwo`

#### Scenario: A client command
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user runs `/search-open dragon`
- **THEN** the journal holds a `typed` event `/search-open dragon` for `alpha/aria` and no `input` event for it

#### Scenario: A command with no world in focus
- **GIVEN** there is no current world
- **WHEN** the user runs `/search-open dragon`
- **THEN** the core calls `RecordTyped` for no world

#### Scenario: A quote is no typed text
- **GIVEN** the world `alpha/aria` has a paced send of two texts
- **WHEN** both texts went to the server
- **THEN** the core called `RecordTyped` for neither text

### Requirement: RecordTyped writes a typed event
WHEN a client calls `RecordTyped` with a world and a text, the server SHALL write one event of the kind `typed`, the source player and the stream `main` with that text, and answer with its sequence number. It SHALL NOT send the text to the game. The world SHALL NOT need to be connected.

#### Scenario: A typed text of a connected world
- **GIVEN** a server with the fake world `alpha/aria`, which is connected
- **WHEN** a client calls `RecordTyped` for `alpha/aria` with `look`
- **THEN** the answer holds the sequence number of a `typed` event `look` with the source `player`, which the stream gives
- **AND** the fake world got no line `look`

#### Scenario: A typed text of a disconnected world
- **GIVEN** a server with the fake world `alpha/aria`, which is disconnected
- **WHEN** a client calls `RecordTyped` for `alpha/aria` with `/world-connect alpha/aria`
- **THEN** the answer holds the sequence number of a `typed` event with that text
