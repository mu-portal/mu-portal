# Spec Delta

## ADDED Requirements

### Requirement: The server passes the renames of a save
`SaveLayout` SHALL take an optional list of renames, each an old and a new block id, at most 64. The server SHALL keep a step for each of the last 32 saves and edits of each layout in memory, also one with no rename, and `GetClientConfig` SHALL give them with the layout, with the versions before and after each save. IF an entry is no block id, THEN the save SHALL fail and write nothing.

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

### Requirement: mu layout block-rename renames a block
`mu layout block-rename <layout> <id> <name>` SHALL call `EditLayout` with a rename. The server SHALL apply it with the rules of `/block-rename`, keep the rename as for `SaveLayout`, and reply with the new plan. The verb SHALL print the line about a leftover table, if there is one, to stderr.

#### Scenario: Rename from the shell
- **GIVEN** `mine` holds the lines `output` and `output as side right of main`
- **WHEN** the user runs `mu layout block-rename mine side comms`
- **THEN** the exit status is 0, and `mine.toml` holds `output as comms right of main`

#### Scenario: A taken name
- **GIVEN** the same layout
- **WHEN** the user runs `mu layout block-rename mine side main`
- **THEN** the exit status is 1, stderr contains `main`, and the file does not change
