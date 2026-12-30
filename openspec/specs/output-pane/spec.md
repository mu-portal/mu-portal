# output-pane Specification

## Purpose
The output pane is the widget of the terminal client that shows the lines of one world. Each pane and each later spawn is one instance of it, with its own lines, scroll position and selection.

## Requirements

### Requirement: The pane wraps lines to its width
The pane SHALL wrap each line to the width of its area, at a space where it can. It SHALL break a word only where the word is wider than the area. A row SHALL hold no cell past the right edge of the area. A wide grapheme that does not fit at the end of a row SHALL start the next row.

#### Scenario: A long line wraps at a space
- **GIVEN** a pane 20 columns wide that holds the line `the quick brown fox jumps over the lazy dog`
- **WHEN** the pane renders
- **THEN** the rows show `the quick brown fox`, `jumps over the lazy` and `dog`

#### Scenario: A word wider than the pane
- **GIVEN** a pane 10 columns wide that holds the line `abcdefghijklmnop`
- **WHEN** the pane renders
- **THEN** the rows show `abcdefghij` and `klmnop`

#### Scenario: A wide grapheme at the end of a row
- **GIVEN** a pane 5 columns wide that holds the line `abcd日本`
- **WHEN** the pane renders
- **THEN** the first row shows `abcd` and the second row shows `日本`
- **AND** no cell of the first row is past column 5

### Requirement: A line always has a row
Each line SHALL take at least one row, an empty line too. A grapheme wider than the area SHALL take a row of its own and show as U+FFFD in one cell. An area 0 columns wide SHALL show no row.

#### Scenario: An empty line
- **GIVEN** a pane that holds the lines `a`, an empty line and `b`
- **WHEN** the pane renders
- **THEN** the rows show `a`, an empty row and `b`

#### Scenario: A grapheme wider than the pane
- **GIVEN** a pane 1 column wide that holds the line `x日y`
- **WHEN** the pane renders
- **THEN** the rows show `x`, U+FFFD and `y`

### Requirement: The pane follows new lines at the bottom
If the last row of the newest line is on the screen, the pane is at the bottom. At the bottom, a new line SHALL scroll the pane, so the newest line stays on the last row. Away from the bottom, a new line SHALL NOT move the rows on the screen.

#### Scenario: At the bottom
- **GIVEN** a pane 3 rows high that shows the lines `1`, `2` and `3`
- **WHEN** the line `4` arrives
- **THEN** the rows show `2`, `3` and `4`

#### Scenario: Scrolled back
- **GIVEN** a pane 3 rows high that holds the lines `1` to `10` and shows `4`, `5` and `6`
- **WHEN** the line `11` arrives
- **THEN** the rows still show `4`, `5` and `6`

#### Scenario: Scrolled back by one row
- **GIVEN** a pane 3 rows high that holds the lines `1` to `10` and shows `7`, `8` and `9`
- **WHEN** the line `11` arrives
- **THEN** the rows still show `7`, `8` and `9`

#### Scenario: Back at the bottom
- **GIVEN** a pane 3 rows high that holds the lines `1` to `10`
- **AND** the user scrolled it back, then forward until it shows `8`, `9` and `10`
- **WHEN** the line `11` arrives
- **THEN** the rows show `9`, `10` and `11`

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

### Requirement: The pane drops its oldest lines
The pane SHALL keep at most its capacity of lines. Past that capacity, it SHALL drop the oldest lines. A scroll position on a dropped line SHALL move to the oldest line that the pane keeps. A pane with no lines SHALL render an empty area, and a drop of zero lines SHALL change nothing.

#### Scenario: The oldest line goes
- **GIVEN** a pane with a capacity of 1000 lines that holds the lines `1` to `1000`
- **WHEN** the line `1001` arrives
- **THEN** the pane holds the lines `2` to `1001`

#### Scenario: The scroll position was on a dropped line
- **GIVEN** a pane with a capacity of 1000 lines that holds the lines `1` to `1000`
- **AND** its top row starts the line `1`
- **WHEN** the lines `1001` to `1005` arrive
- **THEN** the top row starts the line `6`

