# Spec Delta

## ADDED Requirements

### Requirement: The search view shows the lines of one world
The search view SHALL show lines of the journal of one world, in the order of the journal, with the oldest at the top. It SHALL show each line of the kinds of the view, also a line that does not match the search text. Each line SHALL show as the output pane shows it, with the colors of the game and with its wrap. The pane of the world SHALL NOT scroll.

#### Scenario: The lines between two matches
- **GIVEN** the journal holds the lines `a dragon`, `two` and `a drake` of the game for `alpha/aria`, which has the focus
- **WHEN** the user presses Ctrl+F and types `dra`
- **THEN** the view shows the rows `a dragon`, `two` and `a drake` from top to bottom

#### Scenario: The colors of the game
- **GIVEN** the client runs with the built-in theme, and the journal holds a line of the game for `alpha/aria` with the code for red and the text `a dragon`
- **WHEN** the user presses Ctrl+F
- **THEN** the cells of `a dragon` have the red of the theme

#### Scenario: A long line wraps
- **GIVEN** the client runs on a screen of 80 columns and 24 rows, and the journal holds one line of the game for `alpha/aria` with 100 letters `a` and then ` lantern`
- **WHEN** the user presses Ctrl+F
- **THEN** the view shows that line in 2 rows, and no row holds `…`

#### Scenario: The sent lines show with the game lines
- **GIVEN** the journal holds the line `one` of the game, the sent line `look` and the line `two` of the game for `alpha/aria`
- **WHEN** the user presses Ctrl+F
- **THEN** the view shows the rows `one`, `> look` and `two` from top to bottom

#### Scenario: The pane stays
- **GIVEN** the journal holds 300 lines of the game for `alpha/aria`, and the output pane shows its newest line
- **WHEN** the user presses Ctrl+F, then Home, then Esc
- **THEN** the output pane shows the same rows as before the search

### Requirement: A view with no line says why
WHILE the view reads its first lines, it SHALL show the one row `loading`, with no selection. IF the world has no line of the kinds of the view, THEN the view SHALL show the one row `no line`, with no selection.

#### Scenario: A world with no sent line
- **GIVEN** the journal holds the line `one` of the game for `alpha/aria`, and no sent line
- **WHEN** the user presses Ctrl+F and then Tab three times
- **THEN** the top row of the frame holds `sent lines`, and the view shows the one row `no line`

#### Scenario: A read that still runs
- **GIVEN** the search view is open, and the server did not answer the first call yet
- **WHEN** the client draws the screen
- **THEN** the view shows the one row `loading`

### Requirement: Typed text finds while the user types
WHEN the search text changes to a text that is not empty, the view SHALL select the newest line that matches the text and that is not newer than the selected line, with no key to start it. It SHALL read the journal for a line that it does not hold. IF no such line exists, THEN the selection SHALL stay. A line matches by the rule of the capability `text-match`.

#### Scenario: Each character moves the selection
- **GIVEN** the journal holds the lines `a dragon`, `a drake` and `three` of the game for `alpha/aria`, which has the focus, and the search view is open
- **WHEN** the user types `dra`, and then `g`
- **THEN** after `dra` the row of `a drake` is selected
- **AND** after `g` the row of `a dragon` is selected, and the view still shows the three rows

#### Scenario: Backspace keeps the selection
- **GIVEN** the same lines, and the search view is open with the text `drag` and the row of `a dragon` selected
- **WHEN** the user presses Backspace
- **THEN** the search row holds `> dra`, and the row of `a dragon` is still selected

#### Scenario: No line matches
- **GIVEN** the journal holds the lines `one` and `two` of the game for `alpha/aria`, and the search view is open
- **WHEN** the user types `zzzz`
- **THEN** the row of `two` is still selected, and the bottom row of the frame holds `no older match`

#### Scenario: A match far before the loaded lines
- **GIVEN** the journal holds the line `a dragon` and then the lines `t1` to `t500` of the game for `alpha/aria`, and the search view is open
- **WHEN** the user types `dragon`
- **THEN** after the answer of the server, the row of `a dragon` is selected, and the view shows the row of `t1` below it

#### Scenario: The selected line matches
- **GIVEN** the journal holds the lines `a dragon` and `two dragons` of the game for `alpha/aria`, and the search view is open
- **WHEN** the user types `dragon`
- **THEN** the row of `two dragons` is selected

### Requirement: The keys go to the next match
WHEN the user runs `search-older` or `modal-run` with a search text, the view SHALL select the newest line that matches and that is older than the selected line. WHEN the user runs `search-newer`, it SHALL select the oldest line that matches and that is newer than the selected line. IF no such line exists, THEN the selection SHALL stay. With an empty search text, these entries SHALL do nothing.

