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
- **GIVEN** a core with the worlds `alpha/aria` and `beta/bryn`, and `alpha/aria` is the current world
- **WHEN** the game of `alpha/aria` sends `one` and `two`, and the client takes a snapshot
- **THEN** the snapshot names both worlds and the current world `alpha/aria`
- **AND** the pane of `main` of `alpha/aria` has the oldest line 0 and the newest line 1

#### Scenario: No world
- **GIVEN** a core whose first list of the worlds is empty
- **WHEN** the client takes a snapshot
- **THEN** the snapshot has no world and no current world, and it has the pane of `main` of no world

#### Scenario: A pane with no line
- **GIVEN** a pane with the lines 0 to 9
- **WHEN** the server sends a Reset to an empty journal, and the client takes a snapshot
- **THEN** the pane has the same id, the oldest number 10 and no newest number

#### Scenario: A pane that the layout hides and shows again
- **GIVEN** the pane of the output `side` has the lines 0 to 4
- **WHEN** the client hides `side` and then places it again
- **THEN** the pane of `side` has the same id and the lines 0 to 4, and no other pane has that id

#### Scenario: A world without the focus gets a line
- **GIVEN** a core with the worlds `alpha/aria` and `beta/bryn`, and `alpha/aria` is the current world
- **WHEN** the game of `beta/bryn` sends a line, and the client takes a snapshot
- **THEN** the snapshot marks `beta/bryn` as unseen, and it does not mark `alpha/aria`

### Requirement: A text runs a command or goes to the current world
A client SHALL give the core a typed text. A text that is a command SHALL run, with the rules of the client commands. Any other text SHALL go to the current world. The core SHALL tell the client whether it took the text. The client then clears its editor. A text that the core took SHALL go into the history of the current world.

#### Scenario: A line for the game
- **GIVEN** the world `alpha/aria` is the current world
- **WHEN** the client gives the text `look`
- **THEN** the core took the text, it sends `look` to `alpha/aria`, and the history of `alpha/aria` ends with `look`

#### Scenario: A command that every client has
- **GIVEN** the worlds `alpha/aria` and `beta/bryn`, and `alpha/aria` is the current world
- **WHEN** the client gives the text `/world-switch beta/bryn`
- **THEN** the core took the text, and `beta/bryn` is the current world

#### Scenario: A bad command
- **WHEN** the client gives the text `/nosuch`
- **THEN** the core did not take the text, and a warning has the text `unknown command /nosuch`

#### Scenario: No world has the focus
- **GIVEN** there is no current world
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
With each command and each typed text, a client SHALL give the world that it showed as the current world, the worlds in the order that it showed, and the ids of the alert and of the layout that it showed. A command that can name a world and names none SHALL act on the world that the client showed as the current world, also if another world is the current world in the core. IF that world does not show in the core, THEN the command SHALL change nothing, and a warning SHALL name the world.

#### Scenario: The focus moved before a connect
- **GIVEN** the client showed `alpha/aria` as the current world, and `beta/bryn` is the current world in the core
- **WHEN** the client runs the command `world-connect`, `world-disconnect` or `players-refresh` with no world
- **THEN** the core makes that call to the server for `alpha/aria`, and no call for `beta/bryn`

#### Scenario: The shown world left the list
- **GIVEN** the client showed `alpha/aria` as the current world, and a new list of the worlds does not hold it
- **WHEN** the client runs the command `world-connect`, `world-disconnect` or `players-refresh` with no world
- **THEN** the core makes no call to the server, and a warning has the text `no world is named alpha/aria`

#### Scenario: The client showed no world
- **GIVEN** the client showed no world, and then the first world came and is the current world in the core
- **WHEN** the client runs the command `world-connect` with no world
- **THEN** the core makes no call to the server, and a warning contains `there is no current world`

#### Scenario: A command that names its world
- **GIVEN** the client showed `alpha/aria` as the current world
- **WHEN** the client runs the command `world-connect` for `beta/bryn`
- **THEN** the core asks the server to connect `beta/bryn`

### Requirement: A change of the current world counts in the shown list
The commands `world-switch-1` to `world-switch-9` SHALL make the world at that place of the list that the client showed the current world. `world-next` and `world-prev` SHALL start at the world that the client showed as the current world, and SHALL take the next world of that list that still shows in the core. IF the world at the place left the list, THEN the current world SHALL stay, and a warning SHALL name the world. With no world to take, the current world SHALL stay with no warning.

