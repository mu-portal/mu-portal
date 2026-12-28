# lua-scripts Specification

## Purpose

The Lua scripts of a world: what a script can do with a line of input, the order of the scripts, the limits of a script, and what a failure does.

## Requirements

### Requirement: A script registers one input function
A script SHALL be Luau source text. WHEN a world loads a script, the server SHALL run the text once. A script SHALL register at most one input function, with `mu.on_input`. A script with no input function SHALL load, and SHALL change no line. A second call of `mu.on_input` in one script SHALL be a load error. A file that holds Luau bytecode SHALL be a load error.

#### Scenario: A script changes a line
- **GIVEN** `scripts/global/shout.lua` holds `mu.on_input(function(line) return line:upper() end)`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `HI`
- **AND** the exit status is 0

#### Scenario: A script with no input function
- **GIVEN** `scripts/global/quiet.lua` holds `local x = 1`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `hi`
- **AND** the exit status is 0

#### Scenario: A second input function
- **GIVEN** `scripts/global/two.lua` calls `mu.on_input` twice
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stderr names `scripts/global/two.lua`
- **AND** the exit status is 1

#### Scenario: A file of bytecode
- **GIVEN** `scripts/global/bin.lua` starts with the first bytes of Luau bytecode
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stderr names `scripts/global/bin.lua`
- **AND** the exit status is 1

### Requirement: The input function decides what the game gets
WHEN an input function returns nothing or `nil`, the line SHALL go on as it is. WHEN it returns a string, the line SHALL go on with that text. WHEN it returns `false`, the server SHALL drop the line: the line SHALL NOT reach the game, and SHALL make no event. WHEN it returns the value of `mu.refuse(text)`, the server SHALL refuse the line. IF it returns any other value, THEN the server SHALL treat the call as a Lua error.

#### Scenario: A function that returns nothing
- **GIVEN** `scripts/global/a.lua` holds `mu.on_input(function(line) end)`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `hi`

#### Scenario: A function that drops a line
- **GIVEN** `scripts/global/a.lua` returns `false` for the line `secret plan`, and nothing for each other line
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `secret plan` and `hi`
- **THEN** stdout is the one line `hi`
- **AND** stderr is empty

#### Scenario: A function that returns a number
- **GIVEN** `scripts/global/a.lua` holds `mu.on_input(function(line) return 7 end)`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is empty
- **AND** stderr names `a` and holds `hi`

#### Scenario: A function that returns a line break
- **GIVEN** `scripts/global/a.lua` returns the text `say hi`, a line feed and `say bye`
- **WHEN** a client sends `hi` to a world with that script
- **THEN** the game gets no line
- **AND** the journal holds one script error and no player event

#### Scenario: A function that returns true or a table
- **GIVEN** `scripts/global/a.lua` returns `true` for the line `yes`, and an empty table for the line `tab`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `yes`, `tab` and `hi`
- **THEN** stdout is the one line `hi`
- **AND** stderr holds two lines, and each one names `a`

#### Scenario: A line break in the dry run
- **GIVEN** `scripts/global/a.lua` returns the text `say hi`, a line feed and `say bye`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is empty
- **AND** stderr holds one line that names the line break

### Requirement: A refused line tells the player why
WHEN a script refuses a line, the line SHALL NOT reach the game and SHALL make no player event. The server SHALL record one echo event for the world. The text of the event SHALL hold the text of the refusal and the refused line. The server SHALL cut the text of a refusal at 1024 characters. The scripts after the one that refused SHALL NOT run on that line.

#### Scenario: A long refusal
- **GIVEN** a world whose script `a` returns `mu.refuse` with a text of 2000 characters `é`
- **WHEN** the line `hi` goes through the scripts
- **THEN** the text of the refusal is 1024 characters `é`

#### Scenario: A refusal in a session
- **GIVEN** a connected world whose script `a` returns `mu.refuse("no pose in a page here")` for each line that starts with `p `
- **WHEN** a client sends `p Bob=;'s hat`
- **THEN** the reply holds no sequence number
- **AND** the game gets no line
- **AND** the journal holds one echo event that holds `no pose in a page here` and `p Bob=;'s hat`
- **AND** the journal holds no player event and no script error