#### Scenario: Enter goes to the older match
- **GIVEN** the journal holds the lines `a dragon`, `two`, `a drake` and `four` of the game for `alpha/aria`, and the search view is open with the text `dra` and the row of `a drake` selected
- **WHEN** the user presses Enter
- **THEN** the row of `a dragon` is selected

#### Scenario: Ctrl+P and Ctrl+N
- **GIVEN** the same lines, and the search view is open with the text `dra` and the row of `a drake` selected
- **WHEN** the user presses Ctrl+P, and then Ctrl+N
- **THEN** after Ctrl+P the row of `a dragon` is selected, and after Ctrl+N the row of `a drake`

#### Scenario: Enter with an empty search text
- **GIVEN** the same lines, and the search view is open with an empty search text and the row of `four` selected
- **WHEN** the user presses Enter, Ctrl+P and Ctrl+N
- **THEN** the row of `four` is still selected, and the bottom row of the frame holds no `match`
- **AND** the server gets no call

### Requirement: The bottom row of the frame shows the state of a find
WHILE a find runs, the bottom row of the frame SHALL hold `searching`. IF a find gives no line, THEN the bottom row SHALL hold `no older match` for a find toward older lines, or `no newer match` for a find toward newer lines. A find is a change of the search text or a run of `search-older`, `search-newer` or `modal-run`. The note SHALL stay until the next find, the next change of the kinds or the next move of the selection. The bottom row SHALL hold no count of the lines of the view.

#### Scenario: A find that still runs
- **GIVEN** the search view is open with the text `dra`, and the server did not answer the call of a find yet
- **WHEN** the client draws the screen
- **THEN** the bottom row of the frame holds `searching`

#### Scenario: No older match
- **GIVEN** the same lines, and the search view is open with the text `dra` and the row of `a dragon` selected
- **WHEN** the user presses Enter
- **THEN** the row of `a dragon` is still selected, and the bottom row of the frame holds `no older match`

#### Scenario: No newer match
- **GIVEN** the same lines, and the search view is open with the text `dra` and the row of `a drake` selected
- **WHEN** the user presses Ctrl+N
- **THEN** the row of `a drake` is still selected, and the bottom row of the frame holds `no newer match`

#### Scenario: A move clears the note
- **GIVEN** the bottom row of the frame holds `no older match`
- **WHEN** the user presses Down
- **THEN** the bottom row of the frame holds no `match`

### Requirement: The matched characters show in each line
WHILE the search text is not empty, the matched characters of each line that the view shows SHALL be in the style of `modal-match`, also in a line that is not selected. The other characters of the line SHALL keep the colors of the game. With an empty search text, no character SHALL have that style.

#### Scenario: The matched characters
- **GIVEN** the client runs with the built-in theme, and the journal holds the line `The dragon enters the cave.` of the game for `alpha/aria`
- **WHEN** the user presses Ctrl+F and types `drag cav`
- **THEN** the cells of `drag` and of `cav` in that line have the color `#61afef` and bold
- **AND** the cells of `on enters the ` do not have that color

#### Scenario: A match in a line that is not selected
- **GIVEN** the client runs with the built-in theme, the journal holds the lines `a dragon` and `two dragons` of the game for `alpha/aria`, and the search view is open
- **WHEN** the user types `dragon`
- **THEN** the cells of `dragon` in both rows have the color `#61afef`

#### Scenario: An erased search text
- **GIVEN** the client runs with the built-in theme, and the search view shows the line `a dragon` with the text `dragon`
- **WHEN** the user erases the search text
- **THEN** no cell of `a dragon` has the color `#61afef`

### Requirement: The top row of the frame names the world, the kinds and the time
The top row of the frame SHALL hold the title `Search`, the id of the world, the kinds, and the date and the time of the selected line. The kinds SHALL be `all lines`, `game lines`, `IC lines` or `sent lines`. The date and the time SHALL be in the time zone of the system of the client, as `YYYY-MM-DD HH:MM`. With no selected line, the top row SHALL hold no date.

#### Scenario: The world and the kinds
- **GIVEN** the client runs with the fake world `alpha/aria` in focus
- **WHEN** the user presses Ctrl+F
- **THEN** the top row of the frame holds `Search`, `alpha/aria` and `all lines`

#### Scenario: The time of a line
- **GIVEN** the client runs in a time zone that is 5 hours behind UTC, and the journal holds one line of the game for `alpha/aria` with the time 2026-11-30 02:14 UTC
- **WHEN** the user presses Ctrl+F
- **THEN** the top row of the frame holds `2026-11-29 21:14`

#### Scenario: The date follows the selection
- **GIVEN** the client runs in the time zone UTC, and the journal holds two lines of the game for `alpha/aria`, with the times 2026-11-28 09:30 UTC and 2026-11-29 21:14 UTC
- **WHEN** the user presses Ctrl+F, and then Up
- **THEN** the top row of the frame holds `2026-11-29 21:14` first, and `2026-11-28 09:30` after Up

