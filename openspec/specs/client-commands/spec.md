# client-commands Specification

## Purpose
Defines the registry of what the player can ask the terminal client to do, and the client commands: a line that starts with `/` and goes to the client, not to the game.

## Requirements

### Requirement: One registry names each entry
The client SHALL have one registry of entries. Each entry SHALL have a unique name in lowercase words joined with `-`, and a description of one line. Its argument SHALL be none, an optional world, a required world, text, the name of a block of the layout, or the name of a layout. A key of the keymap SHALL reach the client only through an entry. A command SHALL reach the client only through an entry. The help SHALL list the entries from the same registry.

#### Scenario: Help lists the entries
- **GIVEN** the client runs
- **WHEN** the user types `/help-toggle` and presses Enter
- **THEN** the help modal shows a line that holds `world-connect`
- **AND** the help modal shows a line that holds `world-next`
- **AND** the server records no player event

#### Scenario: An entry takes the id of a block
- **GIVEN** the layout in use holds the lines `output`, `editor below main` and `editor as scratch right of editor`
- **WHEN** the client lists the values of the argument of the entry `block-hide`
- **THEN** the values are `main`, `editor` and `scratch`

### Requirement: Each front end runs an entry the same way
A key, a command and the entry view SHALL only choose an entry and its argument. The client SHALL run the entry the same way for each of them. An entry that acts on the text of the editor SHALL NOT run from a command, because the command is that text. A key can run every entry, an editing entry included, and its binding gives the argument of an entry that needs one. The palette layout of the entry view can run every entry, an editing entry included.

#### Scenario: A key and a command give the same focus
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user presses Alt+Right, or types `/world-next` and presses Enter
- **THEN** in both cases the top row shows `[beta/bryn]`

#### Scenario: An editing entry is not a command
- **WHEN** the user types `/editor-undo` and presses Enter
- **THEN** the screen shows a warning line that contains `not a command`
- **AND** the editor holds `/editor-undo`

#### Scenario: The palette and a key give the same focus
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user presses Ctrl+Shift+P, types `world-next` and presses Enter
- **THEN** the top row shows `[beta/bryn]`, as after Alt+Right

### Requirement: A line that starts with a slash is a command
A command is a text of one line that starts with `/` and not with `//`. Enter and Alt+Enter SHALL run a command and SHALL NOT send it to the game. The first word after `/` SHALL name an entry, and the rest SHALL be its argument. A command that runs SHALL clear the editor. A text of several lines SHALL NOT run a command.

#### Scenario: A command does not reach the game
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user types `/world-next` and presses Enter
- **THEN** the server records no player event
- **AND** the editor is empty

#### Scenario: Several lines are not a command
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user types `/client-quit`, presses Ctrl+J, types `two` and presses Alt+Enter
- **THEN** the server records the player events `/client-quit` and `two` for `alpha/aria`
- **AND** the client is still running

### Requirement: Two slashes send one slash
If the text is one line that starts with `//`, the client SHALL send it without its first `/`.

#### Scenario: An escaped slash
- **GIVEN** the current world is the fake world `alpha/aria`
- **WHEN** the user types `//me waves` and presses Enter
- **THEN** the server records a player event `/me waves` for `alpha/aria`

### Requirement: A bad command keeps its text
A bad command names no entry, or an entry that does not run as a command. It can also lack a required world, or name a world that the client does not hold. It can also give an argument to an entry that takes none. An argument of only spaces SHALL count as no argument. For a bad command, the client SHALL show a warning line that says why. The text SHALL stay in the editor, and the client SHALL send nothing.

#### Scenario: An unknown command
- **WHEN** the user types `/fly` and presses Enter
- **THEN** the screen shows a warning line that contains `unknown command`
- **AND** the editor holds `/fly`

#### Scenario: A missing world
- **WHEN** the user types `/world-switch` and presses Enter
- **THEN** the screen shows a warning line that contains `needs a world`
- **AND** the editor holds `/world-switch`

#### Scenario: An argument to an entry that takes none
- **WHEN** the user types `/client-quit now` and presses Enter
- **THEN** the screen shows a warning line that contains `takes no argument`
- **AND** the editor holds `/client-quit now`
- **AND** the client is still running

