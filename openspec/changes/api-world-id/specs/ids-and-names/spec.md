# Spec Delta

## MODIFIED Requirements

### Requirement: The API gives the id of a world beside its name
Seven messages of the API SHALL hold the id of the world that they name, beside its name. `World` SHALL hold it in the field `id`. `WorldChange`, `Event`, `ReadPosition` and `StoredEvent` SHALL hold it in the field `world_id`. `Device` and `PresenceRecord` SHALL hold the id of the current world in the field `current_world_id`. The id SHALL be the text of 26 characters, except in `StoredEvent`, which SHALL hold the 16 bytes. No other message of an answer SHALL hold an id of a world.

#### Scenario: The id of an event
- **GIVEN** a server with the fake world `alpha/aria`, and a client that reads the events
- **WHEN** the game of `alpha/aria` sends the line `one`
- **THEN** the event of the line holds `alpha/aria` in `world`, and its `world_id` equals the field `id` of `alpha/aria` in `ListWorlds`

#### Scenario: The id of an added world
- **GIVEN** a server with no world `alpha/aria`
- **WHEN** a client calls `AddWorld` for `alpha/aria`
- **THEN** the change of the answer holds `alpha/aria` in `world`, and its `world_id` equals the field `id` of `alpha/aria` in `ListWorlds`

#### Scenario: The id of the current world of a device
- **GIVEN** a server with the fake world `alpha/aria`, and a reader of `WatchPresence`
- **WHEN** the client `desk` reports the id of `alpha/aria` as its current world, and the position 10 for the stream `main` of that id
- **THEN** the record of `desk` holds `alpha/aria` in `current_world` and the id of `alpha/aria` in `current_world_id`
- **AND** the position holds `alpha/aria` in `world` and the same id in `world_id`

#### Scenario: A record with no current world
- **GIVEN** a server with a reader of `WatchPresence`
- **WHEN** the client `desk` reports no current world
- **THEN** the record of `desk` holds an empty `current_world` and an empty `current_world_id`

#### Scenario: The id in a line of a backup
- **GIVEN** a server with a journal file, and the fake world `alpha/aria` recorded one event
- **WHEN** the user runs `mu journal backup <dir>/b.jsonl`
- **THEN** the `world_key` of the event line is the field `id` of `alpha/aria` in `ListWorlds`

## ADDED Requirements

### Requirement: A request names a world that exists by its id
`SendRequest`, `RecordTypedRequest`, `ConnectRequest`, `DisconnectRequest`, `RefreshPlayerNamesRequest`, `RemoveWorldRequest`, `RenameWorldRequest` and `SetWorldPasswordRequest` SHALL name their world by its id, as the text of 26 characters in the field `world_id`. The server SHALL read an id in lower case as the same id. A new name, a key of a layout and a pattern of `worlds` SHALL stay a name.

#### Scenario: A send by the id
- **GIVEN** a server with the fake worlds `alpha/aria` and `alpha/ash`
- **WHEN** a client calls `Send` with the id that `ListWorlds` gave for `alpha/aria` and the text `one`
- **THEN** the stream holds `You say, "one"` for `alpha/aria`, and no event of `alpha/ash` contains `one`

#### Scenario: A rename by the id and the new name
- **GIVEN** a server serves the disconnected world `alpha/aria`
- **WHEN** a client calls `RenameWorld` with the id of `alpha/aria` and the new name `alpha/bryn`
- **THEN** `ListWorlds` holds `alpha/bryn` with that id, and no world `alpha/aria`

#### Scenario: An id in lower case
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `Send` with the id of `alpha/aria` in lower case and the text `one`
- **THEN** the stream holds `You say, "one"` for `alpha/aria`

### Requirement: The server refuses a request that breaks a rule of the schema
IF a request has no id of a world where the schema requires one, a text there that is no ULID, or no value of a required choice, THEN the call SHALL fail with `invalid_argument`, and the server SHALL change nothing. The message SHALL name the field and the rule, SHALL hold no value of the request, and SHALL say that the client and the server can be different builds of mu.

#### Scenario: A request with no id
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `Send` with the text `one` and no `world_id`, as a client of an older build does
- **THEN** the call fails with `invalid_argument`, and the message contains `world_id` and `different builds`
- **AND** the server records no event

#### Scenario: A name in the place of an id
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `Send` with `alpha/aria` in `world_id`
- **THEN** the call fails with `invalid_argument`, and the message contains `world_id` and does not contain `alpha/aria`

#### Scenario: Each call with a required id
- **WHEN** a client calls each of `Send`, `RecordTyped`, `Connect`, `Disconnect`, `RefreshPlayerNames`, `RemoveWorld`, `RenameWorld` and `SetWorldPassword` with a request that holds no field
- **THEN** each call fails with `invalid_argument`, and the message of each call contains `world_id` and `different builds`

#### Scenario: A read of the secret store with no choice
- **WHEN** a client calls `GetSecretStore` with a request that holds no field
- **THEN** the call fails with `invalid_argument`, and the message contains `scope`

#### Scenario: A read of the general store
- **GIVEN** a server whose secret store is the Keychain in memory
- **WHEN** a client calls `GetSecretStore` with the choice of the general store
- **THEN** the call succeeds, and the answer names the store