#### Scenario: A new world before the place
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and then the world `alpha/zed` came between them
- **WHEN** the client runs the command `world-switch-2`
- **THEN** `beta/bryn` is the current world

#### Scenario: A typed place
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and then the world `alpha/zed` came between them
- **WHEN** the client gives the text `/world-switch-2`
- **THEN** the core took the text, and `beta/bryn` is the current world

#### Scenario: The world at the place left the list
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and a new list of the worlds does not hold `beta/bryn`
- **WHEN** the client runs the command `world-switch-2`
- **THEN** `alpha/aria` is still the current world, and a warning has the text `no world is named beta/bryn`

#### Scenario: A place past the end of the list
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and then the world `gamma/gil` came after them
- **WHEN** the client runs the command `world-switch-3`
- **THEN** the current world stays, and the listener gets no change

#### Scenario: The focus moved before a step
- **GIVEN** the client showed the worlds `alpha/aria`, `beta/bryn` and `gamma/gil` with `alpha/aria` as the current world, and `beta/bryn` is the current world in the core
- **WHEN** the client runs the command `world-next`
- **THEN** `beta/bryn` is the current world

#### Scenario: The next world left the list
- **GIVEN** the client showed the worlds `alpha/aria`, `beta/bryn` and `gamma/gil` with `alpha/aria` as the current world, and a new list of the worlds does not hold `beta/bryn`
- **WHEN** the client runs the command `world-next`
- **THEN** `gamma/gil` is the current world

#### Scenario: The shown world in focus left the list
- **GIVEN** the client showed the worlds `alpha/aria`, `beta/bryn` and `gamma/gil` with `alpha/aria` as the current world, and a new list of the worlds does not hold `alpha/aria`, so `beta/bryn` is the current world in the core
- **WHEN** the client runs the command `world-prev`
- **THEN** `gamma/gil` is the current world

#### Scenario: A step back over the start
- **GIVEN** the client showed the worlds `alpha/aria`, `beta/bryn` and `gamma/gil` with `alpha/aria` as the current world, and a new list of the worlds does not hold `gamma/gil`
- **WHEN** the client runs the command `world-prev`
- **THEN** `beta/bryn` is the current world

