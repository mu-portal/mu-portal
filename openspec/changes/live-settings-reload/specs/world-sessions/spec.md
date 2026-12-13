# Spec Delta

## RENAMED Requirements

- FROM: `### Requirement: A changed world takes its settings at the next connect`
- TO: `### Requirement: A reload applies the settings of a changed world`

## MODIFIED Requirements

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

## ADDED Requirements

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
