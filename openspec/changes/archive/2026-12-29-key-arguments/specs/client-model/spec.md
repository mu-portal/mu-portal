# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: The entry tab-send writes a page for the tab`
- TO: `### Requirement: The entry pane-tab-send writes a page for the tab`

- FROM: `### Requirement: The entry tab-send refuses with a reason`
- TO: `### Requirement: The entry pane-tab-send refuses with a reason`

- FROM: `### Requirement: The entry tab-send needs the shown tab`
- TO: `### Requirement: The entry pane-tab-send needs the shown tab`

## MODIFIED Requirements

### Requirement: A change of the current world counts in the shown list
The command `world-switch` with a place from 1 to 9 SHALL make the world at that place of the list that the client showed the current world. `world-next` and `world-prev` SHALL start at the world that the client showed as the current world, and SHALL take the next world of that list that still shows in the core. IF the world at the place left the list, THEN the current world SHALL stay, and a warning SHALL name the world. With no world to take, the current world SHALL stay with no warning.

#### Scenario: A new world before the place
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and then the world `alpha/zed` came between them
- **WHEN** the client runs the command `world-switch 2`
- **THEN** `beta/bryn` is the current world

#### Scenario: A typed place
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and then the world `alpha/zed` came between them
- **WHEN** the client gives the text `/world-switch 2`
- **THEN** the core took the text, and `beta/bryn` is the current world

#### Scenario: The world at the place left the list
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and a new list of the worlds does not hold `beta/bryn`
- **WHEN** the client runs the command `world-switch 2`
- **THEN** `alpha/aria` is still the current world, and a warning has the text `no world is named beta/bryn`

#### Scenario: A place past the end of the list
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, and then the world `gamma/gil` came after them
- **WHEN** the client runs the command `world-switch 3`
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

### Requirement: A command says which tab the client showed
With each command and each typed text, a client SHALL give the tab that it showed in front of each pane with a group, beside the values of the requirement "A command says what the client showed".

#### Scenario: The shown tabs in a snapshot
- **GIVEN** a core with the world `alpha/aria`, whose layout has the output `comms` with `show = ["chan-*"]` and `group = "stream"`, and the game sent `[Public] Bob: hi`, and the client ran `pane-tab-next`
- **WHEN** the client takes a snapshot and reads what it showed from it
- **THEN** that value names the tab `chan-public` of the pane of `comms`

### Requirement: A step of a tab needs the shown tab
IF the layout on the screen has another id than the client showed, or if another tab is in front of a pane than the client showed, THEN the entry `pane-tab-next` and the command that shows a named tab SHALL change nothing, with no notice. In each other case they SHALL run, also if another world is the current world in the core than the client showed.

#### Scenario: The layout changed before a step
- **GIVEN** the client showed a layout with a pane of `group = "stream"` and two tabs beside `all`, and then a configuration gave another layout
- **WHEN** the client runs `pane-tab-next`, or the command that shows a named tab of the first pane
- **THEN** no tab changes, and the listener gets no change from the command

#### Scenario: Two steps from one snapshot
- **GIVEN** the client showed a pane of `group = "stream"` with the tab `all` in front and two tabs beside it, and the client ran `pane-tab-next` and took no new snapshot
- **WHEN** the client runs `pane-tab-next` again with the same shown value
- **THEN** the first tab beside `all` stays in front

#### Scenario: The first list between a command and its Enter
- **GIVEN** no world is the current world yet, a pane with `worlds = ["*"]` and `group = "player"` shows the tabs `all` and `bryn:Bob` with `all` in front, and the user typed `/pane-tab-next`
- **WHEN** the first list of the worlds makes `alpha/aria` the current world, and the user presses Enter before the client takes that change
- **THEN** the tab `bryn:Bob` is in front, and the editor is empty

#### Scenario: A click on a tab after a change of the current world
- **GIVEN** the client showed a pane with `worlds = ["*"]` and the tab `bryn:Bob` while `alpha/aria` was the current world, and then `beta/bryn` became the current world with the same layout
- **WHEN** the client runs the command that shows the tab `bryn:Bob`, with what it showed
- **THEN** the tab `bryn:Bob` is in front

