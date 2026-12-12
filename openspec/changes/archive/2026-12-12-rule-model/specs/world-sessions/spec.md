# Spec Delta

## MODIFIED Requirements

### Requirement: A pass changes only the scripts
A pass SHALL NOT add, remove, connect or disconnect a world. It SHALL NOT change a value of a world other than its scripts. It SHALL NOT change the configuration of a client or report a change of `server.toml`. The scripts of a world SHALL come from the files at the pass. The type chain, the lists of the table `disable` and the login name of those files SHALL apply to the scripts.

#### Scenario: A changed field waits for the reload
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user sets `columns = 72` in `characters/alpha/aria.toml`, and then writes a script that adds `?` to `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`
- **AND** the user runs `mu config reload`
- **THEN** stdout holds the line `alpha/aria: changed, applies at the next connect`
- **AND** stdout holds no line `alpha/aria: scripts changed, applied`

#### Scenario: A new world waits for the reload
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user adds the files of the world `beta/ben`, and then writes a script that adds `?` to `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`
- **THEN** `ListWorlds` does not hold `beta/ben`

#### Scenario: A disable of the TOML file applies with the saved script
- **GIVEN** `alpha/aria` is connected to a fake game, `scripts/global/a.lua` adds `!` to each line of input, and `scripts/global/b.lua` adds `.`
- **WHEN** the user sets `disable.scripts = ["a"]` in `characters/alpha/aria.toml`, and then writes a script that adds `?` to `scripts/global/b.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and a client sends `hi`
- **THEN** the game gets the line `hi?`

### Requirement: A fake world takes the rules of global.toml
If `mu server` runs with `--config <dir>`, each fake world SHALL take the rules of `global.toml` in that directory. It SHALL also take the scripts of `scripts/global` in that directory. A fake world SHALL take no other field of a layer. A bad rule in `global.toml` SHALL stop the start, as for a configured world.

#### Scenario: A fake world with a rule
- **GIVEN** `global.toml` has the rule `chan` with `pattern = '^You say, "\['` and `stream = "chat"`
- **AND** a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client sends `[Public] hi` to `alpha/aria` and reads the stream
- **THEN** the game event `You say, "[Public] hi"` has the one stream `chat`

#### Scenario: A fake world with no rules
- **GIVEN** `global.toml` has no rule
- **AND** a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client sends `[Public] hi` to `alpha/aria` and reads the stream
- **THEN** the game event `You say, "[Public] hi"` has the one stream `main`

#### Scenario: A fake world with a script
- **GIVEN** `scripts/global/a.lua` adds `!` to each line of input
- **AND** a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client sends `hi` to `alpha/aria`
- **THEN** the game gets the line `hi!`
