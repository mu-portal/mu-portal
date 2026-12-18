# search-view Specification

## Purpose

Defines the search view of the terminal client: a modal that finds lines of a world in the journal, also from an earlier day, and shows a found line among the lines around it.

## Requirements

### Requirement: The entry search opens the search view
WHEN the user runs the entry `search`, the client SHALL open the search view, a modal with the title `Search`. The view SHALL search the lines of the world in focus. With no world in focus, it SHALL search the lines of all worlds. By default, `[keys]` SHALL bind Ctrl+F to `search`. The entry SHALL run as a command with an optional text, and the list of commands SHALL hold it. The search text SHALL be the text of the command, or empty. The entry SHALL be in the group `Scroll`.

#### Scenario: Ctrl+F opens the view
- **GIVEN** the client runs with the fake world `alpha/aria` in focus
- **WHEN** the user presses Ctrl+F
- **THEN** a modal with the title `Search` shows, and its search row shows `type to filter`

#### Scenario: The command gives the text
- **GIVEN** the journal holds the line `The dragon enters the cave.` of the game for `alpha/aria`, which has the focus
- **WHEN** the user types `/search drag cav` and presses Enter
- **THEN** the search row holds `> drag cav`, and the list shows one row that holds `The dragon enters the cave.`
- **AND** the editor is empty, and the server records no player event

#### Scenario: Another key opens the view
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+s" = "search"`, and a server serves that directory with the fake world `alpha/aria`
- **WHEN** the user presses Alt+S
- **THEN** a modal with the title `Search` shows

#### Scenario: The list of commands opens the view
- **GIVEN** the client runs with the fake world `alpha/aria` in focus
- **WHEN** the user presses Ctrl+Shift+P, types `search` and presses Enter two times
- **THEN** a modal with the title `Search` shows, and its search row shows `type to filter`

#### Scenario: The text of the editor stays
- **GIVEN** the editor holds `draft`
- **WHEN** the user presses Ctrl+F, types `x` and presses Esc
- **THEN** no modal shows, and the editor holds `draft`

#### Scenario: No world in focus
- **GIVEN** a server with no world
- **WHEN** the user presses Ctrl+F
- **THEN** the top row of the frame holds `all worlds`

### Requirement: The newest line is at the bottom
The list SHALL show the lines that match, with the newest line in its last row and older lines above it. With an empty search text, it SHALL show the newest lines of the scope. WHEN the view opens and when the search text, the kinds or the scope change, the last row SHALL be selected, in the style of `modal-selected`.

#### Scenario: An empty search text
- **GIVEN** the journal holds the lines `one`, `two` and `three` of the game for `alpha/aria`, in this order, and `alpha/aria` has the focus
- **WHEN** the user presses Ctrl+F
- **THEN** the last three rows of the list hold `one`, `two` and `three` from top to bottom
- **AND** the row of `three` is selected

### Requirement: A list with no line says why
WHILE a search runs and no line of it is loaded, the list SHALL show the one row `searching`, with no selection. IF the search ended with no line, THEN the list SHALL show the one row `no match`, with no selection.

#### Scenario: No match
- **GIVEN** the journal holds the line `one` of the game for `alpha/aria`, which has the focus
- **WHEN** the user presses Ctrl+F and types `zzzz`
- **THEN** the list shows the one row `no match`
- **AND** after Enter the search view still shows the row `no match`

#### Scenario: A search that still runs
- **GIVEN** the search view is open, and the server did not answer the first call yet
- **WHEN** the client draws the screen
- **THEN** the list shows the one row `searching`

### Requirement: The search row holds the search text
The last row inside the frame SHALL be the search row. It SHALL show `> ` and the search text, or `type to filter` in the style of `modal-filter` with an empty search text. Typed text, a paste and `modal-erase` SHALL edit the search text as they edit the search text of the history search.

#### Scenario: A paste goes to the search text
- **GIVEN** the search view is open with an empty search text
- **WHEN** the user pastes `dragon`, a line break and `x`
- **THEN** the search row holds `> dragon`
- **AND** after Esc the editor is empty

### Requirement: The search text has a limit
The search text SHALL hold at most 1024 bytes. IF a typed character, a paste or the text of the command `search` does not fit, THEN the view SHALL take the longest part from its start that fits and that ends at the end of a character, and it SHALL drop the rest.

