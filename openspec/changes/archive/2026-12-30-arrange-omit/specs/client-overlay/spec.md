# Spec Delta

## MODIFIED Requirements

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