#### Scenario: A refusal in the dry run
- **GIVEN** `scripts/global/a.lua` returns `mu.refuse("not here")` for the line `x`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `x` and `hi`
- **THEN** stdout is the one line `hi`
- **AND** stderr holds one line that holds `not here` and `x`
- **AND** the exit status is 0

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

### Requirement: The scripts run on each Send and on no other line
The server SHALL run the input functions of a world on the text of each `Send`. It SHALL run them after the line breaks of the text are replaced. The server SHALL NOT run an input function on the login line, on a keepalive NOP or on an anti-idle line.

#### Scenario: A script does not see the login line
- **GIVEN** a world with a login, and a script that refuses every line
- **WHEN** the world connects and logs in
- **THEN** the game gets the login line
- **AND** the journal holds no echo event of a refusal

#### Scenario: A script does not see a keepalive line
- **GIVEN** a world on a paused clock with `keepalive.seconds = 60`, and a script that refuses every line in its input function
- **WHEN** the clock passes 60 seconds after the connect
- **THEN** the game gets `IAC NOP`
- **AND** the journal holds no script error and no echo event of a refusal

#### Scenario: A script does not see an anti-idle line
- **GIVEN** a world on a paused clock with `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 60`, and a script that refuses every line in its input function
- **WHEN** the clock passes 60 seconds after the connect
- **THEN** the game gets `@@`

### Requirement: A script knows its world and the origin of a line
A script SHALL read the table `mu.world`. It SHALL hold exactly these keys: `name`, `id`, `game`, `character`, `types` and `login`. `name` SHALL hold the name of the world. `id` SHALL hold the id of the world. `types` SHALL list the type chain, from the type of the game to the last type. `login` SHALL be the login name, or `nil` for a world with none. The input function SHALL get the line and its origin: `player`, `script` or `system`. No value of a secret SHALL reach a script.

#### Scenario: The fields of the world
- **GIVEN** the game `alpha` extends `pennmush`, and the character `aria` has the login name `Aria`
- **AND** a script returns the fields `name`, `game`, `character`, `types` and `login` of `mu.world` with `|` between them
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `alpha/aria|alpha|aria|pennmush,tinymux|Aria`

#### Scenario: The old key of the name of the world
- **GIVEN** a script returns `mu.world.id`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `00000000000000000000000000`

#### Scenario: A world with no login
- **GIVEN** the character `aria` has no login, and a script returns `tostring(mu.world.login)`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `nil`

#### Scenario: The keys of the world table
- **GIVEN** the character `aria` has `login.secret = "env:MU_TEST_SECRET"`, the variable holds `hunter2`, and a script returns the sorted keys of `mu.world`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `character,game,id,login,name,types`

#### Scenario: The origin of a line from a client
- **GIVEN** a script that returns its second argument
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `player`

#### Scenario: The origin of a line from a handler
- **GIVEN** a connected world with a handler that sends `x` for the game line `go`, and a script that returns its second argument
- **WHEN** the game sends the line `go`
- **THEN** the game gets the line `script`

### Requirement: A script gets only the safe libraries
A script SHALL get the libraries `string`, `table`, `math` and `utf8`, the table `mu` and the function `require`. A script SHALL NOT get `os`, `debug`, `coroutine`, `bit32`, `buffer` or `vector`. A script SHALL NOT get the functions `getfenv`, `setfenv`, `loadstring`, `collectgarbage`, `newproxy` or `gcinfo`. This SHALL hold for a script of each layer and of a built-in type.

#### Scenario: The names that a script has
- **GIVEN** a script that returns, for each name of the requirement, the name and the Lua type of its value
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout shows `table` for `string`, `table`, `math`, `utf8` and `mu`
- **AND** stdout shows `function` for `require`
- **AND** stdout shows `nil` for each other name of the requirement