#### Scenario: A wide character at the limit
- **GIVEN** the search view is open, and the search text holds 1023 letters `a`
- **WHEN** the user types `é`, and then `b`
- **THEN** the search text holds 1023 letters `a` and then `b`, and no `é`

#### Scenario: A paste past the limit
- **GIVEN** the search view is open with an empty search text
- **WHEN** the user pastes 1100 letters `a`
- **THEN** the search text holds 1024 letters `a`

#### Scenario: A long text of the command
- **GIVEN** the world `alpha/aria` has the focus
- **WHEN** the user runs `/search` with a text of 1100 letters `a`
- **THEN** the search view is open, and the search text holds 1024 letters `a`

#### Scenario: A search text at the limit
- **GIVEN** the search view is open, and the search text holds 1024 letters `a`
- **WHEN** the user types `b`
- **THEN** the search text still holds 1024 letters `a` and no `b`

### Requirement: Typed text searches while the user types
WHEN the search text changes, the client SHALL search for the new text, with no key to start it. The list SHALL keep its rows until the first lines for the new text come.

#### Scenario: Each character narrows the list
- **GIVEN** the journal holds the lines `a dragon` and `a drake` of the game for `alpha/aria`, which has the focus, and the search view is open
- **WHEN** the user types `dra`, and then `g`
- **THEN** after `dra` the list shows both lines
- **AND** after `g` the list shows only the row of `a dragon`

#### Scenario: Backspace widens the list
- **GIVEN** the journal holds the lines `a dragon` and `a drake` of the game for `alpha/aria`, which has the focus, and the search text is `drag`
- **WHEN** the user presses Backspace
- **THEN** the search row holds `> dra`, and the list shows both lines

### Requirement: A row shows the time and the kind of a line
Each line SHALL take one row. The row SHALL start with the date and the time of the line in the time zone of the system of the client, as `YYYY-MM-DD HH:MM`, and two spaces. A line that the player sent SHALL then have `> `. Then the text SHALL follow, with no color of the game.

#### Scenario: The time of a line
- **GIVEN** the client runs in a time zone that is 5 hours behind UTC, and the journal holds a line of the game for `alpha/aria` with the text `a dragon` and the time 2026-11-30 02:14 UTC
- **WHEN** the user presses Ctrl+F
- **THEN** the row of that line starts with `2026-11-29 21:14  a dragon`

#### Scenario: A sent line
- **GIVEN** the client runs in the time zone UTC, and the journal holds an event of the kind `input` from the player for `alpha/aria` with the text `look` and the time 2026-12-17 20:03 UTC
- **WHEN** the user presses Ctrl+F
- **THEN** the row of that line holds `2026-12-17 20:03  > look`

### Requirement: A row shows the text of a line in one row
Each line break of the text SHALL show as `⏎` in the style of `modal-filter`, and each tab as one space. IF the text is wider than the row, THEN the row SHALL show a part that holds the first matched character, with `…` at each end that it cuts. The matched characters that the row shows SHALL be in the style of `modal-match`.

#### Scenario: The matched characters
- **GIVEN** the client runs with the built-in theme, and the journal holds the line `The dragon enters the cave.` of the game for `alpha/aria`
- **WHEN** the user presses Ctrl+F and types `drag cav`
- **THEN** the cells of `drag` and of `cav` in that row have the color `#61afef` and bold
- **AND** the cells of `on enters the ` do not have that color

#### Scenario: A match at the end of a long line
- **GIVEN** the client runs on a screen of 80 columns and 24 rows, and the journal holds one line of the game for `alpha/aria` with 300 letters `a` and then ` lantern`
- **WHEN** the user presses Ctrl+F and types `lantern`
- **THEN** the row of that line shows `…` after the time, and it shows `lantern`

#### Scenario: A sent text of two lines
- **GIVEN** the journal holds an event of the kind `input` from the player for `alpha/aria` with the lines `Aria waves.` and `She sits down.`
- **WHEN** the user presses Ctrl+F and types `sits`
- **THEN** the row of that event holds `> Aria waves.⏎She sits down.`

### Requirement: The top row of the frame names the scope and the kinds
The top row of the frame SHALL hold the title `Search`, the scope and the kinds. The scope SHALL be the id of the world, or `all worlds`. The kinds SHALL be `all lines`, `game lines` or `sent lines`.

#### Scenario: The scope and the kinds
- **GIVEN** the client runs with the fake world `alpha/aria` in focus
- **WHEN** the user presses Ctrl+F
- **THEN** the top row of the frame holds `Search`, `alpha/aria` and `all lines`

