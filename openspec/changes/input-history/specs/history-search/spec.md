# Spec Delta

## MODIFIED Requirements

### Requirement: The search follows its world
WHEN a text that the server refused goes back into the history of the world in focus while the search is open, or when texts join that history from the journal or from another client, the list SHALL show the new history, and the selected text SHALL stay selected. WHEN the focus moves to another world or to none, the client SHALL close the search.

#### Scenario: A refused text while the search is open
- **GIVEN** the user sent `old`, typed the lines `one` and `two`, and pressed Alt+Enter, so `two` waits behind `one`
- **AND** the history search is open, and the row `old` is selected
- **WHEN** the server refuses `one`, because the world is not connected
- **THEN** the list shows `two`, and the row `old` is still selected

#### Scenario: A refused text at the limit of the history
- **GIVEN** the history of the world in focus holds 1000 different texts, and the server holds one more text of the user with a second one behind it
- **AND** the history search is open, and a text in the middle of the list is selected
- **WHEN** the server refuses the first of the two texts, and the user presses Enter and then Down
- **THEN** after Enter the editor holds the text that was selected, and after Down the next newer text of the history

#### Scenario: The world leaves the list
- **GIVEN** the history search is open for `alpha/aria`, and the client also shows `beta/bryn`
- **WHEN** `alpha/aria` leaves the list of the worlds
- **THEN** no modal shows, and `beta/bryn` has the focus

#### Scenario: The fill lands while the search is open
- **GIVEN** the user sent `new` to `alpha/aria` after the start, the journal holds the `typed` event `old` from before the start, and the history search is open with the row `new` selected
- **WHEN** the fill of `alpha/aria` ends
- **THEN** the rows of the list are `old` and `new` from top to bottom, and the row `new` is still selected

#### Scenario: A text of another client while the search is open
- **GIVEN** the history search is open for `alpha/aria`, and the row `one` is selected
- **WHEN** another client records `+who` for `alpha/aria`
- **THEN** the list shows `+who` in its last row, and the row `one` is still selected