### Requirement: Each script has its own global names
A global name that one script sets SHALL NOT be visible in another script of the same world.

#### Scenario: A global of another script
- **GIVEN** `scripts/characters/alpha/aria/a.lua` sets the global `seen` to 1, and `scripts/global/b.lua` returns `tostring(seen)`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `nil`

#### Scenario: A script cannot reach the names of another script
- **GIVEN** `scripts/characters/alpha/aria/a.lua` runs `rawset(getmetatable(_G).__index, "seen", 1)` inside `pcall`
- **AND** `scripts/global/b.lua` returns `tostring(seen)`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `nil`

### Requirement: A Lua error holds the line
IF a call of an input function ends with a Lua error, THEN the server SHALL hold the line: the line SHALL NOT reach the game and SHALL make no player event. The server SHALL record one script error. Its text SHALL name the script and the line number of the error, and SHALL hold the held line. The script SHALL stay on.

#### Scenario: An error on one line
- **GIVEN** `scripts/global/a.lua` calls `error("bad")` for the line `boom`, and returns nothing for each other line
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `boom`, `hi` and `boom`
- **THEN** stdout is the one line `hi`
- **AND** stderr holds two lines, and each one holds `a`, `bad` and `boom`
- **AND** the exit status is 0

#### Scenario: An error in a session
- **GIVEN** a connected world whose script `a` calls `error("bad")` for the line `boom`
- **WHEN** a client sends `boom`
- **THEN** the reply holds no sequence number, and the game gets no line
- **AND** the journal holds one script error that holds `a` and `boom`, and no player event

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

### Requirement: A call has a time limit
IF one call of an input function runs for more than 1 second, THEN the server SHALL stop it within 256 steps, hold the line and turn that script off. `pcall` and `xpcall` SHALL NOT end the stop. The server SHALL record one script error that names the script and the limit of 1 second. The top level of a script SHALL have the same limit at its load. A library function that runs with no step SHALL run to its end.

#### Scenario: A loop on each side of the time limit
- **GIVEN** a test clock that is 1 ms later at each read
- **AND** a world whose script `a` runs a loop of 200,000 turns for the line `low` and of 300,000 turns for the line `high`, and then adds `!` to the line
- **WHEN** the lines `low`, `high` and `low` go through the scripts
- **THEN** the results are `low!`, a held line and `low`
- **AND** one script error names `a`, `1 second` and the line `high`

#### Scenario: An endless loop inside pcall on the test clock
- **GIVEN** a test clock that is 1 ms later at each read
- **AND** a world whose script `a` runs `pcall(function() while true do end end)` and then returns `caught`
- **WHEN** the line `one` goes through the scripts
- **THEN** the line is held, and one script error names `a` and `1 second`

#### Scenario: A load of more than 1 second
- **GIVEN** a test clock that is 1 ms later at each read
- **WHEN** a world loads the script `scripts/global/a.lua`, which runs `while true do end` at its top level
- **THEN** the load gives one error that names `scripts/global/a.lua` and `1 second`

#### Scenario: An error after a stop is no stop
- **GIVEN** a test clock that is 1 ms later at each read
- **AND** a world whose script `a` runs `while true do end`, and whose script `b` runs `error('boom')`
- **WHEN** the lines `one` and `two` go through the scripts
- **THEN** the error of the line `two` names `b` and `boom`, and not `1 second`

### Requirement: The Lua state of a world has a memory limit
An allocation that takes the Lua state of a world over 16 MiB SHALL fail with a Lua error. IF that error ends a call of an input function, THEN the server SHALL hold the line and turn that script off. It SHALL record one script error that names the script and the memory limit.

#### Scenario: A call that takes too much memory
- **GIVEN** `scripts/global/a.lua` builds a string of 32 MiB in its input function
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `one` and `two`
- **THEN** stdout is the one line `two`
- **AND** stderr holds one line that names `a` and the memory limit