#### Scenario: A selection on a dropped line
- **GIVEN** a pane with a capacity of 1000 lines that holds the lines `1` to `1000`
- **AND** a selection from the start of `1` to the end of `2`
- **WHEN** the line `1001` arrives
- **THEN** the copy text is `2`

#### Scenario: A selection with both ends on dropped lines
- **GIVEN** a pane with a capacity of 1000 lines that holds the lines `1` to `1000`
- **AND** a selection from the start of `1` to the end of `2`
- **WHEN** the lines `1001` and `1002` arrive
- **THEN** the pane has no selection

#### Scenario: An empty pane
- **GIVEN** a pane with no lines
- **WHEN** the pane drops its oldest lines, and then drops zero lines
- **THEN** the pane renders an empty area

### Requirement: The scroll bar shows the position
If the pane holds more rows than its area shows, its last column SHALL show a scroll bar. The position of the thumb SHALL be the fraction of the lines above the top row, not the fraction of the rows. If all rows fit, the pane SHALL show no scroll bar.

#### Scenario: Halfway
- **GIVEN** a pane 10 rows high that holds 100 one-row lines, scrolled so that line 50 is the top row
- **WHEN** the pane renders
- **THEN** the thumb of the scroll bar is in the middle rows of the last column

#### Scenario: All rows fit
- **GIVEN** a pane 10 rows high that holds 3 lines
- **WHEN** the pane renders
- **THEN** the last column shows no scroll bar

#### Scenario: Exactly as many rows as the pane
- **GIVEN** a pane 10 rows high that holds 10 one-row lines
- **WHEN** the pane renders
- **THEN** the last column shows no scroll bar

#### Scenario: The scroll bar takes a column
- **GIVEN** a pane 10 columns wide and 2 rows high that holds the lines `aaaaaaaaa` and `bbbbbbbbbbb`
- **WHEN** the pane renders
- **THEN** the last column shows a scroll bar
- **AND** the rows wrap at 9 columns

#### Scenario: Rows that fit only at the full width
- **GIVEN** a pane 10 columns wide and 2 rows high that holds the lines `aaaaaaaaaa` and `b`
- **WHEN** the pane renders twice
- **THEN** both renders show no scroll bar
- **AND** the rows show `aaaaaaaaaa` and `b`

### Requirement: Styles show on their text
The pane SHALL draw each part of a line with the style of that part: the foreground color, the background color, bold, dim, italic, underline, reverse and strikethrough. A style SHALL apply to its text only, in each row that the text wraps onto.

#### Scenario: A red word that wraps
- **GIVEN** a pane 10 columns wide that holds a line whose text `aaaaaaaa redword` has `redword` in red
- **WHEN** the pane renders
- **THEN** the cells of `redword` on the second row are red
- **AND** the cells of `aaaaaaaa` are in the default color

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

### Requirement: A selection copies game lines
A selection SHALL run from one position to another, where a position is a line and a byte in that line. The pane SHALL draw the selected cells in reverse. The copy text of a selection SHALL be the selected text of each line, with one LF between lines, not the wrapped rows. The copy text SHALL hold no style.

#### Scenario: A selection across a wrapped line
- **GIVEN** a pane 10 columns wide that holds the lines `first line here` and `second`
- **WHEN** the user selects from the start of `line` to the end of `second`
- **THEN** the copy text is `line here` LF `second`

#### Scenario: The selection shows
- **GIVEN** a pane with a selection of the word `here`
- **WHEN** the pane renders
- **THEN** the four cells of `here` are in reverse

### Requirement: Each cell maps to a position
Each cell of a text row SHALL map to a position. Each cell of a wide grapheme SHALL map to the start of that grapheme. A cell past the end of the text of a row SHALL map to the end of that row. On the last row of a line, that is the end of the line. A cell of the scroll bar or of the unfinished line SHALL map to no position.

