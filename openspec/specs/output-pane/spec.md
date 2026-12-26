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
The pane SHALL keep its scroll position as a line and a byte in that line. After a resize, the top row SHALL be the row that holds that byte, in the new wrap. A pane at the bottom SHALL stay at the bottom.

#### Scenario: A narrower pane
- **GIVEN** a pane 40 columns wide, scrolled back so that its top row starts the line `line 50`
- **WHEN** the pane becomes 20 columns wide
- **THEN** the top row starts the line `line 50`

#### Scenario: A resize at the bottom
- **GIVEN** a pane 40 columns wide at the bottom, whose newest line is `the quick brown fox jumps over the lazy dog`
- **WHEN** the pane becomes 20 columns wide
- **THEN** the last row shows `dog`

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