#### Scenario: An unknown world
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** the user types `/world-switch gamma/gil` and presses Enter
- **THEN** the screen shows a warning line that contains `gamma/gil`
- **AND** the editor holds `/world-switch gamma/gil`

### Requirement: Connect and disconnect a world by command
`/world-connect` SHALL ask the server to connect the world that it names, and `/world-disconnect` to disconnect it. With no world, each SHALL act on the current world. With no world and no current world, it SHALL be a bad command. If the server refuses, the client SHALL show the reason as a warning line.

#### Scenario: Connect the world in focus
- **GIVEN** the current world is the fake world `alpha/aria`, and a test disconnected it through the API
- **WHEN** the user types `/world-connect` and presses Enter
- **THEN** the server connects `alpha/aria`
- **AND** the screen shows `Welcome, aria.` after the disconnect

#### Scenario: Disconnect a named world
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/world-disconnect beta/bryn` and presses Enter
- **THEN** the server reports `beta/bryn` as disconnected
- **AND** `alpha/aria` is still connected

#### Scenario: A key bound to connect with no world in focus
- **GIVEN** `clients/global.toml` holds `[keys]` with `"alt+c" = "world-connect"`, and a server serves that directory with no world
- **WHEN** the user starts `mu client` and presses Alt+C
- **THEN** the screen shows a warning line that contains `no current world`
- **AND** the client is still running

#### Scenario: Connect with no world in focus
- **GIVEN** a server with no world
- **WHEN** the user types `/world-connect` and presses Enter
- **THEN** the screen shows a warning line that contains `no current world`
- **AND** the editor holds `/world-connect`

#### Scenario: A trailing space is no argument
- **GIVEN** the current world is the fake world `alpha/aria`, and a test disconnected it through the API
- **WHEN** the user types `/world-connect ` with a trailing space and presses Enter
- **THEN** the server connects `alpha/aria`

#### Scenario: Disconnect an unknown world
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** the user types `/world-disconnect gamma/gil` and presses Enter
- **THEN** the screen shows a warning line that contains `gamma/gil`
- **AND** `alpha/aria` is still connected

### Requirement: Switch to a world by name or by place
`/world-switch <world>` SHALL make that world the current world. `/world-switch <n>`, with `<n>` one digit from 1 to 9, SHALL make the world at that place in the top row the current world. If no world is at that place, the command SHALL do nothing and show no notice. A text that is no place and names no world SHALL give a warning that names the text.

#### Scenario: Focus by name
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/world-switch beta/bryn` and presses Enter
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A world with a trailing space
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/world-switch beta/bryn ` with a trailing space and presses Enter
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: A place
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/world-switch 2` and presses Enter
- **THEN** the top row shows `[beta/bryn]`

#### Scenario: No world at the place
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/world-switch 3` and presses Enter
- **THEN** the top row shows `[alpha/aria]`, and the screen shows no warning line

#### Scenario: A number that is no place
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/world-switch 12` and presses Enter
- **THEN** a warning line contains `no world is named 12`, and the top row shows `[alpha/aria]`

#### Scenario: The digit zero
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/world-switch 0` and presses Enter
- **THEN** a warning line contains `no world is named 0`, and the top row shows `[alpha/aria]`

#### Scenario: The last place
- **GIVEN** a server with nine fake worlds, of which `iota/ivy` is the last in the top row, and the current world is the first one
- **WHEN** the user types `/world-switch 9` and presses Enter
- **THEN** the top row shows `[iota/ivy]`

#### Scenario: A digit for another command
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/world-connect 2` and presses Enter
- **THEN** a warning line contains `no world is named 2`

### Requirement: Each entry has one group
Each entry of the registry SHALL have one group. The groups SHALL be, in order, `Editor`, `Completion`, `History`, `Scroll`, `Search`, `Worlds`, `Blocks`, `Layouts`, `Arrange`, `Modal` and `Client`. Each group SHALL hold at least one entry.

#### Scenario: Each group holds an entry
- **GIVEN** the client runs on a screen of 120 columns and 200 rows
- **WHEN** the user presses F1
- **THEN** a row of an entry shows under each of the eleven headings
- **AND** `editor-send` shows under `Editor`, `world-connect` under `Worlds`, `layout-use` under `Layouts`, `modal-run` under `Modal` and `client-quit` under `Client`

