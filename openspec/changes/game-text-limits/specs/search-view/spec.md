# Spec Delta

## ADDED Requirements

### Requirement: The search view has a status column
The column between the left side of the frame and the lines of the search view SHALL be a status column, as in an output pane. It SHALL show the source bar U+258E on each row of a line that the player sent. It SHALL show U+FFFD on each row of a line of the game that says that a hidden character was left out. On each other row it SHALL be empty.

#### Scenario: A sent line and a copy of it
- **GIVEN** the journal holds the sent line `look` and the game line `> look` for `alpha/aria`
- **WHEN** the user presses Ctrl+F
- **THEN** the view shows two rows `> look`, and only the row of the sent line has `▎` in the status column

#### Scenario: A sent line with a color code
- **GIVEN** the journal holds the sent line `a`, the code for red, U+202E, `b` for `alpha/aria`
- **WHEN** the user presses Ctrl+F
- **THEN** the view shows the row `> ab`, with `▎` in the status column

#### Scenario: A sent line of two rows
- **GIVEN** the journal holds a sent line for `alpha/aria` that takes two rows in the view
- **WHEN** the user presses Ctrl+F
- **THEN** both rows have `▎` in the status column

#### Scenario: A line with a hidden character
- **GIVEN** the journal holds the game line `g`, U+202E, `old` for `alpha/aria`
- **WHEN** the user presses Ctrl+F
- **THEN** the view shows the row `gold`, with `�` in the status column

#### Scenario: The matched characters of a line with a hidden character
- **GIVEN** the client runs with the built-in theme, and the journal holds the game line `g`, U+202E, `old coin` for `alpha/aria`
- **WHEN** the user presses Ctrl+F and types `coin`
- **THEN** the cells of `coin`, and no other cell of that row, have the style of `modal-match`

#### Scenario: A selected sent line
- **GIVEN** the client runs with the built-in theme, and the newest line of the journal for `alpha/aria` is the sent line `look`
- **WHEN** the user presses Ctrl+F, which selects that line
- **THEN** its status column shows `▎` with the attribute `reverse`, as the other cells of the selected row

#### Scenario: The width of the lines
- **GIVEN** the client runs on a screen of 80 columns, and the journal holds a game line of 76 letters `a` for `alpha/aria`
- **WHEN** the user presses Ctrl+F
- **THEN** the view shows that line in one row

#### Scenario: The header and the footer of a quote
- **GIVEN** the world `alpha/aria` has a header and a footer of a quote, and the user marked a line of the game
- **WHEN** the user opens the review step
- **THEN** the status column of the rows of the header and of the footer is empty
