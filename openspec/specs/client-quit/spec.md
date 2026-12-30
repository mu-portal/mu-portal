# client-quit Specification

## Purpose

Defines how a person leaves the terminal client: the confirm box that a quit opens, the keys that answer it, and what it says about lost text.

## Requirements

### Requirement: A key of client-quit opens the confirm box
WHEN the user presses a key of the entry `client-quit`, the client SHALL open a box with the title `leave the client?` and SHALL keep running. A key sequence and a wheel step that run the entry SHALL do the same. This SHALL hold in the panes, in a modal and in arrange mode. An open modal SHALL close, and SHALL NOT open again after the answer. Arrange mode SHALL stay on. Each editor SHALL keep its text.

#### Scenario: Ctrl+C and Ctrl+D
- **GIVEN** the client runs with the built-in keys on a screen of 80 columns and 24 rows, and the editor holds `hi`
- **WHEN** the user presses Ctrl+C, or presses Ctrl+D
- **THEN** a box with the title `leave the client?` shows, the client still runs, and the editor holds `hi`

#### Scenario: A held key
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user holds Ctrl+D, so that the terminal sends it 30 times
- **THEN** the client still runs, and the box with the title `leave the client?` shows

#### Scenario: A key sequence
- **GIVEN** `clients/global.toml` holds `[keys]` with `"leader q" = "client-quit"`, and Ctrl+G is the leader key
- **WHEN** the user presses Ctrl+G and then Q
- **THEN** a box with the title `leave the client?` shows, and the client still runs

#### Scenario: A wheel step
- **GIVEN** `clients/global.toml` holds `[keys]` with `"wheel-down" = "client-quit"`
- **WHEN** the user turns the mouse wheel down one step over the pane of `main`
- **THEN** a box with the title `leave the client?` shows, and the client still runs

#### Scenario: An open help
- **GIVEN** the help is open with the title `Help`
- **WHEN** the user presses Ctrl+C, and then Esc
- **THEN** after the Ctrl+C the box with the title `leave the client?` shows, and no `Help` shows
- **AND** after the Esc no modal shows, and the client still runs

### Requirement: Only the keys of the confirm context answer the box
WHILE the confirm box is open, a key that the confirm context binds to `modal-run` SHALL end the client. A key that it binds to `modal-close` SHALL close the box. By default, these are Enter and Space, and Esc. Each other key SHALL do nothing. So SHALL a bound key with a modifier, unless the context binds that key with its modifier. Each paste and each mouse event SHALL do nothing.

#### Scenario: Enter leaves
- **GIVEN** the client is attached to a server with a connected world, runs with the built-in keys, and shows the box with the title `leave the client?`
- **WHEN** the user presses Enter
- **THEN** the client leaves the alternate screen, restores the terminal and exits with status 0
- **AND** the server still runs, and `ListWorlds` still returns the world in the state `connected`

#### Scenario: Space leaves
- **GIVEN** the client runs with the built-in keys, and shows the box with the title `leave the client?`
- **WHEN** the user presses Space
- **THEN** the client exits with status 0

#### Scenario: Esc stays
- **GIVEN** the client runs with the built-in keys, the editor holds `hi`, and the box with the title `leave the client?` shows
- **WHEN** the user presses Esc, and then types `x`
- **THEN** no box shows, the client still runs, and the editor holds `hix`

#### Scenario: Another key does nothing
- **GIVEN** the client runs with the built-in keys, the editor holds `hi`, and the box with the title `leave the client?` shows
- **WHEN** the user presses `x`, `y`, `n`, Tab, Up, Backspace, F1, Ctrl+C and Ctrl+D
- **THEN** the client still runs, and the box still shows
- **AND** after Esc the editor holds `hi`, and no modal shows

#### Scenario: A key with a modifier does nothing
- **GIVEN** the client runs with the built-in keys, and the box with the title `leave the client?` shows
- **WHEN** the terminal sends Shift+Enter, Alt+Enter, Ctrl+Space, Shift+Space and Alt+Esc
- **THEN** the client still runs, and the box still shows

#### Scenario: A paste and the mouse do nothing
- **GIVEN** a layout with the editors `editor` and `notes`, `editor` has the input focus and holds `hi`, and the box with the title `leave the client?` shows
- **WHEN** the user pastes `one` with a line break after it, presses the left button on `notes`, and turns the mouse wheel up one step
- **THEN** the client still runs, and the box still shows
- **AND** after Esc `editor` has the input focus and holds `hi`, and each output shows the same rows as before

### Requirement: A key of client-quit can also confirm
WHERE the confirm context binds a key of the entry `client-quit` to `modal-run`, the first press of that key SHALL open the confirm box, and the next press SHALL end the client. The client SHALL NOT refuse such a binding, and SHALL NOT warn of it.

