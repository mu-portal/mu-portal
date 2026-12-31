# client-overlay Specification

## Purpose

Defines the modal of the terminal client, one box that the client draws over its panes. It covers the place, the size and the scroll of the modal, its key context, the mouse while it is open, and the help modal.

## Requirements

### Requirement: A modal draws over the panes and moves none
The client SHALL show at most one modal. It SHALL draw the modal after every pane, the alert bar and the statusline, so the modal covers them. The client SHALL clear each cell under the modal before it draws the modal. Each pane SHALL keep its place and its rows. Each cell outside the modal SHALL show what it shows with no modal, in the style of `modal-backdrop` added to its own style. The completion menu, the history search, the search view and the draft list SHALL add no backdrop.

#### Scenario: The panes keep their place
- **GIVEN** the client runs on a screen of 80 columns and 24 rows with the fake world `alpha/aria`, and `main` shows the line `hello`
- **WHEN** the user presses F1
- **THEN** a modal shows in the middle of the screen
- **AND** each row of `main` outside the modal shows the same text as before F1
- **AND** the row of the statusline shows the same text as before F1

#### Scenario: Events still show under the modal
- **GIVEN** the help modal is open, and the fake world `alpha/aria` is the current world
- **WHEN** the game sends the line `later`
- **THEN** after the user presses Esc, `main` shows the line `later`

#### Scenario: The completion menu has no backdrop
- **GIVEN** `clients/global.toml` holds `[theme.modal-backdrop]` with `dim = true`, and the user typed `/disc`
- **WHEN** the user presses Ctrl+Space
- **THEN** a modal shows, and no cell outside it has the attribute `dim`

#### Scenario: The history search has no backdrop
- **GIVEN** `clients/global.toml` holds `[theme.modal-backdrop]` with `dim = true`, and the history of the current world holds `one`
- **WHEN** the user presses Ctrl+R
- **THEN** a modal shows, and no cell outside it has the attribute `dim`

#### Scenario: The search view has no backdrop
- **GIVEN** `clients/global.toml` holds `[theme.modal-backdrop]` with `dim = true`
- **WHEN** the user presses Ctrl+F
- **THEN** the search view shows, and no cell outside it has the attribute `dim`

#### Scenario: The draft list has no backdrop
- **GIVEN** `clients/global.toml` holds `[theme.modal-backdrop]` with `dim = true`, and the current world has a draft
- **WHEN** the user runs `/draft-list`
- **THEN** the list shows, and no cell outside it has the attribute `dim`

### Requirement: The content of a modal gives its size
Except the history search, the search view and the draft list, a modal SHALL be as wide as its longest line, plus 2 columns of frame and 2 of padding. The title of the completion menu SHALL count as one of its lines. Its height SHALL be its lines plus 2 rows of frame. The lines of the entry view SHALL be its filter row and its full help layout. The entry view SHALL leave 2 columns left and right, and 1 row above and below. If it does not fit, it SHALL fill that space. The client SHALL center it.

#### Scenario: A modal in the center
- **GIVEN** the client runs on a screen of 120 columns and 40 rows
- **WHEN** the user presses F1
- **THEN** the columns to the left and to the right of the frame of the modal differ in count by at most 1
- **AND** the rows above and below the frame differ in count by at most 1

#### Scenario: A screen too small for the help
- **GIVEN** the client runs on a screen of 40 columns and 12 rows
- **WHEN** the user presses F1
- **THEN** the frame of the modal starts in column 3 and row 2, and ends in column 38 and row 11

#### Scenario: The size follows a resize
- **GIVEN** the help modal is open on a screen of 80 columns and 24 rows
- **WHEN** the screen becomes 50 columns and 14 rows
- **THEN** the frame of the modal ends at least 2 columns before the right edge and at least 1 row before the bottom edge

#### Scenario: A menu narrower than its title
- **GIVEN** the current world is the fake world `alpha/aria`, whose game sent `Al pages: a`
- **WHEN** the user types `page ` and presses Ctrl+Space
- **THEN** the menu lists `Al` under the title `name`, and the menu is 8 columns wide

