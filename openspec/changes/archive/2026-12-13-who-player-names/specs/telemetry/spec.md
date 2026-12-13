## MODIFIED Requirements

### Requirement: A script error names its kind
The attribute `mu.script.error.kind` of `mu.script.errors` SHALL be `bad-name`, `slow-match`, `slow-rule`, `engine-error`, `panicked` or `too-many-streams` for an error of a line rule. It SHALL be `list-cut` for a hidden list of players that ended with no last line. It SHALL be `depth`, `rate` or `line-break` for a command that the engine dropped. It SHALL be `lua-error`, `lua-limit`, `lua-slow`, `lua-load` or `lua-log` for an error of a Lua script.

#### Scenario: A rule error names its kind
- **GIVEN** a world with the rule `chan` with `pattern = '^\[([^\]]+)\] '` and `stream = "chan-$1"`
- **WHEN** the game sends the line `[Role.Play] hi`
- **THEN** the server records 1 in `mu.script.errors` for that world, with `mu.script.error.kind` equal to `bad-name`

#### Scenario: A hook that adds a line break
- **GIVEN** a world with a hook that changes each player line to `say hi`, a line break and `say bye`
- **WHEN** a client sends `hi` to that world
- **THEN** the server records 1 in `mu.script.errors` for that world, with `mu.script.error.kind` equal to `line-break`

#### Scenario: Each kind of a Lua script error
- **GIVEN** a world with a Lua script
- **WHEN** a call of the script ends with a Lua error
- **THEN** the server records 1 in `mu.script.errors` for that world, with the kind `lua-error`
- **AND** a call past the step limit or the memory limit gives the kind `lua-limit`
- **AND** a slow call gives the kind `lua-slow`
- **AND** a script that does not load gives the kind `lua-load`
- **AND** a call of `mu.log.warn` or `mu.log.error` gives the kind `lua-log`

#### Scenario: A line with too many streams
- **GIVEN** a world with the rule `a` with `pattern = 'hi'` and the streams `s1` to `s8`, and then the rule `b` with `pattern = 'hi'` and `stream = "s9"`
- **WHEN** the game sends the line `hi`
- **THEN** the server records 1 in `mu.script.errors` for that world, with `mu.script.error.kind` equal to `too-many-streams`

#### Scenario: A list with no last line names its kind
- **GIVEN** a world whose hidden list of players starts and runs out of time
- **WHEN** the game sends the next line
- **THEN** the server records 1 in `mu.script.errors` for that world, with `mu.script.error.kind` equal to `list-cut`
