# Spec Delta

## MODIFIED Requirements

### Requirement: A key marks a line of the game
WHEN the user runs `search-mark` on a selected line outside the review step, the client SHALL mark that line, or remove its mark if it has one. Only a line of the game SHALL take a mark. IF the selected line is a sent line, THEN `search-mark` SHALL mark nothing, and the client SHALL show a warning.

#### Scenario: A mark and its removal
- **GIVEN** the search view shows the rows of `one`, `two` and `three` of the game for `alpha/aria`, which is the current world, with the row of `three` selected
- **WHEN** the user presses Ctrl+T, then Up, then Ctrl+T, then Ctrl+T again
- **THEN** after the second Ctrl+T the bottom row of the frame holds `2 marked`
- **AND** after the third Ctrl+T it holds `1 marked`

#### Scenario: A mark on a sent line
- **GIVEN** `alpha/aria` is the current world, and the search view shows the sent line `> wave bob` selected
- **WHEN** the user presses Ctrl+T
- **THEN** a warning line holds `only a game line can be marked`, and the bottom row of the frame holds no `marked`

### Requirement: A key opens the review step
WHEN the user runs `search-quote-preview` with at least one marked line, the search view SHALL show the review step. The review step SHALL show each marked line and no other line of the journal, with the oldest at the top, each with its whole text, with its wrap and with no color of the game. IF no line is marked, THEN `search-quote-preview` SHALL do nothing, and the client SHALL show a warning.

#### Scenario: The marked lines in the order of the journal
- **GIVEN** the search view shows the rows of `one`, `two` and `three` of the game for `alpha/aria`, and the user marked `three` and then `one`
- **WHEN** the user presses Alt+Enter
- **THEN** the view shows the rows `one` and `three` from top to bottom, and no row of `two`

#### Scenario: A long line with a color
- **GIVEN** the client runs on a screen of 80 columns and 24 rows, and the journal holds one line of the game for `alpha/aria` with the code for red, 100 letters `a` and then ` lantern`, which the user marked
- **WHEN** the user presses Alt+Enter
- **THEN** the view shows that line in 2 rows, no row holds `…`, and no cell of the line has the red of the theme

#### Scenario: No marked line
- **GIVEN** the search view is open with no marked line
- **WHEN** the user presses Alt+Enter
- **THEN** a warning line holds `no line is marked`, and the view shows the same rows as before

### Requirement: The review step names what goes to the game
The top row of the frame of the review step SHALL hold `Quote`, the id of the world, the count of the lines that go, the count of the sends, and the wait in milliseconds. The counts SHALL be those that the core gives for the marked lines, the prefix, the header and the footer of the review step. One line SHALL show as `1 line`, and one send as `1 send`.

#### Scenario: Two groups
- **GIVEN** `global.toml` sets `quote.prefix = "@emit "`, `quote.max_bytes = 20` and `quote.wait_ms = 500`, and the user marked the lines `aaaa`, `bbbb` and `cccc` of the fake world `alpha/aria`
- **WHEN** the user presses Alt+Enter
- **THEN** the top row of the frame holds `Quote`, `alpha/aria`, `3 lines`, `2 sends` and `wait 500 ms`

#### Scenario: One line
- **GIVEN** the fake world `alpha/aria` has no quote value, and the user marked the line `one`
- **WHEN** the user presses Alt+Enter
- **THEN** the top row of the frame holds `1 line`, `1 send` and `wait 1000 ms`

#### Scenario: The counts with a header and a footer
- **GIVEN** `global.toml` sets `quote.header = "replay starts"` and `quote.footer = "replay ends"`, and the user marked the lines `one` and `two` of the fake world `alpha/aria`
- **WHEN** the user presses Alt+Enter
- **THEN** the top row of the frame holds `4 lines` and `4 sends`

### Requirement: Enter in the review step sends the quote
WHEN the user runs `modal-run` in the review step, the client SHALL give the core the quote: the current world, the marked lines, the prefix, and the header and the footer that the review step shows. IF the core took the quote, THEN the client SHALL close the search view. IF the core did not take it, THEN the review step SHALL stay open with its rows and its prefix. In the review step, `search-range`, `search-kind-next`, `search-older`, `search-newer` and `search-quote-preview` SHALL do nothing.

#### Scenario: A quote of two lines
- **GIVEN** `global.toml` sets `quote.prefix = "@emit "`, the user marked the lines `one` and `two` of the fake world `alpha/aria`, and pressed Alt+Enter
- **WHEN** the user presses Enter
- **THEN** no modal shows, and the editor holds the text that it held before
- **AND** the server records the player events `@emit one` and `@emit two` for `alpha/aria`, in this order