#### Scenario: The second cell of a wide grapheme
- **GIVEN** a pane that holds the line `a日b`
- **WHEN** a test asks for the position of column 3 of that row
- **THEN** the position is byte 1 of the line, the start of `日`

#### Scenario: Past the end of a line
- **GIVEN** a pane 20 columns wide that holds the line `abc`
- **WHEN** a test asks for the position of column 10 of that row
- **THEN** the position is byte 3 of the line

#### Scenario: No position
- **GIVEN** a pane with a scroll bar and the unfinished line `Name: `
- **WHEN** a test asks for the position of a cell of the scroll bar, and of a cell of the unfinished line
- **THEN** neither cell has a position

### Requirement: Cells take the learned width
The pane SHALL give each cell of a grapheme the width that the width profile gives it, when the grapheme is in a risky width class or that width differs from the `unicode-width` value. The pane SHALL use the same width to wrap the line. A profile width of 0 SHALL count as no answer for that class.

#### Scenario: A profile that adds code point widths
- **GIVEN** a width profile that gives the family emoji `👨‍👩‍👧` a width of 8
- **AND** a pane 20 columns wide that holds the line `👨‍👩‍👧x`
- **WHEN** the pane renders
- **THEN** the cell of `x` is at column 9

#### Scenario: The default profile
- **GIVEN** the default width profile
- **AND** a pane that holds the line `👨‍👩‍👧x`
- **WHEN** the pane renders
- **THEN** the cell of `x` is at column 3

### Requirement: An image is a line of its own
An image line SHALL take a fixed number of rows at every width, and the pane SHALL NOT wrap it. The pane SHALL clip its columns at the right edge of the area. With the kitty graphics protocol, each cell of the image SHALL be a kitty unicode placeholder with its row mark and column mark. Its foreground color SHALL be the image id as a 24-bit color. An image SHALL take at least 1 and at most 297 rows and columns.

#### Scenario: An image at two widths
- **GIVEN** a pane that holds an image line of 4 rows and 10 columns
- **WHEN** the pane renders at 40 columns and then at 20 columns
- **THEN** the image takes 4 rows at each width

#### Scenario: Placeholder cells
- **GIVEN** a pane in a terminal with the kitty graphics protocol, and an image line with the id 7
- **WHEN** the pane renders
- **THEN** the cell in row 2, column 3 of the image is a placeholder
- **AND** that placeholder has the row mark of row 1 and the column mark of column 2
- **AND** its foreground color is the id 7

#### Scenario: An image id above 255
- **GIVEN** a pane in a terminal with the kitty graphics protocol, and an image line with the id 256
- **WHEN** the pane renders
- **THEN** the foreground color of each placeholder is red 0, green 1 and blue 0

#### Scenario: The size limits of an image
- **GIVEN** images of 297 rows, of 298 rows, of 400 rows, of 298 columns and of 0 rows and 0 columns
- **WHEN** the pane takes each one as a line
- **THEN** the image lines take 297, 297 and 297 rows, 297 columns, and 1 row and 1 column

#### Scenario: An image wider than the pane
- **GIVEN** a pane 5 columns wide that holds an image line of 2 rows and 10 columns
- **WHEN** the pane renders
- **THEN** each of the 2 rows holds 5 placeholder cells, the columns 0 to 4 of the image

### Requirement: An image falls back to its URL
An image line SHALL hold the URL of its image. In a terminal without the kitty graphics protocol, and for an image that the terminal does not hold, the pane SHALL show an image line as one text row that holds the URL. After a failure, the row SHALL start with the reason. The URL SHALL show each control character as U+FFFD. The copy text of an image line SHALL be the URL in every terminal.

#### Scenario: No kitty graphics
- **GIVEN** a pane in a terminal without the kitty graphics protocol
- **AND** an image line of 4 rows and 10 columns with the URL `https://example.com/map.png`
- **WHEN** the pane renders
- **THEN** the image line takes one row that shows `https://example.com/map.png`

