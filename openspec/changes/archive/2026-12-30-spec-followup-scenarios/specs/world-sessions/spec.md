# Spec Delta

## MODIFIED Requirements

### Requirement: A reload applies changed scripts to the open session
WHEN a reload finds that the scripts, the type chain or the login name of a world with a script changed, the server SHALL load the scripts of that world into a new Lua state. IF each script loads, THEN the session SHALL use the new state from its next line on, and the connection SHALL stay open. The journal of that world SHALL then hold one echo event with the source system and the text `scripts changed, applied`. A reload that changes none of the three SHALL keep the Lua state of that world.

#### Scenario: A changed script with no reconnect
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user changes the script to add `?`, runs `mu config reload`, and sends `hi`
- **THEN** the game gets the line `hi?`
- **AND** the game got one connection in all

#### Scenario: A new script and a removed script
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user removes `a.lua`, adds `scripts/global/b.lua` that adds `?`, runs `mu config reload`, and sends `hi`
- **THEN** the game gets the line `hi?`

#### Scenario: A reload with no change of a script keeps the state
- **GIVEN** `alpha/aria` is connected to a fake game, `scripts/global/a.lua` adds a count of its calls to each line, and a client sent `x`
- **WHEN** the user adds a comment line to `characters/alpha/aria.toml`, runs `mu config reload`, and sends `x`
- **THEN** the game gets the line `x2`

#### Scenario: A changed script starts with a new state
- **GIVEN** `alpha/aria` is connected to a fake game, `scripts/global/a.lua` adds a count of its calls to each line, and a client sent `x`
- **WHEN** the user adds a comment line to `scripts/global/a.lua`, runs `mu config reload`, and sends `x`
- **THEN** the game gets the line `x1`

#### Scenario: A world that is not connected
- **GIVEN** `alpha/aria` is disconnected, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user changes the script to add `?`, runs `mu config reload`, connects `alpha/aria` and sends `hi`
- **THEN** the game gets the line `hi?`

#### Scenario: A changed script beside a changed field, after a reconnect
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user changes the script to add `?`, sets `columns = 72` in `characters/alpha/aria.toml`, and runs `mu config reload`
- **AND** the user disconnects `alpha/aria`, connects it again, and sends `hi`
- **THEN** the game gets the line `hi?`

#### Scenario: A reload that swaps the scripts records a system line
- **GIVEN** a server with `--script-watch off` serves the world `alpha/aria`, which is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user changes `scripts/global/a.lua` to add `?` in place of `!`, runs `mu config reload`, and sends `hi`
- **THEN** the game gets the line `hi?`
- **AND** the journal of `alpha/aria` holds exactly one echo event with the source system and the text `scripts changed, applied`

#### Scenario: A reload with no change of a script records no system line
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user adds a comment line to `characters/alpha/aria.toml` and runs `mu config reload`
- **THEN** the journal of `alpha/aria` holds no event with the text `scripts changed, applied`

#### Scenario: A reload that adds a world records no system line
- **GIVEN** a running server, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user adds the files of the world `beta/ben` and runs `mu config reload`
- **THEN** the journal of `beta/ben` holds no event with the text `scripts changed, applied`