#### Scenario: A script that catches the memory error
- **GIVEN** `scripts/global/a.lua` builds a string of 32 MiB inside `pcall` in its input function, and then adds `!` to the line
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `one`
- **THEN** stdout is the line `one!`

### Requirement: A slow call turns the script off
IF one call of an input function takes more than 250 ms, THEN the result of that call SHALL stand for its line. The server SHALL turn that script off and record one script error that names the script. A call of exactly 250 ms SHALL NOT be slow. IF the server stopped the call at a limit, THEN it SHALL record the error of that limit and no error of a slow call.

#### Scenario: A stopped call that is also slow
- **GIVEN** a world whose script `a` runs `while true do end`, and a test timer that reports 250 ms and 1 ns for the first call of `a`
- **WHEN** the line `one` goes through the scripts
- **THEN** the line is held, and the one script error names the step limit

#### Scenario: A slow call keeps its result
- **GIVEN** a world whose script `a` adds `!` to the line
- **AND** a test timer that reports 250 ms and 1 ns for the first call of `a`
- **WHEN** the lines `one` and `two` go through the scripts
- **THEN** the results are `one!` and `two`
- **AND** one script error names `a`

#### Scenario: A call of exactly 250 ms
- **GIVEN** a world whose script `a` adds `!` to the line, and a test timer that reports 250 ms for each call of `a`
- **WHEN** the lines `one` and `two` go through the scripts
- **THEN** the results are `one!` and `two!`
- **AND** no script error is recorded

### Requirement: A script that is off skips its lines until it is on again
WHILE a script is off, the server SHALL skip its input function, and the other scripts SHALL run. WHEN the world connects again, or its scripts load again, the script SHALL be on again.

#### Scenario: A connect turns the script on again
- **GIVEN** a connected world whose script `a` went off after it passed the step limit on the line `loop`
- **WHEN** the world disconnects and connects again, and a client sends `loop`
- **THEN** the journal holds a second script error that names `a` and the step limit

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

### Requirement: A call writes 100 log lines at most
The server SHALL keep the first 100 log calls of one call of an input function, and of one load. For the next log call, it SHALL keep one warning that says so. It SHALL drop each log call after that one. WHEN the text of a `print` call holds 1024 characters, `print` SHALL NOT convert its next values to text.

#### Scenario: A call that writes 150 log lines
- **GIVEN** a world whose script `a` calls `mu.log.info` 150 times on each line, with the numbers 1 to 150
- **WHEN** the lines `one` and `two` go through the scripts
- **THEN** each line gives the info texts `1` to `100`, in that order, and then one warning that holds `100 log lines`

#### Scenario: A print of a long text
- **GIVEN** a world whose script `a` calls `print` with a text of 5000 characters `x` and with a table whose `__tostring` counts its calls
- **WHEN** the line `hi` goes through the scripts
- **THEN** the one log text is 1024 characters `x`, and the count is 0

### Requirement: Warnings and errors of a script count against the rate
The `warn` and `error` calls of the scripts of a world SHALL count against the rate limit of script commands of that world. IF the calls of one second pass the limit, THEN the server SHALL drop the calls over it. It SHALL then record what it records for a command over the rate.

#### Scenario: Many warnings on one line
- **GIVEN** a world with a paused clock and the rate limit of 20 commands in each second
- **AND** a script `a` that calls `mu.log.warn` 25 times on each line
- **WHEN** a client sends one line
- **THEN** the journal holds 20 script errors with the text of the warning, and one script error of the rate

### Requirement: A script reads the time through mu.time
`mu.time()` SHALL return the time of the server as a number of seconds since the Unix epoch.

#### Scenario: The time is a number
- **GIVEN** a script that returns `type(mu.time())` and whether the value is above 1700000000
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `number true`

### Requirement: A script that does not load at the start is left out
WHEN the session of a world starts and a script of that world does not load, the server SHALL leave that script out. The other scripts of the world SHALL load and run. The server SHALL record one script error for the world that names the file of the script and the line number of the error.

