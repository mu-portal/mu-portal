# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A text runs a command or goes to the world in focus`
- TO: `### Requirement: A text runs a command or goes to the current world`

- FROM: `### Requirement: A move of the focus counts in the shown list`
- TO: `### Requirement: A change of the current world counts in the shown list`

## MODIFIED Requirements

### Requirement: A snapshot gives the present state
A snapshot SHALL hold a revision number, the worlds, the current world, the layout, and the notices that show now. For each pane it SHALL hold the id, the number of the oldest line and the number of the newest line. IF a pane has no line, THEN the snapshot SHALL give no newest number. The oldest number SHALL then be the one of the next line. It SHALL hold no text of a line.

#### Scenario: A world with lines
- **GIVEN** a core with the worlds `alpha/aria` and `beta/bryn`, and `alpha/aria` has the focus
- **WHEN** the game of `alpha/aria` sends `one` and `two`, and the client takes a snapshot
- **THEN** the snapshot names both worlds and the focus `alpha/aria`
- **AND** the pane of `main` of `alpha/aria` has the oldest line 0 and the newest line 1

#### Scenario: No world
- **GIVEN** a core whose first list of the worlds is empty
- **WHEN** the client takes a snapshot
- **THEN** the snapshot has no world and no focus, and it has the pane of `main` of no world

#### Scenario: A pane with no line
- **GIVEN** a pane with the lines 0 to 9
- **WHEN** the server sends a Reset to an empty journal, and the client takes a snapshot
- **THEN** the pane has the same id, the oldest number 10 and no newest number

#### Scenario: A pane that the layout hides and shows again
- **GIVEN** the pane of the output `side` has the lines 0 to 4
- **WHEN** the client hides `side` and then places it again
- **THEN** the pane of `side` has the same id and the lines 0 to 4, and no other pane has that id

#### Scenario: A world without the focus gets a line
- **GIVEN** a core with the worlds `alpha/aria` and `beta/bryn`, and `alpha/aria` has the focus
- **WHEN** the game of `beta/bryn` sends a line, and the client takes a snapshot
- **THEN** the snapshot marks `beta/bryn` as unseen, and it does not mark `alpha/aria`

### Requirement: A text runs a command or goes to the current world
A client SHALL give the core a typed text. A text that is a command SHALL run, with the rules of the client commands. Any other text SHALL go to the current world. The core SHALL tell the client whether it took the text. The client then clears its editor. A text that the core took SHALL go into the history of the current world.

#### Scenario: A line for the game
- **GIVEN** the world `alpha/aria` has the focus
- **WHEN** the client gives the text `look`
- **THEN** the core took the text, it sends `look` to `alpha/aria`, and the history of `alpha/aria` ends with `look`

#### Scenario: A command that every client has
- **GIVEN** the worlds `alpha/aria` and `beta/bryn`, and `alpha/aria` has the focus
- **WHEN** the client gives the text `/world-switch beta/bryn`
- **THEN** the core took the text, and `beta/bryn` has the focus

#### Scenario: A bad command
- **WHEN** the client gives the text `/nosuch`
- **THEN** the core did not take the text, and a warning has the text `unknown command /nosuch`

#### Scenario: No world has the focus
- **GIVEN** no world has the focus
- **WHEN** the client gives the text `look`
- **THEN** the core did not take the text, and a warning contains `the line goes nowhere`

### Requirement: A client adds its own commands
A client SHALL be able to give the core a list of its own commands. The core SHALL check the text of such a command as it checks its own commands. It SHALL then give the name and the argument back to the client, and it SHALL run nothing. The matches for a command SHALL hold the commands of the client and the commands of the core.

#### Scenario: A command of the client
- **GIVEN** a client with the command `scroll-top` of its own
- **WHEN** the client gives the text `/scroll-top`
- **THEN** the core took the text, and it gives `scroll-top` back with no argument

#### Scenario: An argument that a command of the client does not take
- **GIVEN** a client with the command `scroll-top` of its own, which takes no argument
- **WHEN** the client gives the text `/scroll-top 3`
- **THEN** the core did not take the text, and a warning has the text `/scroll-top takes no argument`

#### Scenario: A command that another client has
- **GIVEN** a client with no command of its own
- **WHEN** the client gives the text `/scroll-top`
- **THEN** the core did not take the text, and a warning has the text `unknown command /scroll-top`

#### Scenario: The matches of a command
- **GIVEN** a client with the command `editor-next` of its own
- **WHEN** the client asks for the matches of `/next`
- **THEN** the matches hold `editor-next` and `world-next`