#### Scenario: No other shown world is left
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn` with `alpha/aria` as the current world, and a new list of the worlds does not hold `beta/bryn`
- **WHEN** the client runs the command `world-next`
- **THEN** `alpha/aria` is still the current world, and the listener gets no change

### Requirement: A change of the layout needs the shown layout
IF another world is the current world in the core than the client showed, or if the layout on the screen has another id, THEN a command that changes, saves or chooses the layout of the screen SHALL change nothing and save nothing. A warning SHALL have the text `the layout on the screen changed first, so this command changed nothing`. The command `layout-use` sets the layout of the device, so it SHALL run in each case.

#### Scenario: Each command after a change of the layout
- **GIVEN** the client took a snapshot, and then a configuration gave the current world another layout
- **WHEN** the client runs, with a good argument, one of the commands `block-place`, `block-hide`, `block-size`, `output-set` with a new value, `quiet-set` with a new value, `plan-insert`, `plan-delete`, `plan-edit`, `layout-save`, `layout-use-world`, `layout-forget` and `layout-next`
- **THEN** the layout stays, the core makes no call to the server, and the warning comes

#### Scenario: Each command after a move of the focus
- **GIVEN** the client showed `alpha/aria` as the current world, and `beta/bryn` is the current world in the core with the same layout
- **WHEN** the client runs, with a good argument, one of the commands `block-place`, `block-hide`, `block-size`, `output-set` with a new value, `quiet-set` with a new value, `plan-insert`, `plan-delete`, `plan-edit`, `layout-save`, `layout-use-world`, `layout-forget` and `layout-next`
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
- **WHEN** the client runs `plan-show`, `quiet-set` with no value, or `output-set` with the id of an output alone
- **THEN** the core prints the answer for the layout that it holds now, and no warning comes

### Requirement: Each change has the next revision number
The core SHALL give each change to the listener with a revision number. The number SHALL be one more than the number of the change before it. A snapshot SHALL hold the number of the last change that it includes. So a snapshot and each change with a higher number SHALL give the present state. An input that changes nothing that a client can read SHALL give no change.

#### Scenario: Two changes
- **GIVEN** a snapshot with the revision 4
- **WHEN** the current world changes, and then the game sends a line
- **THEN** the listener gets a change with the revision 5 and then a change with the revision 6

#### Scenario: A snapshot includes a change that the listener did not get yet
- **GIVEN** the current world changed, and the listener did not get the change yet
- **WHEN** the client takes a snapshot
- **THEN** the snapshot has the new current world, and its revision is the number of that change

#### Scenario: A state from a snapshot and the later changes
- **GIVEN** any order of events of the server and commands of the client
- **WHEN** a client takes one snapshot in between, and then follows each change with a higher number
- **THEN** its worlds, current world, layout and lines are the ones of a new snapshot

#### Scenario: A command that changes nothing
- **GIVEN** the world `alpha/aria` is the current world
- **WHEN** the client runs the command that makes `alpha/aria` the current world
- **THEN** the listener gets no change

### Requirement: A text and a walk name their world
The current world of the core can change before the client takes the change. So a client SHALL name the world whose editor it means with each text and with each step of the history. The core SHALL use the named world in these calls, also if another world is the current world. IF the named world does not show, THEN the core SHALL NOT take a text for a game.

#### Scenario: The focus moved before the line came
- **GIVEN** the editor of `alpha/aria` holds `look`, and `beta/bryn` is the current world in the core
- **WHEN** the client gives the text `look` of `alpha/aria`
- **THEN** the core sends `look` to `alpha/aria`, and the history of `beta/bryn` does not change

#### Scenario: A line of a world that left the list
- **GIVEN** the last list of the worlds does not hold `alpha/aria`
- **WHEN** the client gives the text `look` of `alpha/aria`
- **THEN** the core did not take the text, and a warning has the text `no world is named alpha/aria, so the line goes nowhere`

#### Scenario: The focus moved before a step of the history
- **GIVEN** the editor of `alpha/aria` holds `draft`, and `beta/bryn` is the current world in the core
- **WHEN** the client asks for the older text of `alpha/aria` with `draft`
- **THEN** no walk starts in the history of `beta/bryn`

### Requirement: An edit of the layout has one owner
A client SHALL be able to begin an edit of the layout and to show steps of it with no save. It SHALL end the edit with a save or with no save. The core SHALL end a running edit with no save for each of these events: the current world changes, a configuration applies, a journal loads, or the server refuses a change of the layout. A notice SHALL then give the cause. A step of an edit that ended SHALL change nothing.

#### Scenario: An edit that the client saves
- **GIVEN** an edit that showed a layout with the pane `side`
- **WHEN** the client ends the edit with a save
- **THEN** the core saves that layout on the server

#### Scenario: An edit that the client gives up
- **GIVEN** an edit that showed a layout with the pane `side`
- **WHEN** the client ends the edit with no save
- **THEN** the snapshot has the layout from before the edit, and the core saves nothing

#### Scenario: The focus moves during an edit
- **GIVEN** an edit of the kind arrange mode runs in the layout of `alpha/aria`
- **WHEN** the current world changes to `beta/bryn`
- **THEN** the snapshot holds no edit, and the layout of `alpha/aria` is the one from before the edit
- **AND** a notice has the text `the current world changed, so arrange mode ended with no save`

#### Scenario: A late step during a new edit
- **GIVEN** the current world changed and ended an edit, and the client began a second edit
- **WHEN** the client shows a step of the first edit and ends the first edit with a save
- **THEN** the layout and the second edit do not change, and the core saves nothing

#### Scenario: A late step
- **GIVEN** the current world changed and ended an edit
- **WHEN** the client shows one more step of that edit
- **THEN** the layout does not change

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
- **GIVEN** the client showed an error of `alpha/aria`, and then the current world changed to `beta/bryn` in the core
- **WHEN** the client runs the command `alert-dismiss`, and then `alpha/aria` is the current world again
- **THEN** a new snapshot holds no alert

#### Scenario: The client showed no alert
- **GIVEN** the client showed no alert, and then a warning came
- **WHEN** the client runs the command `alert-dismiss`
- **THEN** a new snapshot holds the warning

### Requirement: A step of a stack needs the shown layout
IF another world is the current world in the core than the client showed, or if the layout on the screen has another id, THEN the command `pane-next` and the command that shows a named block of a stack SHALL change nothing, with no notice.

#### Scenario: The layout changed before a step
- **GIVEN** the client showed a layout with a stack of two blocks, and then a configuration gave another layout with a stack
- **WHEN** the client runs `pane-next` or the command that shows a named block of the first stack
- **THEN** the same blocks are in front, and the listener gets no change from the command

#### Scenario: The layout is the shown one
- **GIVEN** the client showed a layout with a stack of two blocks
- **WHEN** the client runs the command `pane-next`
- **THEN** the second block of the stack is in front

### Requirement: The next layout starts at the key press
The command `layout-next` SHALL ask the server for the names of the layouts. WHEN the names come, the core SHALL set the layout after the one that the screen had at the command, for the choice that the screen had at the command. A later change of the current world or a later change of the layout SHALL NOT change that.

#### Scenario: The focus moves before the names come
- **GIVEN** `alpha/aria` is the current world and has an entry of its own with the layout `default`, `beta/bryn` has no entry, and the client ran the command `layout-next`
- **WHEN** the current world changes to `beta/bryn`, and then the server gives the names `default` and `mine`
- **THEN** the core asks the server to set `mine` for the entry of `alpha/aria`, and it makes no other call for a layout

#### Scenario: The layout changes before the names come
- **GIVEN** the screen has the layout `default` of the device, and the client ran the command `layout-next`
- **WHEN** a configuration puts the layout `mine` on the screen, and then the server gives the names `default`, `mine` and `wide`
- **THEN** the core asks the server to set `mine` for the layout of the device, and not `wide`

#### Scenario: The names come at once
- **GIVEN** the screen has the layout `default` of the device, and the client ran the command `layout-next`
- **WHEN** the server gives the names `default` and `mine`
- **THEN** the core asks the server to set `mine` for the layout of the device

### Requirement: A snapshot names the pane of a world
A snapshot SHALL name the pane of the current world, or of no world when there is no current world, by the rule of the requirement "The pane of a world" of the capability client-layout. It SHALL give the id of the block of that pane, and the snapshot SHALL hold the pane of that block. The core SHALL make that pane when it starts, when a world comes, and when the layout on the screen or the current world changes, so the snapshot always names a pane that exists.

#### Scenario: A layout with main
- **GIVEN** a core with the layout `default` and the world `alpha/aria`, which is the current world
- **WHEN** the client takes a snapshot
- **THEN** the snapshot names the block `main`, and the snapshot holds the pane of `main` of `alpha/aria`

#### Scenario: A layout with no main
- **GIVEN** a core with the world `alpha/aria`, which is the current world, and its layout holds the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]`
- **WHEN** the client takes a snapshot
- **THEN** the snapshot names the block `side`, and the snapshot holds the pane of `side` of `alpha/aria`

