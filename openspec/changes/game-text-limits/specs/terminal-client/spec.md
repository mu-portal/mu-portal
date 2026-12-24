# Spec Delta

## MODIFIED Requirements

### Requirement: Lines show their source
The client SHALL show a line from the game with the styles of its SGR sequences, and drop each other escape sequence. It SHALL show a line from the player with the prefix `> `. It SHALL show an event of the system or a credential as a system line. After that, the client SHALL show a tab as a space and each other control character as U+FFFD. Thus no text sends a sequence to the terminal. Only the status column proves the source, because a game can send each prefix.

#### Scenario: Prefixes
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `output as sent right of main`, and the client shows `alpha/aria`
- **WHEN** the user types `hello` and presses Enter
- **THEN** the pane of `sent` shows `> hello`
- **AND** the pane of `main` shows `You say, "hello"` and the system line `connect aria ****`

#### Scenario: Control characters
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends a line that holds BEL, DEL, a tab and the C1 character U+009B
- **THEN** the screen shows U+FFFD for each of BEL, DEL and U+009B, and a space for the tab

#### Scenario: Colors
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line ESC `[1;31mred` ESC `[0m plain`
- **THEN** the screen shows `red plain`
- **AND** the cells of `red` are bold and red, and the cells of `plain` have the default style

#### Scenario: Other escape sequences
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line `a` ESC `]0;title` BEL `b` ESC `[2Jc`
- **THEN** the screen shows `abc`
- **AND** the rows of the screen above that line do not change

#### Scenario: A line of the game that copies a system line
- **GIVEN** the client shows `alpha/aria`, and the pane of `main` shows the system line `🔌 connect aria ****`
- **WHEN** the game sends the line `🔌 connect aria ****`
- **THEN** the two rows show the same text, and only the row of the system line has `▎` in the status column

### Requirement: An unfinished line shows once
A prompt event of a world SHALL show as the last row of its pane. A later prompt of the same world, or a line of its game in the same pane, SHALL replace that row. Each event SHALL start the escape parser in its ground state. Only a line event SHALL change the SGR style that carries to the next line.

#### Scenario: A line in two reads
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends `hel` in one read and `lo` with a line end in a later read
- **THEN** the screen shows `hello` on exactly one row
- **AND** no row shows `hel` on its own

#### Scenario: A prompt with no line end
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends `Name: ` with no line end
- **THEN** the last row of the pane shows `Name: `

#### Scenario: A read that ends inside an escape sequence
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends `ab` ESC `[3` in one read, and `1mred` with a line end in a later read
- **THEN** the screen shows `abred` on exactly one row
- **AND** the cells of `red` are red

#### Scenario: A prompt does not carry its style
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends ESC `[31mName: ` with no line end, then the line `plain`
- **THEN** the cells of `plain` have the default style

#### Scenario: An open OSC
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line `a` ESC `]0;title` and then the line `next`
- **THEN** the screen shows `a` and `next` on two rows

#### Scenario: A notice while a prompt shows
- **GIVEN** the client shows `alpha/aria`, and the last row of the pane is the prompt `HP: 10>`
- **WHEN** the user runs the command `/nosuch`
- **THEN** the last row of the pane is still `HP: 10>`, and the row above it shows the notice

#### Scenario: A disconnect while a prompt shows
- **GIVEN** the client shows `alpha/aria`, and the last row of the pane is the prompt `HP: 10>`
- **WHEN** the world disconnects
- **THEN** the last row of the pane is the system line of the disconnect, and no row shows `HP: 10>`

### Requirement: The client measures character widths at startup
Before its first frame, the client SHALL ask the terminal for the state of mode 2027. It SHALL also ask for the cursor position after one grapheme of each width class. It SHALL end the queries with a device attributes query. If the terminal knows mode 2027 and the mode is off, the client SHALL turn it on. The pane SHALL use the widths that the terminal gave.

#### Scenario: A terminal that adds code point widths
- **GIVEN** a terminal that answers the cursor position query after `👨‍👩‍👧` at column 9, so the width of that class is 8
- **WHEN** the client starts, and the game sends the line `👨‍👩‍👧x`
- **THEN** the cell of `x` is at column 9 of the text area, which is column 10 of the screen

#### Scenario: A terminal that does not answer
- **GIVEN** a terminal that answers no query
- **WHEN** the user starts `mu client`
- **THEN** the top row shows the worlds
- **AND** after the game line `👨‍👩‍👧x`, the cell of `x` is at column 3 of the text area, because the `unicode-width` value of `👨‍👩‍👧` is 2

#### Scenario: A late answer
- **GIVEN** a terminal that answers the queries only after the client draws its first frame
- **WHEN** the answers arrive
- **THEN** the editor stays empty