### Requirement: The keys move the selection
In the search view, `modal-up` and `modal-down` SHALL move the selection by one line. The other move entries SHALL move it as they move the selection of the entry view. A move SHALL stop at the oldest and at the newest line of the journal.

#### Scenario: Up and Down
- **GIVEN** the journal holds the lines `one`, `two` and `three` of the game for `alpha/aria`, and the user pressed Ctrl+F
- **WHEN** the user presses Up two times and then Down
- **THEN** the row of `two` is selected

#### Scenario: A line of two rows
- **GIVEN** the client runs on a screen of 80 columns and 24 rows, the journal holds the line `one` and then a line of 100 letters `a` of the game for `alpha/aria`, and the user pressed Ctrl+F
- **WHEN** the user presses Up
- **THEN** the row of `one` is selected

### Requirement: Esc closes the search view
WHEN the user runs `modal-close` in the search view, with no open range and outside the review step, the client SHALL close the search view. The editor SHALL keep its text and its cursor. The next `search` or `quote` SHALL start with no memory of the view before it.

#### Scenario: One Esc
- **GIVEN** the editor holds `draft`, and the user pressed Ctrl+F, typed `t`, and pressed Enter
- **WHEN** the user presses Esc
- **THEN** no modal shows, and the editor holds `draft`

#### Scenario: A new search starts empty
- **GIVEN** the user pressed Ctrl+F, typed `dragon`, pressed Tab, and pressed Esc
- **WHEN** the user presses Ctrl+F
- **THEN** the search row shows `type to find`, and the top row of the frame holds `all lines`

### Requirement: The search view closes with its world and its journal
The search view SHALL NOT add a line that the journal gets while the view is open, until the user moves down from the newest line of the view. WHEN the focus moves to another world or to none, the client SHALL close the search view. WHEN the server gives the client a new journal, the client SHALL close the search view.

#### Scenario: A new line does not come into the view
- **GIVEN** the search view of `alpha/aria` shows the rows of `one` and `two`
- **WHEN** the game of `alpha/aria` sends the line `three`
- **THEN** the view still shows the two rows, and no row of `three`

#### Scenario: The world leaves the list
- **GIVEN** the search view is open for `alpha/aria`, and the client also shows `beta/bryn`
- **WHEN** `alpha/aria` leaves the list of the worlds
- **THEN** no modal shows, and `beta/bryn` has the focus

#### Scenario: A new journal
- **GIVEN** the search view is open
- **WHEN** the stream of the server gives a first message with another journal id
- **THEN** no modal shows

### Requirement: The kinds and the finds have modal entries
The entries `search-kinds`, `search-older` and `search-newer` SHALL be modal entries in the group `Modal`. The table `[keys.modal]` SHALL take each of them as the entry of a key. A modal entry SHALL NOT run as a command. By default, the modal context SHALL bind Tab to `search-kinds`, Ctrl+P to `search-older` and Ctrl+N to `search-newer`. In a modal other than the search view, each of them SHALL do nothing.

#### Scenario: Another key for the kinds
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"f2" = "search-kinds"`, and the search view is open
- **WHEN** the user presses F2
- **THEN** the top row of the frame holds `game lines`

#### Scenario: Another key for the older match
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"f5" = "search-older"`, and the search view shows the rows of `a dragon` and `a drake` with the text `dra` and the row of `a drake` selected
- **WHEN** the user presses F5
- **THEN** the row of `a dragon` is selected

#### Scenario: A modal entry is no command
- **WHEN** the user types `/search-kinds` and presses Enter
- **THEN** the screen shows a warning line, and the editor holds `/search-kinds`

#### Scenario: The find keys in the list of commands
- **GIVEN** the list of commands is open
- **WHEN** the user presses Ctrl+P and Ctrl+N
- **THEN** the list of commands shows the same rows and the same selection as before

#### Scenario: A key of the panes in the view
- **GIVEN** the client runs with the built-in keys and the fake worlds `alpha/aria` and `beta/bryn`, and the search view is open for `alpha/aria`
- **WHEN** the user presses Ctrl+N
- **THEN** the search view is still open, and the top row of its frame holds `alpha/aria`

### Requirement: The entry search-worlds stays and does nothing
The entry `search-worlds` SHALL stay a modal entry in the group `Modal`, and `[keys.modal]` SHALL take it as the entry of a key. So a client layer from before this change stays good. The entry SHALL do nothing in each modal, and the modal context SHALL bind no key to it by default.