### Requirement: A modal has a frame and a title
A modal SHALL have a frame with rounded corners in the style of `modal-frame`. Its title SHALL be on the top row of the frame, in the style of `modal-title`. Its lines SHALL be in the style of `modal`. The cells of the modal SHALL keep the background of the terminal unless the theme sets one.

#### Scenario: The frame of the help
- **GIVEN** the client runs with the built-in theme
- **WHEN** the user presses F1
- **THEN** the top left cell of the modal holds `╭`
- **AND** the top row of the frame holds `Help` in the color `#61afef` and bold
- **AND** no cell of the modal has a background color

### Requirement: A modal scrolls its lines
A modal SHALL open at its first line, and the history search, the search view and the draft list at their last. IF its lines do not fit, THEN the bottom of its frame SHALL show the rows in view as `<first>-<last>/<count>`, except in the search view. The entries `modal-up`, `modal-down`, `modal-page-up`, `modal-page-down`, `modal-top` and `modal-bottom` SHALL move the selection of the entry view, the history search and the draft list. A move SHALL scroll the fewest lines to show the selected row.

#### Scenario: Page down in the help
- **GIVEN** the view is open in the help layout on a screen of 80 columns and 24 rows
- **AND** the modal shows its first line on its first row
- **WHEN** the user presses PageDown twice
- **THEN** the selected row shows in the modal
- **AND** the modal no longer shows its first line on its first row
- **AND** the bottom row of the frame holds a range that does not start with `1-`

#### Scenario: Down moves one line
- **GIVEN** the view is open in the help layout, does not fit, and the first entry is selected
- **WHEN** the user presses Down
- **THEN** the second entry is selected
- **AND** the modal still shows its first line on its first row
- **AND** the editor keeps its text and the history of sends is not walked

#### Scenario: The history search opens at its last line
- **GIVEN** the history of the current world holds `t1` to `t20`, sent in this order, on a screen of 80 columns and 24 rows
- **WHEN** the user presses Ctrl+R
- **THEN** the last row of the list shows `t20`
- **AND** the bottom row of the frame holds `11-20/20`

### Requirement: A scroll stays inside the lines of a modal
A scroll SHALL NOT go before the first line or past the last line. The last line SHALL be at most at the last row in view. This SHALL hold after a resize too.

#### Scenario: The scroll stops at the end
- **GIVEN** the help modal is open on a screen of 80 columns and 24 rows
- **WHEN** the user presses End, and then PageDown
- **THEN** the last row in the modal shows the last entry of the registry
- **AND** the bottom row of the frame ends its range with the count of the lines

#### Scenario: Up at the first line
- **GIVEN** the help modal is open and shows its first line
- **WHEN** the user presses Up, PageUp and Home
- **THEN** the modal still shows its first line on its first row

#### Scenario: A modal that fits does not scroll
- **GIVEN** the client runs on a screen of 200 columns and 80 rows, and the help modal is open
- **WHEN** the user presses Down, PageDown and End
- **THEN** the modal still shows its first line on its first row
- **AND** the bottom row of the frame holds no `/`

#### Scenario: A resize after the end
- **GIVEN** the help modal is open on a screen of 80 columns and 24 rows, and the user pressed End
- **WHEN** the screen becomes 200 columns and 80 rows
- **THEN** the modal shows its first line on its first row, and no row of the modal is empty

### Requirement: A modal has its own key context
While the entry view or the history search is open, each key SHALL go to the modal context, and not to the keymap of the panes. The only exception is the key that opens the history search, while that search is open. A key that the context binds SHALL run its entry. An unbound printable character with no modifier or only Shift, and a paste, SHALL go to the filter. Every other unbound key SHALL do nothing. The editor SHALL keep its text, and no key SHALL send a text to a world.

#### Scenario: Typed text does not reach the editor
- **GIVEN** the editor holds `draft`, and the view is open in the help layout
- **WHEN** the user types `xyz`, pastes `pasted`, and presses Enter
- **THEN** the modal is still open
- **AND** the filter row holds `> xyzpasted`
- **AND** after Esc the editor holds `draft`
- **AND** the server records no player event

#### Scenario: An entry of the panes does nothing
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, `alpha/aria` is the current world, and the view is open in the help layout
- **WHEN** the user presses Ctrl+N
- **THEN** after Esc `alpha/aria` is still the current world

