# Spec Delta

## MODIFIED Requirements

### Requirement: Each world keeps an input history
The client SHALL keep an input history in memory for each world, split into one part for the editors with no binding and one for each target. A send SHALL add its whole text to the part of its editor in the world that it goes to, and SHALL add nothing from a bound editor with no target. A command of the client SHALL go into the history of the current world, or, when the target of a bound editor is of another world, into the history of that world. An empty text, or one equal to the newest of its part, SHALL NOT go in. A world SHALL keep at most 1000 entries and drop the oldest.

#### Scenario: A send enters the history
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user types `one` and presses Enter, then presses Up
- **THEN** the editor holds `one`

#### Scenario: A pose is one entry
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user types `a`, Ctrl+J and `b`, presses Alt+Enter, then presses Up
- **THEN** the editor holds the lines `a` and `b`

#### Scenario: No empty entry
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `one` and then an empty line, and presses Up
- **THEN** the editor holds `one`

#### Scenario: Each world has its own history
- **GIVEN** the user sent `one` to `alpha/aria`
- **WHEN** the user presses Alt+Right to `beta/bryn` and presses Up
- **THEN** the editor is empty

#### Scenario: No repeat
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `one`, `one` and `two`, then presses Up twice
- **THEN** the editor holds `one`
- **AND** after a third Up the editor still holds `one`

#### Scenario: An escaped slash in the history
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user sends `//me waves`, then presses Up and Enter
- **THEN** the server records the player event `/me waves` twice for `alpha/aria`

#### Scenario: Down with no walk
- **GIVEN** the current world is the fake world `alpha/aria`, and its history holds `one`
- **WHEN** the user types `draft` and presses Down
- **THEN** the editor holds `draft`

#### Scenario: A command for a conversation of another world
- **GIVEN** the current world is `alpha/aria`, and the editor `reply` is bound to an output that shows the pages of `alpha/aria` and `beta/bryn`, with the tab of `Bob` of `beta/bryn` in front
- **WHEN** the user sends `/search-open dragon` from `reply`, presses Escape, then presses Up in `reply`
- **THEN** `reply` holds `/search-open dragon`
