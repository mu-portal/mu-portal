## MODIFIED Requirements

### Requirement: The scripts run from the character to the built-in type
WHEN a line of input goes to a world, the scripts of the character SHALL run first. The scripts of the game SHALL run next, and then the scripts of the global layer. The scripts of each type SHALL run last, from the type of the game to the last type of its chain. Within one layer, the scripts SHALL run in the byte order of their file names. Each function SHALL get the text that the function before it gave. A drop, a refusal or a held line SHALL end the run.

#### Scenario: One script in each layer
- **GIVEN** the game `alpha` extends the user type `rp`, and `rp` extends `tinymux`
- **AND** the scripts `scripts/characters/alpha/aria/c.lua`, `scripts/games/alpha/g.lua`, `scripts/global/o.lua` and `scripts/types/rp/t.lua` each add a space and their own name to the end of the line
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `x c g o t`

#### Scenario: Two scripts in one layer
- **GIVEN** `scripts/global/9-b.lua` and `scripts/global/10-a.lua` each add a space and their own name to the end of the line
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `x 10-a 9-b`

#### Scenario: A script that replaces the script of a type runs in its place
- **GIVEN** the game `alpha` extends the user type `rp`, `scripts/types/rp/t.lua` adds ` type` to the line, and `scripts/global/o.lua` adds ` global`
- **AND** `scripts/characters/alpha/aria/t.lua` adds ` mine`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `x global mine`

#### Scenario: A drop ends the run
- **GIVEN** `scripts/characters/alpha/aria/a.lua` returns `false`, and `scripts/global/b.lua` writes a warning to the log on each call
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is empty and stderr is empty

#### Scenario: A name that is the start of another name
- **GIVEN** `scripts/global/a.lua` and `scripts/global/a-x.lua` each add a space and their own name to the end of the line
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `x a-x a`

### Requirement: A call has a step limit
IF one call of an input function runs more than 1,000,000 steps, THEN the server SHALL stop it at the next step. A step is one turn of a loop, one call or one return of a function, or one try of a pattern match. `pcall` and `xpcall` SHALL NOT end the stop. The server SHALL hold the line and turn that script off. It SHALL record one script error that names the script and the step limit. The top level of a script SHALL have the same limit at its load.

#### Scenario: An endless loop in a call
- **GIVEN** `scripts/global/a.lua` runs `while true do end` in its input function, and `scripts/global/b.lua` adds `!` to the line
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `one` and `two`
- **THEN** stdout is the one line `two!`
- **AND** stderr holds one line that names `a` and the step limit

#### Scenario: An endless loop inside pcall
- **GIVEN** `scripts/global/a.lua` runs `pcall(function() while true do end end)` in a loop in its input function
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `one`
- **THEN** the command ends, and stdout is empty
- **AND** stderr names `a` and the step limit

#### Scenario: A call under the limit
- **GIVEN** `scripts/global/a.lua` runs a loop of 1000 steps in its input function, and then adds `!` to the line
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `one` and `two`
- **THEN** stdout is the lines `one!` and `two!`
- **AND** stderr is empty

#### Scenario: An endless loop at the load
- **GIVEN** `scripts/global/a.lua` runs `while true do end` at its top level
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `one`
- **THEN** stderr names `scripts/global/a.lua`
- **AND** the exit status is 1

#### Scenario: A loop on each side of the limit
- **GIVEN** `scripts/global/a.lua` runs `for i = 1, 990000 do end` for the line `low`, and `for i = 1, 1010000 do end` for the line `high`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `low` and `high`
- **THEN** stdout is the one line `low`
- **AND** stderr holds one line that names `a` and the step limit

#### Scenario: Two scripts on one line each have the whole limit
- **GIVEN** `scripts/global/a.lua` and `scripts/global/b.lua` each run a loop of 600,000 steps, and then add their own name to the line
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `xab`
- **AND** stderr is empty

#### Scenario: A slow pattern
- **GIVEN** `scripts/global/a.lua` calls `string.find` in its input function, on a text of 40 letters `a`, with a pattern that holds `a*` eight times and then `b`
- **AND** `scripts/global/b.lua` adds `!` to the line
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `one` and `two`
- **THEN** stdout is the one line `two!`
- **AND** stderr holds one line that names `a` and the step limit

### Requirement: A script writes to the log through mu.log
A script SHALL call `mu.log.debug`, `mu.log.info`, `mu.log.warn` and `mu.log.error` with one text. `print` SHALL do what `mu.log.info` does. WHEN a script calls `warn` or `error`, the server SHALL record one script error with the name of the script and the text. A `debug` or `info` call SHALL make no event. The server SHALL cut a text at 1024 characters. A log call SHALL NOT change what the line does.

#### Scenario: A warning is a script error
- **GIVEN** a connected world whose script `a` calls `mu.log.warn("careful")` and then returns nothing
- **WHEN** a client sends `hi`
- **THEN** the game gets the line `hi`
- **AND** the journal holds one script error that holds `a` and `careful`

#### Scenario: An info line makes no event
- **GIVEN** a connected world whose script `a` calls `print("seen")` and `mu.log.debug("seen")`
- **WHEN** a client sends `hi`
- **THEN** the journal holds the player event `hi` and no script error

#### Scenario: Each level in the dry run
- **GIVEN** `scripts/global/a.lua` calls each of the four log functions and `print` with the text `t`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stderr holds five lines, and each one holds `a`, its level and `t`
- **AND** stdout is the line `hi`

#### Scenario: A long text
- **GIVEN** `scripts/global/a.lua` calls `mu.log.warn` with a text of 2000 characters `x`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** the line of stderr holds 1024 characters `x` and no more
