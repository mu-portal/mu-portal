# Spec Delta

## MODIFIED Requirements

### Requirement: A remove refuses a world that it cannot remove
IF the name of a remove has no character file and the engine does not have its world, or the name is a fake world, THEN the call SHALL fail and delete nothing. Its error SHALL name the world. IF a directory is at the character path, THEN the call SHALL fail, delete nothing, and name the directory. A `RemoveWorld` call with a text that is no id SHALL fail with `invalid_argument` and the reason.

#### Scenario: An unknown world
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`
- **WHEN** the user runs `mu world remove alpha/nobody` on its socket
- **THEN** stderr contains `alpha/nobody: the server lists no world of this name`, and the exit status is 1

#### Scenario: A fake world
- **GIVEN** a server runs with `--fake-world alpha/aria=env:PW`
- **WHEN** the user runs `mu world remove alpha/aria` on its socket
- **THEN** stderr names `alpha/aria`, and the exit status is 1
- **AND** `ListWorlds` holds `alpha/aria`

#### Scenario: A directory at the character path
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`, and the user replaced `characters/alpha/aria.toml` with a directory
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** stderr names `characters/alpha/aria.toml is a directory, not a character file`, the exit status is 1, and the directory exists

#### Scenario: The API refuses a bad id
- **WHEN** a client calls `RemoveWorld` with `Alpha/Aria` in the field of the id
- **THEN** the call fails with `invalid_argument`, and the message contains `world_id`

### Requirement: A world call needs a configuration directory
IF the server has no configuration directory, THEN an add SHALL fail with an error that says so. A remove names a listed world, and such a server lists none. WHEN the server names a directory that is missing, an add SHALL make it.

#### Scenario: A missing directory
- **GIVEN** a server serves `<dir>/conf`, which does not exist
- **WHEN** the user runs `mu world add alpha/aria` on its socket with `--host mux.example.org --port 4201 --type tinymux`
- **THEN** the exit status is 0, and `<dir>/conf/characters/alpha/aria.toml` exists

#### Scenario: No directory
- **GIVEN** a server runs with `MU_CONFIG` and `XDG_CONFIG_HOME` unset and `HOME` empty
- **WHEN** the user runs `mu world add alpha/aria` on its socket with `--host mux.example.org --port 4201 --type tinymux`
- **THEN** stderr contains `no configuration directory`, and the exit status is 1
