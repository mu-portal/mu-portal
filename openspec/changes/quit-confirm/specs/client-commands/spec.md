## ADDED Requirements

### Requirement: The command client-quit leaves if nothing is lost
`/client-quit`, and the entry `client-quit` that the list of commands runs, SHALL end the client at once if the quit loses no text. IF lines wait to be sent, THEN they SHALL open the confirm box of the capability `client-quit` and SHALL NOT end the client. They SHALL do the same if an editor holds a text that is not saved as its draft, or a text of no world. The line of the command itself SHALL NOT count.

#### Scenario: Quit
- **GIVEN** no line waits to be sent, and each draft is saved
- **WHEN** the user types `/client-quit` and presses Enter
- **THEN** the client exits with status 0, and no box with the title `leave the client?` showed
- **AND** the server is still running

#### Scenario: Quit from the list of commands
- **GIVEN** no line waits to be sent, and each draft is saved
- **WHEN** the user presses Ctrl+Shift+P, types `client-quit` and presses Enter
- **THEN** the client exits with status 0

#### Scenario: A line waits
- **GIVEN** the client runs with the built-in keys, and 1 line of `alpha/aria` waits to be sent
- **WHEN** the user types `/client-quit` and presses Enter, and then presses Enter again
- **THEN** after the first Enter the client still runs, and a box with the title `leave the client?` shows `1 line not sent yet is dropped`
- **AND** after the second Enter the client exits with status 0

#### Scenario: A line waits, from the list of commands
- **GIVEN** 1 line of `alpha/aria` waits to be sent
- **WHEN** the user presses Ctrl+Shift+P, types `client-quit` and presses Enter
- **THEN** the client still runs, the list of commands is closed, and a box with the title `leave the client?` shows

#### Scenario: A draft that is not saved
- **GIVEN** a layout with the editors `editor` and `notes`, `notes` holds `hi`, the save of `hi` failed, and `editor` has the input focus
- **WHEN** the user types `/client-quit` and presses Enter
- **THEN** the client still runs, and a box with the title `leave the client?` shows `unsaved drafts are lost`

#### Scenario: A text whose save did not start
- **GIVEN** a client with no place for the file of the drafts, a layout with the editors `editor` and `notes`, and `editor` has the input focus
- **AND** `notes` holds `hi`, and no save of `hi` started
- **WHEN** the user types `/client-quit` and presses Enter
- **THEN** the client still runs, and a box with the title `leave the client?` shows `unsaved drafts are lost`

#### Scenario: Only the draft of the command failed
- **GIVEN** a layout with the editors `editor` and `notes`, `notes` holds `hi`, the draft of `hi` is saved, and `editor` has the input focus
- **AND** the file of the drafts then takes no write, the user typed `/client-quit`, and the save of that line failed
- **WHEN** the user presses Enter
- **THEN** the client exits with status 0, and no box with the title `leave the client?` showed

#### Scenario: Only the command in the editor
- **GIVEN** a client with no place for the file of the drafts, whose one editor is empty, and no line waits to be sent
- **WHEN** the user types `/client-quit` and presses Enter
- **THEN** the client exits with status 0

#### Scenario: A command with no world in focus
- **GIVEN** a server with no world
- **WHEN** the user types `/help-toggle` and presses Enter
- **THEN** the help modal shows a line that holds `world-connect`
- **AND** the client is still running

## REMOVED Requirements

### Requirement: Quit by the command client-quit
**Reason**: The command opens the confirm box in place of a warning and a second command.
**Migration**: The requirement "The command client-quit leaves if nothing is lost" replaces it, and keeps the scenario of a command with no world in focus.
