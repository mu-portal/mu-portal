# history-search Specification

## Purpose

Defines the history search of the client: a modal that lists the input history of the current world, narrows it with typed text, and puts the selected text in the editor.

## Requirements

### Requirement: Ctrl+R opens the history search
WHEN the user runs the entry `history-search`, the client SHALL open the history search, a modal with the title `History`. It SHALL list the input history of the current world, and no text of another world. By default, `[keys]` SHALL bind Ctrl+R to `history-search`. The entry acts on the text of the editor, so it SHALL NOT run as a command. With no current world, the entry SHALL do nothing.

#### Scenario: Open the search
- **GIVEN** the user sent `one` and then `two` to the current world
- **WHEN** the user presses Ctrl+R
- **THEN** a modal with the title `History` shows the rows `one` and `two`

#### Scenario: Only the world in focus
- **GIVEN** the user sent `one` to `alpha/aria` and `two` to `beta/bryn`, and `alpha/aria` is the current world
- **WHEN** the user presses Ctrl+R
- **THEN** the list shows `one` and does not show `two`

#### Scenario: Another key opens the search
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+h" = "history-search"`, a server serves that directory with the fake world `alpha/aria`, and the user sent `one`
- **WHEN** the user presses Alt+H
- **THEN** a modal with the title `History` shows the row `one`

#### Scenario: The list of commands opens the search
- **GIVEN** the user sent `one` to the current world
- **WHEN** the user presses Ctrl+Shift+P, types `history-search` and presses Enter
- **THEN** a modal with the title `History` shows the row `one`

#### Scenario: The search is no command
- **WHEN** the user types `/history-search` and presses Enter
- **THEN** the screen shows a warning line, and the editor holds `/history-search`

#### Scenario: No world in focus
- **GIVEN** a server with no world
- **WHEN** the user presses Ctrl+R
- **THEN** no modal shows

#### Scenario: Ctrl+R in the completion menu
- **GIVEN** the history of the current world holds `/world-switch beta/bryn`, the user typed `/world-s`, and pressed Ctrl+Space
- **WHEN** the user presses Ctrl+R
- **THEN** the history search is open, and the search row holds `> /world-s`

### Requirement: The text of the editor starts the search
WHEN the history search opens, the search text SHALL be the text of the editor with the input focus, if that text is one line. Each tab SHALL become one space in the search text. IF the editor holds several lines or no text, THEN the search text SHALL be empty. The text of the editor SHALL stay in the editor.

#### Scenario: One line starts the search
- **GIVEN** the history of the current world holds `page bob=hi` and `wave`
- **WHEN** the user types `page` and presses Ctrl+R
- **THEN** the search row holds `> page`
- **AND** the list shows only `page bob=hi`

#### Scenario: Several lines start an empty search
- **GIVEN** the history of the current world holds `wave`, and the editor holds the lines `a` and `b`
- **WHEN** the user presses Ctrl+R
- **THEN** the search row shows `type to filter`, and the list shows `wave`

#### Scenario: A tab in the editor
- **GIVEN** the history of the current world holds `say a`, a tab and `b` as one text, and the terminal sent a bracketed paste of the same text to the empty editor
- **WHEN** the user presses Ctrl+R
- **THEN** the search row holds `> say a b`, and the list shows the row `say a b`

### Requirement: The newest text is at the bottom
With an empty search text, the list SHALL show the history with the newest text in its last row and older texts above it. A text that the history holds several times SHALL show once, at the place of its newest entry. WHEN the search opens and when the search text changes, the last row SHALL be selected, in the style of `modal-selected`. IF no text is in the list, THEN the list SHALL show the one row `no match`, with no selection.

#### Scenario: The order of the list
- **GIVEN** the user sent `one`, `two` and `three` to the current world
- **WHEN** the user presses Ctrl+R
- **THEN** the rows of the list are `one`, `two` and `three` from top to bottom
- **AND** the row `three` is selected

#### Scenario: A repeated text
- **GIVEN** the user sent `one`, `two` and `one` to the current world
- **WHEN** the user presses Ctrl+R
- **THEN** the rows of the list are `two` and `one` from top to bottom

#### Scenario: An empty history
- **GIVEN** the user sent no text to the current world
- **WHEN** the user presses Ctrl+R
- **THEN** the list shows the one row `no match`

