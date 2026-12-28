# Spec Delta

## MODIFIED Requirements

### Requirement: A snapshot gives the id of each world
A snapshot SHALL hold, for each world, the id that the server gave in its last list of the worlds. IF the server gave a world an empty id or a text that is no id of the form that mu writes, THEN the core SHALL NOT list that world, and SHALL show one warning for the list. WHEN a list no longer holds the id of a listed world, and holds the name of that world under an id that the core does not hold, the core SHALL keep that world under the new id.

#### Scenario: The id of a world
- **GIVEN** a core whose list of the worlds holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **WHEN** the client takes a snapshot
- **THEN** the world `alpha/aria` of the snapshot has the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`

#### Scenario: A new list gives another id
- **GIVEN** a core whose list of the worlds holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and `alpha/aria` is the current world
- **WHEN** the server sends a list that holds `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8JA`, and the client takes a snapshot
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

## ADDED Requirements

### Requirement: The core keeps the state of a world by its id
The core SHALL keep the panes, the lines, the input history, the returned texts, the paced sends, the read positions and the place as the current world of a world by the id of the world. WHEN a list gives a held id with another name, the core SHALL keep each of these, and the snapshot SHALL give the new name. The core SHALL put an event to the world of the id of the event.

#### Scenario: A rename keeps the lines and the current world
- **GIVEN** a core lists `alpha/aria` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, it is the current world, and its pane holds the line `hello`
- **WHEN** the server sends a list that holds that id with the name `alpha/cara`, and the client takes a snapshot
- **THEN** the snapshot holds one world, with that id and the name `alpha/cara`, and it is the current world
- **AND** the pane of that world holds the line `hello`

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
WHEN the server refuses a call of the core that names a world with `not_found`, the core SHALL show the message of the server as it does for each refusal, and SHALL read the list of the worlds again.

#### Scenario: A send to a world that another client removed
- **GIVEN** a core lists `beta/bryn`, and the client sent `hi` to it
- **WHEN** the server refuses the send with `not_found` and the message `unknown world "beta/bryn"`
- **THEN** a warning holds `unknown world "beta/bryn"`, the text `hi` comes back for `beta/bryn`, and the core asks the server for the list of the worlds