#### Scenario: A syntax error beside a good script
- **GIVEN** `scripts/global/bad.lua` holds `mu.on_input(function(line` and no more, and `scripts/global/good.lua` adds `!` to the line
- **WHEN** a server starts with `--config <dir>` and the fake world `alpha/aria`, and a client sends `hi`
- **THEN** the game gets the line `hi!`
- **AND** the journal of `alpha/aria` holds one script error that names `scripts/global/bad.lua`

### Requirement: `mu world input` shows what the game gets
`mu world input <world> --config <dir>` SHALL read lines from stdin, and SHALL run the scripts of that world on each one. It SHALL use the origin `player` and one Lua state for the whole input. It SHALL print each line that the game gets on stdout, and SHALL filter it only for a terminal. It SHALL print each refusal, each script error and each log line on stderr. It SHALL need no server. An unknown world, a bad configuration or a script that does not load SHALL give the exit status 1.

#### Scenario: An unknown world
- **WHEN** the user runs `mu world input nowhere/nobody --config <dir>` with an empty stdin
- **THEN** stderr names `nowhere/nobody`
- **AND** the exit status is 1

#### Scenario: A world with no script
- **GIVEN** the configuration has no script
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `one` and `two`
- **THEN** stdout is the lines `one` and `two`
- **AND** the exit status is 0

#### Scenario: A script that keeps a count
- **GIVEN** `scripts/global/a.lua` adds a count of its calls to each line
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `x` and `x`
- **THEN** stdout is the lines `x1` and `x2`

