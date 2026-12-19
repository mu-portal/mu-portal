# Spec Delta

## ADDED Requirements

### Requirement: The entry quote opens the search view on the IC lines
WHEN the user runs the entry `quote`, the client SHALL open the search view for the world in focus, with the kinds `IC lines` and no marked line. The entry SHALL run as a command with an optional text, and the list of commands SHALL hold it. The search text SHALL be the text of the command, or empty. The entry SHALL be in the group `Scroll`. IF no world has the focus, THEN `quote` SHALL open no view, and the client SHALL show a warning.

#### Scenario: The command opens the view
- **GIVEN** `global.toml` has the rule `pages` with `pattern = '^Bob pages'` and `stream = "pages"`, and the client runs with the fake world `alpha/aria` in focus
- **AND** the journal holds the lines `Bob pages: hi` and `Bob waves.` of the game for `alpha/aria`
- **WHEN** the user types `/quote` and presses Enter
- **THEN** a modal with the title `Search` shows, and the top row of its frame holds `alpha/aria` and `IC lines`
- **AND** the list shows the row of `Bob waves.` and no row of `Bob pages: hi`

#### Scenario: The quote command gives the text
- **GIVEN** the journal holds the lines `a dragon` and `a cave` of the game for `alpha/aria`, which has the focus
- **WHEN** the user types `/quote dragon` and presses Enter
- **THEN** the search row holds `> dragon`, and the list shows only the row of `a dragon`

#### Scenario: No world has the focus
- **GIVEN** the client runs with no world
- **WHEN** the user types `/quote` and presses Enter
- **THEN** no modal shows, and a warning line holds `quote needs a world in focus`

### Requirement: A key marks a line of the game
WHEN the user runs `search-mark` on a selected line, in the list or in the view of the lines around a line, the client SHALL mark that line, or remove its mark if it has one. Only a line of the game of the world in focus SHALL take a mark. IF the selected line is a sent line or a line of another world, THEN `search-mark` SHALL mark nothing, and the client SHALL show a warning.

#### Scenario: A mark and its removal
- **GIVEN** the search view shows the rows of `one`, `two` and `three` of the game for `alpha/aria`, which has the focus, with the row of `three` selected
- **WHEN** the user presses Ctrl+T, then Up, then Ctrl+T, then Ctrl+T again
- **THEN** after the second Ctrl+T the bottom row of the frame holds `2 marked`
- **AND** after the third Ctrl+T it holds `1 marked`

#### Scenario: A mark on a sent line
- **GIVEN** `alpha/aria` has the focus, and the search view shows the sent line `> wave bob` selected
- **WHEN** the user presses Ctrl+T
- **THEN** a warning line holds `only a game line of alpha/aria can be marked`, and the bottom row of the frame holds no `marked`

#### Scenario: A mark on a line of another world
- **GIVEN** `alpha/aria` has the focus, and the search view shows the line `two dragons` of `beta/bryn` selected, with all worlds
- **WHEN** the user presses Ctrl+T
- **THEN** a warning line holds `only a game line of alpha/aria can be marked`

#### Scenario: A mark in the lines around a line
- **GIVEN** the user opened the lines around `a dragon` of the game for `alpha/aria`, which has the focus
- **WHEN** the user presses Ctrl+T, and then Esc
- **THEN** the bottom row of the frame holds `1 marked`, and the row of `a dragon` in the list has the style of `modal-marked`

### Requirement: A key starts a range and keeps it
WHEN the user runs `search-range` on a selected line with no open range, the client SHALL open a range that starts at that line. WHILE a range is open, each line from its start to the selected line that can take a mark SHALL show as marked. WHEN the user runs `search-range` with an open range, the client SHALL give each of these lines a mark and close the range. WHILE a range is open, `search-mark` SHALL do nothing.