#### Scenario: The pane of another world
- **GIVEN** the client showed the pane of `alpha/aria` of an output with `group = "stream"` and no `worlds`, the pane of `beta/bryn` of that output has a tab beside `all` too, and then `beta/bryn` became the current world with the same layout
- **WHEN** the client runs `pane-tab-next`, or the command that shows a named tab of the pane of `alpha/aria`, with what it showed
- **THEN** the tab `all` stays in front in the panes of both worlds, and the listener gets no change from the command

### Requirement: The entry pane-tab-send writes a page for the tab
WHEN the client runs `pane-tab-send` with a text, the core SHALL take the one pane on the screen whose block in front has `group = "player"`, and the tab in front of it. It SHALL write the page form of the world of that tab, with `{names}` replaced by the names of the tab joined by `, `, and `{text}` replaced by the text. It SHALL send the result to that world as a typed text, as the editor sends a line. The core SHALL check no part of the text.

#### Scenario: A reply to one person
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`, whose layout has the output `pages` with `show = ["pages"]` and `group = "player"`, whose game sent `Bob pages: hi`, and the tab `Bob` is in front
- **WHEN** the user types `/pane-tab-send see you` and presses Enter
- **THEN** the server records the player event `page Bob=see you` for `alpha/aria`
- **AND** the editor is empty

#### Scenario: A reply to two persons
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`, whose layout has the output `pages` with `show = ["pages"]` and `group = "player"`, whose game sent `To (Aria, Jo Ann), Bob pages: hi`, and the tab `Jo Ann+Bob` is in front
- **WHEN** the user types `/pane-tab-send :waves` and presses Enter
- **THEN** the server records the player event `page "Jo Ann" Bob=:waves` for `alpha/aria`, because the input script `mux-page` of the type writes the list `Jo Ann, Bob` in the form of the game

#### Scenario: A reply goes to the world of the tab
- **GIVEN** the configured worlds `alpha/aria` and `beta/bryn` of the type `tinymux`, the current world is `alpha/aria`, its layout has the output `pages` with `show = ["pages"]`, `worlds = ["*"]` and `group = "player"`, the game of `beta/bryn` sent `Bob pages: hi`, and the tab `bryn:Bob` is in front
- **WHEN** the user types `/pane-tab-send hi` and presses Enter
- **THEN** the server records the player event `page Bob=hi` for `beta/bryn`, and no player event for `alpha/aria`

### Requirement: The entry pane-tab-send refuses with a reason
IF `pane-tab-send` has no text, if no pane on the screen has a block in front with `group = "player"`, if two such panes are on the screen, if the tab `all` is in front, if the world of the tab left the list of the worlds, or if that world has no page form, THEN the core SHALL send nothing and give a warning that names the reason, and the text SHALL stay in the editor.

#### Scenario: The tab all
- **GIVEN** a configured world `alpha/aria` of the type `tinymux`, whose layout has the output `pages` with `show = ["pages"]` and `group = "player"`, and the tab `all` is in front
- **WHEN** the user types `/pane-tab-send hi` and presses Enter
- **THEN** a warning line contains `all`, the server records no player event, and the editor holds `/pane-tab-send hi`

#### Scenario: No pane of persons
- **GIVEN** the layout `default` is in use with the fake world `alpha/aria`
- **WHEN** the user types `/pane-tab-send hi` and presses Enter
- **THEN** a warning line contains `group = "player"`, and the editor holds `/pane-tab-send hi`

#### Scenario: Two panes of persons
- **GIVEN** the current world is a configured world `alpha/aria` of the type `tinymux`, whose layout holds the outputs `pages` and `talk`, each with `show = ["pages"]` and `group = "player"`
- **WHEN** the user types `/pane-tab-send hi` and presses Enter
- **THEN** a warning line contains `pages` and `talk`, and the server records no player event