### Requirement: Typed text narrows the list
The last row inside the frame SHALL be the search row. It SHALL show `> ` and the search text, or `type to filter` in the style of `modal-filter` with an empty search text. The cursor SHALL show at the end of the search text. If that text does not fit, the row SHALL show its end. Typed text, a paste and `modal-erase` SHALL edit it as they edit the filter of the entry view, but each tab of a paste SHALL become one space. The list SHALL show only the texts that match.

#### Scenario: Each character narrows the list
- **GIVEN** the history of the current world holds `wave`, `wink` and `page bob`, and the search is open
- **WHEN** the user types `w`, and then `i`
- **THEN** after `w` the list shows `wave` and `wink`
- **AND** after `i` the list shows only `wink`

#### Scenario: Backspace widens the list
- **GIVEN** the history of the current world holds `wave` and `wink`, the search is open, and the search text is `wi`
- **WHEN** the user presses Backspace
- **THEN** the search row holds `> w`, and the list shows `wave` and `wink`

#### Scenario: A paste goes to the search
- **GIVEN** the history search is open with an empty search text
- **WHEN** the user pastes `wave`, a line break and `x`
- **THEN** the search row holds `> wave`
- **AND** after Esc the editor is empty

#### Scenario: A paste with a tab
- **GIVEN** the history of the current world holds `say a`, a tab and `b` as one text, and the history search is open with an empty search text
- **WHEN** the user pastes the same text
- **THEN** the search row holds `> say a b`, and the list shows the row `say a b`

#### Scenario: Backspace with an empty search text
- **GIVEN** the user sent `one` and `two` to the current world, pressed Ctrl+R and then Up
- **WHEN** the user presses Backspace
- **THEN** the row `one` is still selected

#### Scenario: A long search text
- **GIVEN** the client runs on a screen of 80 columns and 24 rows, and the editor holds one line of 200 characters that ends with `end`
- **WHEN** the user presses Ctrl+R
- **THEN** the search row ends with `end`, and the cursor of the terminal is right after it

### Requirement: The best match is at the bottom
The client SHALL match the texts by the rule of the capability `text-match`. It SHALL rank the texts that match as it ranks the names in the list of commands, with the best match in the last row. A text equal to the search text SHALL rank first, then each text that starts with it, then each other text. Among the other texts, a word at the start of a word of the text SHALL rank before a word in its middle. Between two texts of the same rank and score, the newer text SHALL be nearer to the bottom.

#### Scenario: The newer of two equal matches
- **GIVEN** the user sent `wave ann`, `wave bob` and `look` to the current world
- **WHEN** the user presses Ctrl+R and types `wave`
- **THEN** the rows of the list are `wave ann` and `wave bob` from top to bottom, and `wave bob` is selected

#### Scenario: An equal text before a newer text
- **GIVEN** the user sent `look` and then `look bob` to the current world
- **WHEN** the user presses Ctrl+R and types `look`
- **THEN** the rows of the list are `look bob` and `look` from top to bottom

#### Scenario: A text that starts with two words
- **GIVEN** the user sent `page bob` and then `page ann, bob` to the current world
- **WHEN** the user presses Ctrl+R and types `page b`
- **THEN** the rows of the list are `page ann, bob` and `page bob` from top to bottom

#### Scenario: A backslash before a space
- **GIVEN** the user sent `think a\ b` and then `think a b` to the current world
- **WHEN** the user presses Ctrl+R and types `think a\ b`
- **THEN** the last row of the list is `think a\ b`

#### Scenario: The start of a word before its middle
- **GIVEN** the user sent `say bob`, `a-bob` and `kabob` to the current world
- **WHEN** the user presses Ctrl+R and types `bob`
- **THEN** the rows of the list are `kabob`, `a-bob` and `say bob` from top to bottom

#### Scenario: A loose match
- **GIVEN** the history of the current world holds `page bob`
- **WHEN** the user presses Ctrl+R and types `pgb`
- **THEN** the list shows the one row `no match`

#### Scenario: The words in another order
- **GIVEN** the history of the current world holds `page bob=hi`
- **WHEN** the user presses Ctrl+R and types `bob page`, and then removes it and types `page bob`
- **THEN** after `bob page` the list shows the one row `no match`
- **AND** after `page bob` the list shows `page bob=hi`

### Requirement: Case and accents in the match
The match SHALL ignore case, unless the search text holds an uppercase letter. This rule SHALL read the whole search text, and not each word alone. A letter with an accent SHALL NOT match the same letter with no accent. The characters `!`, `^`, `$` and `'` SHALL have no special meaning in the search text.

#### Scenario: Case in the search text
- **GIVEN** the history of the current world holds `wave Bob` and `wave bob`
- **WHEN** the user presses Ctrl+R and types `Bob`
- **THEN** the list shows only `wave Bob`