#### Scenario: A range that grows and shrinks
- **GIVEN** the search view shows the rows of `t1` to `t9` of the game for `alpha/aria`, which has the focus, with the row of `t9` selected
- **WHEN** the user presses Ctrl+R, then Up four times, then Down
- **THEN** after the four Up the bottom row of the frame holds `5 marked`, and the rows of `t5` to `t9` have the style of `modal-marked`
- **AND** after Down it holds `4 marked`, and the row of `t5` has no such style

#### Scenario: A range upward and downward of its start
- **GIVEN** the search view shows the rows of `t1` to `t9`, with the row of `t5` selected
- **WHEN** the user presses Ctrl+R, then Down two times
- **THEN** the bottom row of the frame holds `3 marked`, and the rows of `t5` to `t7` have the style of `modal-marked`

#### Scenario: A kept range
- **GIVEN** the user opened a range at `t9` and moved the selection to `t5`
- **WHEN** the user presses Ctrl+R, then Up two times, then Ctrl+T
- **THEN** the bottom row of the frame holds `6 marked`, and the row of `t4` has no style of `modal-marked`

#### Scenario: A range over sent lines
- **GIVEN** `alpha/aria` has the focus, and the search view shows the rows `one`, `> look` and `two` with all lines, with the row of `two` selected
- **WHEN** the user presses Ctrl+R, then Up two times
- **THEN** the bottom row of the frame holds `2 marked`, and the row of `> look` has no style of `modal-marked`

#### Scenario: A mark key in an open range
- **GIVEN** the user opened a range at `t9` and moved the selection to `t8`
- **WHEN** the user presses Ctrl+T
- **THEN** the bottom row of the frame still holds `2 marked`

### Requirement: A change of the lines keeps an open range as marks
WHEN the search text, the kinds or the scope change while a range is open, the client SHALL first give each line of the range a mark and close the range. WHEN the user runs `modal-run` in the list or `search-quote` while a range is open, the client SHALL do the same.

#### Scenario: Typed text during a range
- **GIVEN** the user opened a range at `t9` and moved the selection to `t7`
- **WHEN** the user types `x`, then presses Backspace, then Up
- **THEN** the bottom row of the frame holds `3 marked` after each of the three keys

### Requirement: The marks stay until the view closes
The client SHALL keep each mark while the search view is open, also for a line that the list no longer shows. WHEN the search view closes, the client SHALL drop each mark. The pane of the world SHALL show no mark.

#### Scenario: Another search text
- **GIVEN** the search view shows the rows of `a dragon` and `a cave` of the game for `alpha/aria`, and the user marked the row of `a cave`
- **WHEN** the user types `dragon`
- **THEN** the list shows only the row of `a dragon`, and the bottom row of the frame holds `1 marked`
- **AND** after the user erases the text, the row of `a cave` has the style of `modal-marked`

#### Scenario: A new view has no mark
- **GIVEN** the user marked a row, and pressed Esc
- **WHEN** the user presses Ctrl+F
- **THEN** the bottom row of the frame holds no `marked`, and no row has the style of `modal-marked`

### Requirement: The frame counts the marked lines
WHILE at least one line is marked or in an open range, the bottom row of the frame SHALL hold the count of these lines and `marked`, after the reach of the search. A line that is marked and in the open range SHALL count one time. With no such line, the bottom row SHALL hold no `marked`.

#### Scenario: A marked line in a range
- **GIVEN** the search view shows the rows of `t1` to `t9`, and the user marked the row of `t8`
- **WHEN** the user selects the row of `t9`, presses Ctrl+R, and then Up two times
- **THEN** the bottom row of the frame holds `3 marked`

### Requirement: A quote holds at most 1000 marked lines
IF a run of `search-mark`, a second `search-range` or `search-quote` gives more than 1000 marked lines, THEN it SHALL do nothing, and the client SHALL show a warning. An open range SHALL stay open. WHILE a range is open in the view of the lines around a line, the view SHALL ask for more lines only while it holds at most 900 lines, so that no line of the range leaves the view.