#### Scenario: A URL with control characters
- **GIVEN** a pane in a terminal without the kitty graphics protocol, and an image line with the URL `https://x/` ESC `[2J` BEL
- **WHEN** the pane renders
- **THEN** the row shows `https://x/` U+FFFD `[2J` U+FFFD

#### Scenario: The copy of an image
- **GIVEN** a pane in a terminal with the kitty graphics protocol, and a selection over an image line with the URL `https://example.com/map.png`
- **WHEN** the user copies the selection
- **THEN** the copy text is `https://example.com/map.png`

#### Scenario: An image that the terminal does not hold yet
- **GIVEN** a pane in a terminal with the kitty graphics protocol, and an image line whose picture did not come yet
- **WHEN** the pane renders
- **THEN** the image line takes one row that shows its URL, and no cell is a placeholder

#### Scenario: An image that failed
- **GIVEN** an image line with the URL `https://example.com/map.png`, whose picture failed with the reason `the host answered with the status 404`
- **WHEN** the pane renders
- **THEN** the row shows `no picture, the host answered with the status 404: https://example.com/map.png`
- **AND** the copy text of the line is `https://example.com/map.png`

#### Scenario: An image in a pane of all worlds
- **GIVEN** a pane of all worlds with an image line of `alpha/aria` and the URL `https://example.com/map.png`
- **WHEN** the pane renders before the picture comes and after it
- **THEN** the first frame shows `alpha/aria: https://example.com/map.png`, and the second one shows the picture with no owner
- **AND** the copy text of the line is `https://example.com/map.png` in both

### Requirement: A picture that comes does not move the place of the reader
WHEN an image line changes between its URL and its picture, a pane at the bottom SHALL stay at the bottom, and a scrolled pane SHALL keep its top line. IF the top line is the image line itself, THEN its first row SHALL be the top row. A selection SHALL keep its copy text.

#### Scenario: A pane at the bottom
- **GIVEN** a pane at the bottom whose last line is an image line that shows its URL
- **WHEN** the picture of 5 rows comes
- **THEN** the last row of the picture is the last row of the pane

#### Scenario: A scrolled pane
- **GIVEN** a scrolled pane whose top line is `first`, with an image line under it
- **WHEN** the picture of 5 rows comes
- **THEN** the top line is still `first`

#### Scenario: The image line is the top line
- **GIVEN** a scrolled pane whose top row is the row 3 of a picture
- **WHEN** the terminal drops the picture, and the line shows its URL
- **THEN** the URL is the top row

#### Scenario: A selection over an image line
- **GIVEN** a selection from a text line before an image line to a text line after it
- **WHEN** the picture comes
- **THEN** the copy text does not change

### Requirement: A scrolled pane marks the newer lines below
WHILE a pane is away from its bottom and holds a finished line that came after the pane was last at its bottom, the last cell of its scroll bar SHALL show `↓`. A scroll bar of fewer than two rows SHALL show no mark. A change of the unfinished line SHALL NOT count as a line.

#### Scenario: A new line below a scrolled pane
- **GIVEN** a pane 3 rows high that holds the lines `1` to `10`, scrolled back so that it shows `4`, `5` and `6`
- **WHEN** the line `11` arrives, and the pane renders
- **THEN** the last cell of the scroll bar shows `↓`
- **AND** the rows still show `4`, `5` and `6`

#### Scenario: A scroll with no new line
- **GIVEN** a pane 3 rows high that holds the lines `1` to `10` and is at its bottom
- **WHEN** the user scrolls it back one row, and the pane renders
- **THEN** no cell of the scroll bar shows `↓`

#### Scenario: Forward, but not to the bottom
- **GIVEN** the pane of the scenario "A new line below a scrolled pane", with the mark
- **WHEN** the user scrolls it forward by one row
- **THEN** the last cell of the scroll bar still shows `↓`