### Requirement: The bottom row of the frame shows the reach of the search
The bottom row of the frame SHALL hold the first and the last row on the screen and the count of the loaded lines, as each modal shows them. IF older lines can still match, THEN it SHALL show `+` after the count, and then `back to` and the date of the oldest line that the search read. It SHALL show no total count of the matches.

#### Scenario: A search that reached the oldest line
- **GIVEN** the journal holds the lines `one`, `two` and `three` of the game for `alpha/aria`, which has the focus
- **WHEN** the user presses Ctrl+F
- **THEN** the bottom row of the frame holds `1-3/3`, and it holds no `+` and no `back to`

#### Scenario: Older lines can match
- **GIVEN** the client runs in the time zone UTC on a screen of 80 columns and 24 rows, and the journal holds 150 lines of the game for `alpha/aria`, which has the focus
- **AND** the line 51 from the oldest has the time 2026-11-12 08:00 UTC
- **WHEN** the user presses Ctrl+F
- **THEN** the bottom row of the frame holds `/100+` and `back to 2026-11-12`

### Requirement: The view loads the lines in pages
A search SHALL load the 100 newest lines that match. WHEN the selection reaches the oldest loaded line, and older lines can match, the view SHALL load 100 more. The selected line SHALL stay selected. A search SHALL load at most 1000 lines. With 1000 lines loaded, the bottom row of the frame SHALL hold `narrow the search`, and the view SHALL load no more.

#### Scenario: The next 100 lines
- **GIVEN** the journal holds the lines `t1` to `t150` of the game for `alpha/aria`, in this order, and the user pressed Ctrl+F
- **WHEN** the user presses Home
- **THEN** the row of `t51` is selected first
- **AND** after the next lines come, the row of `t51` is still selected, and Home selects the row of `t1`

#### Scenario: The limit of the loaded lines
- **GIVEN** the journal holds 1200 lines of the game for `alpha/aria`, and the user pressed Ctrl+F
- **WHEN** the user presses Home until the selection does not move
- **THEN** the bottom row of the frame holds `/1000` and `narrow the search`

### Requirement: A key cycles the kinds of line
WHEN the user runs `search-kinds` in the list of the search view, the kinds SHALL change from all lines to the lines of the game, then to the sent lines, then to all lines again. The client SHALL search again with the same text. By default, the modal context SHALL bind Tab to `search-kinds`. In another modal, and in the view of the lines around a line, `search-kinds` SHALL do nothing.

#### Scenario: Three steps
- **GIVEN** the journal holds the line `Bob waves.` of the game and the sent line `wave bob` for `alpha/aria`, and the search view is open with the text `bob`
- **WHEN** the user presses Tab three times
- **THEN** after the first Tab the top row of the frame holds `game lines`, and the list shows only `Bob waves.`
- **AND** after the second Tab it holds `sent lines`, and the list shows only `> wave bob`
- **AND** after the third Tab it holds `all lines`, and the list shows both rows

#### Scenario: Tab in the list of commands
- **GIVEN** the list of commands is open
- **WHEN** the user presses Tab
- **THEN** the list of commands shows the same rows and the same selection as before

### Requirement: A key switches between one world and all worlds
WHEN the user runs `search-worlds` in the list of the search view, the scope SHALL change from the world in focus to all worlds, or back. The client SHALL search again with the same text. With no world in focus, `search-worlds` SHALL do nothing. By default, the modal context SHALL bind Ctrl+A to `search-worlds`. In another modal, and in the view of the lines around a line, `search-worlds` SHALL do nothing.

#### Scenario: All worlds and back
- **GIVEN** `alpha/aria` has the focus, the journal holds the line `a dragon` for `alpha/aria` and the line `two dragons` for `beta/bryn`, and the search view is open with the text `dragon`
- **WHEN** the user presses Ctrl+A, and then Ctrl+A again
- **THEN** after the first press the top row of the frame holds `all worlds`, and the list shows the rows of both lines
- **AND** after the second press the top row holds `alpha/aria`, and the list shows only the row of `a dragon`

### Requirement: A row names its world in a search of all worlds
WHILE the scope is all worlds, each row SHALL show the id of the world of its line and two spaces, after the time and before the text.