#### Scenario: The line 1001
- **GIVEN** the journal holds 1200 lines of the game for `alpha/aria`, and the user marked 1000 of them with a range
- **WHEN** the user selects a line with no mark and presses Ctrl+T
- **THEN** a warning line holds `a quote holds at most 1000 lines`, and the bottom row of the frame holds `1000 marked`

#### Scenario: A range past 1000 lines
- **GIVEN** the journal holds the lines `alpha 1` to `alpha 600` and `beta 1` to `beta 500` of the game of `alpha/aria`
- **AND** the user searched for `alpha` and marked its 600 lines with a range, and then searched for `beta` and opened a range over its 500 lines
- **WHEN** the user presses Ctrl+R
- **THEN** a warning line holds `a quote holds at most 1000 lines`
- **AND** the range is still open: after Esc, the bottom row of the frame holds `600 marked`

#### Scenario: The review key with a range past 1000 lines
- **GIVEN** the marks and the open range of the scenario "A range past 1000 lines"
- **WHEN** the user presses Alt+Enter
- **THEN** a warning line holds `a quote holds at most 1000 lines`, and the view still shows the list
- **AND** after Esc, the bottom row of the frame holds `600 marked`

#### Scenario: A range of the size of the view
- **GIVEN** the journal holds 1200 lines of the game for `alpha/aria`, and the user opened the lines around the newest one
- **WHEN** the user presses Ctrl+R, and then Home until the selection does not move
- **THEN** the bottom row of the frame holds a count of at most 1000 with `marked`, and the newest line still has the style of `modal-marked`

### Requirement: The IC lines show alone around a line
WHILE the kinds are `IC lines`, the view of the lines around a line SHALL show only the IC lines of the world, in the order of the journal, and the top row of its frame SHALL also hold `IC lines`. It SHALL read older and newer IC lines by the rules of that view.

#### Scenario: A page between two poses
- **GIVEN** `global.toml` has the rule `pages` with `pattern = '^Bob pages'` and `stream = "pages"`, and `alpha/aria` has the focus
- **AND** the journal holds the lines `one`, `Bob pages: hi` and `two` of the game for `alpha/aria`, and then the sent line `look`
- **WHEN** the user types `/quote`, presses Enter, selects the row of `two` and presses Enter
- **THEN** the view shows the rows `one` and `two` and no other row, and the top row of the frame holds `IC lines`

#### Scenario: A range in that view
- **GIVEN** the same lines, and the user opened the IC lines around `two`
- **WHEN** the user presses Ctrl+R, then Up, then Alt+Enter
- **THEN** the review step shows the rows `one` and `two`, and no row of `Bob pages: hi`

### Requirement: A key opens the review step
WHEN the user runs `search-quote` with at least one marked line, the search view SHALL show the review step. The review step SHALL show each marked line and no other line, with the oldest at the top, each with its whole text, with its wrap and with no color of the game. IF no line is marked, THEN `search-quote` SHALL do nothing, and the client SHALL show a warning.

#### Scenario: The marked lines in the order of the journal
- **GIVEN** the search view shows the rows of `one`, `two` and `three` of the game for `alpha/aria`, and the user marked `three` and then `one`
- **WHEN** the user presses Alt+Enter
- **THEN** the view shows the rows `one` and `three` from top to bottom, and no row of `two`
- **AND** the view shows no row with a time

#### Scenario: A long line with a color
- **GIVEN** the client runs on a screen of 80 columns and 24 rows, and the journal holds one line of the game for `alpha/aria` with the code for red, 100 letters `a` and then ` lantern`, which the user marked
- **WHEN** the user presses Alt+Enter
- **THEN** the view shows that line in 2 rows, no row holds `…`, and no cell of the line has the red of the theme

#### Scenario: No marked line
- **GIVEN** the search view is open with no marked line
- **WHEN** the user presses Alt+Enter
- **THEN** a warning line holds `no line is marked`, and the list shows the same rows as before

