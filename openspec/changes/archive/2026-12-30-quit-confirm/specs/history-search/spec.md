## MODIFIED Requirements

### Requirement: Esc keeps the editor
WHEN the history search closes with no Enter, the editor SHALL keep its text and its cursor, and an open walk SHALL stay at its entry.

#### Scenario: Esc keeps the text and the cursor
- **GIVEN** the history of the current world holds `one`, the user typed `draft`, and pressed Left two times
- **WHEN** the user presses Ctrl+R, types `x`, presses Esc and types `-`
- **THEN** the editor holds `dra-ft`

#### Scenario: Ctrl+C closes the search
- **GIVEN** no text waits for the server, the editor holds `draft`, and the history search is open
- **WHEN** the user presses Ctrl+C
- **THEN** the history search is closed, and a box with the title `leave the client?` shows
- **AND** after Esc no modal shows, and the editor holds `draft`

#### Scenario: Esc during a walk
- **GIVEN** the user sent `one` and `two` to the current world, and pressed Up
- **WHEN** the user presses Ctrl+R, Esc and Up
- **THEN** the editor holds `one`