#### Scenario: An uppercase letter in one word
- **GIVEN** the history of the current world holds `Bob waves` and `Bob Waves`
- **WHEN** the user presses Ctrl+R and types `Bob waves`
- **THEN** the list shows only `Bob waves`

#### Scenario: A word that starts with digits
- **GIVEN** the history of the current world holds `meet at 10pm` and `meet at 10PM`
- **WHEN** the user presses Ctrl+R and types `10pm`
- **THEN** the list shows both texts

#### Scenario: An accent in a text
- **GIVEN** the history of the current world holds `café` and `cafe`
- **WHEN** the user presses Ctrl+R and types `cafe`
- **THEN** the list shows only `cafe`

#### Scenario: A capital letter with an accent
- **GIVEN** the history of the current world holds `page Šarka`
- **WHEN** the user presses Ctrl+R and types `šarka`
- **THEN** the list shows `page Šarka`

#### Scenario: An exclamation mark in the search text
- **GIVEN** the history of the current world holds `page bob` and `look`
- **WHEN** the user presses Ctrl+R and types `!bob`
- **THEN** the list shows the one row `no match`

### Requirement: The match covers the whole text
The match SHALL read the whole text of an entry, whatever its length and its count of lines. White space SHALL only separate the words of the search text, and a search text of only white space SHALL match each text.

#### Scenario: A word on the second line
- **GIVEN** the history of the current world holds a text with the lines `Aria waves.` and `She sits down.`
- **WHEN** the user presses Ctrl+R and types `sits`
- **THEN** the list shows the row `Aria waves.⏎She sits down.`

#### Scenario: Two words on two lines
- **GIVEN** the history of the current world holds a text with the lines `Aria waves.` and `She sits down.`
- **WHEN** the user presses Ctrl+R and types `waves sits`
- **THEN** the list shows the row `Aria waves.⏎She sits down.`

#### Scenario: A word at the end of a long pose
- **GIVEN** the history of the current world holds two texts of 4096 characters that end with `lantern`, and only one of them holds an `é`
- **AND** no other text holds `lantern`
- **WHEN** the user presses Ctrl+R and types `lantern`
- **THEN** the list shows only the rows of those two texts

#### Scenario: The limit of a loose match
- **GIVEN** the history of the current world holds a text of 256 bytes and a text of 257 bytes, and each starts with `page bob`
- **WHEN** the user presses Ctrl+R and types `pgb`, and then removes it and types `page b`
- **THEN** after `pgb` the list shows the one row `no match`
- **AND** after `page b` the list shows both texts

#### Scenario: Spaces in the search text
- **GIVEN** the history of the current world holds `page bob` and `look`
- **WHEN** the user presses Ctrl+R and types `page` and one space
- **THEN** the list shows only `page bob`
- **AND** with one space alone, the list shows both texts

#### Scenario: A very long word in the search text
- **GIVEN** the history of the current world holds one word of 5000 characters, and the editor holds the same word
- **WHEN** the user presses Ctrl+R
- **THEN** the list shows the one row of that word, which ends with `…`, and the client still runs
- **AND** after Esc the editor holds the same word

### Requirement: Each text takes one row
The list SHALL show each text in one row. Each line break SHALL show as `⏎` in the style of `modal-filter`, and each tab as one space. IF a text is wider than the row, THEN the row SHALL show its start and end with `…`. The matched characters that the row shows SHALL be in the style of `modal-match`.

#### Scenario: A text of several lines
- **GIVEN** the client runs with the built-in theme, and the history of the current world holds a text with the lines `a` and `b`
- **WHEN** the user presses Ctrl+R
- **THEN** the list shows the row `a⏎b`, and the cell of `⏎` has the color `#5c6370`

#### Scenario: A long text
- **GIVEN** the client runs on a screen of 80 columns and 24 rows, and the history of the current world holds one line of 200 characters
- **WHEN** the user presses Ctrl+R
- **THEN** the row shows the first 75 characters of that line and then `…`

#### Scenario: A text as wide as the row
- **GIVEN** the client runs on a screen of 80 columns and 24 rows, and the history of the current world holds one line of 76 characters
- **WHEN** the user presses Ctrl+R
- **THEN** the row shows the 76 characters and no `…`

#### Scenario: The matched characters after a line break
- **GIVEN** the client runs with the built-in theme, and the history of the current world holds a text with the lines `a` and `bob`
- **WHEN** the user presses Ctrl+R and types `bob`
- **THEN** the three cells of `bob` in the row `a⏎bob` have the color `#61afef` and bold

