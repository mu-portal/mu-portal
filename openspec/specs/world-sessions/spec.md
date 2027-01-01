# world-sessions Specification

## Purpose
Defines how the server keeps several worlds connected at once and how a command reaches one world. It also defines the fake world that stands in for a game.

## Requirements

### Requirement: The name of a world names one character on one game
Each world SHALL have a name of the form `<game>/<character>`. Each name SHALL have exactly one slash. Each part SHALL hold 1 to 64 characters, only the ASCII letters `a` to `z`, the digits and hyphens, and SHALL start with a letter. Each command to a world SHALL give its name, and each event SHALL carry one.

#### Scenario: A bad world id is refused
- **WHEN** the user runs `mu server --socket <dir>/s.sock --fake-world Alpha_1=env:PW`
- **THEN** stderr contains `Alpha_1`
- **AND** the exit status is 2

#### Scenario: Ids outside the rule
- **WHEN** the engine parses `-alpha/aria`, `alpha`, `alpha/b/c`, `alpha/`, `1alpha/aria`, `alpha/arïa`, `Alpha/aria` and `alpha/a_b`
- **THEN** each parse fails

#### Scenario: Ids inside the rule
- **WHEN** the engine parses `alpha/aria`, `alpha-2/bea` and `a/b-9`
- **THEN** each parse succeeds, and the display of each name is the text it came from

#### Scenario: A part of 65 characters
- **WHEN** the engine parses a name whose game part has 65 characters, and a name whose two parts have 64 characters each
- **THEN** the first parse fails, and the second succeeds

### Requirement: The fake world stands in for a game
The hidden flag `--fake-world <world>=env:<NAME>` of `mu server` SHALL add a fake world. The flag can repeat. The fake world SHALL take the password from the environment variable `<NAME>` and the login name from the character part of the name. A fake world SHALL send its login as soon as it connects. It SHALL have no keepalive, SHALL NOT reconnect, and SHALL have `line_break = "%r"` and the `names` of the type `tinymux`. `mu server --help` SHALL NOT list the flag.

#### Scenario: The flag is hidden
- **WHEN** the user runs `mu server --help`
- **THEN** stdout does not contain `fake-world`

#### Scenario: A missing password variable
- **GIVEN** the environment variable `ALPHA_PW` is not set
- **WHEN** the user runs `mu server --socket <dir>/s.sock --fake-world alpha/aria=env:ALPHA_PW`
- **THEN** stderr contains `ALPHA_PW`
- **AND** the exit status is 1

#### Scenario: A fake world does not reconnect
- **GIVEN** a server with the fake world `alpha/aria`, connected
- **WHEN** a client sends `@drop` to `alpha/aria`
- **THEN** `ListWorlds` returns `alpha/aria` in the state `disconnected`
- **AND** the fake game gets no new connection

#### Scenario: The fake world gets a joined line
- **GIVEN** a server with `--fake-world alpha/aria=env:ALPHA_PW`
- **WHEN** a client sends `one` followed by LF and `two` to `alpha/aria`
- **THEN** the stream holds a game event with the text `You say, "one%rtwo"`

### Requirement: The fake world answers like a game
The fake world SHALL greet, accept the login line `connect <login> <password>`, and answer each later line `<text>` with `You say, "<text>"`. On the line `@drop`, it SHALL close the connection. On the line `@line <text>`, it SHALL send `<text>` as it is. It SHALL answer `IAC DO TIMING-MARK` with `IAC WILL TIMING-MARK`, after it answers every line that came before the mark, before and after the login. A mark SHALL NOT count as a line that the game got.

#### Scenario: The fake world answers
- **GIVEN** a server with `--fake-world alpha/aria=env:ALPHA_PW`
- **WHEN** a client sends `hello` to `alpha/aria`
- **THEN** the stream holds a game event with the text `Welcome, aria.`
- **AND** the stream then holds a game event with the text `You say, "hello"`

#### Scenario: The fake world answers a mark in order
- **GIVEN** a connection to the fake game, logged in
- **WHEN** the connection sends the line `one` and then `IAC DO TIMING-MARK`
- **THEN** the connection reads `You say, "one"` and then `IAC WILL TIMING-MARK`
- **AND** the lines that the game got are the login and `one`

#### Scenario: The fake world sends a given line
- **GIVEN** a server with `--fake-world alpha/aria=env:ALPHA_PW`
- **WHEN** a client sends `@line Bob pages: hi` to `alpha/aria`
- **THEN** the next game event has the text `Bob pages: hi`

### Requirement: A command reaches only its world
The API call `Send` SHALL send one line to the world whose id it holds, and no other world. The reply SHALL hold the sequence number of the player event. If a hook gagged the line, the reply SHALL hold no number. An id that the server does not list SHALL fail with `not_found`. A world in the state `connecting`, `reconnecting` or `disconnected` SHALL fail with `failed_precondition`. A call that the server refuses SHALL record no event.

#### Scenario: Two characters on one game
- **GIVEN** a server with the fake worlds `alpha/aria` and `alpha/ash`
- **WHEN** a client sends `one` to `alpha/aria`
- **THEN** the stream holds `You say, "one"` for `alpha/aria`
- **AND** no event of `alpha/ash` contains `one`

#### Scenario: An unknown world
- **WHEN** a client sends `hello` with the id `01JG3ZK0A1B2C3D4E5F6G7H8J9`, which the server does not list
- **THEN** the call fails with the code `not_found`
- **AND** the server records no event

#### Scenario: A world that is not connected
- **GIVEN** the world `alpha/aria` is in the state `disconnected`
- **WHEN** a client sends `hello` to `alpha/aria`
- **THEN** the call fails with the code `failed_precondition`
- **AND** the server records no event

#### Scenario: A world that is still connecting
- **GIVEN** the world `alpha/aria` is in the state `connecting`
- **WHEN** a client sends `hello` to `alpha/aria`
- **THEN** the call fails with the code `failed_precondition`
- **AND** the server records no event

#### Scenario: A world that waits to reconnect
- **GIVEN** the world `alpha/aria` is in the state `reconnecting`
- **WHEN** a client sends `hello` to `alpha/aria`
- **THEN** the call fails with the code `failed_precondition`
- **AND** the server records no event

#### Scenario: An empty line
- **GIVEN** the world `alpha/aria` is connected
- **WHEN** a client sends an empty text to `alpha/aria`
- **THEN** the fake world gets an empty line
- **AND** the stream holds a player event with an empty text for `alpha/aria`

