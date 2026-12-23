# Spec Delta

## ADDED Requirements

### Requirement: An API span names its listener and its scope
The span of each API call with a caller SHALL carry `mu.listener`, the listener that the call came through, and `mu.scope`, the scope of its caller. The value of `mu.listener` for the Unix socket SHALL be `unix`. The values of `mu.scope` SHALL be `read`, `play` and `owner`.

#### Scenario: A call on the Unix socket
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** a client calls `Send` for `alpha/aria` on the Unix socket, and the server gets SIGTERM
- **THEN** the span named `mu.v1.PlayService/Send` has `mu.listener` equal to `unix` and `mu.scope` equal to `owner`

#### Scenario: A stream on the Unix socket
- **GIVEN** a server that exports to a fake collector
- **WHEN** a client subscribes on the Unix socket, and the server gets SIGTERM
- **THEN** the span named `mu.v1.ViewService/Subscribe` has `mu.listener` equal to `unix` and `mu.scope` equal to `owner`

### Requirement: A call that the server refuses for its scope leaves a span and a warning
WHEN the server refuses a call because the scope of its caller is too low, the server SHALL make the span of that call with the status `error` and with `rpc.connect_rpc.error_code` equal to `permission_denied`. It SHALL also write one warning to its log. The warning SHALL hold the service, the method, the listener and the scope of the caller, and no value of the request.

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
- **AND** the span named `mu.v1.PlayService/Send` has no `mu.world`

#### Scenario: An allowed call writes no warning
- **GIVEN** a test that reads the log of an API whose caller has the scope `read`
- **WHEN** the client calls `ListWorlds`
- **THEN** the log holds no warning

## MODIFIED Requirements

### Requirement: A span for each API call
The server SHALL make one span for each call that reaches its handler, or that it refuses for its scope or its missing caller. Its name SHALL be `mu.v1.<service>/<method>`. It SHALL carry `rpc.system`, `rpc.service` and `rpc.method`. If an allowed call names a world, it SHALL carry `mu.world`. If the handler or the check returns an error, it SHALL have the status `error` and `rpc.connect_rpc.error_code`. The span of a call that gives a stream SHALL end when the call returns the stream.

#### Scenario: The span of a Send
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** a client calls `Send` for `alpha/aria`, and the server gets SIGTERM
- **THEN** the collector got a span named `mu.v1.PlayService/Send` with `mu.world` equal to `alpha/aria`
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
The server SHALL make one span named `command` for each command that a world handles. It SHALL carry `mu.world`, `mu.command`, `mu.origin` and `mu.depth`. The values of `mu.command` SHALL be `send`, `connect`, `disconnect`, `login`, `refresh-player-names`, `echo`, `typed` and `emit`. The values of `mu.origin` SHALL be `player`, `script` and `system`. The span of a command from the API SHALL be a child of the span of that call. The span of a command that fails SHALL have the status `error`.

#### Scenario: A command under its call
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** a client calls `Send` for `alpha/aria`, and the server gets SIGTERM
- **THEN** the collector got a span named `command` with `mu.world` equal to `alpha/aria`, `mu.command` equal to `send` and `mu.origin` equal to `player`
- **AND** its parent is the span named `mu.v1.PlayService/Send`

#### Scenario: A command of the server
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector
- **WHEN** the server connects the world at the start, and gets SIGTERM
- **THEN** the collector got a span named `command` with `mu.command` equal to `connect` and `mu.origin` equal to `system`

#### Scenario: A command that fails
- **GIVEN** a server with the fake world `alpha/aria` that exports to a fake collector, and `alpha/aria` is disconnected
- **WHEN** a client calls `Send` for `alpha/aria`, and the server gets SIGTERM
- **THEN** the collector got a span named `command` with `mu.command` equal to `send` and the status `error`

### Requirement: The span of a search carries its counts
The span of the call `SearchLines` SHALL carry `mu.search.examined`, the count of the lines that the call examined, and `mu.search.matches`, the count of the lines of its reply, as numbers. It SHALL carry `mu.search.indexed`, which is true when the index of the journal file gave the lines to examine. The span SHALL NOT carry the query.

#### Scenario: The span of a search
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` exports to a fake collector, and a client called `Send` for `alpha/aria` with the text `say marker-5`
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `marker-5` and the kind `LINE_KIND_SENT`, and the server gets SIGTERM
- **THEN** the collector got a span named `mu.v1.ViewService/SearchLines` with `mu.world` equal to `alpha/aria`
- **AND** that span has `mu.search.matches` equal to 1 and `mu.search.indexed` equal to true

#### Scenario: A search with a short word
- **GIVEN** a server with `--journal-file <dir>/j.db` and the fake world `alpha/aria` exports to a fake collector
- **WHEN** a client calls `SearchLines` for `alpha/aria` with the query `ox`, and the server gets SIGTERM
- **THEN** the span named `mu.v1.ViewService/SearchLines` has `mu.search.indexed` equal to false