#### Scenario: A password stays out of the message
- **WHEN** a client calls `SetWorldPassword` with no `world_id` and the password `s3cret-pw`
- **THEN** the call fails with `invalid_argument`, and the message does not contain `s3cret-pw`

### Requirement: A call for an id that the server does not list fails with not_found
IF a request of a call other than `ReportPresence` holds the id of a world that the server does not list, THEN the call SHALL fail with `not_found` and change nothing. IF the journal knows the id, THEN the message SHALL be `unknown world "<name>"` with the name that the journal holds. IF the journal does not know the id, THEN the message SHALL be `unknown world "<id>"`.

#### Scenario: An id that the journal does not know
- **GIVEN** a server with the fake world `alpha/aria`
- **WHEN** a client calls `Connect` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`
- **THEN** the call fails with `not_found`, and the message is `unknown world "01JG3ZK0A1B2C3D4E5F6G7H8J9"`

#### Scenario: A call with the id of a removed world
- **GIVEN** a server with a journal file and the world `alpha/bryn`, and a client removed `alpha/bryn`
- **WHEN** a client calls `Connect` with the id that `ListWorlds` gave for `alpha/bryn` before
- **THEN** the call fails with `not_found`, and the message is `unknown world "alpha/bryn"`

#### Scenario: A remove and a rename of an id that the server does not list
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`
- **WHEN** a client calls `RemoveWorld` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and then `RenameWorld` with that id and the new name `alpha/bryn`
- **THEN** each call fails with `not_found`, and `ListWorlds` holds `alpha/aria` and no other world

#### Scenario: A password for an id that the server does not list
- **WHEN** a client calls `SetWorldPassword` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, and then `GetSecretStore` with the choice of that id
- **THEN** each call fails with `not_found`

### Requirement: A call of the store changes only the world of its id
WHEN a remove or a rename of the store has its lock, the name that the server found for the id of the request SHALL still have that id. IF the name has another id or no id then, THEN the call SHALL fail with `not_found`, and SHALL change no file, no secret and no world. The same rule SHALL hold for a call of the password after the server read the world of the name from the store.

#### Scenario: A remove for an id that the name no longer has
- **GIVEN** a store serves a directory with the world `alpha/aria`
- **WHEN** the store removes `alpha/aria` for the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, which is not the id of `alpha/aria`
- **THEN** the call fails as not found, `characters/alpha/aria.toml` exists, and the engine has `alpha/aria`

#### Scenario: A rename for an id that the name no longer has
- **GIVEN** a store serves a directory with the disconnected world `alpha/aria`
- **WHEN** the store renames `alpha/aria` to `alpha/bryn` for the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, which is not the id of `alpha/aria`
- **THEN** the call fails as not found, `characters/alpha/aria.toml` holds what it held, and no file `characters/alpha/bryn.toml` exists

#### Scenario: A password call for an id that the name no longer has
- **GIVEN** a server serves a directory with the world `alpha/aria`
- **WHEN** the server reads the login of `alpha/aria` for a call of the password with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, which is not the id of `alpha/aria`
- **THEN** the read fails with `not_found`, and the message is `unknown world "alpha/aria"`

### Requirement: A mu verb finds the id for a typed name
`mu world remove`, `mu world rename` and `mu world password-set` SHALL read the list of the worlds of the server, and SHALL send the id of the world with exactly the typed name. IF the list holds no world with that name, THEN the verb SHALL make no other call, SHALL print `<name>: the server lists no world of this name` on stderr, and SHALL exit with the status 1. None of these verbs SHALL take an id, and none of them SHALL print one.

#### Scenario: A character file that the server does not list
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`, and the user wrote `port = 0` into `characters/alpha/bad.toml` and ran `mu config reload`
- **WHEN** the user runs `mu world remove alpha/bad`
- **THEN** stderr contains `alpha/bad: the server lists no world of this name`, the exit status is 1, and `characters/alpha/bad.toml` exists

#### Scenario: A good file before its reload
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`, and the user then wrote the good files of `beta/bryn` by hand
- **WHEN** the user runs `mu world remove beta/bryn`
- **THEN** stderr contains `beta/bryn: the server lists no world of this name`, the exit status is 1, and `characters/beta/bryn.toml` exists

#### Scenario: A rename of a name that the server does not list
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`
- **WHEN** the user runs `mu world rename alpha/nobody alpha/bryn`
- **THEN** stderr contains `alpha/nobody: the server lists no world of this name`, the exit status is 1, and `ListWorlds` holds `alpha/aria` and no other world

#### Scenario: A password for a name that the server does not list
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`
- **WHEN** the user runs `mu world password-set alpha/nobody`
- **THEN** stderr contains `alpha/nobody: the server lists no world of this name`, the exit status is 1, and the command asks for no password

#### Scenario: An id in the place of a name
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`, which has the id `<id>`
- **WHEN** the user runs `mu world remove <id>`
- **THEN** stderr holds `"<id>" is not a world name of the form <game>/<character>`, the exit status is 2, and `ListWorlds` holds `alpha/aria`