### Requirement: A failed write of Send disconnects the world
If the write of the line of `Send` to the game fails, the call SHALL fail with `failed_precondition`. The server SHALL then record the disconnect of the world and no player event.

#### Scenario: A write that fails
- **GIVEN** the world `alpha/aria` is connected on a test transport whose writes fail
- **WHEN** a client sends `hello` to `alpha/aria`
- **THEN** the call fails with the code `failed_precondition`
- **AND** the server records one disconnected event for `alpha/aria`
- **AND** the server records no player event

### Requirement: The line breaks in the text of Send
A text of `Send` with CR SHALL fail with `invalid_argument`. If the world has a `line_break`, the server SHALL replace each LF of the text with it. The replace SHALL come before the hooks, the journal and the write to the game. A text with LF to a world with no `line_break` SHALL fail with `invalid_argument`.

#### Scenario: A carriage return in the text
- **WHEN** a client sends `one` followed by CR and `two` to `alpha/aria`
- **THEN** the call fails with the code `invalid_argument`
- **AND** the server records no event

#### Scenario: A line break in the text
- **GIVEN** the world `alpha/aria` has no `line_break`
- **WHEN** a client sends `one` followed by LF and `two` to `alpha/aria`
- **THEN** the call fails with the code `invalid_argument`
- **AND** the server records no event
- **AND** the fake world gets no line

#### Scenario: A line break that the world joins
- **GIVEN** the world `alpha/aria` has `line_break = "|/"`, and is connected
- **WHEN** a client sends `one`, LF, `two`, LF, LF and `three` to `alpha/aria`
- **THEN** the game gets the one line `one|/two|/|/three`
- **AND** the stream holds a player event with the text `one|/two|/|/three`

#### Scenario: A carriage return to a world that joins
- **GIVEN** the world `alpha/aria` has `line_break = "%r"`
- **WHEN** a client sends `one` followed by CR, LF and `two` to `alpha/aria`
- **THEN** the call fails with the code `invalid_argument`
- **AND** the server records no event

#### Scenario: A hook sees the joined line
- **GIVEN** the world `alpha/aria` has `line_break = "%r"`, and a hook that records each player line it gets
- **WHEN** a client sends `one` followed by LF and `two` to `alpha/aria`
- **THEN** the hook gets `one%rtwo`

### Requirement: A world connects and disconnects alone
The API calls `Connect` and `Disconnect` SHALL change the state of the world they name only. A world that disconnects SHALL leave every other world in its state.

