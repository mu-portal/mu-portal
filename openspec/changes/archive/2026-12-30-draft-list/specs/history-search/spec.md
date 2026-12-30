# Spec Delta

## MODIFIED Requirements

### Requirement: The keys move the selection
While the history search is open, `modal-up` and `modal-down` SHALL move the selection by one row up and down. The other move entries SHALL move it as in the entry view. A move SHALL stop at the first and the last row.

#### Scenario: Ctrl+R again
- **GIVEN** the user sent `one`, `two` and `three` to the current world
- **WHEN** the user presses Ctrl+R two times
- **THEN** the row `two` is selected

#### Scenario: Another key moves the selection
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+h" = "history-search"`, and the user sent `one` and `two` to the current world
- **WHEN** the user presses Alt+H two times
- **THEN** the row `one` is selected

#### Scenario: A move with no match
- **GIVEN** the history search is open, and the list shows the one row `no match`
- **WHEN** the user presses Up, Down, PageUp, PageDown, Home or End, or turns the wheel
- **THEN** the list still shows the one row `no match`, with no selection

#### Scenario: A page and the ends of the list
- **GIVEN** the client runs on a screen of 80 columns and 24 rows, the history of the current world holds `t1` to `t20`, sent in this order, and the user pressed Ctrl+R
- **WHEN** the user presses PageUp, and then Up
- **THEN** after PageUp the row `t11` is selected, and the bottom row of the frame holds `11-20/20`
- **AND** after Up the row `t10` is selected, and the bottom row of the frame holds `10-19/20`
- **AND** then Home selects `t1`, and End selects `t20`

#### Scenario: The key of the search and a plain letter
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"r" = "modal-down"`, and the user sent `one` and `two` to the current world
- **WHEN** the user presses Ctrl+R two times
- **THEN** the row `one` is selected

#### Scenario: A printable key types its character
- **GIVEN** `clients/global.toml` holds `[keys]` with `"~" = "history-search"`, the user sent `one` to the current world, and the editor is empty
- **WHEN** the user presses `~` two times
- **THEN** the search is open, and the search row holds `> ~`

#### Scenario: The table of the modal keys wins
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"ctrl+r" = "none"`, and the user sent `one` and `two` to the current world
- **WHEN** the user presses Ctrl+R two times
- **THEN** the search is open, and the row `two` is selected

#### Scenario: Up and Down
- **GIVEN** the user sent `one`, `two` and `three` to the current world, and pressed Ctrl+R
- **WHEN** the user presses Up two times and then Down
- **THEN** the row `two` is selected

#### Scenario: A move stops at each end
- **GIVEN** the user sent `one` and `two` to the current world, and pressed Ctrl+R
- **WHEN** the user presses Down, and then Up three times
- **THEN** after Down the row `two` is selected
- **AND** after the last Up the row `one` is selected

#### Scenario: A key of the search view under the key of the search
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+t" = "history-search"`, and the user sent `one` and `two` to the current world
- **WHEN** the user presses Ctrl+T two times
- **THEN** the row `one` is selected

## ADDED Requirements

### Requirement: The key that opens the search moves up in it
While the history search is open, the key that `[keys]` binds to `history-search` SHALL select the row above. This SHALL not hold for a key that types a character, nor for a key that `[keys.modal]` binds to `none` or to an entry that acts in the history search. Any other key that `[keys.modal]` binds to an entry of another modal, such as `draft-delete`, SHALL do nothing there, and a letter bound this way SHALL not go into the search text.

#### Scenario: A key of the draft list under the key of the search
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+x" = "history-search"`, and the user sent `one` and `two` to the current world
- **WHEN** the user presses Ctrl+X two times
- **THEN** the row `one` is selected

#### Scenario: A letter of an entry of another modal
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"x" = "draft-delete"`, and the history search is open
- **WHEN** the user presses `x` and then `o`
- **THEN** the search is open, and the search row holds `> o`
