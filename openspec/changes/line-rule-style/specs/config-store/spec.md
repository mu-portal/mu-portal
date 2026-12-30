# Spec Delta

## ADDED Requirements

### Requirement: ListWorlds gives the style rules of a world
`ListWorlds` SHALL give, for each world, the rules that decide its styles, in the order of the check, with the `match_kib` of the world. These rules SHALL be each rule with `style`, and each rule with `stop` that comes before one of them. A world with no rule with `style` SHALL give no rule. A reply from a server that does not know the field SHALL read as no rule.

#### Scenario: A style and the stop before it
- **GIVEN** the character `alpha/aria` has the rules `talk` with `stream = "talk"`, `quiet` with `stop = true`, `me` with `style = { fg = "red" }`, and `last` with `stop = true`, in that order
- **AND** `global.toml` has the rule `chan` with `stream = "chat"`
- **WHEN** a client calls `ListWorlds`
- **THEN** the world `alpha/aria` has the style rules `quiet` and `me`, in that order

#### Scenario: A world with no style
- **GIVEN** no layer has a rule with `style`
- **WHEN** a client calls `ListWorlds`
- **THEN** each world has no style rule

### Requirement: A change of the style rules counts in the watch
WHEN a reload changes the style rules or the `match_kib` of a listed world, the server SHALL count one change of the list of the worlds for the clients that watch the configuration. This SHALL hold for a world with an open session and for one with none. A reload that changes only other line rules SHALL count no such change.

#### Scenario: A new color
- **GIVEN** a server with the connected world `alpha/aria`, whose rule `me` has `style = { fg = "red" }`
- **WHEN** the file changes to `style = { fg = "blue" }`, and a reload runs
- **THEN** the count of the changes of the list rises
- **AND** `ListWorlds` gives the rule `me` with the color blue

#### Scenario: A world with no session
- **GIVEN** a server with the disconnected world `alpha/aria`, and no rule with a style
- **WHEN** `global.toml` gets a rule with a style, and a reload runs
- **THEN** the count of the changes of the list rises

#### Scenario: Another cut
- **GIVEN** a server with the world `alpha/aria`, which has a rule with a style
- **WHEN** only its `match_kib` changes, and a reload runs
- **THEN** the count of the changes of the list rises, and `ListWorlds` gives the new `match_kib`

#### Scenario: Another stream
- **GIVEN** a server with the connected world `alpha/aria`, which has the rule `me` with a style and the rule `chan` with `stream = "chat"`
- **WHEN** the file changes to `stream = "talk"` in `chan`, and a reload runs
- **THEN** the count of the changes of the list stays the same