#### Scenario: Ctrl+R in the list of commands
- **GIVEN** the history of the current world holds `one`, the view is open in the palette layout, and the user pressed Down one time
- **WHEN** the user presses Ctrl+R
- **THEN** the title of the modal is still `Commands`, and the same row is selected

#### Scenario: A key with no binding in the history search
- **GIVEN** the editor holds `draft`, and the user pressed Ctrl+R
- **WHEN** the user presses Left, Delete and Ctrl+U
- **THEN** the modal is still open, and the search row still holds `> draft`
- **AND** after Esc the editor holds `draft`

### Requirement: The default keys of the modal context
By default, the modal context SHALL bind Esc to `modal-close`, Enter to `modal-run` and Backspace to `modal-erase`. It SHALL bind F1 to `help-toggle`, Ctrl+Shift+P to `commands-toggle`, and Ctrl+C and Ctrl+D to `client-quit`. `client-quit` SHALL close the modal and open the confirm box. Up, Down, PageUp, PageDown, Home and End SHALL run `modal-up`, `modal-down`, `modal-page-up`, `modal-page-down`, `modal-top` and `modal-bottom`. A modal entry SHALL NOT run as a command.

#### Scenario: Ctrl+C still quits
- **GIVEN** no text waits for the server, and the view is open in the help layout
- **WHEN** the user presses Ctrl+C
- **THEN** no `Help` shows, a box with the title `leave the client?` shows, and the client still runs
- **WHEN** the user presses Enter
- **THEN** the client exits with status 0

#### Scenario: Ctrl+D quits from a modal
- **GIVEN** no text waits for the server, and the view is open in the help layout
- **WHEN** the user presses Ctrl+D and then Enter
- **THEN** the client exits with status 0

#### Scenario: Ctrl+C with a text that waits closes the modal
- **GIVEN** 1 line waits to be sent, and the view is open in the help layout
- **WHEN** the user presses Ctrl+C
- **THEN** no `Help` shows
- **AND** a box with the title `leave the client?` shows `1 line not sent yet is dropped`
- **AND** the client still runs

#### Scenario: A modal entry is no command
- **GIVEN** the client runs with the fake world `alpha/aria`, and no modal is open
- **WHEN** the user types `/modal-run` and presses Enter
- **THEN** the screen shows a warning line
- **AND** the editor holds `/modal-run`

### Requirement: The modal closes before the alert bar
IF a modal is open, THEN Esc SHALL run `modal-close` and do nothing else. In the argument step of the entry view, `modal-close` SHALL show the list again. Otherwise it SHALL close the modal. When the modal closes, each pane SHALL show what it shows with no modal. The next key SHALL go to the keymap of the panes, or to the arrange context while arrange mode is on.

#### Scenario: Esc closes the modal and keeps the alert bar
- **GIVEN** the alert bar shows an error, and the view is open in the help layout
- **WHEN** the user presses Esc
- **THEN** no modal shows
- **AND** the alert bar still shows the error
- **AND** after a second Esc the top row of the pane of `main` shows no alert bar

#### Scenario: A box of arrange mode closes
- **GIVEN** `clients/layouts/mine.toml` holds `quiet = ["sent"]` and `place` with the lines `output` and `editor below main`, the layout `mine` is in use, the client got a line of the stream `chan-public` alone, arrange mode is on, and the box `not shown` is open
- **WHEN** the user presses Esc and then `+`
- **THEN** no box shows, and the last row starts with ` ADD`

### Requirement: A modal takes the mouse while it is open
While a modal is open, each step of the mouse wheel SHALL run the binding of `wheel-up` or `wheel-down` in the key context of the modal. The entry view and the history search use the modal context, and the completion menu uses the completion context. By default, both bind `wheel-up` to `modal-up` and `wheel-down` to `modal-down`. Every other mouse event SHALL do nothing. A move SHALL NOT light a rule. A press SHALL NOT close the modal, give the focus to a pane, start a drag or select text.

#### Scenario: A click under the modal
- **GIVEN** the editor has the input focus, the view is open in the help layout, and a second editor shows outside the modal
- **WHEN** the user presses the left button on the second editor
- **THEN** the modal is still open
- **AND** after Esc the first editor still has the input focus