#### Scenario: Ctrl+C confirms
- **GIVEN** `clients/global.toml` holds `[keys.confirm]` with `"ctrl+c" = "modal-run"`
- **WHEN** the user presses Ctrl+C, and then Ctrl+C again
- **THEN** after the first Ctrl+C the client still runs, and the box shows `enter or space leaves, esc stays`
- **AND** after the second Ctrl+C the client exits with status 0

### Requirement: Only an answer closes the confirm box
The confirm box SHALL stay open until the user answers it. A new size of the screen, the start and the end of a catch-up, the loss of the server, a new configuration and a change of the current world SHALL NOT close it. A key for the box SHALL never send the text of an editor.

#### Scenario: A new size
- **GIVEN** the box with the title `leave the client?` shows on a screen of 80 columns and 24 rows
- **WHEN** the terminal becomes 30 columns and 24 rows, and then 80 columns and 24 rows
- **THEN** the box with the title `leave the client?` shows, and the client still runs

#### Scenario: The end of a catch-up
- **GIVEN** a catch-up runs, and the user pressed Ctrl+C
- **WHEN** the catch-up ends
- **THEN** the box with the title `leave the client?` shows over the panes
- **AND** an Enter then ends the client with status 0

#### Scenario: The start of a catch-up
- **GIVEN** the editor holds `hi`, and the box with the title `leave the client?` shows
- **WHEN** a Reset starts a catch-up, and the catch-up ends
- **THEN** the box with the title `leave the client?` shows again, and the editor holds `hi`

#### Scenario: The server is lost
- **GIVEN** the box with the title `leave the client?` shows
- **WHEN** the client loses its server
- **THEN** the box still shows, and an Enter ends the client with status 0

#### Scenario: A new configuration
- **GIVEN** the client runs with the built-in keys, and the box with the title `leave the client?` shows
- **WHEN** the client gets a configuration whose `[keys.confirm]` holds `"y" = "modal-run"`
- **THEN** the box still shows, and `y` ends the client with status 0

### Requirement: The confirm box names the lines that the quit drops
IF lines wait to be sent, THEN the confirm box SHALL show `<count> lines not sent yet are dropped`, or `1 line not sent yet is dropped`, with the count of all the worlds. The row SHALL follow the count while the box is open. IF no line waits, THEN the box SHALL show no such row.

#### Scenario: Two lines wait
- **GIVEN** the user sent `one` and `two`, and the server answered neither
- **WHEN** the user presses Ctrl+C
- **THEN** the box shows `2 lines not sent yet are dropped`

#### Scenario: The count follows
- **GIVEN** the user sent `one` and `two`, the server answered neither, and the user pressed Ctrl+C
- **WHEN** the server takes `one`, and then `two`
- **THEN** after `one` the box shows `1 line not sent yet is dropped`
- **AND** after `two` the box still shows, and holds no `not sent yet`

#### Scenario: Nothing to lose
- **GIVEN** no line waits to be sent, and each draft is saved
- **WHEN** the user presses Ctrl+C
- **THEN** the box holds only its title and the row `enter or space leaves, esc stays`

### Requirement: The confirm box tells that unsaved drafts are lost
IF the quit loses the text of an editor, THEN the confirm box SHALL show `unsaved drafts are lost`. It loses a text if the last save of the draft of that editor failed, if the client has no file for the drafts, or if the text is over 1,048,576 bytes. It also loses each text of an editor of no world, because such an editor has no draft. A save that still runs SHALL NOT count as failed. The row SHALL follow each change while the box is open.

#### Scenario: A file that takes no write
- **GIVEN** the file of the drafts takes no write, the user typed `hi`, and the client warned that the drafts are not saved
- **WHEN** the user presses Ctrl+C
- **THEN** the box shows `unsaved drafts are lost`

#### Scenario: A client with no file
- **GIVEN** a client with no place for the file of the drafts, whose editor holds `hi`
- **WHEN** the user presses Ctrl+C
- **THEN** the box shows `unsaved drafts are lost`

#### Scenario: A text over the limit
- **GIVEN** the editor holds a text of 1,048,577 bytes
- **WHEN** the user presses Ctrl+C
- **THEN** the box shows `unsaved drafts are lost`

#### Scenario: A text at the limit
- **GIVEN** the editor holds a text of 1,048,576 bytes, and its draft is saved
- **WHEN** the user presses Ctrl+C
- **THEN** the box holds no `unsaved drafts`

#### Scenario: A text of no world
- **GIVEN** a server with no world, and the editor holds `hi`
- **WHEN** the user presses Ctrl+C
- **THEN** the box shows `unsaved drafts are lost`

#### Scenario: The draft of another editor
- **GIVEN** a layout with the editors `editor` and `notes`, `notes` holds `hi`, and the draft of `hi` is saved
- **AND** the file of the drafts then takes no write, the user typed `x` in `editor`, and the save of `x` failed
- **WHEN** the user empties `editor` and presses Ctrl+C
- **THEN** the box holds no `unsaved drafts`