### Requirement: The review step names what goes to the game
The top row of the frame of the review step SHALL hold `Quote`, the id of the world, the count of the lines that go, the count of the sends, and the wait in milliseconds. The counts SHALL be those that the core gives for the marked lines and the prefix of the review step. One line SHALL show as `1 line`, and one send as `1 send`.

#### Scenario: Two groups
- **GIVEN** `global.toml` sets `quote.prefix = "@emit "`, `quote.max_bytes = 20` and `quote.wait_ms = 500`, and the user marked the lines `aaaa`, `bbbb` and `cccc` of the fake world `alpha/aria`
- **WHEN** the user presses Alt+Enter
- **THEN** the top row of the frame holds `Quote`, `alpha/aria`, `3 lines`, `2 sends` and `wait 500 ms`

#### Scenario: One line
- **GIVEN** the fake world `alpha/aria` has no quote value, and the user marked the line `one`
- **WHEN** the user presses Alt+Enter
- **THEN** the top row of the frame holds `1 line`, `1 send` and `wait 1000 ms`

### Requirement: The review step edits the prefix
The last row inside the frame of the review step SHALL hold `> ` and the prefix. With an empty prefix it SHALL show `no prefix` in the style of `modal-filter`. The prefix SHALL start as the prefix of the world. Typed text and a paste SHALL add to the prefix, and `modal-erase` SHALL remove its last character. The prefix SHALL take no control character and at most 64 characters. The counts of the top row SHALL follow each change. The client SHALL keep the prefix until the search view closes.

#### Scenario: The prefix of the world
- **GIVEN** `global.toml` sets `quote.prefix = "@emit "`, and the user marked a line of the fake world `alpha/aria`
- **WHEN** the user presses Alt+Enter
- **THEN** the last row inside the frame holds `> @emit`

#### Scenario: An empty prefix
- **GIVEN** the fake world `alpha/aria` has no quote value, and the user marked a line
- **WHEN** the user presses Alt+Enter
- **THEN** the last row inside the frame shows `no prefix`

#### Scenario: A typed prefix changes the counts
- **GIVEN** `global.toml` sets `quote.max_bytes = 10`, and the user marked the lines `aaaa` and `bbbb` of the fake world `alpha/aria` and pressed Alt+Enter, and the top row of the frame holds `1 send`
- **WHEN** the user types `say `
- **THEN** the last row inside the frame holds `> say`, and the top row of the frame holds `2 sends`

#### Scenario: The limit of the prefix
- **GIVEN** the review step is open with an empty prefix
- **WHEN** the user types 70 letters `a`
- **THEN** the last row inside the frame holds 64 letters `a`

#### Scenario: The prefix stays after a step back
- **GIVEN** the review step is open, and the user typed `say `
- **WHEN** the user presses Esc, and then Alt+Enter
- **THEN** the last row inside the frame holds `> say`

### Requirement: Enter in the review step sends the quote
WHEN the user runs `modal-run` in the review step, the client SHALL give the core the quote: the world in focus, the marked lines and the prefix. IF the core took the quote, THEN the client SHALL close the search view. IF the core did not take it, THEN the review step SHALL stay open with its lines and its prefix. In the review step, `search-mark`, `search-range`, `search-kinds`, `search-worlds` and `search-quote` SHALL do nothing.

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
- **WHEN** the user presses Ctrl+T, Ctrl+R, Tab, Ctrl+A and Alt+Enter
- **THEN** the view shows the same rows and the same top row of the frame as before

### Requirement: The review step moves with the selection
WHEN the review step opens, its oldest line SHALL be selected. The move entries SHALL move the selection as they do in the view of the lines around a line. The review step SHALL read no line from the journal.

#### Scenario: Down and Up
- **GIVEN** the review step shows the rows `one`, `two` and `three`
- **WHEN** the user presses Down two times, and then Up
- **THEN** the row of `two` is selected