#### Scenario: One world drops
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`, both connected
- **WHEN** a client calls `Disconnect` for `alpha/aria`
- **THEN** the stream holds a disconnect event for `alpha/aria`
- **AND** a client that sends `still here` to `beta/bryn` gets a game event with the text `You say, "still here"`

#### Scenario: A world connects again
- **GIVEN** the world `alpha/aria` is in the state `disconnected`
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the stream holds a connect event and a login event for `alpha/aria`
- **AND** `ListWorlds` returns `alpha/aria` in the state `connected`

### Requirement: A handler acts through commands
The engine SHALL run each handler of a world on each event of that world after the journal records it. A server handler SHALL run on the events of every world. A handler SHALL return commands. The engine SHALL run each command and SHALL record its result as a new event. A command from a handler SHALL NOT run the same handler again for its own event in the same step. No handler SHALL run on an event of the kind script error.

#### Scenario: A handler answers a line
- **GIVEN** a world with a test handler that returns a send of `wave` for each game event with the text `Hello?`
- **WHEN** the game sends `Hello?`
- **THEN** the game gets the line `wave`
- **AND** the journal holds an event with the text `wave` and the source script

#### Scenario: A loop of handlers stops
- **GIVEN** a server handler that returns one custom event for each custom event it sees
- **WHEN** a test emits one custom event with the text `ping` on `alpha/aria`
- **THEN** the journal holds exactly 8 custom events from the handler after the first one
- **AND** the journal holds one event of the kind script error that names the depth limit

#### Scenario: A handler that answers every event
- **GIVEN** a server handler that returns one custom event for each event of any kind
- **WHEN** a test emits one custom event with the text `ping` on `alpha/aria`
- **THEN** the journal holds exactly one event of the kind script error
- **AND** the journal records no event after that script error

### Requirement: A loop through the game has a bound
A line from the game SHALL start at the depth 0. Each world SHALL accept commands from handlers at a rate of at most 20 in one second, with a burst of at most 20. The engine SHALL drop each command over the limit. It SHALL record at most one script error for each second in which it dropped a command. After a drop, the world SHALL accept commands from handlers again as the rate allows.

#### Scenario: A handler that answers its own echo
- **GIVEN** a world with a test handler that sends `again` for each game event, and a fake world that echoes each line
- **WHEN** a client sends `start`
- **THEN** the game gets exactly 20 lines `again` in the first second
- **AND** the journal holds exactly one script error for that second

#### Scenario: The limit opens again
- **GIVEN** the loop of `again` stopped at the limit in the first second
- **WHEN** one second passes, and a client sends `start` again
- **THEN** the game gets the line `again` again

### Requirement: The events of handler commands name their source
An input from a handler SHALL have the source script. A connect or a disconnect from a handler SHALL have the source system.

#### Scenario: A handler connects
- **GIVEN** a world with a test handler that returns a connect for each disconnect of its world
- **WHEN** a client sends `@drop` to the world
- **THEN** the journal holds a connect event with the source system after the disconnect

### Requirement: A control frame comes after the work before it
The engine SHALL have a control frame. A frame SHALL go on the queue of one world. It SHALL NOT be a command, and the journal SHALL NOT record it. The session SHALL answer a frame only after it handles each request before the frame. During a connect, the session SHALL answer it only after the connect ends. If the world is up, the session SHALL send the mark of the framer and answer after the framer reads the answer. A framer with no mark gets an answer at once.

#### Scenario: A wait covers the echo of the game
- **GIVEN** an engine with the fake world `alpha/aria`, connected
- **WHEN** a test sends `one` to `alpha/aria` and then waits for the engine
- **THEN** the journal already holds a game event with the text `You say, "one"`, with no wait for that event

#### Scenario: A wait on a world that is down
- **GIVEN** an engine with the fake world `alpha/aria`, never connected
- **WHEN** a test waits for the engine
- **THEN** the wait returns, and the journal holds no event

#### Scenario: A wait outlasts a connect
- **GIVEN** an engine with the fake world `alpha/aria`, whose connect is held
- **WHEN** a test connects the world, starts a wait, and then lets the connect go on
- **THEN** after the wait returns, the journal already holds a game event with the text `Welcome, aria.`

#### Scenario: The line framer reads the answer to a mark
- **WHEN** the line framer reads `IAC WILL TIMING-MARK` or `IAC WONT TIMING-MARK` between two lines
- **THEN** it gives the first line, the end of a mark, and the second line, in that order
- **AND** neither line holds a byte of the mark

### Requirement: A frame that waits gets an answer when the world goes down
When the world goes down, or its connect fails, the session SHALL answer each frame that waits. An answer of the game that no frame waits for SHALL change nothing.

#### Scenario: A wait survives a drop
- **GIVEN** an engine with the fake world `alpha/aria`, connected
- **WHEN** a test sends `@drop` to `alpha/aria` and then waits for the engine
- **THEN** the wait returns, and the journal already holds a disconnect event of `alpha/aria`

#### Scenario: A wait survives a failed connect
- **GIVEN** an engine with the fake world `alpha/aria`, whose connect is held
- **WHEN** a test connects the world, starts a wait, and then drops the gate of the connect
- **THEN** the wait returns, and the journal already holds a disconnect event of `alpha/aria` with the text `the connect failed: the connect gate closed`

#### Scenario: A mark that no frame waits for
- **GIVEN** a world whose framer gives the end of a mark for the game line `mark`
- **WHEN** the game sends `mark` and then `after`, with no wait
- **THEN** the journal holds a game event with the text `after`, and the world is still connected

### Requirement: The engine can wait until it has no work left
The server handlers SHALL publish the number of the last event they handled, from the last number of the journal at the start. A wait of the engine SHALL send rounds. Each round SHALL wait until the server handlers handle the last event of the journal, and SHALL then send one frame to each world. The wait SHALL return after the first round that adds no event to the journal. If a world ends a frame with no answer, the wait SHALL fail.

#### Scenario: A wait covers a loop of server handlers
- **GIVEN** a server handler that returns one custom event for each custom event it sees
- **WHEN** a test emits one custom event with the text `ping` on `alpha/aria` and then waits for the engine
- **THEN** the journal already holds exactly 8 custom events from the handler after the first one, and one script error

#### Scenario: A wait adds nothing
- **GIVEN** an engine with the fake world `alpha/aria`, connected
- **WHEN** a test waits for the engine
- **THEN** the last sequence number of the journal is the same as before the wait
- **AND** the game got no line from the wait

### Requirement: Worlds connect at the start or on request
At the start of the server, each fake world and each configured world with `autoconnect = true` SHALL connect. Each other configured world SHALL start in the state `disconnected`, and `Connect` SHALL connect it. A world with a login SHALL wait for its login moment before it sends the login.

#### Scenario: Two worlds connect
- **GIVEN** a server with the fake worlds `alpha/aria` and `beta/bryn`
- **WHEN** a client calls `ListWorlds` after both connect events
- **THEN** the reply holds `alpha/aria` and `beta/bryn`, each in the state `connected`

#### Scenario: A configured world waits
- **GIVEN** a server with the fake world `beta/bryn` and a configuration that holds the world `alpha/aria`, with no `autoconnect`
- **WHEN** a client calls `ListWorlds` after the connect event of `beta/bryn`
- **THEN** the reply holds `alpha/aria` in the state `disconnected` and `beta/bryn` in the state `connected`

#### Scenario: A configured world that connects at the start
- **GIVEN** a fake game on TCP, and a configuration that holds the world `alpha/aria` with its host and port and `autoconnect = true`
- **WHEN** the server starts
- **THEN** the stream holds a connect event for `alpha/aria` with no call of `Connect`

#### Scenario: A configured world connects on request
- **GIVEN** a fake game on TCP, and a configuration that holds the world `alpha/aria` with its host and port
- **WHEN** a client calls `Connect` for `alpha/aria`
- **THEN** the call succeeds, and the stream holds a connect event for `alpha/aria`

#### Scenario: A failed connect at the start
- **GIVEN** a server with the fake world `beta/bryn`, and a configuration that holds the world `alpha/aria` with `autoconnect = true`
- **AND** the secret of `alpha/aria` names an environment variable that is not set
- **WHEN** a client calls `ListWorlds` after the connect event of `beta/bryn`
- **THEN** the server started
- **AND** the reply holds `alpha/aria` in the state `disconnected` and `beta/bryn` in the state `connected`

### Requirement: ListWorlds gives the state of each world
The API call `ListWorlds` SHALL return each world with its name and its state, one of `connecting`, `connected`, `reconnecting` and `disconnected`. A world in the state `reconnecting` SHALL also carry the time of its next attempt. A world with a `line_break` SHALL also carry that text, and a world with none SHALL carry no such field. Each world SHALL also carry its `names.commands`. **BREAKING**: the state `reconnecting` is new, so a client that refuses an unknown state fails on it.

#### Scenario: A world that waits to reconnect
- **GIVEN** a configured world `alpha/aria` in the state `reconnecting`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` in the state `reconnecting`, with a time of the next attempt that is after the call

#### Scenario: The line break of a world
- **GIVEN** a server with the fake world `alpha/aria`, and a configured world `beta/bryn` with no `line_break`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` with the line break `%r`
- **AND** the reply holds `beta/bryn` with no line break

#### Scenario: The name commands of a world
- **GIVEN** a server with the fake world `alpha/aria`, and a configured world `beta/bryn` whose user type sets no `names`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` with the name commands `p`, `page`, `w` and `whisper`
- **AND** the reply holds `beta/bryn` with no name command

### Requirement: A wait of the engine covers a pending login
The session SHALL answer a control frame only after the login of its world went out. A world that goes down SHALL also answer it. A world in the state `reconnecting` SHALL answer a frame at once, as a world that is down does.

#### Scenario: A wait outlasts the quiet before the login
- **GIVEN** an engine on a paused clock with a world that waits for a quiet second before its login
- **WHEN** a test connects the world and waits for the engine
- **THEN** after the wait returns, the journal already holds the login event of the world

#### Scenario: A wait on a world that waits to reconnect
- **GIVEN** an engine with a world in the state `reconnecting`
- **WHEN** a test waits for the engine
- **THEN** the wait returns before the next attempt of the world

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