### Requirement: The keys move the selection
While the history search is open, `modal-up` and `modal-down` SHALL move the selection by one row up and down. The other move entries SHALL move it as in the entry view. A move SHALL stop at the first and the last row.

#### Scenario: Ctrl+R again
- **GIVEN** the user sent `one`, `two` and `three` to the current world
- **WHEN** the user presses Ctrl+R two times
- **THEN** the row `two` is selected

#### Scenario: Another key moves the selection
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+h" = "history-search"`, and the user sent `one` and `two` to the current world
- **WHEN** the user presses Alt+H two times
- **THEN** the row `one` is selected

#### Scenario: A move with no match
- **GIVEN** the history search is open, and the list shows the one row `no match`
- **WHEN** the user presses Up, Down, PageUp, PageDown, Home or End, or turns the wheel
- **THEN** the list still shows the one row `no match`, with no selection

#### Scenario: A page and the ends of the list
- **GIVEN** the client runs on a screen of 80 columns and 24 rows, the history of the current world holds `t1` to `t20`, sent in this order, and the user pressed Ctrl+R
- **WHEN** the user presses PageUp, and then Up
- **THEN** after PageUp the row `t11` is selected, and the bottom row of the frame holds `11-20/20`
- **AND** after Up the row `t10` is selected, and the bottom row of the frame holds `10-19/20`
- **AND** then Home selects `t1`, and End selects `t20`

#### Scenario: The key of the search and a plain letter
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"r" = "modal-down"`, and the user sent `one` and `two` to the current world
- **WHEN** the user presses Ctrl+R two times
- **THEN** the row `one` is selected

#### Scenario: A printable key types its character
- **GIVEN** `clients/global.toml` holds `[keys]` with `"~" = "history-search"`, the user sent `one` to the current world, and the editor is empty
- **WHEN** the user presses `~` two times
- **THEN** the search is open, and the search row holds `> ~`

#### Scenario: The table of the modal keys wins
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"ctrl+r" = "none"`, and the user sent `one` and `two` to the current world
- **WHEN** the user presses Ctrl+R two times
- **THEN** the search is open, and the row `two` is selected

#### Scenario: Up and Down
- **GIVEN** the user sent `one`, `two` and `three` to the current world, and pressed Ctrl+R
- **WHEN** the user presses Up two times and then Down
- **THEN** the row `two` is selected

#### Scenario: A move stops at each end
- **GIVEN** the user sent `one` and `two` to the current world, and pressed Ctrl+R
- **WHEN** the user presses Down, and then Up three times
- **THEN** after Down the row `two` is selected
- **AND** after the last Up the row `one` is selected

#### Scenario: A key of the search view under the key of the search
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+t" = "history-search"`, and the user sent `one` and `two` to the current world
- **WHEN** the user presses Ctrl+T two times
- **THEN** the row `one` is selected

### Requirement: Enter puts the text in the editor
WHEN the user runs `modal-run` in the history search, the client SHALL close the search and put the whole selected text in the editor, with the cursor at its end. It SHALL NOT send the text. IF no row is selected, THEN `modal-run` SHALL do nothing.

#### Scenario: Enter does not send
- **GIVEN** the user sent `one` and then `two` to `alpha/aria`, and pressed Ctrl+R and Up
- **WHEN** the user presses Enter and types `!`
- **THEN** no modal shows, and the editor holds `one!`
- **AND** the server records no player event after `two`

#### Scenario: Enter on a pose
- **GIVEN** the newest text of the history is a text with the lines `a` and `b`, and the user pressed Ctrl+R
- **WHEN** the user presses Enter
- **THEN** the editor holds the 2 lines `a` and `b`

#### Scenario: Enter with no match
- **GIVEN** the editor holds `zzzz`, no text of the history matches `zzzz`, and the user pressed Ctrl+R
- **WHEN** the user presses Enter
- **THEN** the search is still open
- **AND** after Esc the editor holds `zzzz`

### Requirement: Enter starts a walk at the text
WHEN Enter puts a text in the editor, the client SHALL start a walk of the history at the newest entry with that text. Up and Down SHALL go on from that entry. Past the newest entry, Down SHALL bring back the text that the editor held before the search. IF a walk is open when the search opens, THEN Down SHALL bring back the text from before that walk.