#### Scenario: The mark goes at the bottom
- **GIVEN** the pane of the scenario "A new line below a scrolled pane", with the mark
- **WHEN** the pane returns to the bottom, and the user then scrolls it back one row
- **THEN** no cell of the scroll bar shows `↓`

#### Scenario: An unfinished line gives no mark
- **GIVEN** a pane 3 rows high that holds the lines `1` to `10` and is scrolled back
- **WHEN** the unfinished line `Name: ` arrives, and the pane renders
- **THEN** no cell of the scroll bar shows `↓`

#### Scenario: The mark above an unfinished line
- **GIVEN** a pane 4 rows high that holds the lines `1` to `10` and is scrolled back
- **WHEN** the line `11` and the unfinished line `Name: ` arrive, and the pane renders
- **THEN** the last row shows `Name: `, and the last cell of the row above it shows `↓`

#### Scenario: A scroll bar of one row
- **GIVEN** a pane 1 row high that holds the lines `1` to `10` and is scrolled back
- **WHEN** the line `11` arrives, and the pane renders
- **THEN** no cell of the scroll bar shows `↓`

#### Scenario: A pane with room for the unfinished line only
- **GIVEN** a pane 1 row high that holds the lines `1` to `10` and is scrolled back, below a row that shows the text `title`
- **WHEN** the line `11` and the unfinished line `Name: ` arrive, and the pane renders
- **THEN** the row of the pane shows `Name: `, and the row above it still shows `title`

### Requirement: Each output pane has a status column
The leftmost column of each output pane SHALL be its status column. The pane SHALL draw no character of the text of a line there. The text area of the pane is the columns to the right of the status column. The width and the columns of a pane in the other requirements of this specification are those of the text area. A row of a pane starts with the first character of its text area.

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
- **AND** the client counts the glyph as one cell, so this terminal shows the text of the row one cell further right, as it does with the rules between the panes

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

### Requirement: A time divider stands above a line with a boundary
WHEN a pane draws a line that carries a boundary, it SHALL draw one row, the time divider, directly above the first row of that line. The row SHALL start with `── `, the words and one space, and `─` SHALL fill the rest of the text area. The status column SHALL show the source bar on the row. A line with a new date and a reconnect SHALL have one row for both.

#### Scenario: A new date
- **GIVEN** a pane 30 columns wide holds a line of 2026-12-25 and a line of 2026-12-26
- **WHEN** the pane renders
- **THEN** the row between the two lines is `── Sat 26 Dec ` and then `─` up to the last column
- **AND** the status column of that row has `▎`

#### Scenario: A reconnect
- **GIVEN** a pane holds a line of the game, and the world was then away from 06:41 to 09:41 of the same day
- **WHEN** the world connects
- **THEN** the row above the line `connected` starts with `── reconnected 09:41, away 3 h ─`

#### Scenario: Both boundaries
- **GIVEN** a pane holds a line of 2026-12-25, and the world was then away for 13 hours up to 2026-12-26 09:41
- **WHEN** the world connects
- **THEN** one row above the line `connected` starts with `── Sat 26 Dec · reconnected 09:41, away 13 h ─`

#### Scenario: A line far back
- **GIVEN** a pane holds 5000 lines, and the line 100 carries a new date
- **WHEN** the user scrolls to the top and then forward to the line 100
- **THEN** the time divider is directly above that line

### Requirement: The words of a time divider
A new date SHALL show as the short day, the day of the month and the short month, with the year only if the year differs. A reconnect SHALL show as `reconnected`, its time with 24 hours, and `away` with one unit, rounded down: minutes under an hour, hours under a day, and days from then on. A reconnect on another day than its line SHALL show the day before the time. ` · ` SHALL stand between a date and a reconnect.

#### Scenario: A new year in the row
- **GIVEN** a pane holds a line of 2026-12-31
- **WHEN** a line of 2027-01-01 comes
- **THEN** the row above it starts with `── Fri 1 Jan 2027 ─`

