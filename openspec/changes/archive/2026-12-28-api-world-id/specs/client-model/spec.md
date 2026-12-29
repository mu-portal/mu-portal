# Spec Delta

## MODIFIED Requirements

### Requirement: A snapshot gives the id of each world
A snapshot SHALL hold, for each world, the id that the server gave in its last list of the worlds. IF the server gave a world an empty id or a text that is no id of the form that mu writes, THEN the core SHALL NOT list that world, and SHALL show one warning for the list. WHEN a restore gives the name of a held world another id, the core SHALL keep that world under the new id.

#### Scenario: The id of a world
- **GIVEN** a core whose list of the worlds holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **WHEN** the client takes a snapshot
- **THEN** the world `alpha/aria` of the snapshot has the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`

#### Scenario: A new list gives another id
- **GIVEN** a core whose list of the worlds holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and `alpha/aria` is the current world
- **WHEN** the server sends a Reset, and then a list that holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`, and the client takes a snapshot
- **THEN** the world `alpha/aria` of the snapshot has the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`, and `alpha/aria` is still the current world

#### Scenario: A server that gives no id
- **GIVEN** a core whose list of the worlds holds `alpha/aria` with an empty field `id`
- **WHEN** the client takes a snapshot
- **THEN** the snapshot holds no world, and a warning has the text `the server gave no id for a world, because it runs an older version of mu; start the server again`

#### Scenario: A text that is no id
- **GIVEN** a core with no world
- **WHEN** the server sends a list that holds `alpha/aria` with the id `alpha/aria`, and `beta/bryn` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`
- **THEN** the snapshot holds `beta/bryn` and no world `alpha/aria`, and the core shows one warning

#### Scenario: Two worlds with no id give one warning
- **GIVEN** a core with no world
- **WHEN** the server sends a list that holds `alpha/aria` and `beta/bryn`, each with an empty field `id`
- **THEN** the snapshot holds no world, and the core shows one warning

### Requirement: The core searches the journal for a client
WHEN a client starts a search with a scope, a search text and the kinds of line, the core SHALL call `SearchLines` of the server. The scope SHALL be one world or all worlds. The core SHALL keep the lines of the answer, and it SHALL give the listener a change that names the search. The core SHALL hold one search, and a new search SHALL replace it.

#### Scenario: A search
- **WHEN** the client starts a search for `alpha/aria` with the text `dragon`
- **THEN** the server gets one call of `SearchLines` for `alpha/aria` with the query `dragon` and the limit 100
- **AND** after the answer, the listener gets a change that names the search

#### Scenario: A search of all worlds
- **WHEN** the client starts a search of all worlds with the text `dragon`
- **THEN** the server gets one call of `SearchLines` with the scope of each world

#### Scenario: A new search replaces the one before it
- **GIVEN** a search with the text `dragon` holds the line `a dragon`
- **WHEN** the client starts a search with the text `cave`, and the server answers with no line
- **THEN** a page of the search gives no line

## ADDED Requirements

### Requirement: The core keeps the state of a world by its id
The core SHALL keep the panes, the lines, the input history, the returned texts, the paced sends, the read positions and the place as the current world of a world by the id of the world. WHEN a list gives a held id with another name, the core SHALL keep each of these, and the snapshot SHALL give the new name. The core SHALL put an event to the world of the id of the event, and SHALL drop an event with no such id.

#### Scenario: A rename keeps the lines and the current world
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, it is the current world, and its pane holds the line `hello`
- **WHEN** the server sends a list that holds that id with the name `alpha/cara`, and the client takes a snapshot
- **THEN** the snapshot holds one world, with that id and the name `alpha/cara`, and it is the current world
- **AND** the pane of that world holds the line `hello`

#### Scenario: A rename that changes the order
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` and `beta/bryn`, `alpha/aria` is the current world, the pane of `alpha/aria` holds the line `hello`, and the pane of `beta/bryn` holds the line `there`
- **WHEN** the server sends a list that holds `beta/bryn` and that id with the name `gamma/gil`
- **THEN** the snapshot gives `beta/bryn` and then `gamma/gil`, and `gamma/gil` is the current world
- **AND** the pane of `gamma/gil` holds `hello`, and the pane of `beta/bryn` holds `there`

#### Scenario: A rename of another world that changes the order
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` and `beta/bryn`, and `beta/bryn` is the current world
- **WHEN** the server sends a list that holds `beta/bryn` and that id with the name `gamma/gil`
- **THEN** `beta/bryn` is still the current world

