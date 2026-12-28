# Spec Delta

## ADDED Requirements

### Requirement: The telemetry of the server names a world by its id too
Each span and each metric of the server that carries `mu.world.name` for a listed world SHALL carry `mu.world.id`, the id of that world as text of 26 characters. The span of a call of `AddWorld` that added a world SHALL carry the id of that world. No span and no metric SHALL carry the field `mu.world`. WHEN a restore gives a world another id, the gauge `mu.world.state` SHALL give 0 for the state of the world under the old id, and 1 under the new id.

#### Scenario: The id on the span of a send
- **GIVEN** a collector, and a server with the fake world `alpha/aria`
- **WHEN** a client sends `one` to `alpha/aria`
- **THEN** the span named `mu.v1.PlayService/Send` has `mu.world.id` equal to the field `id` of `alpha/aria` in `ListWorlds`, and it has no field `mu.world`

#### Scenario: The id on the span of a command and of a connection
- **GIVEN** a collector, and a server with the fake world `alpha/aria`
- **WHEN** `alpha/aria` connects, a client sends `one`, and the world disconnects
- **THEN** the span named `command` and the span named `world.connection` each have `mu.world.id` equal to the id of `alpha/aria`

#### Scenario: The id on a metric of the journal
- **GIVEN** a collector, and a server with the fake world `alpha/aria`
- **WHEN** a client sends `one` and `two` to `alpha/aria`
- **THEN** the last export of `mu.journal.events` for `mu.event.kind` `input` has `mu.world.name` equal to `alpha/aria` and `mu.world.id` equal to the id of `alpha/aria`

#### Scenario: The gauge after a restore
- **GIVEN** a collector, and a server that waits for a restore, with the disconnected world `alpha/aria`, which has the id `<old>`
- **WHEN** the user restores a backup that holds `alpha/aria` with the `world_key` `<key>`
- **THEN** the last export of `mu.world.state` has the value 0 for `disconnected` with `mu.world.id` `<old>`, and the value 1 for `disconnected` with `mu.world.id` `<key>`

#### Scenario: The id on the span of an add
- **GIVEN** a collector, and a server with no world `beta/bryn`
- **WHEN** a client calls `AddWorld` for `beta/bryn`
- **THEN** the span named `mu.v1.WorldService/AddWorld` has `mu.world.name` equal to `beta/bryn`, and `mu.world.id` equal to the field `id` of `beta/bryn` in `ListWorlds`

#### Scenario: A call for an unknown world
- **GIVEN** a collector, and a server with no world `zeta/zed`
- **WHEN** a client calls `Connect` for `zeta/zed`
- **THEN** the span of the call has `mu.world.name` equal to `zeta/zed` and no `mu.world.id`

## MODIFIED Requirements

### Requirement: A span for each API call
The server SHALL make one span for each call that reaches its handler, or that it refuses for its scope or its missing caller. Its name SHALL be `mu.v1.<service>/<method>`. It SHALL carry `rpc.system`, `rpc.service` and `rpc.method`. If an allowed call names a world, it SHALL carry `mu.world.name`. If the handler or the check returns an error, it SHALL have the status `error` and `rpc.connect_rpc.error_code`. The span of a call that gives a stream SHALL end when the call returns the stream.

#### Scenario: The span of a Send
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** a client calls `Send` for `alpha/aria`, and the server gets SIGTERM
- **THEN** the collector got a span named `mu.v1.PlayService/Send` with `mu.world.name` equal to `alpha/aria`
- **AND** that span has `rpc.system` equal to `connect_rpc`, `rpc.service` equal to `mu.v1.PlayService` and `rpc.method` equal to `Send`

#### Scenario: The span of a Subscribe
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** a client subscribes, then calls `Send` for `alpha/aria`, reads the event of that `Send` on the stream, and the server gets SIGTERM
- **THEN** the span named `mu.v1.ViewService/Subscribe` ends before the span named `mu.v1.PlayService/Send` starts

#### Scenario: A failed call
- **GIVEN** a server that exports to a fake collector
- **WHEN** a client calls `Connect` for the unknown world `zeta/zed`, and the server gets SIGTERM
- **THEN** the collector got a span named `mu.v1.PlayService/Connect` with the status `error`
- **AND** that span has `rpc.connect_rpc.error_code` equal to `not_found`

### Requirement: A span for each command of a world
The server SHALL make one span named `command` for each command that a world handles. It SHALL carry `mu.world.name`, `mu.command`, `mu.origin` and `mu.depth`. The values of `mu.command` SHALL be `send`, `connect`, `disconnect`, `login`, `refresh-player-names`, `echo`, `typed` and `emit`. The values of `mu.origin` SHALL be `player`, `script` and `system`. The span of a command from the API SHALL be a child of the span of that call. The span of a command that fails SHALL have the status `error`.