### Requirement: A reload adds a world
WHEN a reload finds a new world, the server SHALL add it to the list. A new world with `autoconnect = true` SHALL connect. Each other new world SHALL start in the state `disconnected`, and `Connect` SHALL connect it.

#### Scenario: A new world that connects
- **GIVEN** a running server and a fake game on TCP
- **WHEN** the user adds a world with the host and port of the game and `autoconnect = true`, and runs `mu config reload`
- **THEN** the fake game gets a connection

#### Scenario: A new world that waits
- **WHEN** the user adds a world with no `autoconnect`, and runs `mu config reload`
- **THEN** `ListWorlds` holds it in the state `disconnected`

### Requirement: A reload applies the settings of a changed world
A reload SHALL NOT close the open session of a changed world. It SHALL apply each changed setting to the session at once, except `host`, `port`, `tls` and `login`, which SHALL apply at the next connect, asked for or automatic. `ListWorlds` SHALL give the line break and the name commands of the applied settings, and a change of them SHALL count as a change of the list of the worlds. The names of an event SHALL come from the same settings.

#### Scenario: A connected world with a new port
- **GIVEN** `alpha/aria` is connected to fake game A
- **WHEN** the user sets the port of fake game B, runs `mu config reload`, and sends a line to `alpha/aria`
- **THEN** game A gets the line, and game B gets no connection
- **AND** after a disconnect and a connect, game B gets a connection

#### Scenario: An automatic reconnect takes the new port
- **GIVEN** `alpha/aria` with reconnect on is connected to fake game A, and a reload set the port of fake game B
- **WHEN** game A closes the connection
- **THEN** game B gets a connection

#### Scenario: The line break of an open session
- **GIVEN** `alpha/aria` is connected with `line_break = "%r"`
- **WHEN** the user sets `line_break = "%n"`, runs `mu config reload`, and sends a text of the two lines `a` and `b`
- **THEN** the game gets the line `a%nb`, and `ListWorlds` gives `%n`

#### Scenario: A new port beside a changed script
- **GIVEN** `alpha/aria` is connected to fake game A, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user sets the port of fake game B, changes the script to add `?`, runs `mu config reload`, and sends `hi` to `alpha/aria`
- **THEN** game A gets the line `hi?`, and game B gets no connection

#### Scenario: The name commands of an open session
- **GIVEN** `alpha/aria` is connected with `names.commands = ["page"]`
- **WHEN** the user sets `names.commands = ["tell"]` and runs `mu config reload`
- **THEN** `ListWorlds` gives `tell`

#### Scenario: A new line rule
- **GIVEN** `alpha/aria` is connected to a fake game
- **WHEN** the user adds a rule that gives the stream `who` to lines that start with `WHO`, runs `mu config reload`, and the game sends `WHO list`
- **THEN** the event of that line has the one stream `who`

#### Scenario: A new keepalive
- **GIVEN** `alpha/aria` is connected to a fake game with `keepalive.mode = "off"`
- **WHEN** the user sets `keepalive.mode = "idle"` and `keepalive.seconds = 1`, and runs `mu config reload`
- **THEN** the game gets `IAC NOP` on the same connection

#### Scenario: A new character set
- **GIVEN** `alpha/aria` is connected to a fake game with `charset = "utf-8"`
- **WHEN** the user sets `charset = "iso-8859-1"`, runs `mu config reload`, and sends `é`
- **THEN** the game gets the byte 233 on the same connection

#### Scenario: A new login waits
- **GIVEN** `alpha/aria` is connected and logged in as `Aria`
- **WHEN** the user sets `login.name = "Ann"`, runs `mu config reload`, and runs the login of `alpha/aria` again
- **THEN** the game gets the login line with `Aria`
- **AND** the journal holds no event with the text `settings changed, applied`, and the list of the worlds did not change

#### Scenario: A change of the list for an open session
- **GIVEN** a client watches the configuration, and `alpha/aria` is connected
- **WHEN** the user changes `line_break` and runs `mu config reload`
- **THEN** the client gets a new count of the changes of the list

### Requirement: A reload connects a world that turns autoconnect on
WHEN a reload changes `autoconnect` of a disconnected world from off to on, the server SHALL connect the world. A reload SHALL NOT connect any other existing world.

#### Scenario: Autoconnect turns on
- **GIVEN** the disconnected world `alpha/aria` has no `autoconnect` and the port of a fake game
- **WHEN** the user sets `autoconnect = true` and runs `mu config reload`
- **THEN** the fake game gets a connection

#### Scenario: A world that the user disconnected
- **GIVEN** `alpha/aria` has `autoconnect = true`, and the user disconnected it
- **WHEN** the user changes `columns` of it and runs `mu config reload`
- **THEN** the fake game gets no new connection

#### Scenario: A restart record does not hide the file value
- **GIVEN** `alpha/aria` has `autoconnect = true`, the user disconnected it, and `mu server restart` ran
- **WHEN** the user runs `mu config reload` with no change of a file
- **THEN** `ListWorlds` holds `alpha/aria` in the state `disconnected`

### Requirement: A removed world leaves when it is not connected
WHEN a reload no longer finds the character file of a world, the server SHALL remove a world that is not `connected` at once, and SHALL stop its attempt to connect. A `connected` world SHALL stay until it disconnects, SHALL NOT reconnect, and SHALL then leave the list.

#### Scenario: A removed disconnected world
- **WHEN** the user removes the character file of the disconnected world `alpha/aria` and runs `mu config reload`
- **THEN** `ListWorlds` does not hold `alpha/aria`, and `Connect` of it fails with `not_found`

#### Scenario: A removed connected world
- **GIVEN** `alpha/aria` with reconnect on is connected to a fake game
- **WHEN** the user removes its character file and runs `mu config reload`
- **THEN** `ListWorlds` still holds `alpha/aria`, and the game gets a line that the user sends
- **AND** after the game closes the connection, `ListWorlds` does not hold it, and the game gets no new connection

#### Scenario: A removed world that waits to reconnect
- **GIVEN** `alpha/aria` is in the state `reconnecting`
- **WHEN** the user removes its character file and runs `mu config reload`
- **THEN** `ListWorlds` does not hold `alpha/aria`

#### Scenario: A world comes back before it leaves
- **GIVEN** a reload printed `alpha/aria: removed, stays until it disconnects`
- **WHEN** the user restores the file, runs `mu config reload`, and then disconnects `alpha/aria`
- **THEN** `ListWorlds` still holds `alpha/aria`