#### Scenario: A layer that binds the entry
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"ctrl+a" = "search-worlds"` and `"f2" = "search-kinds"`, and the search view is open for `alpha/aria`
- **WHEN** the user presses Ctrl+A, and then F2
- **THEN** after Ctrl+A the top row of the frame holds `alpha/aria` and `all lines`, and no warning line shows
- **AND** after F2 the top row of the frame holds `game lines`

#### Scenario: Ctrl+A with the built-in keys
- **GIVEN** the client runs with the built-in keys, and the search view is open for `alpha/aria` with the text `dra`
- **WHEN** the user presses Ctrl+A
- **THEN** the top row of the frame holds `alpha/aria`, and the search row holds `> dra`

### Requirement: The entry quote opens the search view on the IC lines
WHEN the user runs the entry `quote`, the client SHALL open the search view for the world in focus, with the kinds `IC lines` and no marked line. The entry SHALL run as a command with an optional text, and the list of commands SHALL hold it. The search text SHALL be the text of the command, or empty. The entry SHALL be in the group `Scroll`. IF no world has the focus, THEN `quote` SHALL open no view, and the client SHALL show a warning.

#### Scenario: The command opens the view
- **GIVEN** `global.toml` has the rule `pages` with `pattern = '^Bob pages'` and `stream = "pages"`, and the client runs with the fake world `alpha/aria` in focus
- **AND** the journal holds the lines `Bob pages: hi` and `Bob waves.` of the game for `alpha/aria`
- **WHEN** the user types `/quote` and presses Enter
- **THEN** a modal with the title `Search` shows, and the top row of its frame holds `alpha/aria` and `IC lines`
- **AND** the view shows the row of `Bob waves.` and no row of `Bob pages: hi`

#### Scenario: The quote command gives the text
- **GIVEN** the journal holds the lines `a dragon` and `a cave` of the game for `alpha/aria`, which has the focus
- **WHEN** the user types `/quote dragon` and presses Enter
- **THEN** the search row holds `> dragon`, the row of `a dragon` is selected, and the view also shows the row of `a cave`

#### Scenario: No world has the focus
- **GIVEN** the client runs with no world
- **WHEN** the user types `/quote` and presses Enter
- **THEN** no modal shows, and a warning line holds `quote needs a world in focus`

### Requirement: A key marks a line of the game
WHEN the user runs `search-mark` on a selected line, the client SHALL mark that line, or remove its mark if it has one. Only a line of the game SHALL take a mark. IF the selected line is a sent line, THEN `search-mark` SHALL mark nothing, and the client SHALL show a warning.

#### Scenario: A mark and its removal
- **GIVEN** the search view shows the rows of `one`, `two` and `three` of the game for `alpha/aria`, which has the focus, with the row of `three` selected
- **WHEN** the user presses Ctrl+T, then Up, then Ctrl+T, then Ctrl+T again
- **THEN** after the second Ctrl+T the bottom row of the frame holds `2 marked`
- **AND** after the third Ctrl+T it holds `1 marked`

#### Scenario: A mark on a sent line
- **GIVEN** `alpha/aria` has the focus, and the search view shows the sent line `> wave bob` selected
- **WHEN** the user presses Ctrl+T
- **THEN** a warning line holds `only a game line can be marked`, and the bottom row of the frame holds no `marked`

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

#### Scenario: A range in the IC lines
- **GIVEN** `global.toml` has the rule `pages` with `pattern = '^Bob pages'` and `stream = "pages"`, and `alpha/aria` has the focus
- **AND** the journal holds the lines `one`, `Bob pages: hi` and `two` of the game for `alpha/aria`, and then the sent line `look`
- **WHEN** the user types `/quote`, presses Enter, then Ctrl+R, then Up, then Alt+Enter
- **THEN** the review step shows the rows `one` and `two`, and no row of `Bob pages: hi`

### Requirement: A find or a change of the kinds keeps an open range as marks
WHEN the search text or the kinds change while a range is open, the client SHALL first give each line of the range a mark and close the range. WHEN the user runs `search-older`, `search-newer` or `modal-run` while a range is open, the client SHALL do the same. A move entry SHALL keep the range open. IF the range gives more than 1000 marked lines, THEN the client SHALL show the warning of that limit and change nothing else.

#### Scenario: Typed text during a range
- **GIVEN** the search view shows the rows of `t1` to `t9`, and the user opened a range at `t9` and moved the selection to `t7`
- **WHEN** the user types `t2`, then presses Backspace, then Up
- **THEN** the bottom row of the frame holds `3 marked` after each key, and the row of `t6` has no style of `modal-marked`

#### Scenario: A find key during a range
- **GIVEN** the search view shows the rows of `t1` to `t9` with the text `t1`, and the user opened a range at `t9` and moved the selection to `t7`
- **WHEN** the user presses Enter
- **THEN** the row of `t1` is selected, and the bottom row of the frame holds `3 marked`

#### Scenario: Tab during a range
- **GIVEN** the user opened a range at `t9` and moved the selection to `t7`
- **WHEN** the user presses Tab
- **THEN** the top row of the frame holds `game lines`, and the bottom row holds `3 marked`

#### Scenario: Typed text with a range past 1000 lines
- **GIVEN** the marks and the open range of the scenario "A range past 1000 lines"
- **WHEN** the user types `x`
- **THEN** a warning line holds `a quote holds at most 1000 lines`, and the search row shows `type to find`
- **AND** after Esc, the bottom row of the frame holds `600 marked`

### Requirement: The marks stay until the view closes
The client SHALL keep each mark while the search view is open, also for a line that the view no longer shows. A marked line that the view shows SHALL have the style of `modal-marked`. WHEN the search view closes, the client SHALL drop each mark. The pane of the world SHALL show no mark.

#### Scenario: Another kind and back
- **GIVEN** the search view shows the row of `a cave` of the game and the sent line `> look` for `alpha/aria`, and the user marked the row of `a cave`
- **WHEN** the user presses Tab three times
- **THEN** the top row of the frame holds `sent lines`, the view shows no row of `a cave`, and the bottom row of the frame holds `1 marked`
- **AND** after one more Tab, the row of `a cave` has the style of `modal-marked`

#### Scenario: A mark far from the selection
- **GIVEN** the journal holds the lines `t1` to `t1500` of the game for `alpha/aria`, and the user marked the row of `t1500`
- **WHEN** the user presses Home until the selection does not move, and then End until it does not move
- **THEN** the bottom row of the frame holds `1 marked` at each step, and at the end the row of `t1500` has the style of `modal-marked`

#### Scenario: A new view has no mark
- **GIVEN** the user marked a row, and pressed Esc
- **WHEN** the user presses Ctrl+F
- **THEN** the bottom row of the frame holds no `marked`, and no row has the style of `modal-marked`

### Requirement: The frame counts the marked lines
WHILE at least one line is marked or in an open range, the bottom row of the frame SHALL hold the count of these lines and `marked`. A line that is marked and in the open range SHALL count one time. With no such line, the bottom row SHALL hold no `marked`.

#### Scenario: A marked line in a range
- **GIVEN** the search view shows the rows of `t1` to `t9`, and the user marked the row of `t8`
- **WHEN** the user selects the row of `t9`, presses Ctrl+R, and then Up two times
- **THEN** the bottom row of the frame holds `3 marked`

### Requirement: A quote holds at most 1000 marked lines
IF a run of `search-mark`, a second `search-range` or `search-quote` gives more than 1000 marked lines, THEN it SHALL do nothing, and the client SHALL show a warning. An open range SHALL stay open. WHILE a range is open, the view SHALL ask for more lines only while the range holds at most 900 lines, so that no line of the range leaves the view.

#### Scenario: The line 1001
- **GIVEN** the journal holds 1200 lines of the game for `alpha/aria`, and the user marked 1000 of them with a range
- **WHEN** the user selects a line with no mark and presses Ctrl+T
- **THEN** a warning line holds `a quote holds at most 1000 lines`, and the bottom row of the frame holds `1000 marked`

#### Scenario: A range past 1000 lines
- **GIVEN** the journal holds the lines `t1` to `t1600` of the game for `alpha/aria`
- **AND** the user marked the lines `t1001` to `t1600` with a range, and then opened a range at `t1000` and moved the selection to `t501`
- **WHEN** the user presses Ctrl+R
- **THEN** a warning line holds `a quote holds at most 1000 lines`
- **AND** the range is still open: after Esc, the bottom row of the frame holds `600 marked`

#### Scenario: The review key with a range past 1000 lines
- **GIVEN** the marks and the open range of the scenario "A range past 1000 lines"
- **WHEN** the user presses Alt+Enter
- **THEN** a warning line holds `a quote holds at most 1000 lines`, and the view still shows the row of `t501`
- **AND** after Esc, the bottom row of the frame holds `600 marked`

#### Scenario: A range of the size of the view
- **GIVEN** the journal holds the lines `t1` to `t1200` of the game for `alpha/aria`, and the search view is open with the row of `t1200` selected
- **WHEN** the user presses Ctrl+R, and then Home until the selection does not move
- **THEN** the row of `t201` is selected, and the bottom row of the frame holds `1000 marked`

#### Scenario: A range of the size of the view toward newer lines
- **GIVEN** the journal holds the lines `t1` to `t1200` of the game for `alpha/aria`, the search view is open, and the user pressed Home until the selection did not move
- **WHEN** the user presses Ctrl+R, and then End until the selection does not move
- **THEN** the row of `t1000` is selected, and the bottom row of the frame holds `1000 marked`

### Requirement: A key opens the review step
WHEN the user runs `search-quote` with at least one marked line, the search view SHALL show the review step. The review step SHALL show each marked line and no other line, with the oldest at the top, each with its whole text, with its wrap and with no color of the game. IF no line is marked, THEN `search-quote` SHALL do nothing, and the client SHALL show a warning.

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
WHEN the user runs `modal-run` in the review step, the client SHALL give the core the quote: the world in focus, the marked lines and the prefix. IF the core took the quote, THEN the client SHALL close the search view. IF the core did not take it, THEN the review step SHALL stay open with its lines and its prefix. In the review step, `search-mark`, `search-range`, `search-kinds`, `search-older`, `search-newer` and `search-quote` SHALL do nothing.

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
- **WHEN** the user presses Ctrl+T, Ctrl+R, Tab, Ctrl+P, Ctrl+N and Alt+Enter
- **THEN** the view shows the same rows and the same top row of the frame as before

### Requirement: The review step moves with the selection
WHEN the review step opens, its oldest line SHALL be selected. The move entries SHALL move the selection as they do in the lines of the search view. The review step SHALL read no line from the journal.

#### Scenario: Down and Up
- **GIVEN** the review step shows the rows `one`, `two` and `three`
- **WHEN** the user presses Down two times, and then Up
- **THEN** the row of `two` is selected

### Requirement: Esc drops an open range and leaves the review step
WHEN the user runs `modal-close` with an open range, the client SHALL close the range, give its lines no mark, and change nothing else. WHEN the user runs `modal-close` in the review step, the client SHALL show the lines of the search view again, with the same marks, the same search text and the same selected line.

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
- **GIVEN** the world `alpha/aria` has no line, and the search view shows the one row `no line`
- **WHEN** the user presses Ctrl+T and Ctrl+R
- **THEN** no warning line shows, and the bottom row of the frame holds no `marked`

#### Scenario: A mark entry is no command
- **WHEN** the user types `/search-mark` and presses Enter
- **THEN** the screen shows a warning line, and the editor holds `/search-mark`

## MODIFIED Requirements

### Requirement: The entry search opens the search view
WHEN the user runs the entry `search`, the client SHALL open the search view, a modal with the title `Search`, for the world in focus, with the kinds `all lines`. By default, `[keys]` SHALL bind Ctrl+F to `search`. The entry SHALL run as a command with an optional text, and the list of commands SHALL hold it. The search text SHALL be the text of the command, or empty. The entry SHALL be in the group `Scroll`. IF no world has the focus, THEN `search` SHALL open no view and show a warning.

#### Scenario: Ctrl+F opens the view
- **GIVEN** the client runs with the fake world `alpha/aria` in focus
- **WHEN** the user presses Ctrl+F
- **THEN** a modal with the title `Search` shows, and its search row shows `type to find`

#### Scenario: The command gives the text
- **GIVEN** the journal holds the lines `The dragon enters the cave.` and `two` of the game for `alpha/aria`, which has the focus
- **WHEN** the user types `/search drag cav` and presses Enter
- **THEN** the search row holds `> drag cav`, and the row of `The dragon enters the cave.` is selected
- **AND** the editor is empty, and the server records no player event

#### Scenario: Another key opens the view
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+s" = "search"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user presses Alt+S
- **THEN** a modal with the title `Search` shows

#### Scenario: The list of commands opens the view
- **GIVEN** the client runs with the fake world `alpha/aria` in focus
- **WHEN** the user presses Ctrl+Shift+P, types `search` and presses Enter two times
- **THEN** a modal with the title `Search` shows, and its search row shows `type to find`

#### Scenario: The text of the editor stays
- **GIVEN** the editor holds `draft`
- **WHEN** the user presses Ctrl+F, types `x` and presses Esc
- **THEN** no modal shows, and the editor holds `draft`

#### Scenario: No world in focus
- **GIVEN** a server with no world
- **WHEN** the user presses Ctrl+F
- **THEN** no modal shows, and a warning line holds `search needs a world in focus`

### Requirement: The newest line is at the bottom
WHEN the view opens, it SHALL show the newest lines of its world and its kinds, with the newest line in the last row. With an empty search text, the newest line SHALL be selected, in the style of `modal-selected`. With a search text, the view SHALL select the newest line that matches, by the rule of a typed text.

#### Scenario: An empty search text
- **GIVEN** the journal holds the lines `one`, `two` and `three` of the game for `alpha/aria`, in this order, and `alpha/aria` has the focus
- **WHEN** the user presses Ctrl+F
- **THEN** the last three rows of the view hold `one`, `two` and `three` from top to bottom
- **AND** the row of `three` is selected

### Requirement: The search row holds the search text
The last row inside the frame SHALL be the search row. It SHALL show `> ` and the search text, or `type to find` in the style of `modal-filter` with an empty search text. Typed text, a paste and `modal-erase` SHALL edit the search text as they edit the search text of the history search.

#### Scenario: A paste goes to the search text
- **GIVEN** the search view is open with an empty search text
- **WHEN** the user pastes `dragon`, a line break and `x`
- **THEN** the search row holds `> dragon`
- **AND** after Esc the editor is empty

### Requirement: A key cycles the kinds of line
WHEN the user runs `search-kinds` in the search view, the kinds SHALL change from all lines to the lines of the game, then to the IC lines, then to the sent lines, then to all lines again. The view SHALL then show the lines of the new kinds, and it SHALL select the newest of them that is not newer than the line that was selected. IF no such line exists, THEN it SHALL select the oldest line of the new kinds. The search text SHALL stay.

#### Scenario: Three steps
- **GIVEN** `global.toml` has the rule `pages` with `pattern = '^Bob pages'` and `stream = "pages"`, and the fake world `alpha/aria` has the focus
- **AND** the journal holds the lines `Bob waves.` and `Bob pages: hi` of the game and then the sent line `wave bob` for `alpha/aria`, and the search view is open with the row of `> wave bob` selected
- **WHEN** the user presses Tab three times
- **THEN** after the first Tab the top row of the frame holds `game lines`, the view shows only `Bob waves.` and `Bob pages: hi`, and the row of `Bob pages: hi` is selected
- **AND** after the second Tab it holds `IC lines`, and the view shows only `Bob waves.`
- **AND** after the third Tab it holds `sent lines`, and the view shows only `> wave bob`, which is selected

#### Scenario: The fourth step
- **GIVEN** the same lines, and the search view is open with the kinds `sent lines`
- **WHEN** the user presses Tab
- **THEN** the top row of the frame holds `all lines`, and the view shows the three rows

#### Scenario: The place stays
- **GIVEN** the journal holds the lines `t1` to `t500` of the game for `alpha/aria`, and the search view is open with the row of `t20` selected
- **WHEN** the user presses Tab
- **THEN** the top row of the frame holds `game lines`, and the row of `t20` is selected

#### Scenario: The search text stays
- **GIVEN** the search view is open with the text `bob`
- **WHEN** the user presses Tab
- **THEN** the search row holds `> bob`

#### Scenario: Tab in the list of commands
- **GIVEN** the list of commands is open
- **WHEN** the user presses Tab
- **THEN** the list of commands shows the same rows and the same selection as before

### Requirement: The view reads older and newer lines from the journal
WHEN the view opens, it SHALL load the 100 newest lines of its kinds. WHEN the selection reaches the oldest loaded line, and the journal holds older lines, the view SHALL load 100 more of them. WHEN a move entry that moves down runs with the newest loaded line selected, the view SHALL ask the journal for 100 newer lines. It SHALL hold at most 1000 lines, and it SHALL drop lines of the other side past that.

#### Scenario: Older lines
- **GIVEN** the journal holds the lines `t1` to `t300` of the game for `alpha/aria`, in this order, and the user pressed Ctrl+F
- **WHEN** the user presses Home, and after the next lines come, Home again
- **THEN** the row of `t201` is selected first, and then the row of `t101`

#### Scenario: Newer lines than the search
- **GIVEN** the search view is open with `t1`, the newest line of `alpha/aria`, selected, and then the game of `alpha/aria` sent the line `t2`
- **WHEN** the user presses Down
- **THEN** after the next lines come, the view shows the row `t2`

#### Scenario: Back to the newest line
- **GIVEN** the journal holds the lines `t1` to `t1500` of the game for `alpha/aria`, and the user pressed Ctrl+F, and then Home until the selection did not move
- **WHEN** the user presses End until the selection does not move
- **THEN** the row of `t1500` is selected

### Requirement: The search view uses the modal context
WHILE the search view is open, each key SHALL go to the modal context, by the rules that the capability `client-overlay` gives for the history search. Outside the review step, an unbound printable character and a paste SHALL go to the search text. A key other than a printable character that `[keys]` binds to `search` SHALL do nothing while the view is open, unless `[keys.modal]` binds that key.

#### Scenario: Typed text does not reach the editor
- **GIVEN** the editor is empty, and the search view is open
- **WHEN** the user types `abc` and presses Esc
- **THEN** the editor is empty, and the server records no player event

#### Scenario: Ctrl+F in the view
- **GIVEN** the search view is open with the text `dragon`
- **WHEN** the user presses Ctrl+F
- **THEN** the search row still holds `> dragon`

### Requirement: The search view takes the room next to the editor
The search view SHALL be as wide as the screen. It SHALL take its place by the rules of the history search: above the editor with the input focus. If only the other side has room, it SHALL sit below the editor. Its box SHALL take each row of that side. The frame, the search row and one row of a line need 4 rows. IF they fit on neither side, THEN `search` and `quote` SHALL do nothing. WHEN a resize or a growing editor leaves an open search view no room, the client SHALL close it.

#### Scenario: Above the editor
- **GIVEN** the layout `default` is in use on a screen of 80 columns and 24 rows
- **WHEN** the user presses Ctrl+F
- **THEN** the frame of the modal starts in column 1 and row 1, ends in column 80, and its bottom row is the row above the rule of the editor

#### Scenario: No room
- **GIVEN** the layout has the lines `output`, `editor below main` and `statusline below editor`
- **AND** the client runs on a screen of 80 columns and 8 rows, and the editor holds the lines `a` and `b`
- **WHEN** the user presses Ctrl+F
- **THEN** no modal shows, and the editor holds the lines `a` and `b`

#### Scenario: A resize closes the view
- **GIVEN** the layout has the lines `output`, `editor below main` and `statusline below editor`
- **AND** the client runs on a screen of 80 columns and 24 rows, the editor holds the lines `a` and `b`, and the search view is open
- **WHEN** the screen changes to 80 columns and 8 rows, and then back to 80 columns and 24 rows
- **THEN** no modal shows, and the editor holds the lines `a` and `b`

### Requirement: A failed search says so
IF a call of the search view fails, THEN the client SHALL show a warning that starts with `the search failed:` and gives the reason. The view SHALL keep the lines and the selection that it shows. The client SHALL NOT repeat the call by itself. The next find, the next change of the kinds and the next move that needs more lines SHALL call again.

#### Scenario: The server is gone
- **GIVEN** the journal holds the line `a dragon` and then the lines `t1` to `t500` of the game for `alpha/aria`, the search view is open, and the server stopped
- **WHEN** the user types `dragon`
- **THEN** a warning line starts with `the search failed:`, and the row of `t500` is still selected

## REMOVED Requirements

### Requirement: A list with no line says why
**Reason**: The search view has no list of matches. It shows the lines of the world, and "A view with no line says why" covers an empty view.
**Migration**: None. A search text with no match now leaves the selection and shows `no older match`.

### Requirement: Typed text searches while the user types
**Reason**: Typed text no longer narrows a list. "Typed text finds while the user types" replaces it.
**Migration**: None. Type the text, and press Enter for each older match.

### Requirement: A row shows the time and the kind of a line
**Reason**: The view shows each line as the pane shows it, and the top row of the frame holds the date and the time of the selected line.
**Migration**: None.

### Requirement: A row shows the text of a line in one row
**Reason**: A line shows with its whole text and its wrap. "The matched characters show in each line" keeps the style of a match.
**Migration**: None.

### Requirement: The top row of the frame names the scope and the kinds
**Reason**: The view has one scope, the world in focus. "The top row of the frame names the world, the kinds and the time" replaces it.
**Migration**: None.

### Requirement: The bottom row of the frame shows the reach of the search
**Reason**: The view loads no list of matches, so it has no reach to show. The bottom row now holds the note of a find and the count of the marked lines.
**Migration**: None.

### Requirement: The view loads the lines in pages
**Reason**: It described the pages of the list of matches. "The view reads older and newer lines from the journal" covers the lines of the view, and no count of matches limits a find.
**Migration**: None. A find reaches each line of the journal, so `narrow the search` no longer shows.

### Requirement: A key switches between one world and all worlds
**Reason**: The owner chose one layer, and that layer shows the lines of one world. The call `SearchLines` keeps its search of all worlds for other callers, and a later change can give the client a view of it.
**Migration**: No file changes. A key of `[keys.modal]` that runs `search-worlds` stays good and does nothing. To search another world, give that world the focus first.

### Requirement: A row names its world in a search of all worlds
**Reason**: The view no longer searches all worlds.
**Migration**: None.

### Requirement: Enter shows a line among the lines around it
**Reason**: The view always shows the lines around the selected line, so no second screen exists. Enter now goes to the next older match.
**Migration**: None.

### Requirement: The lines around a line show as the pane shows them
**Reason**: "The search view shows the lines of one world" and "The top row of the frame names the world, the kinds and the time" cover it for the one screen of the view.
**Migration**: None.

### Requirement: The lines around a line move with the selection
**Reason**: "The keys move the selection" covers the one screen of the view, and typed text now edits the search text on it.
**Migration**: None.

### Requirement: Esc goes back and then closes
**Reason**: The view has no screen to go back to. "Esc closes the search view" replaces it.
**Migration**: None. One Esc closes the view.

### Requirement: The keys move the selection of the list
**Reason**: The view has no list. "The keys move the selection" replaces it.
**Migration**: None.

### Requirement: The kinds and the scope have modal entries
**Reason**: The scope of all worlds leaves the view. "The kinds and the finds have modal entries" covers `search-kinds` and the two new entries, and "The entry search-worlds stays and does nothing" keeps the name of the old entry.
**Migration**: No file changes. A layer that binds `search-worlds` stays good.

### Requirement: The search view follows its world and its journal
**Reason**: Its first sentence named the list of a search. "The search view closes with its world and its journal" keeps its three rules for the lines of the view.
**Migration**: None.