#### Scenario: A command under its call
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** a client calls `Send` for `alpha/aria`, and the server gets SIGTERM
- **THEN** the collector got a span named `command` with `mu.world.name` equal to `alpha/aria`, `mu.command` equal to `send` and `mu.origin` equal to `player`
- **AND** its parent is the span named `mu.v1.PlayService/Send`

#### Scenario: A command of the server
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** the server connects the world at the start, and gets SIGTERM
- **THEN** the collector got a span named `command` with `mu.command` equal to `connect` and `mu.origin` equal to `system`

#### Scenario: A command that fails
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector, and `alpha/aria` is disconnected
- **WHEN** a client calls `Send` for `alpha/aria`, and the server gets SIGTERM
- **THEN** the collector got a span named `command` with `mu.command` equal to `send` and the status `error`

### Requirement: A span for each connection of a world
The server SHALL make one span named `world.connection` for each connection and for each attempt of a world. It SHALL cover the time from the open of the transport to the disconnect of the world. It SHALL carry `mu.world.name`, and at its end `mu.connection.end`. The value of `mu.connection.end` SHALL be `connect_failed`, `timeout`, `lost`, `journal`, `closed`, `player` or `stopped`. A span that ends with `connect_failed`, `timeout`, `lost` or `journal` SHALL have the status `error`.

#### Scenario: The connection of a fake world
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** the world connects at the start, and the server gets SIGTERM
- **THEN** the collector got one span named `world.connection` with `mu.world.name` equal to `alpha/aria` and `mu.connection.end` equal to `stopped`

#### Scenario: A connect that fails
- **GIVEN** a server that exports to a fake collector, and a configured world `alpha/aria` with `reconnect.mode = "off"` whose port has no listener
- **WHEN** a client calls `Connect` for `alpha/aria`, and the server gets SIGTERM
- **THEN** the collector got a span named `world.connection` with `mu.connection.end` equal to `connect_failed` and the status `error`

#### Scenario: The game closes the connection
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** a client sends `@drop` to `alpha/aria`, and the server gets SIGTERM
- **THEN** the collector got a span named `world.connection` with `mu.connection.end` equal to `closed`, and its status is not `error`

#### Scenario: A connection that is lost
- **GIVEN** a world on a test transport whose writes fail, connected, with a fake collector
- **WHEN** a client sends `hello` to the world
- **THEN** the collector got a span named `world.connection` with `mu.connection.end` equal to `lost` and the status `error`

#### Scenario: A connection that the journal ends
- **GIVEN** a connected world `alpha/aria` with a fake collector, and a journal that fails each record
- **WHEN** the game sends a line, and the retry of its record runs out
- **THEN** the collector got a span named `world.connection` with `mu.connection.end` equal to `journal` and the status `error`

### Requirement: Metrics of the journal
The server SHALL count each event of the journal in the sum `mu.journal.events`, with the attributes `mu.world.name` and `mu.event.kind`. For each event that the API sends, the histogram `mu.subscriber.lag` SHALL get the gap from that event to the last event of the journal. It SHALL count in the sum `mu.subscriber.lagged` each stream that a lag ended.

#### Scenario: The events of a world
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** a client calls `Send` for `alpha/aria` twice, and the server gets SIGTERM
- **THEN** the last export of `mu.journal.events` for `mu.world.name` `alpha/aria` and `mu.event.kind` `input` has the value 2

#### Scenario: The lag of a subscriber
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** a client subscribes, reads three events, and the server gets SIGTERM
- **THEN** the last export of `mu.subscriber.lag` has a count of at least 3

#### Scenario: A stream that a lag ended
- **GIVEN** a journal whose live channel holds four events, and a stream of the API that read its `Hello` and no event
- **WHEN** five events are appended before the stream reads again
- **THEN** the stream ends with `resource_exhausted`
- **AND** the server records 1 in `mu.subscriber.lagged`

### Requirement: Metrics of the worlds
The server SHALL count each dropped command in the sum `mu.commands.dropped`. Its attributes SHALL be `mu.world.name` and `mu.drop.reason`, `depth` or `rate`. It SHALL count each script error in the sum `mu.script.errors`, with `mu.world.name` and `mu.script.error.kind`. It SHALL count each keepalive NOP in the sum `mu.keepalive.sent`, with `mu.world.name`. It SHALL count each anti-idle line that the game gets in the sum `mu.anti_idle.sent`, with `mu.world.name`.

