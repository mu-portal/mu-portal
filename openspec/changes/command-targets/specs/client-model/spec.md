# Spec Delta

## ADDED Requirements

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
- **WHEN** the client takes a snapshot with each of the two worlds in focus
- **THEN** the alerts of the two snapshots have two ids

#### Scenario: A line comes
- **GIVEN** an alert shows, and the client took a snapshot
- **WHEN** the game sends a line, and the client takes a snapshot
- **THEN** the alert and the layout of the new snapshot have the same ids as before

### Requirement: A command says what the client showed
With each command and each typed text, a client SHALL give the world that it showed in focus, the worlds in the order that it showed, and the ids of the alert and of the layout that it showed. A command that can name a world and names none SHALL act on the world that the client showed in focus, also if another world has the focus in the core. IF that world does not show in the core, THEN the command SHALL change nothing, and a warning SHALL name the world.

#### Scenario: The focus moved before a connect
- **GIVEN** the client showed `alpha/aria` in focus, and `beta/bryn` has the focus in the core
- **WHEN** the client runs the command `connect`, `disconnect` or `refresh-player-names` with no world
- **THEN** the core makes that call to the server for `alpha/aria`, and no call for `beta/bryn`

#### Scenario: The shown world left the list
- **GIVEN** the client showed `alpha/aria` in focus, and a new list of the worlds does not hold it
- **WHEN** the client runs the command `connect`, `disconnect` or `refresh-player-names` with no world
- **THEN** the core makes no call to the server, and a warning has the text `no world is named alpha/aria`

#### Scenario: The client showed no world
- **GIVEN** the client showed no world, and then the first world came and has the focus in the core
- **WHEN** the client runs the command `connect` with no world
- **THEN** the core makes no call to the server, and a warning contains `no world has the focus`

#### Scenario: A command that names its world
- **GIVEN** the client showed `alpha/aria` in focus
- **WHEN** the client runs the command `connect` for `beta/bryn`
- **THEN** the core asks the server to connect `beta/bryn`

### Requirement: A move of the focus counts in the shown list
The commands `focus-1` to `focus-9` SHALL give the focus to the world at that place of the list that the client showed. `focus-next` and `focus-prev` SHALL start at the world that the client showed in focus, and SHALL take the next world of that list that still shows in the core. IF the world at the place left the list, THEN the focus SHALL stay, and a warning SHALL name the world. With no world to take, the focus SHALL stay with no warning.

#### Scenario: A new world before the place
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and then the world `alpha/zed` came between them
- **WHEN** the client runs the command `focus-2`
- **THEN** `beta/bryn` has the focus

#### Scenario: A typed place
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and then the world `alpha/zed` came between them
- **WHEN** the client gives the text `/focus-2`
- **THEN** the core took the text, and `beta/bryn` has the focus

#### Scenario: The world at the place left the list
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and a new list of the worlds does not hold `beta/bryn`
- **WHEN** the client runs the command `focus-2`
- **THEN** `alpha/aria` still has the focus, and a warning has the text `no world is named beta/bryn`

#### Scenario: A place past the end of the list
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and then the world `gamma/gil` came after them
- **WHEN** the client runs the command `focus-3`
- **THEN** the focus stays, and the listener gets no change

#### Scenario: The focus moved before a step
- **GIVEN** the client showed the worlds `alpha/aria`, `beta/bryn` and `gamma/gil` with `alpha/aria` in focus, and `beta/bryn` has the focus in the core
- **WHEN** the client runs the command `focus-next`
- **THEN** `beta/bryn` has the focus

#### Scenario: The next world left the list
- **GIVEN** the client showed the worlds `alpha/aria`, `beta/bryn` and `gamma/gil` with `alpha/aria` in focus, and a new list of the worlds does not hold `beta/bryn`
- **WHEN** the client runs the command `focus-next`
- **THEN** `gamma/gil` has the focus

