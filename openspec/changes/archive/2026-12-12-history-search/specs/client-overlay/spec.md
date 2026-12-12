# Spec Delta

## MODIFIED Requirements

### Requirement: A modal draws over the panes and moves none
The client SHALL show at most one modal. It SHALL draw the modal after every pane, the alert bar and the statusline, so the modal covers them. The client SHALL clear each cell under the modal before it draws the modal. Each pane SHALL keep its place and its rows. Each cell outside the modal SHALL show what it shows with no modal, in the style of `modal-backdrop` added to its own style. The completion menu and the history search SHALL add no backdrop.

#### Scenario: The panes keep their place
- **GIVEN** the client runs on a screen of 80 columns and 24 rows with the fake world `alpha/aria`, and `main` shows the line `hello`
- **WHEN** the user presses F1
- **THEN** a modal shows in the middle of the screen
- **AND** each row of `main` outside the modal shows the same text as before F1
- **AND** the row of the statusline shows the same text as before F1

#### Scenario: Events still show under the modal
- **GIVEN** the help modal is open, and the fake world `alpha/aria` has the focus
- **WHEN** the game sends the line `later`
- **THEN** after the user presses Esc, `main` shows the line `later`

#### Scenario: The completion menu has no backdrop
- **GIVEN** `clients/global.toml` holds `[theme.modal-backdrop]` with `dim = true`, and the user typed `/disc`
- **WHEN** the user presses Ctrl+Space
- **THEN** a modal shows, and no cell outside it has the attribute `dim`

#### Scenario: The history search has no backdrop
- **GIVEN** `clients/global.toml` holds `[theme.modal-backdrop]` with `dim = true`, and the history of the world in focus holds `one`
- **WHEN** the user presses Ctrl+R
- **THEN** a modal shows, and no cell outside it has the attribute `dim`

### Requirement: The content of a modal gives its size
Except for the history search, a modal SHALL be as wide as its longest line, plus 2 columns of frame and 2 of padding. The title of the completion menu SHALL count as one of its lines. Its height SHALL be its lines, plus 2 rows of frame. The lines of the entry view SHALL be its filter row and the rows of its full help layout. The entry view SHALL leave 2 columns left and right, and 1 row above and below. If it does not fit, it SHALL fill that space. The client SHALL center it.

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
- **GIVEN** the client runs with the fake world `alpha/aria`, and the editor holds `/qui`
- **WHEN** the user presses Ctrl+Space
- **THEN** the menu lists `quit` under the title `command`, and the menu is 11 columns wide

### Requirement: A modal scrolls its lines
A modal SHALL open at its first line, and the history search at its last line. IF the lines of a modal do not fit, THEN the bottom row of its frame SHALL show the rows in view as `<first>-<last>/<count>`. The move entries `modal-up`, `modal-down`, `modal-page-up`, `modal-page-down`, `modal-top` and `modal-bottom` SHALL move the selection of the entry view and of the history search. The modal SHALL scroll the fewest lines that bring the selected row into view.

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
- **GIVEN** the history of the world in focus holds `t1` to `t20`, sent in this order, on a screen of 80 columns and 24 rows
- **WHEN** the user presses Ctrl+R
- **THEN** the last row of the list shows `t20`
- **AND** the bottom row of the frame holds `11-20/20`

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
- **GIVEN** the fake worlds `alpha/aria` and `beta/bryn`, `alpha/aria` has the focus, and the view is open in the help layout
- **WHEN** the user presses Ctrl+N
- **THEN** after Esc `alpha/aria` still has the focus

#### Scenario: Ctrl+R in the list of commands
- **GIVEN** the history of the world in focus holds `one`, the view is open in the palette layout, and the user pressed Down one time
- **WHEN** the user presses Ctrl+R
- **THEN** the title of the modal is still `Commands`, and the same row is selected

#### Scenario: A key with no binding in the history search
- **GIVEN** the editor holds `draft`, and the user pressed Ctrl+R
- **WHEN** the user presses Left, Delete and Ctrl+U
- **THEN** the modal is still open, and the search row still holds `> draft`
- **AND** after Esc the editor holds `draft`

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
- **GIVEN** the history of the world in focus holds `one` and `two`, sent in this order, and the user pressed Ctrl+R
- **WHEN** the user turns the wheel up one step
- **THEN** the row `one` is selected