#### Scenario: A command past the depth limit
- **GIVEN** a world with the depth limit of 8, and a handler that answers each event of the world with one `Echo`
- **WHEN** a client sends one line, so that the chain of `Echo` commands passes the depth 8
- **THEN** the server records 1 in `mu.commands.dropped` with `mu.drop.reason` equal to `depth`
- **AND** it records 1 in `mu.script.errors` for that world, with `mu.script.error.kind` equal to `depth`

#### Scenario: A command over the rate
- **GIVEN** a world with a paused clock and the rate limit of 20 commands in each second
- **AND** a handler that sends 25 commands for one event
- **WHEN** the engine handles the 25 commands
- **THEN** the server records 5 in `mu.commands.dropped` for that world, with `mu.drop.reason` equal to `rate`
- **AND** it records 1 in `mu.script.errors` for that world, with `mu.script.error.kind` equal to `rate`

#### Scenario: Commands at the rate
- **GIVEN** a world with a paused clock and the rate limit of 20 commands in each second
- **AND** a handler that sends 20 commands for one event
- **WHEN** the engine handles the 20 commands
- **THEN** the server records no value of `mu.commands.dropped` for that world

#### Scenario: The keepalive lines
- **GIVEN** a world on a paused clock with `keepalive.mode = "idle"` and `keepalive.seconds = 60`, connected at the time 0
- **WHEN** the clock reaches 130
- **THEN** the server records 2 in `mu.keepalive.sent` for that world

#### Scenario: The anti-idle lines
- **GIVEN** a world on a paused clock with `keepalive.mode = "off"`, `anti_idle.mode = "idle"`, `anti_idle.command = "@@"` and `anti_idle.seconds = 60`, connected at the time 0
- **WHEN** the clock reaches 130
- **THEN** the server records 2 in `mu.anti_idle.sent` for that world
- **AND** it records no value of `mu.keepalive.sent` for that world

### Requirement: The gauge of the world state
The gauge `mu.world.state` SHALL carry `mu.world.name` and `mu.world.state.name`, one of `connecting`, `connected`, `reconnecting` and `disconnected`. Its value SHALL be 1 for the current state of the world, and 0 for each state that it left. A world SHALL report `disconnected` from the start of the server.

#### Scenario: A world that never connects
- **GIVEN** a server that exports to a fake collector, and a configuration that holds the world `alpha/aria`
- **WHEN** the server starts and gets SIGTERM
- **THEN** the last export of `mu.world.state` for `alpha/aria` has the value 1 for `disconnected`

#### Scenario: The state at the stop
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** the world connects at the start, and the server gets SIGTERM
- **THEN** the last export of `mu.world.state` for `alpha/aria` has the value 1 for `disconnected` and 0 for `connected`

#### Scenario: A world that waits to reconnect
- **GIVEN** a world that was connected and is now in the state `reconnecting`
- **WHEN** a test reads the gauge `mu.world.state` of the world
- **THEN** it has the value 1 for `reconnecting` and 0 for `connected`

### Requirement: Metrics of a failing journal
The server SHALL count each failed try of an append in the sum `mu.journal.failures`. It SHALL count each world that the journal halted in the sum `mu.journal.halts`. Both sums SHALL carry `mu.world.name`.

#### Scenario: Failed tries of an append
- **GIVEN** a connected world `alpha/aria` that exports to a fake collector, and a journal that fails its next 2 records
- **WHEN** the game sends a line
- **THEN** the server records 2 in `mu.journal.failures` for `alpha/aria`
- **AND** the server records no value of `mu.journal.halts`

#### Scenario: A world that the journal halted
- **GIVEN** a connected world `alpha/aria` that exports to a fake collector, and a journal that fails each record
- **WHEN** the game sends a line, and the retry of its record runs out
- **THEN** the server records 1 in `mu.journal.halts` for `alpha/aria`
- **AND** the server records 10 in `mu.journal.failures` for `alpha/aria`, 9 tries of the line and one try of the disconnect

### Requirement: A span and a metric for each fetch of a picture
WHEN the server fetches a picture, it SHALL make one span `image.fetch` with `mu.world.name` and `mu.image.result`, and it SHALL add 1 to the sum `mu.image.fetches` with the same two attributes. The result SHALL be one of `ok`, `blocked`, `redirects`, `status`, `too-large`, `too-slow`, `not-a-picture`, `too-many-pixels` and `failed`. A result other than `ok` SHALL set the status `ERROR` on the span.