#### Scenario: The units of the time away
- **GIVEN** a world that was away for 5 minutes, for 59 minutes and 59 seconds, for 60 minutes, for 23 hours and 59 minutes, for 24 hours and for 80 hours
- **WHEN** the row of each reconnect shows
- **THEN** the rows hold `away 5 min`, `away 59 min`, `away 1 h`, `away 23 h`, `away 1 d` and `away 3 d`

#### Scenario: A reconnect on another day
- **GIVEN** an output of pages, and a world that connected on 2026-12-25 20:14 after 3 hours away
- **WHEN** its next page comes on 2026-12-26
- **THEN** the row above the page starts with `── Sat 26 Dec · reconnected 25 Dec 20:14, away 3 h ─`

### Requirement: A reconnect names its world in a pane of many worlds
WHERE the lines of a pane name their owner, the words of a reconnect SHALL start with the name of its world and one space.

#### Scenario: A row that names its world
- **GIVEN** an output with `worlds = ["*"]`, and `alpha/aria` was away for 13 hours up to 09:41
- **WHEN** the next line of `alpha/aria` comes to the output on the day of the line before it
- **THEN** the row above it starts with `── alpha/aria reconnected 09:41, away 13 h ─`

### Requirement: A narrow pane shortens a time divider
IF the words of a time divider and their `── ` do not fit in the text area, THEN the pane SHALL leave out the time away. IF they still do not fit, and the row has a date, THEN it SHALL leave out the reconnect. IF the words that are left do not fit, THEN the pane SHALL cut them at the last column. The time divider SHALL always take one row.

#### Scenario: Each step of a narrow pane
- **GIVEN** a line with a new date and a reconnect, whose words are `Sat 26 Dec · reconnected 09:41, away 13 h`
- **WHEN** the text area has 44, 43, 33, 32 and 12 columns
- **THEN** the row is `── Sat 26 Dec · reconnected 09:41, away 13 h` in 44 columns
- **AND** it is `── Sat 26 Dec · reconnected 09:41 ─────────` in 43 columns, and `── Sat 26 Dec · reconnected 09:41` in 33 columns
- **AND** it is `── Sat 26 Dec ──────────────────` in 32 columns, and `── Sat 26 De` in 12 columns

#### Scenario: A reconnect alone in a narrow pane
- **GIVEN** a line that carries only a reconnect
- **WHEN** the text area has 10 columns
- **THEN** its row is `── reconne`

### Requirement: A time divider scrolls as a row and counts as no line
A time divider SHALL count as a row of the pane for each scroll, for the bottom of the pane and for the question whether all rows fit. It SHALL NOT count as a line for the scroll bar. A time divider that is the top row SHALL stay the top row after new lines and after a resize. IF a setting removes it, THEN the first row of its line SHALL be the top row. IF, after a resize or that removal, all rows from the top row to the newest line fit, THEN the pane SHALL go to the bottom instead.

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

### Requirement: A time divider holds no text to select
A cell of a time divider SHALL map to no position. A press on it SHALL start no selection and SHALL remove the selection of the pane. A drag over it SHALL leave the end of the selection where it is. The text of a copy SHALL hold no part of a time divider.

#### Scenario: A click on a time divider
- **GIVEN** a pane with a selection and a time divider on the screen
- **WHEN** the user clicks on the time divider
- **THEN** the pane has no selection, and nothing goes to the clipboard

#### Scenario: A drag across a time divider
- **GIVEN** a pane with the line `one`, a time divider and the line `two` below it
- **WHEN** the user presses on the first letter of `one`, moves over the time divider and releases on the last letter of `two`
- **THEN** the clipboard gets `one`, a line break and `two`

### Requirement: A URL in a line is a link
The pane SHALL mark each URL with the scheme `http` or `https` in the text of a line as a link of the terminal, with the escape sequence OSC 8. Each row that holds a part of the URL SHALL have the link of the whole URL, and the rows of one URL SHALL have the same nonempty `id`. Two URLs in the lines on the screen SHALL NOT have the same `id`. The cells around the URL SHALL have no link. The unfinished line SHALL get its links in the same way.