### Requirement: A reload leaves a fake world alone
A reload SHALL NOT change or remove a fake world. IF a new configured world has the name of a fake world, THEN the server SHALL ignore that world, and the command SHALL print a line to stderr that names the world and exit with status 1.

#### Scenario: A configured world with a fake id
- **GIVEN** a server runs with `--fake-world alpha/aria=env:PW`
- **WHEN** the user adds the files of a world `alpha/aria` and runs `mu config reload`
- **THEN** stderr holds a line that contains `alpha/aria`, and the exit status is 1
- **AND** `ListWorlds` holds one `alpha/aria`
- **AND** a second `mu config reload` exits with status 1 and names `alpha/aria` again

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

### Requirement: A changed script that does not load keeps the old scripts
IF a script of a world does not load at a reload, THEN the session of that world SHALL keep its Lua state. Each script SHALL stay as it was. The server SHALL record one script error for that world. The text SHALL name the file of the script and the line number of the error.

#### Scenario: A syntax error in a changed script
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user writes a syntax error to `scripts/global/a.lua`, runs `mu config reload`, and sends `hi`
- **THEN** the game gets the line `hi!`
- **AND** the journal of `alpha/aria` holds one script error that names `scripts/global/a.lua`

#### Scenario: A good change beside a bad one
- **GIVEN** `alpha/aria` is connected to a fake game, `scripts/global/a.lua` adds `!` to each line of input, and `scripts/global/b.lua` adds `.`
- **WHEN** the user changes `a.lua` to add `?`, writes a syntax error to `b.lua`, runs `mu config reload`, and sends `hi`
- **THEN** the game gets the line `hi!.`

#### Scenario: The script loads again after a fix
- **GIVEN** the reload of the scenario "A syntax error in a changed script" ran
- **WHEN** the user writes a script that adds `?` to `scripts/global/a.lua`, runs `mu config reload`, and sends `hi`
- **THEN** the game gets the line `hi?`

#### Scenario: A bad script beside a changed field, after a reconnect
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user writes a syntax error to the script, sets `columns = 72` in `characters/alpha/aria.toml`, and runs `mu config reload`
- **AND** the user disconnects `alpha/aria`, connects it again, and sends `hi`
- **THEN** the game gets the line `hi!`

### Requirement: A saved script applies with no reload
WHEN a file under `scripts/` of the configuration directory changes, the server SHALL make a pass after that path had no change for 300 ms. A pass SHALL swap the scripts of each world whose scripts changed, as a reload does, and the connection SHALL stay open. For each swapped world, the journal SHALL hold exactly one echo event with the source system and the text `scripts changed, applied`. A world whose scripts did not change SHALL record nothing.

#### Scenario: A saved script with no reconnect
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user writes a script that adds `?` to `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and a client sends `hi`
- **THEN** the game gets the line `hi?`
- **AND** the game got one connection in all
- **AND** the journal of `alpha/aria` holds exactly one event with the text `scripts changed, applied`

#### Scenario: A new script and a removed script
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user removes `a.lua` and adds `scripts/global/b.lua` that adds `?`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and a client sends `hi`
- **THEN** the game gets the line `hi?`

#### Scenario: A saved script starts with a new state
- **GIVEN** `alpha/aria` is connected to a fake game, `scripts/global/a.lua` adds a count of its calls to each line, and a client sent `x`
- **WHEN** the user adds a comment line to `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and a client sends `x`
- **THEN** the game gets the line `x1`

#### Scenario: A script of one character
- **GIVEN** `alpha/aria` and `alpha/bea` are connected to fake games, and neither has a script
- **WHEN** the user adds `scripts/characters/alpha/aria/a.lua` that adds `?`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and a client sends `hi` to each world
- **THEN** the game of `alpha/aria` gets the line `hi?`, and the game of `alpha/bea` gets the line `hi`
- **AND** the journal of `alpha/bea` holds no event with the text `scripts changed, applied`

#### Scenario: A world that is not connected
- **GIVEN** `alpha/aria` is disconnected, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user writes a script that adds `?` to `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and the user connects `alpha/aria` and sends `hi`
- **THEN** the game gets the line `hi?`

#### Scenario: A world whose scripts did not change keeps its state
- **GIVEN** `alpha/aria` and `alpha/bea` are connected to fake games, `scripts/characters/alpha/aria/a.lua` adds a count of its calls to each line, and a client sent `x` to `alpha/aria`
- **WHEN** the user adds `scripts/characters/alpha/bea/b.lua` that adds `?`
- **AND** the journal of `alpha/bea` holds the echo event `scripts changed, applied`, and a client sends `x` to `alpha/aria`
- **THEN** the game of `alpha/aria` gets the line `x2`
- **AND** the journal of `alpha/aria` holds no event with the text `scripts changed, applied`

#### Scenario: A configuration directory behind a link
- **GIVEN** `<link>` is a symbolic link to the configuration directory, and a server runs with `--config <link>`
- **AND** `alpha/aria` is connected to a fake game
- **WHEN** the user writes a script that adds `?` to `scripts/global/a.lua` in the directory
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and a client sends `hi`
- **THEN** the game gets the line `hi?`

#### Scenario: A reload after a pass finds no change of a script
- **GIVEN** a pass applied a new `scripts/global/a.lua` to `alpha/aria`
- **WHEN** the user runs `mu config reload`
- **THEN** stdout holds no line `alpha/aria: scripts changed, applied`

### Requirement: A saved script that does not load keeps the old scripts
IF a script of a world does not load at a pass, THEN the session of that world SHALL keep its Lua state. Each script SHALL stay as it was. The server SHALL record one script error for that world that names the file of the script and the line number of the error. The server log SHALL name the world, the file and the error. The world SHALL record no echo event `scripts changed, applied` at that pass.

#### Scenario: A syntax error in a saved script
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user writes a syntax error on line 2 of `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds a script error, and a client sends `hi`
- **THEN** the game gets the line `hi!`
- **AND** the script error names `scripts/global/a.lua` and the line 2
- **AND** stderr of the server holds a warning that names `alpha/aria` and `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds no event with the text `scripts changed, applied`

#### Scenario: The script loads after a fix
- **GIVEN** the pass of the scenario "A syntax error in a saved script" ran
- **WHEN** the user writes a script that adds `?` to `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and a client sends `hi`
- **THEN** the game gets the line `hi?`

### Requirement: A pass reports each error once
A pass SHALL NOT load again the scripts of a world that did not load at the last try, if they have the same text. A reload SHALL load them again. A pass SHALL write each error of a file under `scripts/` to the server log, such as a script name that is not valid, if the last pass did not write the same error.