### Requirement: Esc drops an open range and leaves the review step
WHEN the user runs `modal-close` with an open range, the client SHALL close the range, give its lines no mark, and change nothing else. WHEN the user runs `modal-close` in the review step, the client SHALL show again the list or the lines around a line where `search-quote` ran, with the same marks.

#### Scenario: Esc drops an open range
- **GIVEN** the search view shows the rows of `t1` to `t9`, the user marked the row of `t1`, opened a range at `t9` and moved the selection to `t7`
- **WHEN** the user presses Esc
- **THEN** the search view is still open with the row of `t7` selected, and the bottom row of the frame holds `1 marked`
- **AND** after a second Esc no modal shows

#### Scenario: Esc in the review step
- **GIVEN** the user opened the lines around `a dragon`, marked that line, and pressed Alt+Enter
- **WHEN** the user presses Esc
- **THEN** the view shows the lines around `a dragon` again, and the bottom row of the frame holds `1 marked`

### Requirement: The marks have modal entries
The entries `search-mark`, `search-range` and `search-quote` SHALL be modal entries in the group `Modal`. The table `[keys.modal]` SHALL take each of them as the entry of a key. By default, the modal context SHALL bind Ctrl+T to `search-mark`, Ctrl+R to `search-range`, and Alt+Enter and Ctrl+Enter to `search-quote`. In a modal other than the search view, and with no selected line, each of them SHALL do nothing.