### Requirement: Each entry name follows the dictionary
Each entry name SHALL be a noun, then a verb, then an optional detail, joined with `-`. The noun SHALL be a noun that the dictionary of the commands lists for the group of the entry, and the verb SHALL be a verb that the dictionary lists. Each noun SHALL belong to one group. A number at the end of a name, as in `arrange-pick-3`, SHALL count as its detail.

#### Scenario: Every entry of the registry
- **WHEN** a test reads each entry of the registry with its group, and the dictionary of the commands
- **THEN** each name starts with a noun of the dictionary for its group, and its second word is a verb of the dictionary

#### Scenario: A noun that belongs to another group
- **GIVEN** a registry with the entry `world-next` in the group `Editor`
- **WHEN** a test checks the registry against the dictionary
- **THEN** the check names `world-next` and the group `Worlds`

#### Scenario: A verb first
- **GIVEN** a registry with the entry `refresh-player-names` in the group `Worlds`
- **WHEN** a test checks the registry against the dictionary
- **THEN** the check names `refresh-player-names`

### Requirement: An old entry name is an unknown command
IF the user types a command with a name that a change renamed or removed, THEN the client SHALL treat it as any unknown command: it SHALL keep the text in the editor and show a warning that names the command. No old name SHALL run an entry. The first word of a command SHALL be its whole entry name: the client SHALL NOT join it with the next word into an entry name.

#### Scenario: A typed old name
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/focus-2` and presses Enter
- **THEN** a warning line holds `focus-2`
- **AND** the top row shows `[alpha/aria]`
- **AND** the editor holds `/focus-2`

#### Scenario: An old name with a word after it
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/search open door` and presses Enter
- **THEN** a warning line holds `unknown command /search`
- **AND** the editor holds `/search open door`

#### Scenario: Two words of an entry name
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/block hide main` and presses Enter
- **THEN** a warning line holds `unknown command /block`
- **AND** the editor holds `/block hide main`

#### Scenario: An old name in the palette
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses Ctrl+Shift+P and types `refresh-player-names`
- **THEN** the view shows no row of `refresh-player-names`

#### Scenario: A typed entry of a place
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/world-switch-2` and presses Enter
- **THEN** a warning line holds `unknown command /world-switch-2`
- **AND** the top row shows `[alpha/aria]`
- **AND** the editor holds `/world-switch-2`

#### Scenario: The typed old name of the tab step
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, and the current world is `alpha/aria`
- **WHEN** the user types `/tab-next` and presses Enter
- **THEN** a warning line holds `unknown command /tab-next`
- **AND** the editor holds `/tab-next`

#### Scenario: An entry of a place in the palette
- **GIVEN** the client runs with the built-in keys
- **WHEN** the user presses Ctrl+Shift+P and types `world-switch-2`
- **THEN** the view shows no row of `world-switch-2`

### Requirement: The entries of a pane tab are in the group Blocks
The dictionary of the commands SHALL hold the noun `pane-tab` in the group `Blocks`, and SHALL NOT hold the noun `tab`. The registry SHALL hold the entries `pane-tab-next` and `pane-tab-prev`, each with an optional block name, and the entry `pane-tab-send`, with a text, all in the group `Blocks`. `pane-tab-send` SHALL run from a command, from the entry view and from a key whose binding gives it a text. It SHALL have no default key.

#### Scenario: The help lists the entries of a tab
- **GIVEN** the client runs on a screen of 120 columns and 200 rows
- **WHEN** the user presses F1
- **THEN** `pane-tab-next`, `pane-tab-prev` and `pane-tab-send` show under the heading `Blocks`

#### Scenario: The dictionary holds the noun
- **WHEN** a test reads each entry of the registry with its group, and the dictionary of the commands
- **THEN** `pane-tab-next`, `pane-tab-prev` and `pane-tab-send` pass the check of the dictionary, the dictionary holds the noun `pane-tab` only in the group `Blocks`, and it holds no noun `tab`

#### Scenario: No default key sends a text
- **WHEN** a test reads each binding of the built-in keys
- **THEN** no binding runs `pane-tab-send`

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
