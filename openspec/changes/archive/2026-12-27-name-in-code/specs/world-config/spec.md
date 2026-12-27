## MODIFIED Requirements

### Requirement: Show lists the scripts of a world in their run order
`mu world show <world>` SHALL list each script of the world as an entry of `scripts` that holds the name of the script under the key `name`. No entry SHALL hold the key `id`. The entries SHALL be in the run order of the scripts. Each entry SHALL carry its source: the path of its file relative to the configuration directory, or `built-in <type>`.

#### Scenario: The run order and the sources
- **GIVEN** the game `alpha` extends the user type `rp`, and the files `scripts/global/o.lua`, `scripts/types/rp/t.lua`, `scripts/games/alpha/g.lua` and `scripts/characters/alpha/aria/c.lua`
- **WHEN** the user runs `mu world show alpha/aria --config <dir>`
- **THEN** stdout parses as TOML, and the keys `name` of its `scripts` hold `c`, `g`, `o` and `t`, in that order
- **AND** no entry of `scripts` holds the key `id`
- **AND** the entry of `g` names `scripts/games/alpha/g.lua`