#### Scenario: A world with a running send
- **GIVEN** a quote of two texts goes to `alpha/aria`, and the server did not answer the first text yet
- **AND** the user marked a line of `alpha/aria` and pressed Alt+Enter
- **WHEN** the user presses Enter
- **THEN** a warning line holds `a send to alpha/aria still runs`, and the review step still shows its line

#### Scenario: The keys of the marks in the review step
- **GIVEN** the review step shows the rows `one` and `two`
- **WHEN** the user presses Ctrl+R, Tab, Ctrl+P, Ctrl+N and Alt+Enter
- **THEN** the view shows the same rows and the same top row of the frame as before

#### Scenario: A quote with a header and a footer
- **GIVEN** `global.toml` sets `quote.prefix = "@emit "`, `quote.header = "replay starts"` and `quote.footer = "replay ends"`, and the review step shows the line `one` of the fake world `alpha/aria`
- **WHEN** the user presses Enter
- **THEN** the server records the player events `@emit replay starts`, `@emit one` and `@emit replay ends` for `alpha/aria`, in this order

#### Scenario: The configuration changes during the review step
- **GIVEN** the review step shows the header `replay starts` and the line `one`, and then a new list of the worlds gives `alpha/aria` the header `other text`
- **WHEN** the user presses Enter
- **THEN** the first text that goes to `alpha/aria` holds `replay starts`, and no text holds `other text`

### Requirement: The review step moves with the selection
WHEN the review step opens, its oldest marked line SHALL be selected. The move entries SHALL move the selection as they do in the lines of the search view. The review step SHALL read no line from the journal.

#### Scenario: Down and Up
- **GIVEN** the review step shows the rows `one`, `two` and `three`
- **WHEN** the user presses Down two times, and then Up
- **THEN** the row of `two` is selected

#### Scenario: The first selection with a header
- **GIVEN** the world `alpha/aria` has the header `replay starts`, and the user marked the lines `one` and `two`
- **WHEN** the user presses Alt+Enter, and then Up
- **THEN** the row of `one` is selected after Alt+Enter, and the row of `replay starts` after Up

### Requirement: Esc drops an open range and leaves the review step
WHEN the user runs `modal-close` with an open range, the client SHALL close the range, give its lines no mark, and change nothing else. WHEN the user runs `modal-close` in the review step, the client SHALL show the lines of the search view again, with the marks of the lines that the review step still shows, the same search text and the same selected line.

#### Scenario: Esc drops an open range
- **GIVEN** the search view shows the rows of `t1` to `t9`, the user marked the row of `t1`, opened a range at `t9` and moved the selection to `t7`
- **WHEN** the user presses Esc
- **THEN** the search view is still open with the row of `t7` selected, and the bottom row of the frame holds `1 marked`
- **AND** after a second Esc no modal shows

#### Scenario: Esc in the review step
- **GIVEN** the search view shows the rows of `one` and `a dragon` with the text `dragon`, and the user marked the row of `a dragon` and pressed Alt+Enter
- **WHEN** the user presses Esc
- **THEN** the view shows the rows of `one` and `a dragon` again, with the row of `a dragon` selected
- **AND** the search row holds `> dragon`, and the bottom row of the frame holds `1 marked`

## ADDED Requirements

### Requirement: A key drops a row in the review step
WHEN the user runs `search-mark` in the review step, the client SHALL drop the selected row from the quote. For a marked line, it SHALL also remove the mark of that line. The counts of the top row SHALL follow the change. The prefix SHALL stay as it is.

#### Scenario: A line in the middle
- **GIVEN** the user marked the lines `one`, `two` and `three` of `alpha/aria`, and the review step shows them with the row of `two` selected
- **WHEN** the user presses Ctrl+T
- **THEN** the view shows the rows `one` and `three`, and the top row of the frame holds `2 lines`
- **AND** after Esc, the bottom row of the frame holds `2 marked`, and the row of `two` has no style of `modal-marked`

#### Scenario: The dropped line does not go
- **GIVEN** the review step shows the lines `one` and `two` of `alpha/aria`, and the user pressed Ctrl+T on the row of `one`
- **WHEN** the user presses Enter
- **THEN** the one text that goes to `alpha/aria` holds `two`

#### Scenario: A typed prefix stays
- **GIVEN** the review step shows the lines `one` and `two`, and the user typed `say `
- **WHEN** the user presses Ctrl+T
- **THEN** the last row inside the frame holds `> say`