#### Scenario: A world with no page form
- **GIVEN** a configured world `alpha/aria` of the type `tinymux` whose game `alpha` sets `names.reply = ""`, whose layout has the output `pages` with `show = ["pages"]` and `group = "player"`, whose game sent `Bob pages: hi`, and the tab `Bob` is in front
- **WHEN** the user types `/pane-tab-send hi` and presses Enter
- **THEN** a warning line contains `names.reply`, and the server records no player event

#### Scenario: No text
- **GIVEN** the tab `Bob` of a pane with `group = "player"` is in front
- **WHEN** the user types `/pane-tab-send` and presses Enter
- **THEN** a warning line contains `pane-tab-send`, and the server records no player event

#### Scenario: The world of the tab left the list
- **GIVEN** the current world is `beta/bryn`, the tab `bryn:Bob` is in front of a pane with `worlds = ["*"]` and `group = "player"`, and then a list of the worlds without `beta/bryn` makes `alpha/aria` the current world
- **WHEN** the client gives the text `/pane-tab-send hi`, with what it showed before that list or after it
- **THEN** the core did not take the text, makes no call to send, and gives a warning that contains `beta/bryn`

### Requirement: The entry pane-tab-send needs the shown tab
IF the layout on the screen has another id than the client showed, or if another tab is in front of a pane than the client showed, THEN `pane-tab-send` SHALL send nothing. A warning SHALL have the text `the tab on the screen changed first, so this command sent nothing`, and the core SHALL answer that it did not take the text. In each other case the entry SHALL run, also if another world is the current world in the core than the client showed.

#### Scenario: Another tab in front
- **GIVEN** the client showed the tab `Bob` in front of the pane of `group = "player"`, and then the core put the tab `Carol` in front with no new snapshot of the client
- **WHEN** the client gives the text `/pane-tab-send hi` with what it showed
- **THEN** the core did not take the text, makes no call to send, and gives the warning

#### Scenario: A reply after a change of the current world
- **GIVEN** the client showed the tab `bryn:Bob` in front of a pane with `worlds = ["*"]` and `group = "player"` while `alpha/aria` was the current world, and then `beta/bryn` became the current world with the same layout
- **WHEN** the client gives the text `/pane-tab-send hi` with what it showed
- **THEN** the core took the text, and it sends the page to `beta/bryn` and nothing to `alpha/aria`

#### Scenario: A reply for the pane of another world
- **GIVEN** the client showed the tab `Bob` in front of the pane of `alpha/aria` of an output with `group = "player"` and no `worlds`, the tab `Bob` is in front of the pane of `beta/bryn` too, and then `beta/bryn` became the current world with the same layout
- **WHEN** the client gives the text `/pane-tab-send hi` with what it showed
- **THEN** the core did not take the text, makes no call to send, and gives the warning

### Requirement: A command takes the name of a world
A command that takes a world SHALL take the name that the person typed. The core SHALL act on the listed world with exactly that name, and SHALL take no id in a command. The command `world-switch` SHALL also take a place from 1 to 9, which is no name. A place means the world at that place of the list that the client showed.

#### Scenario: The new name after a rename
- **GIVEN** a core lists the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` with the name `alpha/cara` after a rename from `alpha/aria`
- **WHEN** the client runs the command `world-connect alpha/cara`
- **THEN** the core makes the call `Connect` with that id

#### Scenario: The old name after a rename
- **GIVEN** a core lists the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` with the name `alpha/cara` after a rename from `alpha/aria`
- **WHEN** the client runs the command `world-connect alpha/aria`
- **THEN** the core makes no call to the server, and a warning has the text `no world is named alpha/aria`

#### Scenario: An id as the argument
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **WHEN** the client runs the command `world-switch 01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **THEN** the current world does not change, the core makes no call to the server, and the core shows a warning

#### Scenario: A place for world-switch
- **GIVEN** the client showed the worlds `alpha/aria` and `beta/bryn`, with `alpha/aria` as the current world
- **WHEN** the client runs the command `world-switch 2`
- **THEN** `beta/bryn` is the current world, and the core shows no warning
