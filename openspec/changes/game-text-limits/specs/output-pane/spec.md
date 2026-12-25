# Spec Delta

## ADDED Requirements

### Requirement: Each output pane has a status column
The leftmost column of each output pane SHALL be its status column. The pane SHALL draw no character of the text of a line there. The text area of the pane is the columns to the right of the status column. The width and the columns of a pane in the other requirements of this specification are those of the text area. A row of a pane starts with the first character of its text area. The client SHALL count each glyph of the status column as one cell on each terminal. A terminal that draws the glyph two cells wide shows the text of that row one cell further right, as it does with the rules between the panes.

#### Scenario: One column less
- **GIVEN** the layout `default` is in use in a terminal of 80 columns, and the client shows `alpha/aria`
- **WHEN** the game sends a line of 80 letters `a`
- **THEN** the line takes two rows, with 79 letters and 1 letter
- **AND** the first column of both rows is empty

#### Scenario: Two panes next to each other
- **GIVEN** a layout with an output `side` to the right of `main`
- **WHEN** the game sends a line to each of the two panes
- **THEN** the first letter of each line is in the second column of its pane

#### Scenario: A terminal with wide glyphs
- **GIVEN** a terminal whose answer to the startup probe gives two cells to a character of ambiguous width
- **WHEN** a notice comes
- **THEN** the client puts `▎`, and not `�`, in the status column of its row, and the text of the row in the cells from the second one on

#### Scenario: A picture
- **GIVEN** a terminal with the kitty graphics protocol, and a pane with an image line whose picture came
- **WHEN** the pane renders
- **THEN** the first column of the picture is in the second column of the pane

### Requirement: The source bar marks each line that the game did not send
The status column SHALL show the source bar, U+258E, on each row of a line of the system, of a notice and of an echo, also of the echo of an anti-idle line. It SHALL show no source bar on a row of a line of the game, of a line of a script, of an unfinished line or of an image line.

#### Scenario: A line of the system
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the world connects
- **THEN** the row of the system line has `▎` in the status column

#### Scenario: A notice that wraps
- **GIVEN** the client shows `alpha/aria`
- **WHEN** a notice comes that takes three rows in the pane of `main`
- **THEN** each of the three rows has `▎` in the status column

#### Scenario: An echo and an anti-idle line
- **GIVEN** an output shows the stream `sent`
- **WHEN** the player sends `look`, and mu then sends the anti-idle line `@@`
- **THEN** the rows of `> look` and of `> @@` have `▎` in the status column

#### Scenario: A game copies a line of the system
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line `🔌 connect aria ****`
- **THEN** the row shows that text, and its status column is empty

#### Scenario: A game copies an echo
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line `> look`
- **THEN** the row shows that text, and its status column is empty

#### Scenario: A game draws the bar
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends a line that starts with `▎`
- **THEN** the status column of the row is empty, and the `▎` of the game is in the first column of the text area

#### Scenario: A prompt
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the prompt `HP: 10>`
- **THEN** the status column of the last row is empty

#### Scenario: A pane of all worlds
- **GIVEN** a pane of all worlds
- **WHEN** a line of the system and a line of the game of `alpha/aria` come to it
- **THEN** the row of the first one has `▎` in the status column before `alpha/aria: `
- **AND** the status column of the second one is empty

### Requirement: A sign marks a line with a hidden character
WHERE a line says that a hidden character was left out, the status column SHALL show U+FFFD on each row of that line. This SHALL hold for a line of the game, for a line of a script and for an unfinished line.

#### Scenario: A line of the game
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line `g`, U+202E, `old`
- **THEN** the row shows `gold`, with `�` in the status column

#### Scenario: A line that wraps
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends a line with U+202E that takes two rows
- **THEN** both rows have `�` in the status column

#### Scenario: A prompt with a hidden character
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the prompt `HP`, U+202E, `>`
- **THEN** the last row shows `HP>`, with `�` in the status column

#### Scenario: A control character
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line `a` BEL `b`
- **THEN** the row shows `a�b`, and its status column is empty

### Requirement: A cell of the status column maps to the start of its row
A cell of the status column SHALL map to the position of the first cell of the text area in the same row. The copy text SHALL never hold the source bar or the sign.

#### Scenario: A drag from the status column
- **GIVEN** a pane that shows the notice `🔶 unknown command /nosuch` on one row
- **WHEN** the user drags from the status column of that row to its last character
- **THEN** the copy text is `🔶 unknown command /nosuch`

#### Scenario: A drag to the status column
- **GIVEN** a pane that shows the line `gold` with `�` in the status column
- **WHEN** the user drags from the `d` to the status column
- **THEN** the copy text is `gold`

#### Scenario: The second row of a line
- **GIVEN** a pane with a line that takes two rows
- **WHEN** the user drags from the status column of the second row to the last character of that row
- **THEN** the copy text is the text of the second row

#### Scenario: The status column of a prompt
- **GIVEN** a pane whose last row is an unfinished line
- **WHEN** the user presses the left button on the status column of that row
- **THEN** no selection starts

## MODIFIED Requirements

### Requirement: The pane shows one unfinished line
The pane SHALL show an unfinished line as its last row, after the newest line. A new unfinished line SHALL replace it. A new finished line that ends it SHALL remove it. Each other new finished line SHALL show above it. The unfinished line SHALL NOT enter the stored lines.

#### Scenario: Replaced by the finished line
- **GIVEN** a pane that shows the unfinished line `hel` as its last row
- **WHEN** the line `hello` of the game arrives
- **THEN** the last row shows `hello`
- **AND** no row shows `hel` on its own

#### Scenario: Replaced by a new unfinished line
- **GIVEN** a pane that shows the unfinished line `Name: `
- **WHEN** the unfinished line `Password: ` arrives
- **THEN** the last row shows `Password: `
- **AND** no row shows `Name: `

#### Scenario: A line that does not end it
- **GIVEN** a pane that shows the line `one` and the unfinished line `Name: `
- **WHEN** a line of the system arrives that no other change comes with
- **THEN** the last row shows `Name: `, and the row above it shows the line of the system