#### Scenario: A save of the script of another world records no error again
- **GIVEN** `alpha/aria` and `alpha/bea` are connected to fake games
- **WHEN** the user writes a syntax error to `scripts/characters/alpha/aria/a.lua`, and the journal of `alpha/aria` holds a script error
- **AND** the user writes a script that adds `?` to `scripts/characters/alpha/bea/b.lua`, and the journal of `alpha/bea` holds the echo event `scripts changed, applied`
- **AND** a client sends `hi` to `alpha/aria`
- **THEN** the journal of `alpha/aria` holds one script error

#### Scenario: A script with a name that is not valid
- **GIVEN** `alpha/aria` and `alpha/bea` are connected to fake games
- **WHEN** the user writes `scripts/characters/alpha/aria/Greet.lua`, and stderr of the server holds a line that names it
- **AND** the user writes a script that adds `?` to `scripts/characters/alpha/bea/b.lua`, and the journal of `alpha/bea` holds the echo event `scripts changed, applied`
- **THEN** stderr of the server holds one line that names `scripts/characters/alpha/aria/Greet.lua`

### Requirement: A pass changes only the scripts
A pass SHALL NOT add, remove, connect or disconnect a world. It SHALL NOT change a value of a world other than its scripts. It SHALL NOT change the configuration of a client or report a change of `server.toml`. The scripts of a world SHALL come from the files at the pass. The type chain, the lists of the table `disable` and the login name of those files SHALL apply to the scripts.

#### Scenario: A changed field waits for the reload
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user sets `columns = 72` in `characters/alpha/aria.toml`, and then writes a script that adds `?` to `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`
- **AND** the user runs `mu config reload`
- **THEN** stdout holds the line `alpha/aria: changed, applied`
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

### Requirement: A change of a TOML file starts no pass
A change of a file outside `scripts/` of the configuration directory SHALL start no pass. A change under `scripts/` SHALL start a pass, whatever the name of the file.

#### Scenario: The paths that start a pass
- **WHEN** the watcher reports a change of each of these paths: `characters/alpha/aria.toml`, `global.toml`, `server.toml`, `clients/default.toml`, `scripts/global/a.lua`, `scripts/characters/alpha/aria/b.lua` and `scripts/global/.a.lua.swp`
- **THEN** only the three paths under `scripts/` start a pass

### Requirement: A world that does not resolve at a pass keeps its scripts
IF the files of a world do not resolve at a pass, THEN that world SHALL keep its Lua state. The pass SHALL record nothing in its journal. The other worlds SHALL take their changed scripts. A reload that keeps the last good values of a world SHALL keep the scripts that a pass applied to it.

#### Scenario: A bad character file beside a saved global script
- **GIVEN** `alpha/aria` and `alpha/bea` are connected to fake games, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user writes an unknown field to `characters/alpha/aria.toml`, and then writes a script that adds `?` to `scripts/global/a.lua`
- **AND** the journal of `alpha/bea` holds the echo event `scripts changed, applied`, and a client sends `hi` to each world
- **THEN** the game of `alpha/aria` gets the line `hi!`, and the game of `alpha/bea` gets the line `hi?`
- **AND** stderr of the server holds no line that names `characters/alpha/aria.toml`
- **AND** the configuration of a client holds no notice that names `characters/alpha/aria.toml`

#### Scenario: A world that did not resolve takes its scripts at the next reload
- **GIVEN** the pass of the scenario "A bad character file beside a saved global script" ran
- **WHEN** the user removes the unknown field from `characters/alpha/aria.toml`, runs `mu config reload`, and sends `hi` to `alpha/aria`
- **THEN** the game of `alpha/aria` gets the line `hi?`

#### Scenario: A reload that keeps a world after a pass
- **GIVEN** `alpha/aria` is connected to a fake game, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user writes a script that adds `?` to `scripts/global/a.lua`, and the journal of `alpha/aria` holds the echo event `scripts changed, applied`
- **AND** the user writes an unknown field to `characters/alpha/aria.toml`, runs `mu config reload`, and sends `hi` to `alpha/aria`
- **THEN** stdout of the reload holds no line `alpha/aria: scripts changed, applied`
- **AND** the game gets the line `hi?`

### Requirement: A pass leaves a fake world alone
A pass SHALL NOT change the scripts of a fake world.

#### Scenario: A fake world beside a configured world
- **GIVEN** a server runs with `--config <dir>`, the fake world `beta/ben` and the configured world `alpha/aria`
- **AND** both worlds are connected, and `scripts/global/a.lua` adds `!` to each line of input
- **WHEN** the user writes a script that adds `?` to `scripts/global/a.lua`
- **AND** the journal of `alpha/aria` holds the echo event `scripts changed, applied`, and a client sends `hi` to `beta/ben`
- **THEN** the fake game of `beta/ben` gets the line `hi!`

### Requirement: A server whose watcher cannot start runs on
The watcher SHALL NOT start IF, at the start of the server, the group or others can write the configuration directory or its `scripts/`, or one of the two belongs to a user other than root and the user of the server. IF the watcher cannot start, THEN the server SHALL write one warning that names the watcher and the cause to its log, and SHALL serve as before. `mu config reload` SHALL still apply a changed script.

#### Scenario: A configuration directory that does not exist
- **WHEN** a server starts with `--config <dir>`, and `<dir>` does not exist
- **THEN** stderr of the server holds one warning that names the watcher of the scripts
- **AND** the server serves `ListWorlds`

#### Scenario: A reload still applies a script with no watcher
- **GIVEN** a server started with `--config <dir>`, and `<dir>` did not exist at the start
- **WHEN** the user makes `<dir>` with the files of `alpha/aria` and `scripts/global/a.lua` that adds `!`, and runs `mu config reload`
- **AND** the user changes the script to add `?` and runs `mu config reload`
- **THEN** stdout of the second reload holds the line `alpha/aria: scripts changed, applied`

#### Scenario: A scripts directory that the group can write
- **GIVEN** `<dir>` has the mode 0755 and holds `scripts/global/a.lua`, and `<dir>/scripts` has the mode 0775
- **WHEN** a server starts with `--config <dir>`
- **THEN** stderr of the server holds exactly one warning that names the watcher of the scripts, and it contains `scripts has the mode 0775`