#### Scenario: A move over a rule
- **GIVEN** the view is open in the help layout, and a rule between two panes shows outside the modal
- **WHEN** the mouse moves onto a cell of that rule
- **THEN** the cells of the rule keep the style of `rule`

#### Scenario: The wheel scrolls the modal
- **GIVEN** the view is open in the help layout, and the first entry is selected
- **WHEN** the user turns the wheel down one step
- **THEN** the second entry is selected

#### Scenario: The wheel moves the completion menu
- **GIVEN** the user typed `/la` and pressed Ctrl+Space
- **WHEN** the user turns the wheel down one step
- **THEN** the second row of the menu is selected

#### Scenario: The completion table binds the wheel of the menu
- **GIVEN** `clients/global.toml` holds `[keys.completion]` with `"wheel-down" = "none"`, the user typed `/la`, and pressed Ctrl+Space
- **WHEN** the user turns the wheel down one step
- **THEN** the first row of the menu is still selected

#### Scenario: The wheel moves the history search
- **GIVEN** the history of the current world holds `one` and `two`, sent in this order, and the user pressed Ctrl+R
- **WHEN** the user turns the wheel up one step
- **THEN** the row `one` is selected

### Requirement: The completion menu sits on the editor
A modal of the kind `completion` SHALL put the bottom row of its frame on the row above the editor that has the input focus. If a rule is above that editor, it SHALL go above the rule. Its left edge SHALL be at the column of the `/`, and it SHALL move left to stay inside the screen. Its width SHALL be at most the width of the screen. IF only its frame and some of its rows fit above the editor, THEN it SHALL show the rows that fit, from the first row of the screen.

#### Scenario: Above the editor
- **GIVEN** the layout `default` is in use on a screen of 80 columns and 24 rows, and the user typed `/disc`
- **WHEN** the user presses Ctrl+Space
- **THEN** the bottom row of the frame of the modal is the row above the rule of the editor
- **AND** the left edge of the frame is in column 1
- **AND** the editor row still shows `/disc`

#### Scenario: A short screen
- **GIVEN** the layout `default` is in use on a screen of 80 columns and 8 rows, and the user typed `/la`
- **WHEN** the user presses Ctrl+Space
- **THEN** the frame of the modal starts in row 1 and ends above the rule of the editor
- **AND** the bottom row of the frame shows the rows in view as `1-<rows>/8`
- **AND** the editor row still shows `/la`

#### Scenario: A narrow screen
- **GIVEN** the client runs on a screen of 40 columns and 24 rows with a world whose name is 50 characters long, and the user typed `/world-connect `
- **WHEN** the user presses Ctrl+Space
- **THEN** the frame of the modal starts in column 1 and ends in column 40

### Requirement: The completion menu needs room above the editor
The frame and one row of the completion menu need 3 columns and 3 rows. IF they fit neither above nor below the editor, THEN `completion-menu` SHALL do nothing.

#### Scenario: No room above the editor
- **GIVEN** the client runs on a screen of 80 columns and 24 rows, the user typed `/disc`, and the screen changes to 80 columns and 3 rows
- **WHEN** the user presses Ctrl+Space, and the screen changes back to 80 columns and 24 rows
- **THEN** no modal shows, and the editor holds `/disc`

#### Scenario: No room on a screen of 2 columns
- **GIVEN** the client runs on a screen of 80 columns and 24 rows, the user typed `/disc`, and the screen changes to 2 columns and 24 rows
- **WHEN** the user presses Ctrl+Space, and the screen changes back to 80 columns and 24 rows
- **THEN** no modal shows, and the editor holds `/disc`

#### Scenario: An editor at the top of the screen
- **GIVEN** a layout whose first block on a screen of 80 columns and 24 rows is the editor, and the user typed `/disc`
- **WHEN** the user presses Ctrl+Space
- **THEN** the top row of the frame of the modal is the first row below the editor and the rule under it
- **AND** the editor row still shows `/disc`

### Requirement: The completion menu has its own key context
WHILE a modal of the kind `completion` is open, each key SHALL go to the completion context and not to the modal context. A key that the completion context binds SHALL run its entry. A printable character that it does not bind SHALL go to the editor. A paste SHALL close the menu and go to the editor. Each other key SHALL close the menu and then go to the keymap of the panes. A key that the panes bind to `editor-send` or `editor-send-lines` SHALL only close the menu.