#### Scenario: The rows of two worlds
- **GIVEN** the client runs in the time zone UTC, and `alpha/aria` has the focus
- **AND** the journal holds the line `a dragon` for `alpha/aria` and then the line `two dragons` for `beta/bryn`, each with the time 2026-12-17 20:03 UTC, and the search view is open with the text `dragon`
- **WHEN** the user presses Ctrl+A
- **THEN** the last two rows of the list hold `2026-12-17 20:03  alpha/aria  a dragon` and `2026-12-17 20:03  beta/bryn  two dragons`, from top to bottom

### Requirement: Enter shows a line among the lines around it
WHEN the user runs `modal-run` on a selected row of the list, the view SHALL show the lines of the world of that line, from the journal, with that line selected. It SHALL show the lines of the game and the sent lines, in the order of the journal, with the oldest at the top. The pane of the world SHALL NOT scroll. IF no row is selected, THEN `modal-run` SHALL do nothing. IF the server no longer has the world of the selected line, THEN `modal-run` SHALL do nothing.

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

### Requirement: The lines around a line show as the pane shows them
In the view of the lines around a line, each line SHALL show as the output pane shows it, with the colors of the game and with its wrap. The top row of the frame SHALL hold `Search`, the id of the world, and the date and the time of the selected line. The view SHALL show no search row.

#### Scenario: The colors of the game
- **GIVEN** the client runs with the built-in theme, and the journal holds a line of the game for `alpha/aria` with the code for red and the text `a dragon`
- **WHEN** the user presses Ctrl+F, types `dragon` and presses Enter
- **THEN** the cells of `a dragon` have the red of the theme

#### Scenario: The date follows the selection
- **GIVEN** the client runs in the time zone UTC, and the user opened the lines around a line of 2026-11-29 21:14 UTC, and the line before it has the time 2026-11-28 09:30 UTC
- **WHEN** the user presses Up
- **THEN** the top row of the frame holds `2026-11-28 09:30`

#### Scenario: A long line wraps
- **GIVEN** the client runs on a screen of 80 columns and 24 rows, and the journal holds one line of the game for `alpha/aria` with 100 letters `a` and then ` lantern`
- **WHEN** the user presses Ctrl+F, types `lantern` and presses Enter
- **THEN** the view shows that line in 2 rows, and no row holds `…`
- **AND** no row of the view holds `type to filter`

### Requirement: The lines around a line move with the selection
In the view of the lines around a line, `modal-up` and `modal-down` SHALL move the selection by one line. The other move entries SHALL move it as they move the selection of the entry view. Typed text SHALL do nothing. `modal-run` SHALL do nothing.

#### Scenario: Up and Down in the lines
- **GIVEN** the journal holds the lines `one`, `a dragon` and `three` of the game for `alpha/aria`, in this order, and the user opened the lines around `a dragon`
- **WHEN** the user presses Up, and then Down two times
- **THEN** after Up the row of `one` is selected, and after the two Down the row of `three`

#### Scenario: Typed text and Enter
- **GIVEN** the user opened the lines around `a dragon`
- **WHEN** the user types `x` and presses Enter
- **THEN** the view shows the same rows and the same selection as before
- **AND** after two Esc the editor is empty

### Requirement: The view reads older and newer lines from the journal
WHEN the view of the lines around a line opens, it SHALL load the 100 lines that end with the chosen line, and the 100 lines after it. WHEN the selection reaches the oldest loaded line, and the journal holds older lines, the view SHALL load 100 more of them. WHEN a move entry that moves down runs with the newest loaded line selected, the view SHALL ask the journal for 100 newer lines. It SHALL hold at most 1000 lines.

#### Scenario: Older lines
- **GIVEN** the journal holds the lines `t1` to `t300` of the game for `alpha/aria`, in this order, and the user opened the lines around `t250`
- **WHEN** the user presses Home, and after the next lines come, Home again
- **THEN** the row of `t151` is selected first, and then the row of `t51`

#### Scenario: Newer lines than the search
- **GIVEN** the user opened the lines around `t1`, the newest line of `alpha/aria`, and then the game of `alpha/aria` sent the line `t2`
- **WHEN** the user presses Down
- **THEN** after the next lines come, the view shows the row `t2`

### Requirement: Esc goes back and then closes
WHEN the user runs `modal-close` in the view of the lines around a line, the client SHALL show the list of the search again, with the same search text, the same rows and the same selection. WHEN the user runs `modal-close` in the list, the client SHALL close the search view. The editor SHALL keep its text and its cursor. The next `search` SHALL start with no memory of the search before it.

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