#### Scenario: An empty editor
- **GIVEN** the file of the drafts takes no write, and the client warned that the drafts are not saved
- **WHEN** the user empties each editor and presses Ctrl+C
- **THEN** the box holds no `unsaved drafts`

#### Scenario: A save that runs
- **GIVEN** each save of the drafts works, but the save of `hi` did not end yet
- **WHEN** the user presses Ctrl+C
- **THEN** the box holds no `unsaved drafts`

### Requirement: The confirm box starts a save of the drafts
WHEN the confirm box opens, the client SHALL start a save of each draft that changed since its last save. It SHALL also run each failed save again.

#### Scenario: A first save that fails
- **GIVEN** the file of the drafts takes no write, and no save ran yet
- **WHEN** the user types `hi` and presses Ctrl+C before a save of `hi` started
- **THEN** the box shows `unsaved drafts are lost` when the save fails, with no other key

#### Scenario: A file that takes writes again
- **GIVEN** the editor holds `hi`, the save of `hi` failed, and the file of the drafts takes writes again
- **WHEN** the user presses Ctrl+C
- **THEN** the box holds no `unsaved drafts` when the save ends, and still shows

### Requirement: The confirm box names its keys
The confirm box SHALL be a modal in the center of the screen, with the frame, the title and the backdrop of a modal, and with no cursor. Its last row SHALL be `<keys> leaves, <key> stays`. The first part SHALL name the first two keys of `modal-run` in the confirm context, joined with ` or `, or its only key. The second part SHALL name the first key of `modal-close`. A row that does not fit SHALL go on in the next row.

#### Scenario: The default keys
- **GIVEN** the client runs with the built-in keys on a screen of 80 columns and 24 rows
- **WHEN** the user presses Ctrl+C
- **THEN** the box shows `enter or space leaves, esc stays`, and the terminal cursor is hidden

#### Scenario: Other keys
- **GIVEN** `clients/global.toml` holds `[keys.confirm]` with `"enter" = "none"`, `"space" = "none"`, `"esc" = "none"`, `"y" = "modal-run"` and `"n" = "modal-close"`
- **WHEN** the user presses Ctrl+C
- **THEN** the box shows `y leaves, n stays`

#### Scenario: The smallest screen
- **GIVEN** the client runs with the built-in keys on a screen of 40 columns and 8 rows, 2 lines wait to be sent, and the save of a draft failed whose text is in the editor
- **WHEN** the user presses Ctrl+C
- **THEN** the box shows the rows `2 lines not sent yet are dropped`, `unsaved drafts are lost` and `enter or space leaves, esc stays`, each one whole

### Requirement: A small screen asks in its first row
WHILE a quit waits for its answer on a screen under 40 columns or under 8 rows, the first row SHALL show `leave? <key> yes, <key> no`, with the first key of `modal-run` and of `modal-close` in the confirm context. Before it, the row SHALL show `<count> unsent; ` if lines wait, `unsaved draft; ` if a draft is not saved, and `<count> unsent, unsaved draft; ` for both. The client SHALL cut the row at the right edge.

#### Scenario: Nothing to lose
- **GIVEN** the client runs with the built-in keys in a terminal of 30 columns and 24 rows, no line waits, and each draft is saved
- **WHEN** the user presses Ctrl+C, and then Esc
- **THEN** after the Ctrl+C row 1 shows `leave? enter yes, esc no`, and the other rows are empty
- **AND** after the Esc row 1 shows `need 40x8, have 30x24`

#### Scenario: Lines wait
- **GIVEN** the client runs with the built-in keys in a terminal of 39 columns and 24 rows, and 2 lines wait to be sent
- **WHEN** the user presses Ctrl+C
- **THEN** row 1 shows `2 unsent; leave? enter yes, esc no`

#### Scenario: Lines and a draft
- **GIVEN** the client runs with the built-in keys in a terminal of 80 columns and 7 rows, 2 lines wait to be sent, and the save of a draft failed whose text is in the editor
- **WHEN** the user presses Ctrl+C
- **THEN** row 1 shows `2 unsent, unsaved draft; leave? enter yes, esc no`

### Requirement: The box of a catch-up asks in its last part
WHILE a quit waits for its answer during a catch-up, the box of the catch-up SHALL show the question in its last part, in place of `disconnected`. The question SHALL have the words of the requirement "A small screen asks in its first row". The bar and the count of the events SHALL stay.

#### Scenario: The question in the box
- **GIVEN** the client runs with the built-in keys, and a catch-up read 2 of 6 events
- **WHEN** the user presses Ctrl+C
- **THEN** the box of the catch-up shows `2 of 6 events` and `leave? enter yes, esc no`, and no box with the title `leave the client?` shows

#### Scenario: A line waits
- **GIVEN** the client runs with the built-in keys, the user sent `one`, the server did not answer yet, and a Reset started a catch-up
- **WHEN** the user presses Ctrl+C
- **THEN** the box of the catch-up shows `1 unsent; leave? enter yes, esc no`