#### Scenario: A script that does not load
- **GIVEN** `scripts/global/bad.lua` has a syntax error on its line 3, and `scripts/global/good.lua` adds `!` to the line
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi`
- **THEN** stdout is the line `hi!`
- **AND** stderr names `scripts/global/bad.lua` and the line 3
- **AND** the exit status is 1

#### Scenario: A carriage return in a line
- **GIVEN** the configuration has no script
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `h`, a CR, and `i`
- **THEN** stdout is the line `hi`

### Requirement: A script loads a built-in module with require
WHEN a script calls `require` with the name of a built-in module, `require` SHALL return the value that the text of that module returns. The name of a built-in module SHALL start with `@mu/`. The binary SHALL hold the text of each built-in module. IF the name is not the name of a built-in module, THEN `require` SHALL end with a Lua error that holds the name.

#### Scenario: A script requires the module mux
- **GIVEN** `scripts/global/a.lua` returns `type(require("@mu/mux"))` from its input function
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `table`

#### Scenario: An unknown module at the load
- **GIVEN** `scripts/global/a.lua` calls `require("@mu/none")` at its top level
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stderr names `scripts/global/a.lua` and `@mu/none`
- **AND** the exit status is 1

#### Scenario: A path of the configuration directory
- **GIVEN** `scripts/global/lib.lua` holds `return {}`, and `scripts/global/a.lua` calls `require("./lib")` at its top level
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stderr names `scripts/global/a.lua` and `./lib`
- **AND** the exit status is 1

#### Scenario: An unknown module in a call
- **GIVEN** `scripts/global/a.lua` calls `require("@mu/none")` in its input function
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is empty
- **AND** stderr holds one line that names `a` and `@mu/none`, and holds `x`

#### Scenario: A name that is not a string
- **GIVEN** `scripts/global/a.lua` calls `require(7)` for the line `n`, and `require(nil)` for the line `z`, in its input function
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin lines `n` and `z`
- **THEN** stdout is empty
- **AND** stderr holds two lines that each name `a`
- **AND** the first line holds `number`, and the second line holds `nil`

### Requirement: Each script gets its own copy of a module
WHEN a script calls `require` for a module the first time, the server SHALL run the text of the module once for that script. A later call of `require` with the same name in the same script SHALL return the same value. Another script SHALL get its own copy. A value that one script sets in its copy SHALL NOT be visible in another script.

#### Scenario: Two calls in one script
- **GIVEN** `scripts/global/a.lua` returns `tostring(require("@mu/mux") == require("@mu/mux"))`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `true`

#### Scenario: A value set in the copy of another script
- **GIVEN** `scripts/characters/alpha/aria/a.lua` sets `require("@mu/mux").seen` to `1`
- **AND** `scripts/global/b.lua` returns `tostring(require("@mu/mux").seen)`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `nil`

### Requirement: A module has the names of a script but mu and require
The text of a built-in module SHALL run with the libraries and the base names of a script. It SHALL NOT get the table `mu` or the function `require`. A global name that a module sets SHALL NOT be visible in the script that requires it.

#### Scenario: The names of a module
- **GIVEN** a test module `@mu/leak` that sets the global `leaked` to `1`, and returns `type(mu) .. " " .. type(require)`
- **AND** a world whose script `a` returns the value of `require("@mu/leak")`, a space and `tostring(leaked)`
- **WHEN** the line `x` goes through the scripts
- **THEN** the result is `nil nil nil`

### Requirement: A module runs under the limits of its script
The text of a module SHALL run under the limits of the call or the load that requires it. These are the step limit, the time limit and the memory limit. IF the text of a module ends with a Lua error, THEN `require` SHALL end with that error.

#### Scenario: The steps of a module count against the load
- **GIVEN** a test module `@mu/loop` that runs `while true do end`
- **AND** a world whose script `a` requires `@mu/loop` at its top level
- **WHEN** the world loads its scripts
- **THEN** the load gives one error that names `a` and the step limit

#### Scenario: The steps of a module count against a call
- **GIVEN** a test module `@mu/loop` that runs `while true do end`
- **AND** a world whose script `a` requires `@mu/loop` in its input function, and whose script `b` adds `!` to the line
- **WHEN** the lines `one` and `two` go through the scripts
- **THEN** the results are a held line and `two!`
- **AND** one script error names `a` and the step limit

#### Scenario: An error in a module
- **GIVEN** a test module `@mu/bad` that runs `error("broken")`
- **AND** a world whose script `a` requires `@mu/bad` in its input function
- **WHEN** the lines `x` and `y` go through the scripts
- **THEN** both lines are held
- **AND** two script errors each name `a` and hold `broken`

#### Scenario: The steps of a module and of its call add up
- **GIVEN** a test module `@mu/count` that runs a loop of 600,000 steps
- **AND** a world whose script `a` runs a loop of 600,000 steps, and then requires `@mu/count`, in its input function
- **WHEN** the line `x` goes through the scripts
- **THEN** the line is held, and one script error names `a` and the step limit

#### Scenario: The steps of a module and of its call under the limit
- **GIVEN** a test module `@mu/count` that runs a loop of 300,000 steps
- **AND** a world whose script `a` runs a loop of 300,000 steps, then requires `@mu/count`, and then adds `!` to the line
- **WHEN** the line `x` goes through the scripts
- **THEN** the result is `x!`

### Requirement: A script registers one idle function
A script SHALL register at most one idle function, with `mu.on_idle`. A script with no idle function SHALL load, and SHALL change no anti-idle line. A second call of `mu.on_idle` in one script SHALL be a load error. A call of `mu.on_idle` with a value that is not a function SHALL be a load error that names the type of the value. The server SHALL run the idle functions only at an anti-idle deadline and for `mu world input --idle`, and never on a player line.

#### Scenario: A second idle function
- **GIVEN** `scripts/global/two.lua` calls `mu.on_idle` twice
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>`
- **THEN** stderr names `scripts/global/two.lua`
- **AND** the exit status is 1