### Requirement: The search view uses the modal context
WHILE the search view is open, each key SHALL go to the modal context, by the rules that the capability `client-overlay` gives for the history search. In the list, an unbound printable character and a paste SHALL go to the search text. A key other than a printable character that `[keys]` binds to `search` SHALL do nothing while the view is open, unless `[keys.modal]` binds that key.

#### Scenario: Typed text does not reach the editor
- **GIVEN** the editor is empty, and the search view is open
- **WHEN** the user types `abc` and presses Esc
- **THEN** the editor is empty, and the server records no player event

#### Scenario: Ctrl+F in the view
- **GIVEN** the search view is open with the text `dragon`
- **WHEN** the user presses Ctrl+F
- **THEN** the search row still holds `> dragon`

### Requirement: The keys move the selection of the list
In the list of the search view, `modal-up` and `modal-down` SHALL move the selection by one row. The other move entries SHALL move it as they move the selection of the entry view. A move SHALL stop at the first and the last row.

#### Scenario: Up and Down
- **GIVEN** the journal holds the lines `one`, `two` and `three` of the game for `alpha/aria`, and the user pressed Ctrl+F
- **WHEN** the user presses Up two times and then Down
- **THEN** the row of `two` is selected

### Requirement: The kinds and the scope have modal entries
The entries `search-kinds` and `search-worlds` SHALL be modal entries in the group `Modal`. The table `[keys.modal]` SHALL take each of them as the entry of a key. A modal entry SHALL NOT run as a command.

#### Scenario: Another key for the kinds
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"f2" = "search-kinds"`, and the search view is open
- **WHEN** the user presses F2
- **THEN** the top row of the frame holds `game lines`

#### Scenario: A modal entry is no command
- **WHEN** the user types `/search-kinds` and presses Enter
- **THEN** the screen shows a warning line, and the editor holds `/search-kinds`

### Requirement: The search view takes the room next to the editor
The search view SHALL be as wide as the screen. It SHALL take its place by the rules of the history search: above the editor with the input focus, or below it if only that side has room. Its box SHALL take each row of that side. The frame, the search row and one row of the list need 4 rows. IF they fit on neither side, THEN `search` SHALL do nothing. WHEN a resize or a growing editor leaves an open search view no room, the client SHALL close it.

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

### Requirement: The search view follows its world and its journal
The search view SHALL NOT add a line that the journal gets after the search. WHEN the focus moves to another world or to none, the client SHALL close the search view. WHEN the server gives the client a new journal, the client SHALL close the search view.

#### Scenario: A new line does not come into the list
- **GIVEN** the search view of `alpha/aria` shows the one row of `a dragon` for the text `dragon`
- **WHEN** the game of `alpha/aria` sends the line `two dragons`
- **THEN** the list still shows the one row of `a dragon`

#### Scenario: The world leaves the list
- **GIVEN** the search view is open for `alpha/aria`, and the client also shows `beta/bryn`
- **WHEN** `alpha/aria` leaves the list of the worlds
- **THEN** no modal shows, and `beta/bryn` has the focus

#### Scenario: A new journal
- **GIVEN** the search view is open
- **WHEN** the stream of the server gives a first message with another journal id
- **THEN** no modal shows

### Requirement: A failed search says so
IF a call of a search fails, THEN the client SHALL show a warning that starts with `the search failed:` and gives the reason. The list SHALL keep the rows that it shows. The client SHALL NOT repeat the call by itself. The next change of the search text, of the kinds or of the scope SHALL search again.

#### Scenario: The server is gone
- **GIVEN** the search view shows the row of `a dragon` for the text `dragon`, and the server stopped
- **WHEN** the user types `s`
- **THEN** a warning line starts with `the search failed:`, and the list still shows the row of `a dragon`

### Requirement: Help replaces the search view
WHEN the user runs `help` or `commands` in the search view, the client SHALL close the search view and open the entry view in the layout of that entry, with an empty filter. WHEN that view closes, the editor SHALL hold the text that it held before the search.

#### Scenario: F1 in the search view
- **GIVEN** the editor holds `draft`, and the search view is open
- **WHEN** the user presses F1
- **THEN** the title of the modal is `Help`, and the filter row shows `type to filter`
- **AND** after Esc no modal shows, and the editor holds `draft`