#### Scenario: The shown world in focus left the list
- **GIVEN** the client showed the worlds `alpha/aria`, `beta/bryn` and `gamma/gil` with `alpha/aria` in focus, and a new list of the worlds does not hold `alpha/aria`, so `beta/bryn` has the focus in the core
- **WHEN** the client runs the command `focus-prev`
- **THEN** `gamma/gil` has the focus

#### Scenario: A step back over the start
- **GIVEN** the client showed the worlds `alpha/aria`, `beta/bryn` and `gamma/gil` with `alpha/aria` in focus, and a new list of the worlds does not hold `gamma/gil`
- **WHEN** the client runs the command `focus-prev`
- **THEN** `beta/bryn` has the focus

#### Scenario: No other shown world is left
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn` with `alpha/aria` in focus, and a new list of the worlds does not hold `beta/bryn`
- **WHEN** the client runs the command `focus-next`
- **THEN** `alpha/aria` still has the focus, and the listener gets no change

### Requirement: A dismiss removes the shown alert
The command `alert-dismiss` SHALL remove the alert that the client showed, also if a newer alert hides it in the core. It SHALL remove no other alert. IF the alert that the client showed is gone, or if the client showed none, THEN the command SHALL change nothing, with no notice.

#### Scenario: The client showed the newest alert
- **GIVEN** an error shows, and the client took a snapshot
- **WHEN** the client runs the command `alert-dismiss`
- **THEN** a new snapshot holds no alert

#### Scenario: A newer alert of the same world
- **GIVEN** the client showed a warning of `alpha/aria`, and then an error of `alpha/aria` took its place
- **WHEN** the client runs the command `alert-dismiss`
- **THEN** a new snapshot holds the error, and the listener gets no change from the command

#### Scenario: A newer alert with the same text
- **GIVEN** the client showed a warning of `alpha/aria`, and then a second warning with the same text took its place
- **WHEN** the client runs the command `alert-dismiss`
- **THEN** a new snapshot holds the second warning

#### Scenario: A newer alert hides the shown one
- **GIVEN** the client showed an error of `alpha/aria`, and then a warning of no world came
- **WHEN** the client runs the command `alert-dismiss`, and then the time of the warning ends
- **THEN** a snapshot before the end of that time holds the warning, and a snapshot after it holds no alert

#### Scenario: The world of the shown alert lost the focus
- **GIVEN** the client showed an error of `alpha/aria`, and then the focus moved to `beta/bryn` in the core
- **WHEN** the client runs the command `alert-dismiss`, and then the focus goes back to `alpha/aria`
- **THEN** a new snapshot holds no alert

#### Scenario: The client showed no alert
- **GIVEN** the client showed no alert, and then a warning came
- **WHEN** the client runs the command `alert-dismiss`
- **THEN** a new snapshot holds the warning

### Requirement: A change of the layout needs the shown layout
IF another world has the focus in the core than the client showed, or if the layout on the screen has another id, THEN a command that changes, saves or chooses the layout of the screen SHALL change nothing and save nothing. A warning SHALL have the text `the layout on the screen changed first, so this command changed nothing`. The command `layout-use` sets the layout of the device, so it SHALL run in each case.

#### Scenario: Each command after a change of the layout
- **GIVEN** the client took a snapshot, and then a configuration gave the world in focus another layout
- **WHEN** the client runs, with a good argument, one of the commands `place`, `pane-hide`, `pane-size`, `output` with a new value, `quiet` with a new value, `layout-insert`, `layout-delete`, `layout-edit`, `layout-save`, `layout-here` and `layout-next`
- **THEN** the layout stays, the core makes no call to the server, and the warning comes

#### Scenario: Each command after a move of the focus
- **GIVEN** the client showed `alpha/aria` in focus, and `beta/bryn` has the focus in the core with the same layout
- **WHEN** the client runs, with a good argument, one of the commands `place`, `pane-hide`, `pane-size`, `output` with a new value, `quiet` with a new value, `layout-insert`, `layout-delete`, `layout-edit`, `layout-save`, `layout-here` and `layout-next`
- **THEN** the layout stays, the core makes no call to the server, and the warning comes

#### Scenario: A typed command after a change of the layout
- **GIVEN** the client took a snapshot, and then a configuration gave the world in focus another layout
- **WHEN** the client gives the text `/layout delete 2`
- **THEN** the core did not take the text, the layout stays, and no history holds the text

#### Scenario: A bad argument after a change of the layout
- **GIVEN** the client took a snapshot, and then a configuration gave the world in focus another layout
- **WHEN** the client runs the command `layout-delete` with `0`
- **THEN** the layout stays, and the warning is the one about the layout on the screen

#### Scenario: A layout of the device after a change of the layout
- **GIVEN** the client took a snapshot, and then a configuration gave the world in focus another layout
- **WHEN** the client runs the command `layout-use` with `mine`
- **THEN** the core asks the server to set `mine` for the layout of the device, and no warning about the layout on the screen comes

#### Scenario: The layout is the shown one
- **GIVEN** the client took a snapshot, and then the game sent a line and another world got the unseen mark
- **WHEN** the client runs the command `place` with the sentence `output as side right of main`
- **THEN** the layout holds `side`, and the core saves it

#### Scenario: The shown layout came back
- **GIVEN** the client took a snapshot, and then a configuration gave another layout and the next one gave the first layout again, with no snapshot between them
- **WHEN** the client runs the command `pane-hide` for a block of that layout
- **THEN** the layout does not hold the block

#### Scenario: A command that only prints
- **GIVEN** the client took a snapshot, and then a configuration gave the world in focus another layout
- **WHEN** the client runs `layout-plan`, `quiet` with no value, or `output` with the id of an output alone
- **THEN** the core prints the answer for the layout that it holds now, and no warning comes

### Requirement: A step of a stack needs the shown layout
IF another world has the focus in the core than the client showed, or if the layout on the screen has another id, THEN the command `pane-next` and the command that shows a named block of a stack SHALL change nothing, with no notice.

#### Scenario: The layout changed before a step
- **GIVEN** the client showed a layout with a stack of two blocks, and then a configuration gave another layout with a stack
- **WHEN** the client runs `pane-next` or the command that shows a named block of the first stack
- **THEN** the same blocks are in front, and the listener gets no change from the command

#### Scenario: The layout is the shown one
- **GIVEN** the client showed a layout with a stack of two blocks
- **WHEN** the client runs the command `pane-next`
- **THEN** the second block of the stack is in front

### Requirement: The next layout starts at the key press
The command `layout-next` SHALL ask the server for the names of the layouts. WHEN the names come, the core SHALL set the layout after the one that the screen had at the command, for the choice that the screen had at the command. A later move of the focus or a later change of the layout SHALL NOT change that.

#### Scenario: The focus moves before the names come
- **GIVEN** `alpha/aria` has the focus and an entry of its own with the layout `default`, `beta/bryn` has no entry, and the client ran the command `layout-next`
- **WHEN** the focus moves to `beta/bryn`, and then the server gives the names `default` and `mine`
- **THEN** the core asks the server to set `mine` for the entry of `alpha/aria`, and it makes no other call for a layout

#### Scenario: The layout changes before the names come
- **GIVEN** the screen has the layout `default` of the device, and the client ran the command `layout-next`
- **WHEN** a configuration puts the layout `mine` on the screen, and then the server gives the names `default`, `mine` and `wide`
- **THEN** the core asks the server to set `mine` for the layout of the device, and not `wide`

#### Scenario: The names come at once
- **GIVEN** the screen has the layout `default` of the device, and the client ran the command `layout-next`
- **WHEN** the server gives the names `default` and `mine`
- **THEN** the core asks the server to set `mine` for the layout of the device