#### Scenario: A rename keeps the input history
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and its input history holds `look`
- **WHEN** the server sends a list that holds that id with the name `alpha/cara`
- **THEN** the input history of that id holds `look`

#### Scenario: An event after a rename
- **GIVEN** a core lists the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` with the name `alpha/cara` after a rename, and its pane holds the line `hello`
- **WHEN** an event of a line `two` comes with that id and the name `alpha/cara`
- **THEN** the pane of that world holds `hello` and then `two`

#### Scenario: A list in the middle of a rename
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` and `beta/bryn`, `alpha/aria` is the current world, and its pane holds the line `hello`
- **WHEN** the server sends a list that holds only `beta/bryn`, and then a list that holds `beta/bryn` and that id with the name `alpha/cara`
- **THEN** `beta/bryn` is the current world, and the pane of `alpha/cara` holds the line `hello`

#### Scenario: A rename and an add of the old name
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and its pane holds the line `hello`
- **WHEN** the server sends a list that holds that id with the name `alpha/cara`, and `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`
- **THEN** the snapshot holds two worlds, the pane of `alpha/cara` holds `hello`, and the pane of `alpha/aria` holds no line

#### Scenario: An event with a name that the list does not have yet
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **WHEN** an event of a line `two` comes with that id and the name `alpha/cara`, before a new list
- **THEN** the pane of that id holds `two`, and the snapshot still gives the name `alpha/aria`

#### Scenario: An event with no id
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **WHEN** an event of a line `two` comes with an empty id and the name `alpha/aria`
- **THEN** no pane holds `two`, and the snapshot holds one world

### Requirement: A world keeps its state when a Reset gives its name another id
After a Reset, each world that the core held SHALL be open until an event or a list names its id, or until the core applied the next list. WHEN an event or a list holds an id that the core does not hold and the name of an open world, the core SHALL move that world to the new id, with its place as the current world and each text that it holds for the world. The snapshot SHALL give each move with a number. IF no world of that name is open, THEN the id SHALL give a new world.

#### Scenario: A restore with the list first
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` and `beta/bryn`, and `alpha/aria` is the current world
- **WHEN** the server sends a Reset, and then a list that holds `beta/bryn` and `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`
- **THEN** the snapshot holds two worlds, `alpha/aria` has the id `01JG3ZK0A1B2C3D4E5F6G7H8JA` and is the current world
- **AND** the snapshot gives one move, from `01JG3ZK0A1B2C3D4E5F6G7H8J9` to `01JG3ZK0A1B2C3D4E5F6G7H8JA`

#### Scenario: A restore with events before the list
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` and `beta/bryn`, and `alpha/aria` is the current world
- **WHEN** the server sends a Reset, then an event of a line `two` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA` and the name `alpha/aria`, and then a list that holds `beta/bryn` and `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`
- **THEN** the snapshot holds two worlds, `alpha/aria` has the id `01JG3ZK0A1B2C3D4E5F6G7H8JA` and is the current world, and its pane holds `two`
- **AND** the snapshot gives one move, from `01JG3ZK0A1B2C3D4E5F6G7H8J9` to `01JG3ZK0A1B2C3D4E5F6G7H8JA`

#### Scenario: A Reset that keeps the ids
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and it is the current world
- **WHEN** the server sends a Reset, and then a list that holds `alpha/aria` with that id
- **THEN** `alpha/aria` is the current world, and the snapshot gives no move

#### Scenario: Another world takes a name with no Reset
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and its pane holds the line `hello`
- **WHEN** the server sends a list that holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA` and no world with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **THEN** the snapshot holds one world with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`, its pane holds no line, and the snapshot gives no move

### Requirement: A rename that gives another layout ends a layout edit
IF a new name gives the current world another layout while a layout edit is open, THEN the core SHALL end the edit with no save and SHALL say why.

#### Scenario: A rename that gives another layout ends an edit
- **GIVEN** a core whose configuration gives `alpha/aria` the layout `tall`, `alpha/aria` is the current world, and arrange mode shows a layout that is not saved
- **WHEN** the server sends a list that holds the id of `alpha/aria` with the name `alpha/cara`
- **THEN** the snapshot holds no edit and the layout of the new name, and the core asks for no save
- **AND** a notice says `the current world has another name, so arrange mode ended with no save`

### Requirement: A list from before a Reset moves a world or changes nothing
A list that the core asked for before a Reset SHALL end the open state of a world only by a move. The next list SHALL still move an open world whose name it gives another id.

#### Scenario: A restore with a list from before the Reset
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9` and `beta/bryn`, `alpha/aria` is the current world, and the core asked for the list of the worlds
- **WHEN** the server sends a Reset, then the answer of that list with both worlds and the ids of before, and then a list that holds `beta/bryn` and `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`
- **THEN** the snapshot holds two worlds, `alpha/aria` has the id `01JG3ZK0A1B2C3D4E5F6G7H8JA` and is the current world
- **AND** the snapshot gives one move, from `01JG3ZK0A1B2C3D4E5F6G7H8J9` to `01JG3ZK0A1B2C3D4E5F6G7H8JA`