#### Scenario: Down goes on from the text
- **GIVEN** the user sent `one`, `two` and `three` to the current world, pressed Ctrl+R, and selected `one`
- **WHEN** the user presses Enter and then Down
- **THEN** the editor holds `two`

#### Scenario: A walk from a repeated text
- **GIVEN** the user sent `one`, `two`, `one` and `three` to the current world, pressed Ctrl+R, and selected `one`
- **WHEN** the user presses Enter and then Down
- **THEN** the editor holds `three`

#### Scenario: Back to the text of the editor
- **GIVEN** the user sent `page bob=hi` to the current world, typed `page`, and pressed Ctrl+R and Enter
- **WHEN** the user presses Down
- **THEN** the editor holds `page`

#### Scenario: A search during a walk
- **GIVEN** the user sent `one` and `two` to the current world, typed `draft`, and pressed Up, so the editor holds `two`
- **WHEN** the user presses Ctrl+R, Enter and Down
- **THEN** the editor holds `draft`

### Requirement: Esc keeps the editor
WHEN the history search closes with no Enter, the editor SHALL keep its text and its cursor, and an open walk SHALL stay at its entry.

#### Scenario: Esc keeps the text and the cursor
- **GIVEN** the history of the current world holds `one`, the user typed `draft`, and pressed Left two times
- **WHEN** the user presses Ctrl+R, types `x`, presses Esc and types `-`
- **THEN** the editor holds `dra-ft`

#### Scenario: Ctrl+C closes the search
- **GIVEN** no text waits for the server, the editor holds `draft`, and the history search is open
- **WHEN** the user presses Ctrl+C
- **THEN** the history search is closed, and a box with the title `leave the client?` shows
- **AND** after Esc no modal shows, and the editor holds `draft`

#### Scenario: Esc during a walk
- **GIVEN** the user sent `one` and `two` to the current world, and pressed Up
- **WHEN** the user presses Ctrl+R, Esc and Up
- **THEN** the editor holds `one`

### Requirement: The search sits on the editor
The history search SHALL be as wide as the screen. Its box SHALL hold the frame, the search row and one row for each different text of the history, at least 1 and at most 10. The box SHALL keep its height while the search text changes, with the empty rows above the list. The bottom row of the frame SHALL be the row above the editor with the input focus, or above the rule over that editor. IF fewer rows fit there, THEN the box SHALL show the rows that fit.

#### Scenario: Above the editor
- **GIVEN** the layout `default` is in use on a screen of 80 columns and 24 rows, and the history of the current world holds `one` and `two`
- **WHEN** the user presses Ctrl+R
- **THEN** the frame of the modal starts in column 1, ends in column 80, and is 5 rows high
- **AND** its bottom row is the row above the rule of the editor

#### Scenario: The box keeps its height
- **GIVEN** the history of the current world holds `one`, `two` and `three`, and the search is open
- **WHEN** the user types `two`
- **THEN** the box has the same size and place as before
- **AND** the row `two` is the row above the search row

#### Scenario: A short screen
- **GIVEN** the layout `default` is in use on a screen of 80 columns and 12 rows, and the history of the current world holds 20 different texts
- **WHEN** the user presses Ctrl+R
- **THEN** the frame of the modal starts in row 1 and ends above the rule of the editor
- **AND** the row above the search row shows the newest text

### Requirement: The search goes below the editor
IF the frame, the search row and one row of the list do not fit above the editor, but they fit below it, THEN the history search SHALL put the top row of its frame on the row below the editor, or below the rule under that editor. The search row SHALL stay the last row inside the frame.

#### Scenario: An editor at the top of the screen
- **GIVEN** a layout whose first block on a screen of 80 columns and 24 rows is the editor, and the history of the current world holds `one`
- **WHEN** the user presses Ctrl+R
- **THEN** the top row of the frame of the modal is the first row below the editor and the rule under it

### Requirement: The search needs room next to the editor
The frame, the search row and one row of the list need 4 rows. IF they fit neither above nor below the editor, THEN `history-search` SHALL do nothing. WHEN a resize or a growing editor leaves an open history search no room, the client SHALL close it. The text of the editor SHALL NOT change.

#### Scenario: No room
- **GIVEN** the layout has the lines `output`, `editor below main` and `statusline below editor`
- **AND** the client runs on a screen of 80 columns and 8 rows, and the editor holds the lines `a` and `b`
- **WHEN** the user presses Ctrl+R
- **THEN** no modal shows, and the editor holds the lines `a` and `b`