#### Scenario: A fetch
- **GIVEN** a server with the in-memory exporters
- **WHEN** a client asks for a picture of `alpha/aria`, and the host serves it
- **THEN** there is one span `image.fetch` with `mu.world.name` equal to `alpha/aria` and the result `ok`, and the sum holds 1 for it

#### Scenario: A refused address
- **WHEN** a client asks for a picture at a private address
- **THEN** the span has the result `blocked` and the status `ERROR`

#### Scenario: A kept picture
- **GIVEN** the server keeps a picture
- **WHEN** a client asks for it again
- **THEN** no new span `image.fetch` comes

### Requirement: The span of a search carries its counts
The span of the call `SearchLines` SHALL carry `mu.search.examined`, the count of the lines that the call examined, and `mu.search.matches`, the count of the lines of its reply, as numbers. It SHALL carry `mu.search.indexed`, which is true when the index of the journal file gave the lines to examine. The span SHALL NOT carry the query.

#### Scenario: The span of a search
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` exports to a fake collector, and a client called `Send` for `alpha/aria` with the text `say marker-5`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `marker-5` and the kind `LINE_KIND_SENT`, and the server gets SIGTERM
- **THEN** the collector got a span named `mu.v1.ViewService/SearchLines` with `mu.world.name` equal to `alpha/aria`
- **AND** that span has `mu.search.matches` equal to 1 and `mu.search.indexed` equal to true

#### Scenario: A search with a short word
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` exports to a fake collector
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `ox`, and the server gets SIGTERM
- **THEN** the span named `mu.v1.ViewService/SearchLines` has `mu.search.indexed` equal to false

### Requirement: The metric of the dropped prompts
WHEN the server drops a prompt with no visible text, it SHALL add 1 to the sum `mu.prompts.dropped`, with the attribute `mu.world.name`. The metric SHALL NOT carry the text of the prompt.

#### Scenario: Two keepalives and one prompt
- **GIVEN** the world `alpha/aria` is connected to a fake game
- **WHEN** the game sends ESC `[0m` and GA two times, and then `HP 10> ` and GA
- **THEN** the server records 2 in `mu.prompts.dropped` for `alpha/aria`
- **AND** it records 1 in `mu.journal.events` for that world with `mu.event.kind` equal to `prompt`

#### Scenario: A world with no keepalive
- **WHEN** the game of a world sends only lines and prompts with visible text
- **THEN** the server records no value of `mu.prompts.dropped` for that world

### Requirement: A call that the server refuses for its scope leaves a span and a warning
WHEN the server refuses a call because the scope of its caller is too low, the server SHALL make the span of that call with the status `error` and with `rpc.connect_rpc.error_code` equal to `permission_denied`. It SHALL also write one warning to its log, within the limit of the requirement "The warnings of refusals have a limit". The warning SHALL hold the service, the method, the listener and the scope of the caller, the name of a paired device, and no value of the request.

#### Scenario: The span of a refused call
- **GIVEN** a test that reads the spans of an API whose caller has the scope `play`
- **WHEN** the client calls `StopServer`
- **THEN** the test reads one span named `mu.v1.ServerService/StopServer` with the status `error` and `rpc.connect_rpc.error_code` equal to `permission_denied`
- **AND** that span has `mu.scope` equal to `play`

#### Scenario: The warning of a refused call
- **GIVEN** a test that reads the log of an API whose caller has the scope `read`
- **WHEN** the client calls `Send` for `alpha/aria` with the text `marker-4b7d`
- **THEN** the log holds one warning, with `mu.v1.PlayService`, `Send`, the listener and `read`
- **AND** the log does not hold `marker-4b7d`
- **AND** the span named `mu.v1.PlayService/Send` has no `mu.world.name`

#### Scenario: An allowed call writes no warning
- **GIVEN** a test that reads the log of an API whose caller has the scope `read`
- **WHEN** the client calls `ListWorlds`
- **THEN** the log holds no warning

### Requirement: The telemetry holds no presence
No span, metric or log line of the presence SHALL hold a read position, a current world, a time of the last use, or the device name of a client on the host. For a paired device, `mu.device` of the span is the only trace.

#### Scenario: A report in the export
- **GIVEN** a server that exports to a fake collector, with its log at the level `debug`, and a journal with 4711 events
- **WHEN** a client on the Unix socket with the device name `quiet-otter` reports the position 4711, another client reads it from `WatchPresence`, and the server stops
- **THEN** no name, no value and no log line of the export holds `quiet-otter`, or `4711` as a whole number
- **AND** the span of `ReportPresence` has no `mu.world.name`