### Requirement: The texts and the swaps of a world follow its move
WHEN the core moves a world to a new id, a text of the world that waits for its answer SHALL keep its place: the core SHALL send a later text of the world to the new id only after that answer. A returned text SHALL name the id of the editor that the client holds for it. Each swap of a block that the layout of the snapshot gives for the world SHALL name the new id.

#### Scenario: A text after a restore waits for the answer before it
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and the text `one` of that world has no answer yet
- **WHEN** the server sends a Reset and a list that holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`, and the person sends `two` to that world
- **THEN** the core sends no text before the answer of `one`
- **AND** after that answer, the core sends `two` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`

#### Scenario: A returned text after a restore
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and the server refused the text `one` of that world
- **WHEN** the server sends a Reset and a list that holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`, and the client takes the returned texts for its editor of the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **THEN** the core gives `one` back for the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`

#### Scenario: A swap of a world that moves
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and an open layout edit gave the block `main` of its layout the name `game`
- **WHEN** the server sends a Reset and a list that holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`
- **THEN** no swap of the layout in the snapshot names the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and a swap names the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`

### Requirement: A command takes the name of a world
A command that takes a world SHALL take the name that the person typed. The core SHALL act on the listed world with exactly that name, and SHALL take no id in a command.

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

### Requirement: The core names a world by its id in each request
Each request that the core makes for a world SHALL hold the id of that world. A search of one world SHALL hold the id of the world, and a search of each world SHALL hold the scope of each world. A report of the presence SHALL hold the id of the current world or the value for no current world, and the id of the world of each position.

#### Scenario: A send
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and it is the current world
- **WHEN** the client gives the text `look`
- **THEN** the request of `Send` that the core makes holds that id and the text `look`

#### Scenario: A search of one world and of each world
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **WHEN** the client starts a search of `alpha/aria` for `dragon`, and then a search of each world for `dragon`
- **THEN** the first request of `SearchLines` holds that id, and the second holds the scope of each world

#### Scenario: A report with no current world
- **GIVEN** a core that waits for its first list of the worlds
- **WHEN** the core reports its presence
- **THEN** the message holds the value for no current world

### Requirement: The core reads the list again after an unknown id
WHEN the server refuses a call of the core that names a world with `not_found`, the core SHALL show the warning `<name>: the server no longer lists this world`, with the name that it holds for the world and in place of the message of the server. It SHALL then read the list of the worlds again. A refusal with another code SHALL start no read of the list.

#### Scenario: A send to a world that another client removed
- **GIVEN** a core lists `beta/bryn`, and the client sent `hi` to it
- **WHEN** the server refuses the send with `not_found` and the message `unknown world "beta/bryn"`
- **THEN** a warning has the text `beta/bryn: the server no longer lists this world`, and no warning holds `unknown world`
- **AND** the text `hi` comes back for `beta/bryn`, and the core asks the server for the list of the worlds

#### Scenario: A connect to a world that another client removed
- **GIVEN** a core lists `beta/bryn`
- **WHEN** the client runs the command `world-connect beta/bryn`, and the server refuses the call `Connect` with `not_found`
- **THEN** a warning has the text `beta/bryn: the server no longer lists this world`, and the core asks the server for the list of the worlds

#### Scenario: A search of a world that another client removed
- **GIVEN** a core lists `beta/bryn`
- **WHEN** the client starts a search of `beta/bryn` for `dragon`, and the server refuses the call `SearchLines` with `not_found`
- **THEN** a warning has the text `beta/bryn: the server no longer lists this world`, and the core asks the server for the list of the worlds

#### Scenario: A refusal with another code
- **GIVEN** a core lists `beta/bryn`, and its first list ended
- **WHEN** the client runs the command `world-connect beta/bryn`, and the server refuses the call `Connect` with `failed_precondition` and the message `the world is gone`
- **THEN** a warning holds `the world is gone`, and the core asks the server for no list
