# Spec Delta

## MODIFIED Requirements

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
