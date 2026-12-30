## ADDED Requirements

### Requirement: A small screen takes only a quit and its answer
On a screen under 40 columns or under 8 rows, only a key of `client-quit` that is no key sequence, and then a key of the confirm context, SHALL act. Each other key, each paste and each mouse event SHALL do nothing. A key sequence that waits for its next key SHALL end with no entry run.

#### Scenario: Typing does nothing
- **GIVEN** the client runs in a terminal of 30 columns and 24 rows with the fake world `alpha/aria`, and the editor holds `draft`
- **WHEN** the user types `hi` and presses Enter, and then the terminal becomes 80 columns and 24 rows
- **THEN** the server records no player event, and the editor holds `draft`

#### Scenario: A paste does nothing
- **GIVEN** the client runs in a terminal of 30 columns and 24 rows, and the editor is empty
- **WHEN** the user pastes `hello`, and then the terminal becomes 80 columns and 24 rows
- **THEN** the editor is empty

#### Scenario: Quit works
- **GIVEN** the client runs with the built-in keys in a terminal of 30 columns and 24 rows
- **WHEN** the user presses Ctrl+C, and then Enter
- **THEN** the client exits with status 0

#### Scenario: Esc keeps the client
- **GIVEN** the client runs with the built-in keys in a terminal of 30 columns and 24 rows, one line of `alpha/aria` waits to be sent, and the user pressed Ctrl+C
- **WHEN** the user presses `x`, Ctrl+C and then Esc
- **THEN** the client still runs, the line still waits to be sent, and row 1 shows `need 40x8, have 30x24`

#### Scenario: A question of the command on a small screen
- **GIVEN** the client runs with the built-in keys in a terminal of 80 columns and 24 rows, one line of `alpha/aria` waits to be sent, and `/client-quit` opened the box with the title `leave the client?`
- **WHEN** the terminal becomes 39 columns and 24 rows
- **THEN** row 1 shows `1 unsent; leave? enter yes, esc no`, and the client still runs

#### Scenario: A key sequence ends
- **GIVEN** the client runs in a terminal of 80 columns and 24 rows with the built-in keys, and the user pressed Ctrl+G
- **WHEN** the terminal becomes 30 columns and 24 rows, the user presses `h`, and the terminal becomes 80 columns and 24 rows
- **THEN** the editor is empty, and a key `h` after that goes into the editor

## MODIFIED Requirements

### Requirement: The client needs a screen of 40 columns and 8 rows
`mu client` SHALL draw its layout only on a screen of at least 40 columns and 8 rows. On a smaller screen it SHALL keep running, hide the cursor, and draw only the notice `need 40x8, have <columns>x<rows>` on the first row, cut at the right edge. WHILE a quit waits for its answer, that row SHALL show the question instead, as the requirement "A small screen asks in its first row" of `client-quit` says. The next draw on a big enough screen SHALL show the layout.

#### Scenario: A screen at the minimum
- **GIVEN** the layout `default` is in use, and a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 40 columns and 8 rows
- **THEN** the bottom row is the statusline, and no row shows `need 40x8`

#### Scenario: A screen one column too narrow
- **GIVEN** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 39 columns and 24 rows
- **THEN** row 1 shows `need 40x8, have 39x24`, the other rows are empty, and the terminal cursor is hidden

#### Scenario: A screen one row too short
- **GIVEN** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 80 columns and 7 rows
- **THEN** row 1 shows `need 40x8, have 80x7`, and the other rows are empty

#### Scenario: A screen of one cell
- **GIVEN** a server has the fake world `alpha/aria`
- **WHEN** the user starts `mu client` in a terminal of 1 column and 1 row
- **THEN** the only cell shows `n`, and the client is still running

#### Scenario: A quit warning on a small screen
- **GIVEN** the client runs with the built-in keys in a terminal of 39 columns and 24 rows, and one line of `alpha/aria` waits to be sent
- **WHEN** the user presses Ctrl+C
- **THEN** the client is still running, and row 1 shows `1 unsent; leave? enter yes, esc no`

#### Scenario: The line is sent while a quit waits
- **GIVEN** the client runs with the built-in keys in a terminal of 39 columns and 24 rows, one line of `alpha/aria` waits to be sent, and the user pressed Ctrl+C
- **WHEN** the server takes the line
- **THEN** row 1 shows `leave? enter yes, esc no`

#### Scenario: The screen grows back
- **GIVEN** the client runs in a terminal of 30 columns and 24 rows, and shows the notice
- **WHEN** the terminal becomes 80 columns and 24 rows
- **THEN** the bottom row is the statusline, and no row shows `need 40x8`

## REMOVED Requirements

### Requirement: Below the minimum only quit acts
**Reason**: A quit asks for an answer, and another key does not cancel it any more.
**Migration**: The requirement "A small screen takes only a quit and its answer" replaces it.

### Requirement: A small screen shows the hint of a quit
**Reason**: The question of the quit takes the place of the hint.
**Migration**: The requirement "A small screen asks in its first row" of `client-quit` replaces it.