#### Scenario: An idle function that is not a function
- **GIVEN** `scripts/global/a.lua` holds `mu.on_idle(5)` on its line 1
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>`
- **THEN** stderr names `scripts/global/a.lua`, the line 1 and `number`
- **AND** the exit status is 1

#### Scenario: An idle function does not see a player line
- **GIVEN** a world with anti-idle off, and a script with no input function whose idle function logs `idle ran` and returns `x`
- **WHEN** the user sends `hi`
- **THEN** the game gets `hi`
- **AND** the journal holds the `input` event of `hi` and no script error and no log line

### Requirement: The idle functions decide the anti-idle line
At each anti-idle deadline, the idle functions SHALL run in the order of the input functions, from the character to the type. The first SHALL get `anti_idle.command`, and each next one the line that the one before it gave. `nil` or nothing SHALL keep the line, a string SHALL replace it, and `false` SHALL skip this deadline and end the run. Any other value, a refusal included, SHALL count as a Lua error. The limits of a call and the off state of a script SHALL apply as for an input function.

#### Scenario: An idle function replaces the line
- **GIVEN** the game `alpha` extends `tinymux`, and `scripts/global/a.lua` holds `mu.on_idle(function(line) return line .. " x" end)`
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>`
- **THEN** stdout is the line `@@ x`
- **AND** the exit status is 0

#### Scenario: The idle functions run from the character to the type
- **GIVEN** the game `alpha` extends `tinymux`
- **AND** the character `alpha/aria` has a script whose idle function returns `IDLE`
- **AND** a global script adds ` g` to the line in its idle function
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>`
- **THEN** stdout is the line `IDLE g`

#### Scenario: An idle function skips a deadline
- **GIVEN** a world on a paused clock with `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 60`, connected at the time 0
- **AND** a script whose idle function returns `false` at its first call and nothing after it
- **WHEN** the clock reaches 150
- **THEN** the game gets `@@` at the time 120 and no other line
- **AND** the journal holds one `input` event with the source `system`

#### Scenario: An idle function returns a refusal
- **GIVEN** `scripts/global/a.lua` holds `mu.on_idle(function() return mu.refuse("no") end)`, and the game `alpha` extends `tinymux`
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>`
- **THEN** stdout is empty, and stderr names `a`
- **AND** the exit status is 0

### Requirement: The world checks the line of the idle functions
IF the line after the last idle function is empty, THEN the world SHALL skip this deadline. IF that line holds a CR or an LF, THEN the world SHALL send nothing at this deadline. It SHALL record one script error of the kind `line-break`. `mu world input --idle` SHALL apply the same checks.

#### Scenario: An idle function returns an empty line
- **GIVEN** the game `alpha` extends `tinymux`, and `scripts/global/a.lua` holds `mu.on_idle(function() return "" end)`
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>`
- **THEN** stdout is empty
- **AND** the exit status is 0

#### Scenario: An idle function returns a line break
- **GIVEN** a world on a paused clock with `line_break = "%r"`, `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 60`, connected at the time 0
- **AND** a script whose idle function returns `"a\nb"`
- **WHEN** the clock reaches 90
- **THEN** the game gets no anti-idle line
- **AND** the journal holds one script error of the kind `line-break` and no `input` event

### Requirement: A Lua error in an idle function sends nothing
IF a call of an idle function ends with a Lua error, THEN the world SHALL send no anti-idle line at that deadline. The server SHALL record one script error that names the script and the line number of the error. The script SHALL stay on, and the next deadline SHALL run the idle functions again.

#### Scenario: An error at one deadline
- **GIVEN** a world on a paused clock with `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 60`, connected at the time 0
- **AND** a script `a` whose idle function calls `error("bad")` at its first call and returns `line .. " ok"` after it
- **WHEN** the clock reaches 150
- **THEN** the game gets `@@ ok` at the time 120 and no other line
- **AND** the journal holds one script error that holds `a` and `bad`

### Requirement: `mu world input --idle` shows the anti-idle line
`mu world input <world> --idle --config <dir>` SHALL run the idle functions of that world once, from `anti_idle.command`, whatever the value of `anti_idle.mode`. It SHALL print the line that the game gets on stdout, or nothing for a skip. It SHALL print each script error and each log line on stderr. It SHALL read no stdin and SHALL need no server. A world with no `anti_idle.command` SHALL give the exit status 1, with stderr that names `anti_idle.command`.

#### Scenario: The command of the type
- **GIVEN** the game `alpha` extends `aresmush`, and the configuration has no script
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>`
- **THEN** stdout is the line `keepalive`
- **AND** the exit status is 0

