# Spec Delta

## MODIFIED Requirements

### Requirement: A layer turns a command script off or replaces it
WHERE a layer puts the id of a command script in `disable.scripts`, the scripts SHALL pass the lines of that command as typed. WHERE a layer holds a script with the id of a command script, that script SHALL run in its place. The command script SHALL NOT run.

#### Scenario: A game turns the page script off
- **GIVEN** `games/alpha.toml` sets `extends = "evennia"` and `disable.scripts = ["mux-page"]`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `p Bob=hi` and `w Bob=hi`
- **THEN** stdout is the lines `p Bob=hi` and `whisper Bob = hi`

#### Scenario: A game replaces the emit script
- **GIVEN** `games/alpha.toml` sets `extends = "evennia"`
- **AND** `scripts/games/alpha/mux-emit.lua` turns each emit in the form `\` into `\\`, a space and the text, with `@mu/mux`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `\hi`, `\\ hi` and `emit hi`
- **THEN** stdout is the lines `\\ hi`, `\\ hi` and `emit hi`

#### Scenario: A PennMUSH game replaces the emit script of TinyMUX
- **GIVEN** `games/alpha.toml` sets `extends = "pennmush"`, and `scripts/games/alpha/mux-emit.lua` returns nothing
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `emit hi`
- **THEN** stdout is the line `emit hi`
