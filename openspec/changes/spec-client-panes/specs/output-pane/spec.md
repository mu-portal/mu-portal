# Spec Delta

## MODIFIED Requirements

### Requirement: A resize keeps the top line
The pane SHALL keep its scroll position as a line and a byte in that line. After a resize, the top row SHALL be the row that holds that byte, in the new wrap. IF the top row is a time divider, THEN that time divider SHALL stay the top row. IF all rows from the top row to the newest line fit in the pane after the resize, THEN the pane SHALL go to the bottom instead. A pane at the bottom SHALL stay at the bottom.

#### Scenario: A narrower pane
- **GIVEN** a pane 40 columns wide, scrolled back so that its top row starts the line `line 50`
- **WHEN** the pane becomes 20 columns wide
- **THEN** the top row starts the line `line 50`

#### Scenario: A resize at the bottom
- **GIVEN** a pane 40 columns wide at the bottom, whose newest line is `the quick brown fox jumps over the lazy dog`
- **WHEN** the pane becomes 20 columns wide
- **THEN** the last row shows `dog`

#### Scenario: A resize with a time divider as the top row
- **GIVEN** a pane 20 columns wide and 3 rows high that holds the lines `1` to `10`, where the line `5` has a time divider of the date `Sat 26 Dec`
- **AND** the pane is scrolled back so that its rows show that time divider, `5` and `6`
- **WHEN** the pane becomes 15 columns wide and 4 rows high
- **THEN** the top row starts with `── Sat 26 Dec`, and the rows below it show `5`, `6` and `7`

#### Scenario: A resize that shows the newest line
- **GIVEN** a pane 20 columns wide and 3 rows high that holds the lines `1` to `10`, scrolled back so that it shows `7`, `8` and `9`
- **WHEN** the pane becomes 5 rows high
- **THEN** the pane shows `6` to `10`
- **AND** it shows each new line that arrives

### Requirement: Only a safe URL is a link
The target of a link SHALL be the URL as the line shows it, in its encoded form, which holds only the bytes 33 to 126. The pane SHALL show these as plain text with no link: a URL of another scheme, a URL that no parser accepts, a URL that holds a control character, and a URL whose encoded form is longer than 1,900 bytes. The pane SHALL look for URLs in the first 8 KiB of a line only, and a URL that this limit cuts SHALL have no link. No text of a game SHALL start, change or end a link.

#### Scenario: Another scheme
- **GIVEN** a pane that holds the line `file:///etc/passwd ftp://example.com/a javascript:alert(1)`
- **WHEN** the client draws the screen
- **THEN** no cell of that line is in a link

#### Scenario: A letter outside ASCII
- **GIVEN** a pane that holds the line `https://example.com/café`
- **WHEN** the client draws the screen
- **THEN** the terminal gets `https://example.com/café` inside a link to `https://example.com/caf%C3%A9`

#### Scenario: A control character in a URL
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line `https://example.com/a` BEL `b`
- **THEN** no cell of that line is in a link

#### Scenario: A hidden character in a URL
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line `https://example.com/a`, U+202E, `b`
- **THEN** the screen shows `https://example.com/ab` inside a link to `https://example.com/ab`

#### Scenario: A link of the game
- **GIVEN** the client shows `alpha/aria`
- **WHEN** the game sends the line ESC `]8;;https://evil.example.org/` ESC `\` `click` ESC `]8;;` ESC `\`
- **THEN** the screen shows `click`, and it is in no link

#### Scenario: The longest link
- **GIVEN** a pane that holds a line with a URL whose encoded form has 1,900 bytes and a line with one whose encoded form has 1,901 bytes
- **WHEN** the client draws the screen
- **THEN** the first URL is in a link, and the second URL is in none

#### Scenario: A URL at the end of the searched text
- **GIVEN** a pane that holds a line whose URL starts before the end of its first 8 KiB and ends after it
- **WHEN** the client draws the row of that URL
- **THEN** that URL is in no link

### Requirement: A time divider scrolls as a row and counts as no line
A time divider SHALL count as a row of the pane for each scroll, for the bottom of the pane and for the question whether all rows fit. It SHALL NOT count as a line for the scroll bar. A time divider that is the top row SHALL stay the top row after new lines, and after a resize unless all rows from it to the newest line then fit in the pane. IF a setting then removes it, THEN the first row of its line SHALL be the top row, unless all rows from that row to the newest line then fit in the pane. The pane then goes to the bottom.

#### Scenario: Scroll by one row onto a time divider
- **GIVEN** a pane 3 rows high at the bottom, whose top row is the first row of a line with a time divider
- **WHEN** the user scrolls back by one row, and then forward by one row
- **THEN** the top row is first the time divider and then the first row of that line

#### Scenario: A resize with a time divider at the top
- **GIVEN** a pane 20 columns wide and 3 rows high that holds the lines `1` to `10`, where the line `5` has a time divider of the date `Sat 26 Dec`
- **AND** the pane is scrolled back so that its rows show that time divider, `5` and `6`
- **WHEN** the pane becomes 15 columns wide and 4 rows high
- **THEN** the top row starts with `── Sat 26 Dec`

#### Scenario: New lines with a time divider at the top
- **GIVEN** a scrolled pane whose top row is a time divider
- **WHEN** the game sends new lines
- **THEN** the top row is still that time divider

#### Scenario: The oldest line has a time divider
- **GIVEN** a pane that dropped its oldest lines, and whose oldest line now carries a new date
- **WHEN** the user scrolls to the top
- **THEN** the top row is the time divider of that line

#### Scenario: A time divider that takes the last free row
- **GIVEN** a pane 3 rows high that holds 2 one-row lines
- **WHEN** a third line with a time divider comes
- **THEN** the pane shows a scroll bar, and its last row is the third line

#### Scenario: The scroll bar counts lines
- **GIVEN** a pane 10 rows high that holds 100 one-row lines, each but the first with a time divider, scrolled so that line 50 is at the top
- **WHEN** the pane renders
- **THEN** the thumb of the scroll bar is in the middle rows of the last column

#### Scenario: The setting goes off with a time divider at the top
- **GIVEN** a scrolled pane whose top row is a time divider with only a date
- **WHEN** the client gets a configuration with `date = false`
- **THEN** the top row is the first row of the line that was under the time divider

#### Scenario: The setting goes off and the newest line then shows
- **GIVEN** a pane 3 rows high that holds the lines `1` to `9`, where the lines `8` and `9` each have a time divider with only a date
- **AND** the pane is scrolled back by one row, so that it shows the time divider of `8`, `8` and the time divider of `9`
- **WHEN** the client gets a configuration with `date = false`
- **THEN** the pane is at the bottom and shows `7`, `8` and `9`