#### Scenario: A configuration directory that others can write
- **GIVEN** `<dir>` has the mode 0777
- **WHEN** a server starts with `--config <dir>`
- **THEN** stderr of the server holds exactly one warning that names the watcher of the scripts, and it contains `0777`

#### Scenario: A scripts directory that others can only read
- **GIVEN** `<dir>` and `<dir>/scripts` have the mode 0755 and belong to the user of the server
- **WHEN** a server starts with `--config <dir>`
- **THEN** stderr of the server holds no warning that names the watcher of the scripts

#### Scenario: The owner of a directory
- **GIVEN** a server that runs as the user 501, and three directories with the mode 0755 that belong to the users 501, 0 (root) and 502
- **WHEN** a test asks for each directory if the watcher refuses it
- **THEN** the watcher refuses only the directory of the user 502

### Requirement: The watcher of the scripts has a setting
`mu server` SHALL take the flag `--script-watch <on|off>` and the variable `MU_SCRIPT_WATCH`. The default SHALL be on, and the flag SHALL win over the variable. IF the setting is off, THEN the server SHALL start no watcher and write no warning about one, and `mu config reload` SHALL still apply a changed script. Any other value SHALL be a usage error with exit status 2.

#### Scenario: The setting off starts no watcher
- **WHEN** a server starts with `--script-watch off` and `--config <dir>`, and `<dir>` does not exist
- **THEN** the server serves `ListWorlds`
- **AND** stderr of the server holds no line that names the watcher of the scripts

#### Scenario: The variable turns the watcher off
- **WHEN** a server starts with `MU_SCRIPT_WATCH=off` and `--config <dir>`, and `<dir>` does not exist
- **THEN** the server serves `ListWorlds`
- **AND** stderr of the server holds no line that names the watcher of the scripts

#### Scenario: The flag wins over the variable
- **WHEN** a server starts with `MU_SCRIPT_WATCH=off`, `--script-watch on` and `--config <dir>`, and `<dir>` does not exist
- **THEN** stderr of the server holds one warning that names the watcher of the scripts

#### Scenario: A bad value of the setting
- **WHEN** the user runs `mu server --script-watch maybe`
- **THEN** the command exits with status 2

### Requirement: A changed idle timer counts from the reload
WHEN a reload changes `keepalive` or `anti_idle` of a connected world, the server SHALL count the next time of that timer from the reload. A timer with no change SHALL keep its time.

#### Scenario: A keepalive that a long idle time would pass
- **GIVEN** a session that has been idle for 30 seconds with `keepalive.seconds = 60`
- **WHEN** a reload sets `keepalive.seconds = 20`
- **THEN** the next `IAC NOP` goes out 20 seconds after the reload, and none goes out before

#### Scenario: An anti-idle line that a long idle time would pass
- **GIVEN** a session that has been idle for 30 seconds with `anti_idle.mode = "idle"` and 60 seconds
- **WHEN** a reload sets 20 seconds
- **THEN** the next anti-idle line goes out 20 seconds after the reload, and none goes out before

#### Scenario: A keepalive with no change
- **GIVEN** a session that has been idle for 30 seconds with `keepalive.seconds = 60`
- **WHEN** a reload changes only `line_break`
- **THEN** the next `IAC NOP` goes out 30 seconds after the reload

### Requirement: A reload that turns reconnect off ends the wait
WHEN a reload turns `reconnect` off for a world in the state `reconnecting`, the server SHALL stop the wait and put the world in the state `disconnected`.

#### Scenario: A waiting world
- **GIVEN** `alpha/aria` waits to reconnect
- **WHEN** the user sets `reconnect.mode = "off"` and runs `mu config reload`
- **THEN** `ListWorlds` holds `alpha/aria` in the state `disconnected`

### Requirement: A reload records the applied settings
WHEN a reload changes a setting of a world other than `host`, `port`, `tls`, `login`, `autoconnect` and the scripts, the journal of the world SHALL record one echo event of the system with the text `settings changed, applied`.

#### Scenario: A changed rule
- **GIVEN** `alpha/aria` is connected to a fake game
- **WHEN** the user changes a line rule and runs `mu config reload`
- **THEN** the journal holds one event with the text `settings changed, applied`

#### Scenario: Only a new port
- **GIVEN** `alpha/aria` is connected to a fake game
- **WHEN** the user changes only the port and runs `mu config reload`
- **THEN** the journal holds no event with the text `settings changed, applied`

#### Scenario: A disconnected world
- **GIVEN** `alpha/aria` is disconnected
- **WHEN** the user changes `columns` and runs `mu config reload`
- **THEN** the journal holds one event with the text `settings changed, applied`

#### Scenario: Only a new login of a disconnected world
- **GIVEN** `alpha/aria` is disconnected
- **WHEN** the user changes only `login.name` and runs `mu config reload`
- **THEN** the journal holds no event with the text `settings changed, applied`

### Requirement: ListWorlds gives the quote values of each world
Each world of the reply of `ListWorlds` SHALL carry the quote values of its configuration: `prefix`, `escape`, `max_bytes`, `wait_ms`, `header` and `footer`. A world whose configuration sets no `quote` SHALL carry an empty prefix, header and footer, no escape, `max_bytes` 0 and `wait_ms` 1000. The reply SHALL NOT carry `quote.exclude`.

#### Scenario: A world of the type tinymux
- **GIVEN** the game `alpha` extends `tinymux`, and the character `alpha/aria` sets `quote.wait_ms = 500`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` with the prefix `@emit `, the escape `\%` for `%`, `max_bytes` 3000 and `wait_ms` 500

#### Scenario: A world with no quote table
- **GIVEN** a configured world `beta/bryn` whose user type sets no `quote`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `beta/bryn` with an empty prefix, no escape, `max_bytes` 0 and `wait_ms` 1000

#### Scenario: A wait of zero
- **GIVEN** `global.toml` sets `quote.wait_ms = 0`, and a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` with `wait_ms` 0

#### Scenario: New values after a reload
- **GIVEN** a server runs with the world `alpha/aria`, whose game sets `quote.prefix = "say "`
- **WHEN** the user changes that value to `"pose "`, runs `mu config reload`, and a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` with the prefix `pose `

#### Scenario: A world with a header and a footer
- **GIVEN** the game `alpha` sets `quote.header = "replay starts"` and `quote.footer = "replay ends"`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` with the header `replay starts` and the footer `replay ends`