#### Scenario: Room for one row
- **GIVEN** the layout `default` is in use on a screen of 80 columns and 8 rows, the editor is empty, and the history of the current world holds `one` and `two`
- **WHEN** the user presses Ctrl+R
- **THEN** the list shows the one row `two`, and the bottom row of the frame holds `2-2/2`

#### Scenario: A resize closes the search
- **GIVEN** the layout has the lines `output`, `editor below main` and `statusline below editor`
- **AND** the client runs on a screen of 80 columns and 24 rows, the editor holds the lines `a` and `b`, and the history search is open
- **WHEN** the screen changes to 80 columns and 8 rows, and then back to 80 columns and 24 rows
- **THEN** no modal shows, and the editor holds the lines `a` and `b`

#### Scenario: A refused text closes the search
- **GIVEN** the layout has the lines `output`, `editor below main` and `statusline below editor`
- **AND** the client runs on a screen of 80 columns and 8 rows
- **AND** the user sent a text with the lines `a` and `b`, the server did not answer yet, and the history search is open over an empty editor
- **WHEN** the server refuses the text, because the world is not connected
- **THEN** no modal shows, and the editor holds the lines `a` and `b`

### Requirement: The search follows its world
WHEN a text that the server refused goes back into the history of the current world while the search is open, or when texts join that history from the journal or from another client, the list SHALL show the new history, and the selected text SHALL stay selected. WHEN the current world changes or to none, the client SHALL close the search.

#### Scenario: A refused text while the search is open
- **GIVEN** the user sent `old`, typed the lines `one` and `two`, and pressed Alt+Enter, so `two` waits behind `one`
- **AND** the history search is open, and the row `old` is selected
- **WHEN** the server refuses `one`, because the world is not connected
- **THEN** the list shows `two`, and the row `old` is still selected

#### Scenario: A refused text at the limit of the history
- **GIVEN** the history of the current world holds 1000 different texts, and the server holds one more text of the user with a second one behind it
- **AND** the history search is open, and a text in the middle of the list is selected
- **WHEN** the server refuses the first of the two texts, and the user presses Enter and then Down
- **THEN** after Enter the editor holds the text that was selected, and after Down the next newer text of the history

#### Scenario: The world leaves the list
- **GIVEN** the history search is open for `alpha/aria`, and the client also shows `beta/bryn`
- **WHEN** `alpha/aria` leaves the list of the worlds
- **THEN** no modal shows, and `beta/bryn` is the current world

#### Scenario: The fill lands while the search is open
- **GIVEN** the user sent `new` to `alpha/aria` after the start, the journal holds the `typed` event `old` from before the start, and the history search is open with the row `new` selected
- **WHEN** the fill of `alpha/aria` ends
- **THEN** the rows of the list are `old` and `new` from top to bottom, and the row `new` is still selected

#### Scenario: A text of another client while the search is open
- **GIVEN** the history search is open for `alpha/aria`, and the row `one` is selected
- **WHEN** another client records `+who` for `alpha/aria`
- **THEN** the list shows `+who` in its last row, and the row `one` is still selected

### Requirement: Help replaces the search
WHEN the user runs `help-toggle` or `commands-toggle` in the history search, the client SHALL close the search and open the entry view in the layout of that entry, with an empty filter. WHEN that view closes, the editor SHALL hold the text that it held before the search.

#### Scenario: F1 in the search
- **GIVEN** the editor holds `draft`, and the history search is open
- **WHEN** the user presses F1
- **THEN** the title of the modal is `Help`, and the filter row shows `type to filter`
- **AND** after Esc no modal shows, and the editor holds `draft`

### Requirement: The key that opens the search moves up in it
While the history search is open, the key that `[keys]` binds to `history-search` SHALL select the row above. This SHALL not hold for a key that types a character, nor for a key that `[keys.modal]` binds to `none` or to an entry that acts in the history search. Any other key that `[keys.modal]` binds to an entry of another modal, such as `draft-delete`, SHALL do nothing there, and a letter bound this way SHALL not go into the search text.

#### Scenario: A key of the draft list under the key of the search
- **GIVEN** `clients/global.toml` holds `[keys]` with `"ctrl+x" = "history-search"`, and the user sent `one` and `two` to the current world
- **WHEN** the user presses Ctrl+X two times
- **THEN** the row `one` is selected

#### Scenario: A letter of an entry of another modal
- **GIVEN** `clients/global.toml` holds `[keys.modal]` with `"x" = "draft-delete"`, and the history search is open
- **WHEN** the user presses `x` and then `o`
- **THEN** the search is open, and the search row holds `> o`