### Requirement: The alert and the layout have an id
A snapshot SHALL give an id to the alert that shows, and an id to the layout on the screen. Two alerts SHALL NOT have the same id, also if their texts are the same. Two layouts with another name or another content SHALL NOT have the same id. WHILE the alert or the layout stays the same, its id SHALL stay the same.

#### Scenario: Two alerts with one text
- **GIVEN** a warning with the text `unknown command /nosuch` shows, and the client took a snapshot
- **WHEN** the user runs the command `/nosuch` again, and the client takes a snapshot
- **THEN** the listener gets a change that names the notices
- **AND** the alert of the new snapshot has the same text and another id

#### Scenario: A layout changes
- **GIVEN** the client took a snapshot
- **WHEN** a command puts the output `side` on the screen, and the client takes a snapshot
- **THEN** the layout of the new snapshot has another id

#### Scenario: The same content under another name
- **GIVEN** the client took a snapshot with the layout `mine`
- **WHEN** a configuration gives the same plan under the name `other`, and the client takes a snapshot
- **THEN** the layout of the new snapshot has another id

#### Scenario: Alerts of two worlds
- **GIVEN** a warning of `alpha/aria` and a warning of `beta/bryn` with the same text
- **WHEN** the client takes a snapshot with each of the two current worlds
- **THEN** the alerts of the two snapshots have two ids

#### Scenario: A line comes
- **GIVEN** an alert shows, and the client took a snapshot
- **WHEN** the game sends a line, and the client takes a snapshot
- **THEN** the alert and the layout of the new snapshot have the same ids as before

### Requirement: A command says what the client showed
With each command and each typed text, a client SHALL give the world that it showed in focus, the worlds in the order that it showed, and the ids of the alert and of the layout that it showed. A command that can name a world and names none SHALL act on the world that the client showed in focus, also if another world has the focus in the core. IF that world does not show in the core, THEN the command SHALL change nothing, and a warning SHALL name the world.

#### Scenario: The focus moved before a connect
- **GIVEN** the client showed `alpha/aria` as the current world, and `beta/bryn` has the focus in the core
- **WHEN** the client runs the command `world-connect`, `world-disconnect` or `players-refresh` with no world
- **THEN** the core makes that call to the server for `alpha/aria`, and no call for `beta/bryn`

#### Scenario: The shown world left the list
- **GIVEN** the client showed `alpha/aria` as the current world, and a new list of the worlds does not hold it
- **WHEN** the client runs the command `world-connect`, `world-disconnect` or `players-refresh` with no world
- **THEN** the core makes no call to the server, and a warning has the text `no world is named alpha/aria`

#### Scenario: The client showed no world
- **GIVEN** the client showed no world, and then the first world came and has the focus in the core
- **WHEN** the client runs the command `world-connect` with no world
- **THEN** the core makes no call to the server, and a warning contains `no world has the focus`

#### Scenario: A command that names its world
- **GIVEN** the client showed `alpha/aria` as the current world
- **WHEN** the client runs the command `world-connect` for `beta/bryn`
- **THEN** the core asks the server to connect `beta/bryn`

### Requirement: A change of the current world counts in the shown list
The commands `world-switch-1` to `world-switch-9` SHALL give the focus to the world at that place of the list that the client showed. `world-next` and `world-prev` SHALL start at the world that the client showed in focus, and SHALL take the next world of that list that still shows in the core. IF the world at the place left the list, THEN the focus SHALL stay, and a warning SHALL name the world. With no world to take, the focus SHALL stay with no warning.

#### Scenario: A new world before the place
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and then the world `alpha/zed` came between them
- **WHEN** the client runs the command `world-switch-2`
- **THEN** `beta/bryn` has the focus

#### Scenario: A typed place
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and then the world `alpha/zed` came between them
- **WHEN** the client gives the text `/world-switch-2`
- **THEN** the core took the text, and `beta/bryn` has the focus

#### Scenario: The world at the place left the list
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and a new list of the worlds does not hold `beta/bryn`
- **WHEN** the client runs the command `world-switch-2`
- **THEN** `alpha/aria` still has the focus, and a warning has the text `no world is named beta/bryn`

#### Scenario: A place past the end of the list
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and then the world `gamma/gil` came after them
- **WHEN** the client runs the command `world-switch-3`
- **THEN** the focus stays, and the listener gets no change