### Requirement: A reload applies the quote values of a changed world
A reload SHALL apply the changed `quote` values of a world at once, with no new connect. A change of `prefix`, `escape`, `max_bytes`, `wait_ms`, `header` or `footer` SHALL count as a change of the list of the worlds. A change of `quote.exclude` alone SHALL also reach the server, and it SHALL apply to the next call of `SearchLines`.

#### Scenario: A client learns the new prefix
- **GIVEN** a client reads the stream of a server with the world `alpha/aria`, whose game sets `quote.prefix = "say "`
- **WHEN** the user changes that value to `"pose "` and runs `mu config reload`
- **THEN** the stream tells the client that the list of the worlds changed, and `alpha/aria` stays connected

#### Scenario: A client learns the new header
- **GIVEN** a server runs with the world `alpha/aria`, whose game sets `quote.header = "replay starts"`
- **WHEN** the user changes that value to `"scene starts"`, runs `mu config reload`, and a client calls `ListWorlds` after the stream tells that the list changed
- **THEN** the reply holds `alpha/aria` with the header `scene starts`

### Requirement: A fake world has the quote table of the global layer
A fake world SHALL have the `quote` table that `global.toml` sets, and no other quote value.

#### Scenario: The global layer sets a prefix
- **GIVEN** `global.toml` sets `quote.prefix = "@emit "` and `quote.max_bytes = 100`, and a server runs with `--config <dir>` and the fake world `alpha/aria`
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` with the prefix `@emit `, `max_bytes` 100, no escape and `wait_ms` 1000

#### Scenario: No configuration directory
- **GIVEN** a server runs with the fake world `alpha/aria` and no configuration directory
- **WHEN** a client calls `ListWorlds`
- **THEN** the reply holds `alpha/aria` with an empty prefix, no escape, `max_bytes` 0 and `wait_ms` 1000

### Requirement: A reload reports a world whose secret it cannot read
IF a reload connects a world by itself and the server cannot read the secret of that world, THEN the reload SHALL still apply the change of the world. `mu config reload` SHALL write a line to stderr that names the world and the cause, and this line SHALL NOT change the exit status. IF the world gets more attempts, THEN the line SHALL end with `, and the server tries again`.

#### Scenario: A new world whose variable is not set
- **GIVEN** a running server whose environment does not set `BRYN_PW`
- **WHEN** the user adds the world `beta/bryn` with `autoconnect = true` and `login.secret = "env:BRYN_PW"`, and runs `mu config reload`
- **THEN** stdout holds `beta/bryn: added`, and the exit status is 0
- **AND** stderr holds a line that contains `beta/bryn` and `env:BRYN_PW`, and it does not contain `the server tries again`
- **AND** `ListWorlds` holds `beta/bryn` in the state `disconnected`

#### Scenario: A new world whose store cannot be reached
- **GIVEN** a running server with a service account of 1Password, and a fake `op` that writes `network is unreachable` to stderr and exits with status 1
- **WHEN** the user adds the world `beta/bryn` with `autoconnect = true` and `login.secret = "op://MUSH/bryn/password"`, and runs `mu config reload`
- **THEN** stdout holds `beta/bryn: added`, and the exit status is 0
- **AND** stderr holds a line that contains `beta/bryn` and `network is unreachable`, and ends with `, and the server tries again`
- **AND** `ListWorlds` holds `beta/bryn` in the state `reconnecting`

#### Scenario: Autoconnect turns on while the store cannot be reached
- **GIVEN** a running server with the disconnected world `alpha/aria`, which has `login.secret = "op://MUSH/aria/password"` and no `autoconnect`, and a fake `op` that writes `network is unreachable` to stderr and exits with status 1
- **WHEN** the user sets `autoconnect = true` for `alpha/aria`, and runs `mu config reload`
- **THEN** stderr holds a line that contains `alpha/aria` and `network is unreachable`, and ends with `, and the server tries again`
- **AND** the exit status is 0, and `ListWorlds` holds `alpha/aria` in the state `reconnecting`

### Requirement: The journal holds each line as the game sent it
A line rule, a hook or a script SHALL NOT change the text of a line from the game in the journal, and SHALL NOT keep the line out of it. A hook SHALL run only on a line from the player and on the anti-idle line.

#### Scenario: A rule and a script leave the text alone
- **GIVEN** the configured world `alpha/aria` with the rule `beep` with `pattern = 'beeps'`, `stream = "pages"` and `style = { fg = "cyan" }`, and with the script `scripts/global/a.lua`, whose input function changes each line to `say x`
- **WHEN** the game sends the bytes `Bob ESC[31mbeepsESC[0m you.` and a line end, where `ESC` is the byte 27
- **THEN** the journal holds one event of the kind line for them, and its text is `Bob ESC[31mbeepsESC[0m you.` with the same two color codes

### Requirement: A hook can change a line from the player
The engine SHALL run each hook of a world on each line from the player. The hooks run before the event reaches the journal. A hook SHALL pass the line, replace its text, gag it or refuse it. A gagged line SHALL make no event and SHALL NOT reach the game. A hook can replace a player line with a text that holds CR or LF. Then the line SHALL not reach the game and SHALL make no player event, and the engine SHALL record a script error.

#### Scenario: A hook replaces a player line
- **GIVEN** a world with a test hook that replaces the player line `hi` with `say hi`
- **WHEN** a client sends `hi`
- **THEN** the game gets the line `say hi`
- **AND** the journal holds a player event with the text `say hi`

#### Scenario: A hook puts a line break in a player line
- **GIVEN** a world with a test hook that replaces the player line `hi` with a text that holds LF
- **WHEN** a client sends `hi`
- **THEN** the reply holds no sequence number
- **AND** the game gets no line
- **AND** the journal holds one script error and no player event

#### Scenario: A hook gags a player line
- **GIVEN** a world with a test hook that gags the player line `secret plan`
- **WHEN** a client sends `secret plan`
- **THEN** the reply holds no sequence number
- **AND** the game gets no line
- **AND** no event contains `secret plan`

### Requirement: A hook can refuse a line from the player
WHEN a hook refuses a player line with a text, the line SHALL NOT reach the game and SHALL make no player event. The engine SHALL record one echo event that holds the text. The hooks after it SHALL NOT run on that line.

#### Scenario: A hook refuses a player line
- **GIVEN** a world with a test hook that refuses the player line `x` with the text `not here`
- **WHEN** a client sends `x`
- **THEN** the reply holds no sequence number
- **AND** the game gets no line
- **AND** the journal holds one echo event that holds `not here`, and no player event