#### Scenario: A world with no anti-idle command
- **GIVEN** the game `alpha` extends the user type `plain`, which sets no field, and no layer sets `anti_idle.command`
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>`
- **THEN** stderr names `anti_idle.command`
- **AND** the exit status is 1

#### Scenario: A skip
- **GIVEN** the game `alpha` extends `tinymux`, and `scripts/global/a.lua` holds `mu.on_idle(function() return false end)`
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>`
- **THEN** stdout is empty
- **AND** the exit status is 0

### Requirement: A dry run on a terminal shows no control character
WHERE stdout is a terminal, `mu world input` SHALL write each control character of a printed line but a tab as U+FFFD, with `--idle` and without it. WHERE stdout is not a terminal, it SHALL write the exact text of each line.

#### Scenario: A script puts an escape sequence in a line
- **GIVEN** `scripts/global/a.lua` replaces each line with `a`, a tab, `b`, ESC, `[2K`, U+009B and `c`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` on a terminal, and types the line `hi` and the end of the input
- **THEN** the terminal gets `a`, a tab, `b`, U+FFFD, `[2K`, U+FFFD and `c`
- **AND** the terminal gets no ESC and no U+009B
- **AND** the exit status is 0

#### Scenario: An anti-idle command holds an escape sequence
- **GIVEN** the game `alpha` sets `anti_idle.command` to `a`, ESC and `[2Kb`
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>` on a terminal
- **THEN** the terminal gets `a`, U+FFFD and `[2Kb`, and no ESC
- **AND** the exit status is 0

#### Scenario: A pipe gets the exact line of a script
- **GIVEN** `scripts/global/a.lua` replaces each line with `a`, a tab, `b`, ESC, `[2K`, U+009B and `c`
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `hi` and stdout in a pipe
- **THEN** stdout is exactly `a`, a tab, `b`, ESC, `[2K`, U+009B, `c` and a line end

#### Scenario: A pipe gets the exact anti-idle command
- **GIVEN** the game `alpha` sets `anti_idle.command` to `a`, ESC and `[2Kb`
- **WHEN** the user runs `mu world input alpha/aria --idle --config <dir>` with stdout in a pipe
- **THEN** stdout is exactly `a`, ESC, `[2Kb` and a line end

### Requirement: The key id of mu.world holds the id of the world
WHILE the server runs a script, the key `id` of `mu.world` SHALL hold the id of the world of the script, as text of 26 upper-case characters. WHEN a restore gives the world another id, the script SHALL read the new id from its next line on. A script that froze `mu.world` SHALL read the new id too, and the table SHALL stay frozen. WHERE a verb runs the script with no server, `id` SHALL hold `00000000000000000000000000`.

#### Scenario: The id of the world in a script of the server
- **GIVEN** a connected world `alpha/aria` with a handler that sends the value of `mu.world.id` for the game line `go`
- **WHEN** the game sends the line `go`
- **THEN** the game gets one line, which is the field `id` of `alpha/aria` in `ListWorlds`

#### Scenario: The id of the world after a restore
- **GIVEN** a server that waits for a restore, with the world `alpha/aria` and a handler that sends the value of `mu.world.id` for the game line `go`
- **WHEN** the user restores a backup that holds `alpha/aria` with the `world_key` `<key>`, the world connects, and the game sends the line `go`
- **THEN** the game gets the line `<key>`

#### Scenario: A frozen table follows the cell
- **GIVEN** a script that calls `table.freeze(mu.world)`, with a handler that gives the value of `mu.world.id` and whether `mu.world` is frozen for each typed line
- **WHEN** the world gets another id, and the user types a line
- **THEN** the handler gives the new id, and the table is frozen

#### Scenario: A verb with no server
- **GIVEN** a script returns `mu.world.id`, and no server runs
- **WHEN** the user runs `mu world input alpha/aria --config <dir>` with the stdin line `x`
- **THEN** stdout is the line `00000000000000000000000000`, and the exit status is 0
