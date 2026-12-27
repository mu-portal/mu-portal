# terminal-client

## MODIFIED Requirements

### Requirement: Lines show their source
The client SHALL show a line from the game with the styles of its SGR sequences, and drop each other escape sequence. It SHALL show a line from the player with the prefix `> `. It SHALL show an event of the system or a credential as a system line. After that, the client SHALL show a tab as a space and each other control character as U+FFFD. Thus only the client sends a sequence to the terminal. Only the status column proves the source, because a game can send each prefix.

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