#### Scenario: Another key for the mark
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"f3" = "search-mark"`, and the search view shows a line of the game for `alpha/aria` selected
- **WHEN** the user presses F3
- **THEN** the bottom row of the frame holds `1 marked`

#### Scenario: The keys in the list of commands
- **GIVEN** the list of commands is open
- **WHEN** the user presses Ctrl+T, Ctrl+R and Alt+Enter
- **THEN** the list of commands shows the same rows and the same selection as before

#### Scenario: No selected line
- **GIVEN** the search view is open with the text `zzzz`, and its list shows no row
- **WHEN** the user presses Ctrl+T and Ctrl+R
- **THEN** no warning line shows, and the bottom row of the frame holds no `marked`

#### Scenario: A mark entry is no command
- **WHEN** the user types `/search-mark` and presses Enter
- **THEN** the screen shows a warning line, and the editor holds `/search-mark`

## MODIFIED Requirements

### Requirement: The top row of the frame names the scope and the kinds
The top row of the frame SHALL hold the title `Search`, the scope and the kinds. The scope SHALL be the id of the world, or `all worlds`. The kinds SHALL be `all lines`, `game lines`, `IC lines` or `sent lines`.

#### Scenario: The scope and the kinds
- **GIVEN** the client runs with the fake world `alpha/aria` in focus
- **WHEN** the user presses Ctrl+F
- **THEN** the top row of the frame holds `Search`, `alpha/aria` and `all lines`

### Requirement: A key cycles the kinds of line
WHEN the user runs `search-kinds` in the list of the search view, the kinds SHALL change from all lines to the lines of the game, then to the IC lines, then to the sent lines, then to all lines again. The client SHALL search again with the same text. By default, the modal context SHALL bind Tab to `search-kinds`. In another modal, and in the view of the lines around a line, `search-kinds` SHALL do nothing.

#### Scenario: Three steps
- **GIVEN** `global.toml` has the rule `pages` with `pattern = '^Bob pages'` and `stream = "pages"`, and the fake world `alpha/aria` has the focus
- **AND** the journal holds the lines `Bob waves.` and `Bob pages: hi` of the game and the sent line `wave bob` for `alpha/aria`, and the search view is open with the text `bob`
- **WHEN** the user presses Tab three times
- **THEN** after the first Tab the top row of the frame holds `game lines`, and the list shows only `Bob waves.` and `Bob pages: hi`
- **AND** after the second Tab it holds `IC lines`, and the list shows only `Bob waves.`
- **AND** after the third Tab it holds `sent lines`, and the list shows only `> wave bob`

#### Scenario: The fourth step
- **GIVEN** the same lines, and the search view is open with the text `bob` and the kinds `sent lines`
- **WHEN** the user presses Tab
- **THEN** the top row of the frame holds `all lines`, and the list shows the three rows

#### Scenario: Tab in the list of commands
- **GIVEN** the list of commands is open
- **WHEN** the user presses Tab
- **THEN** the list of commands shows the same rows and the same selection as before

### Requirement: Enter shows a line among the lines around it
WHEN the user runs `modal-run` on a selected row of the list, the view SHALL show the lines of the world of that line, from the journal, with that line selected. It SHALL show the lines of the game and the sent lines, or only IC lines for the kinds `IC lines`, in journal order, with the oldest at the top. The pane of the world SHALL NOT scroll. IF no row is selected, THEN `modal-run` SHALL do nothing. IF the server no longer has the world of the selected line, THEN `modal-run` SHALL do nothing.

#### Scenario: The lines around a line
- **GIVEN** the client runs in the time zone UTC, and the journal holds the lines `one`, `a dragon` and `three` of the game for `alpha/aria`, in this order
- **AND** the line `a dragon` has the time 2026-11-29 21:14 UTC, and the search view is open with the text `dragon`
- **WHEN** the user presses Enter
- **THEN** the view shows the rows `one`, `a dragon` and `three` from top to bottom, and the row of `a dragon` is selected
- **AND** the top row of the frame holds `alpha/aria` and `2026-11-29 21:14`

#### Scenario: A line of another world
- **GIVEN** `alpha/aria` has the focus, the journal holds the lines `two dragons` and `a cave` for `beta/bryn`, and the search view shows `two dragons` with all worlds
- **WHEN** the user selects the row of `two dragons` and presses Enter
- **THEN** the view shows the rows `two dragons` and `a cave`, and the top row of the frame holds `beta/bryn`

#### Scenario: A line of a world that the server no longer has
- **GIVEN** the journal holds the lines `two dragons` and `a cave` for `beta/bryn`, and the search view shows them with all worlds
- **AND** the server no longer lists `beta/bryn`
- **WHEN** the user selects the row of `two dragons` and presses Enter
- **THEN** the server gets no call, and the view still shows the 2 rows of the search

#### Scenario: The pane stays
- **GIVEN** the output pane of `alpha/aria` shows its newest line `three`, and the search view is open
- **WHEN** the user presses Enter on a row, and then Esc two times
- **THEN** the output pane shows the same rows as before the search

#### Scenario: The sent lines show with the game lines
- **GIVEN** the journal holds the line `one` of the game, the sent line `look` and the line `two` of the game for `alpha/aria`, and the search view is open with the kinds `game lines`
- **WHEN** the user selects the row of `two` and presses Enter
- **THEN** the view shows the rows `one`, `> look` and `two` from top to bottom

### Requirement: Esc goes back and then closes
WHEN the user runs `modal-close` in the view of the lines around a line with no open range, the client SHALL show the list of the search again, with the same search text, the same rows and the same selection. WHEN the user runs `modal-close` in the list with no open range, the client SHALL close the search view. The editor SHALL keep its text and its cursor. The next `search` SHALL start with no memory of the search before it.

#### Scenario: Back to the list
- **GIVEN** the search view shows the rows of `t1`, `t2` and `t3` with the text `t`, the row of `t2` is selected, and the user pressed Enter
- **WHEN** the user presses Esc
- **THEN** the search row holds `> t`, and the row of `t2` is selected

#### Scenario: A second Esc
- **GIVEN** the editor holds `draft`, and the user pressed Ctrl+F, typed `t`, and pressed Enter and Esc
- **WHEN** the user presses Esc
- **THEN** no modal shows, and the editor holds `draft`

#### Scenario: A new search starts empty
- **GIVEN** the user pressed Ctrl+F, typed `dragon`, pressed Tab, and pressed Esc
- **WHEN** the user presses Ctrl+F
- **THEN** the search row shows `type to filter`, and the top row of the frame holds `all lines`