#### Scenario: The focus moved before a step
- **GIVEN** the client showed the worlds `alpha/aria`, `beta/bryn` and `gamma/gil` with `alpha/aria` as the current world, and `beta/bryn` has the focus in the core
- **WHEN** the client runs the command `world-next`
- **THEN** `beta/bryn` has the focus

#### Scenario: The next world left the list
- **GIVEN** the client showed the worlds `alpha/aria`, `beta/bryn` and `gamma/gil` with `alpha/aria` as the current world, and a new list of the worlds does not hold `beta/bryn`
- **WHEN** the client runs the command `world-next`
- **THEN** `gamma/gil` has the focus

#### Scenario: The shown world in focus left the list
- **GIVEN** the client showed the worlds `alpha/aria`, `beta/bryn` and `gamma/gil` with `alpha/aria` as the current world, and a new list of the worlds does not hold `alpha/aria`, so `beta/bryn` has the focus in the core
- **WHEN** the client runs the command `world-prev`
- **THEN** `gamma/gil` has the focus

#### Scenario: A step back over the start
- **GIVEN** the client showed the worlds `alpha/aria`, `beta/bryn` and `gamma/gil` with `alpha/aria` as the current world, and a new list of the worlds does not hold `gamma/gil`
- **WHEN** the client runs the command `world-prev`
- **THEN** `beta/bryn` has the focus

#### Scenario: No other shown world is left
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn` with `alpha/aria` as the current world, and a new list of the worlds does not hold `beta/bryn`
- **WHEN** the client runs the command `world-next`
- **THEN** `alpha/aria` still has the focus, and the listener gets no change

### Requirement: A change of the layout needs the shown layout
IF another world has the focus in the core than the client showed, or if the layout on the screen has another id, THEN a command that changes, saves or chooses the layout of the screen SHALL change nothing and save nothing. A warning SHALL have the text `the layout on the screen changed first, so this command changed nothing`. The command `layout-use` sets the layout of the device, so it SHALL run in each case.

#### Scenario: Each command after a change of the layout
- **GIVEN** the client took a snapshot, and then a configuration gave the current world another layout
- **WHEN** the client runs, with a good argument, one of the commands `block-place`, `block-hide`, `block-size`, `output-set` with a new value, `quiet-set` with a new value, `plan-insert`, `plan-delete`, `plan-edit`, `layout-save`, `layout-use-world` and `layout-next`
- **THEN** the layout stays, the core makes no call to the server, and the warning comes

#### Scenario: Each command after a move of the focus
- **GIVEN** the client showed `alpha/aria` as the current world, and `beta/bryn` has the focus in the core with the same layout
- **WHEN** the client runs, with a good argument, one of the commands `block-place`, `block-hide`, `block-size`, `output-set` with a new value, `quiet-set` with a new value, `plan-insert`, `plan-delete`, `plan-edit`, `layout-save`, `layout-use-world` and `layout-next`
- **THEN** the layout stays, the core makes no call to the server, and the warning comes

#### Scenario: A typed command after a change of the layout
- **GIVEN** the client took a snapshot, and then a configuration gave the current world another layout
- **WHEN** the client gives the text `/plan-delete 2`
- **THEN** the core did not take the text, the layout stays, and no history holds the text

#### Scenario: A bad argument after a change of the layout
- **GIVEN** the client took a snapshot, and then a configuration gave the current world another layout
- **WHEN** the client runs the command `plan-delete` with `0`
- **THEN** the layout stays, and the warning is the one about the layout on the screen

#### Scenario: A layout of the device after a change of the layout
- **GIVEN** the client took a snapshot, and then a configuration gave the current world another layout
- **WHEN** the client runs the command `layout-use` with `mine`
- **THEN** the core asks the server to set `mine` for the layout of the device, and no warning about the layout on the screen comes

#### Scenario: The layout is the shown one
- **GIVEN** the client took a snapshot, and then the game sent a line and another world got the unseen mark
- **WHEN** the client runs the command `block-place` with the sentence `output as side right of main`
- **THEN** the layout holds `side`, and the core saves it

#### Scenario: The shown layout came back
- **GIVEN** the client took a snapshot, and then a configuration gave another layout and the next one gave the first layout again, with no snapshot between them
- **WHEN** the client runs the command `block-hide` for a block of that layout
- **THEN** the layout does not hold the block

#### Scenario: A command that only prints
- **GIVEN** the client took a snapshot, and then a configuration gave the current world another layout
- **WHEN** the client runs `plan-show`, `quiet` with no value, or `output` with the id of an output alone
- **THEN** the core prints the answer for the layout that it holds now, and no warning comes
