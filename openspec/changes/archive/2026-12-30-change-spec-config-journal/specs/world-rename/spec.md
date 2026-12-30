# Spec Delta

## MODIFIED Requirements

### Requirement: A failed step undoes the steps before it
IF a step of a rename fails after another step made a change, THEN the server SHALL undo each finished step, in the reverse order. The error SHALL name the step that failed. After the undo, the world `<old>` SHALL be as before the rename. IF an undo fails, THEN the error SHALL also name each path and each reference that the rename left. IF the server cannot add the world `<old>` again, THEN the error SHALL say that the world is out of the server until the next `mu config reload`.

#### Scenario: A layer file that the server cannot write
- **GIVEN** the test runs as a user that is not root, with a server that has the Keychain in memory
- **AND** the disconnected world `alpha/aria` has a stored password and the file `scripts/characters/alpha/aria/a.lua`
- **AND** `clients/global.toml` holds an entry of `alpha/aria` in `[world-layouts]`, and the directory `clients` has the mode 0500
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `clients/global.toml`, and the exit status is 1
- **AND** `characters/alpha/aria.toml` and `scripts/characters/alpha/aria/a.lua` hold what they held, and no path of `alpha/bryn` exists
- **AND** the Keychain in memory holds the item `mu` / `alpha/aria` and no item `mu` / `alpha/bryn`, and `ListWorlds` holds `alpha/aria`

#### Scenario: A journal that refuses the rename
- **GIVEN** a store with a journal that fails each rename, and the disconnected world `alpha/aria` with the file `scripts/characters/alpha/aria/a.lua`
- **WHEN** the store renames `alpha/aria` to `alpha/bryn`
- **THEN** the call fails, and its error names the journal
- **AND** `characters/alpha/aria.toml` and `scripts/characters/alpha/aria/a.lua` hold what they held, and no path of `alpha/bryn` exists

#### Scenario: An undo that fails
- **GIVEN** the test runs as a user that is not root, a service account, and a fake `op` that fails each `item delete`
- **AND** the secret of the disconnected world `alpha/aria` is an item that the server made
- **AND** `clients/global.toml` holds an entry of `alpha/aria`, and the directory `clients` has the mode 0500
- **WHEN** the user runs `mu world rename alpha/aria alpha/bryn`
- **THEN** stderr names `clients/global.toml` and the reference of the new item, and the exit status is 1
- **AND** `characters/alpha/aria.toml` holds what it held

#### Scenario: An undo that cannot add the world again
- **GIVEN** a server with the disconnected world `alpha/aria`, and a journal that fails the rename with the text `the disk is full`, and after that fails each read of the id of a world with the same text
- **WHEN** the server renames `alpha/aria` to `beta/bryn`
- **THEN** the rename fails, and its error says that the undo left the world `alpha/aria` out of the server until the next `mu config reload`, and contains `the disk is full`
- **AND** the server does not list `alpha/aria`

#### Scenario: A reload adds the world that a failed undo left out
- **GIVEN** a rename of the world `alpha/aria` with the id `<id>` failed, its undo left the world out of the server, and the journal works again
- **WHEN** the server reads its configuration directory again, as `mu config reload` asks
- **THEN** the server lists `alpha/aria` with the id `<id>`