#### Scenario: A letter reaches the editor
- **GIVEN** the user typed `/dis` and pressed Ctrl+Space
- **WHEN** the user types `c`
- **THEN** the editor holds `/disc`, and the menu is still open

#### Scenario: Left closes the menu
- **GIVEN** the user typed `/disc` and pressed Ctrl+Space
- **WHEN** the user presses Left and types `x`
- **THEN** no modal shows, and the editor holds `/disxc`

#### Scenario: Up closes the menu
- **GIVEN** the user typed `/disc` and pressed Ctrl+Space
- **WHEN** the user presses Up
- **THEN** no modal shows
- **AND** the editor shows what Up gives with no menu open

#### Scenario: A paste closes the menu
- **GIVEN** the user typed `/dis` and pressed Ctrl+Space
- **WHEN** the user pastes `c x`
- **THEN** no modal shows, and the editor holds `/disc x`

### Requirement: The default keys of the completion context
By default, the completion context SHALL bind Tab to `modal-down`, Shift+Tab to `modal-up`, Enter to `modal-run`, Esc and Ctrl+Space to `modal-close`, Backspace to `modal-erase`, and Ctrl+C and Ctrl+D to `client-quit`. It SHALL bind no other key. The modal context SHALL keep its default keys.

#### Scenario: Tab moves the selection of the menu
- **GIVEN** the user typed `/la` and pressed Ctrl+Space
- **WHEN** the user presses Tab, then Shift+Tab
- **THEN** after the Tab the second row of the menu is selected
- **AND** after the Shift+Tab the first row is selected

#### Scenario: Ctrl+Space closes the menu
- **GIVEN** the user typed `/disc` and pressed Ctrl+Space
- **WHEN** the user presses Ctrl+Space
- **THEN** no modal shows, and the editor holds `/disc`

#### Scenario: Ctrl+D quits from the menu
- **GIVEN** no text waits for the server, and the user typed `/la` and pressed Ctrl+Space
- **WHEN** the user presses Ctrl+D and then Enter
- **THEN** after the Ctrl+D no menu shows, and a box with the title `leave the client?` shows
- **AND** after the Enter the client exits with status 0, and no text goes to a world

#### Scenario: Tab in the help does nothing
- **GIVEN** the view is open in the help layout, and the first entry is selected
- **WHEN** the user presses Tab
- **THEN** the first entry is still selected

### Requirement: The completion menu goes below the editor
IF the frame and one row of the completion menu do not fit above the editor, but they fit below it, THEN the menu SHALL put the top row of its frame on the row below the editor. If a rule is below that editor, it SHALL go below the rule. Its left edge and its width SHALL follow the same rules as above the editor. IF the frame and all its rows do not fit below the editor, THEN it SHALL show the rows that fit, down to the last row of the screen.

#### Scenario: An editor at the top of the screen
- **GIVEN** a layout whose first block on a screen of 80 columns and 24 rows is the editor, and the user typed `/disc`
- **WHEN** the user presses Ctrl+Space
- **THEN** the top row of the frame of the modal is the first row below the editor and the rule under it
- **AND** the editor row still shows `/disc`

### Requirement: A resize closes a completion menu with no room
WHEN a resize leaves an open completion menu no room for its frame and one row, above or below the editor, the client SHALL close the menu. The text of the editor SHALL NOT change. Each key after that SHALL go where it goes with no menu open.

#### Scenario: A resize to a short screen
- **GIVEN** the layout `default` is in use on a screen of 80 columns and 24 rows, the user typed `/disc` and pressed Ctrl+Space, and the menu is open
- **WHEN** the screen changes to 80 columns and 3 rows
- **THEN** no modal shows, and the editor holds `/disc`
- **AND** when the screen changes back to 80 columns and 24 rows, no modal shows

#### Scenario: A resize to a narrow screen
- **GIVEN** the layout `default` is in use on a screen of 80 columns and 24 rows, the user typed `/disc` and pressed Ctrl+Space, and the menu is open
- **WHEN** the screen changes to 2 columns and 24 rows
- **THEN** no modal shows, and the editor holds `/disc`