#### Scenario: No world and a layout with no main
- **GIVEN** a core whose first list of the worlds is empty, and the field `layout` names a layout with the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]`
- **WHEN** the client takes a snapshot
- **THEN** the snapshot names the block `side`, and the snapshot holds the pane of `side` of no world

#### Scenario: A hide of main moves the pane of the world
- **GIVEN** a core with the world `alpha/aria`, which is the current world, and its layout holds the lines `output`, `editor below main` and `output as notices right of main`
- **WHEN** the client runs the command `/block-hide main`, and takes a snapshot
- **THEN** the snapshot names the block `notices`, and the snapshot holds the pane of `notices` of `alpha/aria`

#### Scenario: A move of the focus to a world with no main
- **GIVEN** a core with the worlds `alpha/aria` and `beta/bryn`, `alpha/aria` is the current world and has the layout `default`, and a `[world-layouts]` entry gives `beta/bryn` a layout with the lines `output as side` and `editor below side`, with `[outputs.side]` `show = ["pages", "notices"]`
- **WHEN** the client runs the entry `world-next`, and takes a snapshot
- **THEN** the snapshot names the block `side`, and the snapshot holds the pane of `side` of `beta/bryn`

#### Scenario: A new block in front of the stack
- **GIVEN** a core with the world `alpha/aria`, which is the current world, and its layout holds the lines `output as side`, `editor below side` and `output as chat with side`, with `[outputs.side]` `show = ["pages", "notices"]`
- **WHEN** the client runs the entry `pane-next`, and takes a snapshot
- **THEN** the snapshot names the block `chat`, and the snapshot holds the pane of `chat` of `alpha/aria`