#### Scenario: Another key for the drop
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"f3" = "search-mark"`, and the review step shows the lines `one` and `two` with the row of `one` selected
- **WHEN** the user presses F3
- **THEN** the view shows the row `two` and no row of `one`

### Requirement: A drop selects a marked line
WHEN `search-mark` drops a row of the review step, the client SHALL select the next newer marked line. With no newer marked line, it SHALL select the next older one. It SHALL NOT select the header or the footer.

#### Scenario: The next newer line
- **GIVEN** the review step shows the lines `one`, `two` and `three` with the row of `two` selected
- **WHEN** the user presses Ctrl+T
- **THEN** the row of `three` is selected

#### Scenario: The newest line
- **GIVEN** the world `alpha/aria` has no header and no footer, and the review step shows the lines `one` and `two` with the row of `two` selected
- **WHEN** the user presses Ctrl+T
- **THEN** the row of `one` is selected, and the view shows no other row

#### Scenario: The newest line with a footer
- **GIVEN** the world `alpha/aria` has the footer `replay ends`, and the review step shows the lines `one` and `two` with the row of `two` selected
- **WHEN** the user presses Ctrl+T
- **THEN** the row of `one` is selected, and the view still shows the row `replay ends`

#### Scenario: A drop of the header and of the footer
- **GIVEN** the world `alpha/aria` has the header `replay starts` and the footer `replay ends`, and the review step shows the lines `one` and `two`
- **WHEN** the user drops the header
- **THEN** the row of `one` is selected
- **AND** after a drop of the footer, the row of `two` is selected

### Requirement: The review step closes with its last marked line
WHEN `search-mark` drops the last marked line of the review step, the client SHALL close the review step, also if a header or a footer shows. The search view SHALL then show its lines again with no mark, the same search text and the same selected line.

#### Scenario: The last line
- **GIVEN** the search view shows the rows of `one` and `two`, and the user marked `two` and pressed Alt+Enter
- **WHEN** the user presses Ctrl+T
- **THEN** the title of the modal is `Search`, the view shows the rows of `one` and `two` with the row of `two` selected, and the bottom row of the frame holds no `marked`

#### Scenario: Only an empty line is left
- **GIVEN** the world `alpha/aria` has the header `replay starts`, and the review step shows the line `one` and an empty line
- **WHEN** the user presses Ctrl+T on the row of `one`
- **THEN** the title of the modal is `Quote`, and the top row of the frame holds `0 lines` and `0 sends`
- **AND** after Enter, no text goes to `alpha/aria`, and a warning line holds `no line to send`

#### Scenario: The last line with a header and a footer
- **GIVEN** the world `alpha/aria` has a header and a footer, and the review step shows them and the one line `one`
- **WHEN** the user presses Ctrl+T on the row of `one`
- **THEN** the title of the modal is `Search`, and the bottom row of the frame holds no `marked`

### Requirement: The review step shows the header and the footer
The review step SHALL show the header of the world in a row above the marked lines, and the footer in a row below them, each with its whole text, with its wrap and in the style of `modal-filter`. With an empty text, it SHALL show no row for it. A header or a footer that the user dropped SHALL stay out of the quote until the review step opens again.

#### Scenario: A header and a footer
- **GIVEN** the world `alpha/aria` has the header `replay starts` and the footer `replay ends`, and the user marked the lines `one` and `two`
- **WHEN** the user presses Alt+Enter
- **THEN** the view shows the rows `replay starts`, `one`, `two` and `replay ends` from top to bottom
- **AND** the rows of `replay starts` and `replay ends` have the style of `modal-filter`, and the row of `two` does not

#### Scenario: A long header
- **GIVEN** the client runs on a screen of 80 columns and 24 rows, the world `alpha/aria` has a header of 256 letters `h`, and the user marked the line `one`
- **WHEN** the user presses Alt+Enter
- **THEN** the rows above the row of `one` hold the 256 letters and no `…`, and each of them has the style of `modal-filter`
- **AND** the row of `one` is selected

#### Scenario: Only a footer
- **GIVEN** the world `alpha/aria` has the footer `replay ends` and no header, and the user marked the line `one`
- **WHEN** the user presses Alt+Enter
- **THEN** the view shows the rows `one` and `replay ends`, and no other row

#### Scenario: A quote with no header
- **GIVEN** the world `alpha/aria` has the header `replay starts`, and the review step shows it and the line `one`
- **WHEN** the user presses Up, then Ctrl+T, and then Enter
- **THEN** the one text that goes to `alpha/aria` holds `one`

#### Scenario: A dropped header comes back
- **GIVEN** the user dropped the header `replay starts` in the review step
- **WHEN** the user presses Esc, and then Alt+Enter
- **THEN** the view shows the row `replay starts` again