#### Scenario: A URL in a line
- **GIVEN** a pane 60 columns wide that holds the line `See https://example.com/map, please`
- **WHEN** the client draws the screen
- **THEN** the terminal gets the characters `https://example.com/map` inside a link to `https://example.com/map`
- **AND** `See ` and `, please` are in no link

#### Scenario: A URL that wraps
- **GIVEN** a pane 20 columns wide that holds the line `https://example.com/a/long/path`
- **WHEN** the client draws the screen
- **THEN** each of the two rows is inside a link to `https://example.com/a/long/path`
- **AND** the two links have the same nonempty `id`

#### Scenario: Two lines with the same URL
- **GIVEN** a pane that holds two lines with the text `https://example.com/map`
- **WHEN** the client draws the screen
- **THEN** each row is inside a link to `https://example.com/map`, and the two links have different `id`s

#### Scenario: Another URL in the same cells
- **GIVEN** a pane shows the line `https://example.com/one` in its last row
- **WHEN** the pane shows the line `https://example.com/two` in that row
- **THEN** each cell of that row is in a link to `https://example.com/two`

#### Scenario: One URL two times in a line
- **GIVEN** a pane that holds the line `https://example.com/map https://example.com/map`
- **WHEN** the client draws the screen
- **THEN** the two links have different `id`s

#### Scenario: Two panes with the same line
- **GIVEN** a layout with two outputs that both show the line `https://example.com/map` of `main`
- **WHEN** the client draws the screen
- **THEN** the link in the first pane and the link in the second pane have different `id`s

#### Scenario: Another URL in the unfinished line
- **GIVEN** a pane shows the unfinished line `https://example.com/one`
- **WHEN** the unfinished line `https://example.com/two` takes its place
- **THEN** each cell of that row is in a link to `https://example.com/two`

#### Scenario: The unfinished line has a link
- **GIVEN** a pane whose unfinished line is `Visit https://example.com/map `
- **WHEN** the client draws the screen
- **THEN** `https://example.com/map` is inside a link to `https://example.com/map`

### Requirement: A link does not change its line
The text, the wrap, the selection and the copy of a line SHALL be the same with a link and with none. A click and a drag on a link SHALL do what they do on other text, and the client SHALL open no URL.

#### Scenario: The copy of a line with a link
- **GIVEN** a pane that holds the line `See https://example.com/map`, and a selection over the line
- **WHEN** the user copies the selection
- **THEN** the copy text is `See https://example.com/map`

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

### Requirement: A picture is a link to its URL
The pane SHALL give each placeholder cell of an image the link of the URL of its image line. The rules for the scheme, the encoded form and the length of a link SHALL apply to that URL. The link SHALL NOT change the style of a placeholder cell.

#### Scenario: A drawn picture
- **GIVEN** a pane in a terminal with the kitty graphics protocol that shows the image of `https://example.com/map.png` in 2 rows
- **WHEN** the client draws the screen
- **THEN** the placeholder cells of the two rows are inside links to `https://example.com/map.png` with the same `id`
- **AND** the foreground color of each placeholder is the image id, and no placeholder is underlined

#### Scenario: A picture that failed
- **GIVEN** a pane that shows the reason of a failure and then `https://example.com/map.png` in the row of an image line
- **WHEN** the client draws the screen
- **THEN** `https://example.com/map.png` is inside a link to `https://example.com/map.png`, and the reason is in no link

#### Scenario: A drawn picture under a modal
- **GIVEN** a pane in a terminal with the kitty graphics protocol that shows a picture, and a theme whose `modal-backdrop` has a foreground color
- **WHEN** the user opens a modal
- **THEN** the foreground color of each placeholder is still the image id

#### Scenario: A picture with a long URL
- **GIVEN** a pane in a terminal with the kitty graphics protocol that shows the image of a URL whose encoded form has 1,901 bytes
- **WHEN** the client draws the screen
- **THEN** the pane shows the picture, and no placeholder is in a link
