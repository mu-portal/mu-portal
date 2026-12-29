# Spec Delta

## ADDED Requirements

### Requirement: A rename of a world adds a step to each layout that it changes
WHEN a rename of a world changes a layout file, the server SHALL keep a step for that layout among the steps of its saves, with the version of the file before the rename, the version after it and no rename of a block. IF the rename fails, THEN the server SHALL keep no such step.

#### Scenario: A rename of a world between two saves
- **GIVEN** a server with the player layout `mine`, whose output `comms` has `worlds = ["alpha/aria"]`, and a save of `mine` that renamed the block `main-2` to `channels`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`, a caller then saves `mine` with the rename of `channels` to `talk`, and a caller asks for the client configuration
- **THEN** the last three steps of `mine` hold the first rename, no rename and the second rename, in this order
- **AND** the version before of each of the last two steps is the version after of the step before it

#### Scenario: A rename that fails
- **GIVEN** a store with a journal that fails each rename, and the layout `mine`, which the device `laptop` shows, holds `worlds = ["alpha/aria"]` in the table of an output
- **WHEN** the store renames `alpha/aria` to `beta/bryn`, and then reads its directory again
- **THEN** the configuration of `laptop` holds no step of `mine`

#### Scenario: A layout file that is a link
- **GIVEN** the layout file of `other` is a symbolic link to the one of `mine`, which holds `worlds = ["alpha/aria"]` in the table of an output, and the device `laptop` shows `other`
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`, and a caller asks for the client configuration of `laptop`
- **THEN** the last step of `other` holds no rename, and its version after is the version of `other` in the configuration

## MODIFIED Requirements

### Requirement: The server passes the renames of a save
`SaveLayout` SHALL take an optional list of at most 64 renames, each an old and a new block name. The server SHALL keep in memory a step for each of the last 32 saves, edits and renames of a world that wrote a layout, also one with no rename of a block. `GetClientConfig` SHALL give the steps with the layout, each with the versions before and after it. IF an entry is no block name, THEN the save SHALL fail and write nothing.

#### Scenario: The renames come back
- **GIVEN** a server with the player layout `mine`
- **WHEN** a caller saves `mine` with the rename of `main-2` to `channels` and asks for the client configuration
- **THEN** the configuration holds that rename with the version before and the version after

#### Scenario: A bad id
- **GIVEN** a server with the player layout `mine`
- **WHEN** a caller saves it with a rename to `with`
- **THEN** the call fails with a reason that contains `with`, and the file does not change

#### Scenario: A server restart
- **GIVEN** a save with a rename, then a restart of the server
- **WHEN** a caller asks for the client configuration
- **THEN** it holds no rename

#### Scenario: The limit of one save
- **GIVEN** a server with `mine`
- **WHEN** a caller saves with 64 renames, and then with 65
- **THEN** the first save succeeds, and the second fails and writes nothing

#### Scenario: The oldest step goes
- **GIVEN** 33 saves of `mine`, each with a rename
- **WHEN** a caller asks for the client configuration
- **THEN** it holds 32 steps, and not the first
