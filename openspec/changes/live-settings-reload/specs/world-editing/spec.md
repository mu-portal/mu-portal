# Spec Delta

## MODIFIED Requirements

### Requirement: An add or a remove of a world that the engine still has
WHEN the engine still has a world whose character file is gone, as after a hand delete with no reload, or after a remove or a reload that took out a connected world, an add SHALL print `<id>: added`, or for a connected world that the add gives new values, the change line that `mu config reload` prints. After a hand delete, a remove SHALL take that world out of the engine and print `<id>: removed`, or `<id>: removed, stays until it disconnects` for a `connected` world.

#### Scenario: An add after a hand delete
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`, and the user deleted `<dir>/conf/characters/alpha/aria.toml` by hand with no reload
- **WHEN** the user runs `mu world add alpha/aria` on its socket
- **THEN** stdout is the lines `characters/alpha/aria.toml` and `alpha/aria: added`, and the exit status is 0

#### Scenario: An add over a connected world after a hand delete
- **GIVEN** `alpha/aria` is connected to a fake game, with `autoconnect = true` in its character file
- **AND** the user deleted `characters/alpha/aria.toml` by hand, and ran no reload
- **WHEN** the user runs `mu world add alpha/aria`
- **THEN** stdout is the lines `characters/alpha/aria.toml` and `alpha/aria: changed, applied`, and the exit status is 0

#### Scenario: A remove after a hand delete
- **GIVEN** a server serves `<dir>/conf` with the world `alpha/aria`
- **AND** the user deleted `characters/alpha/aria.toml` by hand, and ran no reload
- **WHEN** the user runs `mu world remove alpha/aria`
- **THEN** stdout is `alpha/aria: removed` and a line end, the exit status is 0, and `ListWorlds` is empty

#### Scenario: An add after a remove of a connected world
- **GIVEN** `alpha/aria` is connected to a fake game, with `autoconnect = true` in its character file
- **AND** `mu world remove alpha/aria` printed `alpha/aria: removed, stays until it disconnects`
- **WHEN** the user runs `mu world add alpha/aria`
- **THEN** stdout is the lines `characters/alpha/aria.toml` and `alpha/aria: changed, applied`, and the exit status is 0

#### Scenario: An add with the same values after a remove of a connected world
- **GIVEN** `alpha/aria` is connected to a fake game, with an empty character file
- **AND** `mu world remove alpha/aria` printed `alpha/aria: removed, stays until it disconnects`
- **WHEN** the user runs `mu world add alpha/aria` with no flag
- **THEN** stdout is the lines `characters/alpha/aria.toml` and `alpha/aria: added`, and the exit status is 0

#### Scenario: An add with the same values after a reload of a connected world
- **GIVEN** `alpha/aria` is connected to a fake game, with an empty character file
- **AND** the user deleted `characters/alpha/aria.toml` by hand and ran `mu config reload`
- **WHEN** the user runs `mu world add alpha/aria` with no flag
- **THEN** stdout is the lines `characters/alpha/aria.toml` and `alpha/aria: added`, and the exit status is 0
